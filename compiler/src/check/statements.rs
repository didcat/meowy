use super::{
    Checker, Result, Scope, Slot, Value,
    dependencies::{BindingIdentity, PointKind},
};
use crate::ast::{self, ExprKind, Span, StmtKind};
use crate::diagnostic::Diagnostic;
use crate::flow::FALSE;
use crate::hir::{self, Type};

impl Checker {
    #[cfg(test)]
    pub(crate) fn stmt(&mut self, stmt: &ast::Stmt) -> Result<Vec<hir::Stmt>> {
        self.checked_stmt(stmt).map(|(_, stmts)| stmts)
    }

    pub(crate) fn checked_stmt(
        &mut self,
        stmt: &ast::Stmt,
    ) -> Result<(hir::PointId, Vec<hir::Stmt>)> {
        if self.statements >= 65_536 || !self.flow.spend(1) {
            return Err(Diagnostic::unsupported(
                "statement lifetime budget exhausted",
                stmt.span,
            ));
        }
        let id = self.statements;
        self.statements += 1;
        self.track_site(id, stmt.span)?;
        let site = self.site.replace(id);
        self.statement.push((id, false));
        let result = self.stmt_point(stmt);
        let (_, used) = self.statement.pop().expect("statement lifetime");
        self.site = site;
        let (point, stmts) = result?;
        self.doc_stage(stmt.span.start)?;
        self.sites.get_mut(&id).expect("checked statement").complete = true;
        self.sites.get_mut(&id).expect("checked statement").point = Some(point);
        if used {
            Ok((point, vec![hir::Stmt::Statement { id, stmts }]))
        } else {
            Ok((point, stmts))
        }
    }

    pub(crate) fn stmt_point(
        &mut self,
        stmt: &ast::Stmt,
    ) -> Result<(hir::PointId, Vec<hir::Stmt>)> {
        self.with_continuation(stmt.span, "statement", |checker| {
            checker.with_point_id(PointKind::Stmt, stmt.span, |checker| {
                checker.stmt_body(stmt)
            })
        })
    }

    pub(crate) fn stmt_body(&mut self, stmt: &ast::Stmt) -> Result<Vec<hir::Stmt>> {
        if let Some(prepared) = self.pending_statement(stmt)? {
            self.pending_declaration_endpoint(
                self.point.expect("pending statement"),
                prepared,
                stmt.span,
            )?;
            return Ok(Vec::new());
        }
        match &stmt.kind {
            StmtKind::GenericFunction { .. } => {
                self.declare_generic(stmt)?;
                Ok(Vec::new())
            }
            StmtKind::Bind {
                name,
                ty,
                mutable,
                value,
            } => {
                if let ExprKind::Function { params, body } = &value.kind {
                    if *mutable {
                        return Err(Diagnostic::unsupported(
                            "mutable function bindings",
                            stmt.span,
                        ));
                    }
                    if let Some(annotation) = ty
                        && self.meta_annotation(annotation)?
                    {
                        let helper = self.type_helper(name, annotation, params, body, stmt.span)?;
                        self.declare(name, helper, stmt.span)?;
                        self.identity_binding_endpoint(
                            self.point.expect("type helper"),
                            BindingIdentity::Helper,
                            stmt.span,
                        )?;
                        return Ok(Vec::new());
                    }
                    self.discover_captures(name, params, body)?;
                    let function =
                        self.declare_function(name, ty.as_ref(), params, body, stmt.span)?;
                    if self.environments.contains_key(&function) {
                        return self.capture_snapshot(function, stmt.span);
                    }
                    self.function_declaration_endpoint(
                        self.point.expect("function declaration"),
                        function,
                        stmt.span,
                    )?;
                    return Ok(Vec::new());
                }
                if let Some(annotation) = ty
                    && self.meta_annotation(annotation)?
                {
                    if *mutable {
                        return Err(Diagnostic::unsupported(
                            "mutable type-value bindings",
                            stmt.span,
                        ));
                    }
                    let value = self.meta_binding(value, annotation)?;
                    self.declare(name, value, stmt.span)?;
                    self.identity_binding_endpoint(
                        self.point.expect("meta binding"),
                        BindingIdentity::Type,
                        stmt.span,
                    )?;
                    return Ok(Vec::new());
                }
                if let Some(mut symbol) = self.binding_symbol(value)?
                    && !matches!(
                        symbol,
                        Value::Local { .. }
                            | Value::Constant(_)
                            | Value::Foundation(crate::foundation::Item::Heap)
                    )
                    && !((*mutable || ty.is_some())
                        && (matches!(symbol, Value::Static { .. } | Value::Manifest(_))
                            || (matches!(symbol, Value::FileModule { .. })
                                && self.field_copy(value))))
                {
                    if let Some(ty) = ty
                        && !*mutable
                        && matches!(symbol, Value::Function { .. } | Value::Generic(_))
                    {
                        self.function_pointer(&mut symbol, ty, value.span, stmt.span)?;
                    } else if *mutable || ty.is_some() {
                        return Err(Diagnostic::unsupported(
                            "annotated or mutable compile-time identity bindings",
                            stmt.span,
                        ));
                    }
                    let identity = BindingIdentity::capture(&symbol);
                    self.declare(name, symbol, stmt.span)?;
                    if let Some(identity) = identity {
                        self.identity_binding_endpoint(
                            self.point.expect("identity binding"),
                            identity,
                            stmt.span,
                        )?;
                    }
                    return Ok(Vec::new());
                }
                let expected = ty.as_ref().map(|ty| self.construct_type(ty)).transpose()?;
                let (input, value, exports) = if name.starts_with('\0') {
                    let (input, value, module) =
                        self.module_value_point(value, expected.as_ref())?;
                    (Some(input), value, Some(module))
                } else {
                    let (input, value) = self.expr_point(value, expected.as_ref())?;
                    (Some(input), value, None)
                };
                let ty = expected.unwrap_or_else(|| value.ty.clone());
                if name.starts_with('\0')
                    && name != "\0module0"
                    && (ty.has_mutable_fields()
                        || (ty != Type::Null
                            && ty != Type::Never
                            && !crate::borrow::carried::eligible(&ty, &mut self.flow, stmt.span)?))
                {
                    return Err(Diagnostic::unsupported(
                        "file-module exports outside immutable reference-free values",
                        stmt.span,
                    ));
                }
                if *mutable
                    && ty.has_reference()
                    && !matches!(ty, Type::Reference(_) | Type::Exclusive(_))
                    && !ty.fixed_borrowed_value()
                {
                    return Err(Diagnostic::unsupported(
                        "mutable reference bindings",
                        stmt.span,
                    ));
                }
                let id = self.local(ty.clone());
                self.track_reference(id, &value, false)?;
                self.track_reference_cell(id, &value, false)?;
                self.track_record_references(id, &value, false)?;
                self.capture_record_shapes(id, &value)?;
                if self.control || self.derived_expr(&value) {
                    self.mark_derived(id);
                }
                if let Some(exports) = exports {
                    self.exports.insert(id, exports);
                }
                if !*mutable && let Some(fact) = self.list_fact(&value) {
                    self.lengths.insert(id, fact);
                }
                if *mutable {
                    self.proofs.mutable.insert(id);
                }
                self.places.insert(id);
                let constant = if *mutable || self.derived.contains(&id) {
                    None
                } else {
                    self.constant(&value)
                };
                if !*mutable && !name.starts_with('\0') {
                    if let Some(mut input) = self.integer_input(&value, &ty) {
                        input.derived |= self.derived.contains(&id);
                        self.inputs.insert(id, input);
                    }
                    if let Some(mut input) = self.boolean_input(&value, &ty) {
                        input.derived |= self.derived.contains(&id);
                        self.bool_inputs.insert(id, input);
                    }
                    if let Some(mut input) = self.record_input(&value, &ty) {
                        input.input.derived |= self.derived.contains(&id);
                        self.record_inputs.insert(id, input);
                    }
                }
                self.declare(
                    name,
                    Value::Local {
                        id,
                        ty,
                        mutable: *mutable,
                        owner: self.owner,
                        constant,
                    },
                    stmt.span,
                )?;
                self.storage_operation(
                    self.point.expect("binding statement"),
                    super::dependencies::OperationKind::Bind,
                    id,
                    input,
                    stmt.span,
                )?;
                Ok(vec![hir::Stmt::Bind { id, value }])
            }
            StmtKind::TypeAlias {
                name,
                params,
                ty,
                exported,
            } => {
                self.declare_alias(name, params, ty, *exported, stmt.span)?;
                self.type_alias_endpoint(self.point.expect("type alias statement"), stmt.span)?;
                Ok(Vec::new())
            }
            StmtKind::Assign { target, value } => {
                let mut form = target;
                while let ExprKind::Group(value) = &form.kind {
                    form = value;
                }
                let number = self.numeric_expression(form);
                let form = number.as_deref().unwrap_or(form);
                if let ExprKind::Unary { op, value: pointer } = &form.kind
                    && op == "*"
                {
                    let (address, target) = self.expr_point(pointer, None)?;
                    if target.ty.pointee().is_some_and(|ty| {
                        !matches!(ty, Type::Bool | Type::Int { .. } | Type::Float { .. })
                    }) {
                        return Err(Diagnostic::unsupported(
                            "indirect stores outside scalar storage",
                            form.span,
                        ));
                    }
                    let Type::Exclusive(ty) = &target.ty else {
                        return Err(Self::error(
                            "E305",
                            "indirect mutation requires exclusive access",
                            form.span,
                        ));
                    };
                    let origins = self.store_target_origins(&target);
                    let (input, value) = self.expr_point(value, Some(ty))?;
                    if self.control || self.derived_expr(&target) || self.derived_expr(&value) {
                        let origins = self.reference_origins(&target)?;
                        if !origins.complete {
                            return Err(Diagnostic::unsupported(
                                "proof dependency tracking for indirect store origins",
                                form.span,
                            ));
                        }
                        for root in origins.roots {
                            self.mark_derived(root);
                        }
                    }
                    self.forget_mutable();
                    self.store_operation(
                        self.point.expect("indirect store statement"),
                        address,
                        input,
                        origins?,
                        form.span,
                    )?;
                    return Ok(vec![hir::Stmt::Store {
                        target,
                        value,
                        span: form.span,
                    }]);
                }
                if matches!(form.kind, ExprKind::Index { .. } | ExprKind::Field { .. }) {
                    return Ok(vec![self.write_path(target, value)?]);
                }
                let Some(name) = self.value_name(target) else {
                    return Err(Diagnostic::unsupported(
                        "assignment through fields or references",
                        target.span,
                    ));
                };
                let Value::Local {
                    id, ty, mutable, ..
                } = self.value(name, target.span)?
                else {
                    return Err(Self::error(
                        "E305",
                        "assignment requires a mutable local binding",
                        target.span,
                    ));
                };
                if !mutable {
                    return Err(Self::error(
                        "E305",
                        format!("binding `{name}` is immutable"),
                        target.span,
                    ));
                }
                if !self.places.contains(&id) && !self.proofs.aliases.contains_key(&id) {
                    return Err(Diagnostic::unsupported(
                        "assignment to emitted result bindings",
                        target.span,
                    ));
                }
                let (input, value) = self.expr_point(value, Some(&ty))?;
                self.track_reference(id, &value, true)?;
                self.track_reference_cell(id, &value, true)?;
                self.track_record_references(id, &value, true)?;
                if self.control || self.derived_expr(&value) {
                    self.mark_derived(id);
                }
                self.forget(id);
                self.storage_operation(
                    self.point.expect("assignment statement"),
                    super::dependencies::OperationKind::Write,
                    id,
                    Some(input),
                    stmt.span,
                )?;
                Ok(vec![hir::Stmt::Assign { id, value }])
            }
            StmtKind::Emit {
                label,
                name,
                ty,
                mutable,
                value,
            } => self.emit(
                label.as_deref(),
                name.as_deref(),
                ty.as_ref(),
                *mutable,
                value,
                stmt.span,
            ),
            StmtKind::Match { arms } => {
                let mut stmts = Vec::new();
                let mut points = Vec::new();
                for (condition, body) in arms {
                    self.control |= self.continuation_control();
                    let Some(condition) = condition else {
                        return Err(Diagnostic::unsupported("matcher fallback arms", stmt.span));
                    };
                    let (point, branch) =
                        self.with_point_id(PointKind::Match, condition.span, |checker| {
                            let (test, (input, condition)) = checker.with_point_id(
                                PointKind::Condition,
                                condition.span,
                                |checker| checker.expr_point(condition, None),
                            )?;
                            if condition.ty != Type::Bool {
                                return Err(Self::error(
                                    "E215",
                                    format!("matcher requires boolean, found {:?}", condition.ty),
                                    condition.span,
                                ));
                            }
                            let dependent = checker.control || checker.derived_expr(&condition);
                            let guard = checker.guard(&condition);
                            let absent = checker.flow.not(guard);
                            let skipped = checker.flow.and(checker.reach, absent);
                            checker.reach = checker.flow.and(checker.reach, guard);
                            let control = checker.control;
                            checker.control |= checker.derived_expr(&condition);
                            let depth = checker.scopes.len();
                            checker.scopes.push(Scope::default());
                            let then =
                                checker.with_point_id(PointKind::Then, body.span, |checker| {
                                    checker.stmt_point(body)
                                });
                            checker.scopes.truncate(depth);
                            checker.control = control;
                            checker.reach = checker.flow.or(checker.reach, skipped);
                            let (taken, (content, then)) = then?;
                            let (skipped, ()) =
                                checker
                                    .with_point_id(PointKind::Else, condition.span, |_| Ok(()))?;
                            let point = checker.point.expect("matcher point");
                            checker.region_edges(test, input, condition.span)?;
                            checker.region_edges(taken, content, body.span)?;
                            checker.branch_edges(point, test, taken, skipped, condition.span)?;
                            checker.branch_input(point, input, true, dependent, condition.span)?;
                            Ok(hir::Stmt::If {
                                point: Some(point),
                                condition,
                                then,
                                otherwise: Vec::new(),
                            })
                        })?;
                    points.push(Some(point));
                    stmts.push(branch);
                }
                self.matcher_endpoints(self.point.expect("matcher statement"), points, stmt.span)?;
                Ok(stmts)
            }
            StmtKind::Expr(value) => {
                if let ExprKind::Call { callee, args } = &value.kind
                    && let Some(Value::Control {
                        target,
                        restart,
                        owner,
                    }) = self.symbol(callee)?
                {
                    Self::scope_arguments(args, value.span)?;
                    if owner != self.owner {
                        return Err(Self::error(
                            "E201",
                            "scope operation cannot cross a function",
                            value.span,
                        ));
                    }
                    let index = self
                        .frames
                        .iter()
                        .position(|frame| frame.id == target)
                        .ok_or_else(|| {
                            Self::error(
                                "E201",
                                "scope operation escaped its target lifetime",
                                value.span,
                            )
                        })?;
                    let entered = self.reach;
                    let first = self.frames[index].first;
                    if restart {
                        let start = self.frames[index].start;
                        for frame in &self.frames[..index] {
                            for (name, slots) in &frame.slots {
                                for slot in slots {
                                    if slot.order >= start
                                        && self.flow.overlap(self.reach, slot.guard)
                                    {
                                        let unsupported = || {
                                            Diagnostic::unsupported(
                                                "restart after an emission into an enclosing scope",
                                                value.span,
                                            )
                                        };
                                        let expected = frame
                                            .expected
                                            .as_ref()
                                            .filter(|_| {
                                                !frame.partial && (!frame.primary || name.is_none())
                                            })
                                            .ok_or_else(unsupported)?;
                                        crate::borrow_contract::type_weight(
                                            expected,
                                            &mut self.flow,
                                            value.span,
                                        )?;
                                        let (_, ty) = crate::borrow::slot(expected, name)
                                            .ok_or_else(unsupported)?;
                                        if !crate::borrow::carried::eligible(
                                            ty,
                                            &mut self.flow,
                                            value.span,
                                        )? || *ty != slot.ty
                                        {
                                            return Err(unsupported());
                                        }
                                        let size = name.as_ref().map_or(0, String::len) + 1;
                                        if !self.flow.spend(size.saturating_mul(
                                            self.proofs.carried.len().checked_ilog2().unwrap_or(0)
                                                as usize
                                                + 2,
                                        )) {
                                            return Err(Diagnostic::unsupported(
                                                "carried publication budget exhausted",
                                                value.span,
                                            ));
                                        }
                                        let key = (frame.id, name.clone());
                                        if self.proofs.carried.len()
                                            >= crate::borrow::carried::MAX_SLOTS
                                            && !self.proofs.carried.contains_key(&key)
                                        {
                                            return Err(Diagnostic::unsupported(
                                                "carried publication budget exhausted",
                                                value.span,
                                            ));
                                        }
                                        self.proofs.carried.entry(key).or_insert(
                                            crate::borrow::carried::Slot {
                                                ty: ty.clone(),
                                                span: value.span,
                                            },
                                        );
                                    }
                                }
                            }
                        }
                        self.forget_mutable();
                    } else {
                        self.track_leave_control(index, value.span)?;
                        let leaves = self.frames[index].leaves;
                        self.frames[index].leaves = self.flow.or(leaves, self.reach);
                    }
                    self.reach = FALSE;
                    return Ok(vec![if restart {
                        if self.restarts >= 65_536
                            || !self.flow.spend(
                                self.proofs.frontiers.len().checked_ilog2().unwrap_or(0) as usize
                                    + 4,
                            )
                        {
                            return Err(Diagnostic::unsupported(
                                "restart site budget exhausted",
                                value.span,
                            ));
                        }
                        let site = self.restarts;
                        self.track_restart_input(site, target, value.span)?;
                        self.restarts += 1;
                        self.proofs.frontiers.insert(
                            site,
                            crate::borrow::frontier::Frontier {
                                target,
                                first,
                                entered,
                            },
                        );
                        self.scope_exit(
                            self.point.expect("restart statement"),
                            target,
                            Some(site),
                            value.span,
                        )?;
                        hir::Stmt::Restart { target, site }
                    } else {
                        let point = self.point.expect("leave statement");
                        self.scope_exit(point, target, None, value.span)?;
                        hir::Stmt::Leave {
                            target,
                            point: Some(point),
                        }
                    }]);
                }
                let (root, value) = self.expr_point(value, None)?;
                if let Some(point) = self.point {
                    self.region_edges(point, root, stmt.span)?;
                }
                Ok(vec![hir::Stmt::Expr(value)])
            }
            StmtKind::Forward { .. } => Err(Self::error(
                "E221",
                "forward signature is not in a definition group",
                stmt.span,
            )),
        }
    }

    pub(crate) fn emit(
        &mut self,
        label: Option<&str>,
        name: Option<&str>,
        annotation: Option<&ast::TypeExpr>,
        mutable: bool,
        value: &ast::Expr,
        span: Span,
    ) -> Result<Vec<hir::Stmt>> {
        if label.is_none()
            && name.is_some()
            && self.owner == 0
            && self.scopes.len() == self.module.depth
            && self
                .frames
                .last()
                .is_some_and(|frame| frame.id == self.module.block)
            && self.pending_query(value)?.is_some()
        {
            if annotation
                .map(|ty| self.spec(ty))
                .transpose()?
                .is_none_or(|ty| matches!(ty, super::Spec::Descriptor(_)))
            {
                return Err(Diagnostic::unsupported(
                    "proof descriptor metadata exports",
                    span,
                ));
            }
            return Err(Self::error(
                "E223",
                "proof descriptors cannot enter runtime exports",
                span,
            ));
        }
        if self.export_type_value(label, name, annotation, mutable, value, span)? {
            self.identity_binding_endpoint(
                self.point.expect("meta export"),
                BindingIdentity::Type,
                span,
            )?;
            return Ok(Vec::new());
        }
        if let Some(function) =
            self.export_function(label, name, annotation, mutable, value, span)?
        {
            self.function_declaration_endpoint(
                self.point.expect("function export"),
                function,
                span,
            )?;
            return Ok(Vec::new());
        }
        if mutable && name.is_none() {
            return Err(Diagnostic::unsupported("mutable primary emissions", span));
        }
        let target = match label {
            Some(name) => self.label(name, span)?,
            None => self.frames.last().expect("frame").id,
        };
        let frame = self
            .frames
            .iter()
            .find(|frame| frame.id == target)
            .expect("frame");
        let union = frame
            .expected
            .as_ref()
            .filter(|ty| Self::record_union(ty))
            .cloned();
        let record = if name.is_none() && matches!(frame.expected, Some(Type::Record { .. })) {
            frame.expected.clone()
        } else {
            None
        };
        let primary = frame.primary && name.is_none();
        let expected = match (&frame.expected, name) {
            (_, Some(_)) if frame.primary => None,
            (Some(ty), name) if Self::record_union(ty) => Self::union_slot(ty, name, mutable),
            (Some(Type::Record { primary, .. }), None) => Some(*primary.clone()),
            (Some(Type::Record { fields, .. }), Some(name)) => Some(
                fields
                    .iter()
                    .find(|field| field.name == name)
                    .map(|field| field.ty.clone())
                    .ok_or_else(|| {
                        Self::error(
                            "E207",
                            format!("field `{name}` is not in the expected record"),
                            span,
                        )
                    })?,
            ),
            (Some(ty), None) => Some(ty.clone()),
            (Some(_), Some(name)) => {
                return Err(Self::error(
                    "E207",
                    format!("scalar result cannot contain field `{name}`"),
                    span,
                ));
            }
            (None, _) => None,
        };
        let annotated = annotation.map(|ty| self.construct_type(ty)).transpose()?;
        if let (Some(expected), Some(annotated)) = (&expected, &annotated)
            && !expected.accepts(annotated)
        {
            return Err(Self::error(
                "E207",
                "emission annotation differs from the required slot type",
                span,
            ));
        }
        let forwarded =
            if name.is_some() && !mutable && annotation.is_none() && self.input_export(target) {
                self.forwarded_module(value)?
            } else {
                None
            };
        let (input, value) = if let Some(record) = record {
            self.composed_point(value, record, annotated.as_ref().or(expected.as_ref()))?
        } else if union.is_some() {
            if let Some(annotated) = annotated.as_ref() {
                self.expr_point(value, Some(annotated))?
            } else {
                self.expression_point(value, expected.as_ref())?
            }
        } else if primary && annotated.is_none() {
            self.primary_emission_point(value, expected.as_ref().expect("primary context"))?
        } else {
            self.expr_point(value, annotated.as_ref().or(expected.as_ref()))?
        };
        if value.ty == Type::Never {
            self.region_edges(self.point.expect("emission statement"), input, span)?;
            return Ok(vec![hir::Stmt::Expr(value)]);
        }
        if mutable && value.ty.has_reference() && !value.ty.fixed_borrowed_value() {
            return Err(Diagnostic::unsupported(
                "mutable reference-bearing record fields",
                span,
            ));
        }
        let mut stmts = Vec::new();
        let mut composed = None;
        if name.is_none()
            && matches!(value.ty, Type::Record { .. })
            && !union.as_ref().is_some_and(|ty| ty.accepts(&value.ty))
        {
            let ty = value.ty.clone();
            let id = self.local(ty.clone());
            composed = Some(id);
            self.track_record_references(id, &value, false)?;
            self.capture_record_shapes(id, &value)?;
            let local = hir::Expr {
                kind: hir::ExprKind::Local(id),
                ty: ty.clone(),
                span,
            };
            stmts.push(hir::Stmt::Bind { id, value });
            let Type::Record { primary, fields } = ty else {
                unreachable!()
            };
            self.write_slot(target, None, *primary.clone(), mutable, None, span)?;
            stmts.push(self.emission(
                target,
                None,
                hir::Expr {
                    kind: hir::ExprKind::Primary(Box::new(local.clone())),
                    ty: *primary,
                    span,
                },
            ));
            for (index, field) in fields.into_iter().enumerate() {
                self.write_slot(
                    target,
                    Some(field.name.clone()),
                    field.ty.clone(),
                    field.mutable,
                    None,
                    span,
                )?;
                stmts.push(self.emission(
                    target,
                    Some(field.name),
                    hir::Expr {
                        kind: hir::ExprKind::Field {
                            value: Box::new(local.clone()),
                            index,
                        },
                        ty: field.ty,
                        span,
                    },
                ));
            }
            self.composed_inputs(target, &stmts)?;
            if self.record_pointees.contains_key(&id)
                || self.record_cells.contains_key(&id)
                || self.record_shapes.contains_key(&id)
            {
                self.record_compositions.entry(target).or_default().push(id);
            }
        } else if let Some(name) = name {
            let ty = value.ty.clone();
            let id = self.local(ty.clone());
            self.track_reference(id, &value, false)?;
            self.track_reference_cell(id, &value, false)?;
            self.track_record_references(id, &value, false)?;
            self.capture_record_shapes(id, &value)?;
            if self.control || self.derived_expr(&value) {
                self.mark_derived(id);
            }
            if !mutable && let Some(fact) = self.list_fact(&value) {
                self.lengths.insert(id, fact);
            }
            self.write_slot(
                target,
                Some(name.into()),
                ty.clone(),
                mutable,
                self.list_fact(&value),
                span,
            )?;
            let binding = forwarded.clone().unwrap_or_else(|| Value::Local {
                id,
                ty: ty.clone(),
                mutable,
                owner: self.owner,
                constant: if mutable || self.derived_local(id) {
                    None
                } else {
                    self.constant(&value)
                },
            });
            self.declare(name, binding, span)?;
            if let Some(module) = forwarded {
                self.module.values.insert(name.into(), module);
            }
            if !mutable {
                self.export_input(target, name, id, &value);
            }
            stmts.push(hir::Stmt::Bind { id, value });
            let emission = self.emission(
                target,
                Some(name.into()),
                hir::Expr {
                    kind: hir::ExprKind::Local(id),
                    ty,
                    span,
                },
            );
            let hir::Stmt::Emit { id: emitted, .. } = &emission else {
                unreachable!()
            };
            let alias = self.slot_alias(id, target, name, *emitted, mutable, span)?;
            stmts.push(emission);
            stmts.push(alias);
        } else {
            self.write_slot(
                target,
                None,
                value.ty.clone(),
                mutable,
                self.list_fact(&value),
                span,
            )?;
            let emission = self.emission(target, None, value);
            self.primary_input(&emission);
            stmts.push(emission);
        }
        self.emission_operation(
            self.point.expect("emission statement"),
            input,
            composed,
            &stmts,
            span,
        )?;
        Ok(stmts)
    }

    pub(crate) fn emission(
        &mut self,
        target: hir::BlockId,
        field: Option<String>,
        value: hir::Expr,
    ) -> hir::Stmt {
        let id = self.proofs.emissions.len();
        self.proofs.emissions.insert(id, self.reach);
        hir::Stmt::Emit {
            id,
            target,
            field,
            value,
        }
    }

    pub(crate) fn write_slot(
        &mut self,
        target: usize,
        name: Option<String>,
        ty: Type,
        mutable: bool,
        list: Option<crate::list::Fact>,
        span: Span,
    ) -> Result<()> {
        if self.reach == FALSE {
            return Ok(());
        }
        if target == self.module.block
            && !self.module.values.is_empty()
            && let Some(name) = &name
        {
            if !self.flow.spend(name.len() + self.module.values.len() + 1) {
                return Err(Diagnostic::unsupported(
                    "module export budget exhausted",
                    span,
                ));
            }
            if self.module.values.contains_key(name) {
                return Err(Self::error(
                    "E205",
                    format!("module export `{name}` is already emitted"),
                    span,
                ));
            }
        }
        let frame = self
            .frames
            .iter()
            .find(|frame| frame.id == target)
            .expect("frame");
        let expected = match (&frame.expected, &name) {
            (Some(Type::Record { primary, .. }), None) => Some(primary.as_ref()),
            (Some(Type::Record { fields, .. }), Some(name)) => fields
                .iter()
                .find(|field| &field.name == name)
                .map(|field| &field.ty),
            (Some(ty), None) => Some(ty),
            _ => None,
        };
        if let (Some(Type::Record { fields, .. }), Some(name)) = (&frame.expected, &name)
            && fields
                .iter()
                .find(|field| &field.name == name)
                .is_some_and(|field| field.mutable != mutable)
        {
            return Err(Self::error(
                "E206",
                "result field mutability differs from its declaration",
                span,
            ));
        }
        if let Some(expected) = expected
            && !expected.accepts(&ty)
            && !frame.expected.as_ref().is_some_and(Self::record_union)
        {
            return Err(Self::error(
                "E207",
                format!("result slot has type {ty:?}, expected {expected:?}"),
                span,
            ));
        }
        if frame.expected.is_some()
            && expected.is_none()
            && !frame.primary
            && !frame.expected.as_ref().is_some_and(Self::record_union)
        {
            return Err(Self::error(
                "E207",
                "result field is absent from the expected type",
                span,
            ));
        }
        let slots = &mut self
            .frames
            .iter_mut()
            .find(|frame| frame.id == target)
            .expect("frame")
            .slots;
        let writes = slots.entry(name.clone()).or_default();
        if writes
            .iter()
            .any(|slot| self.flow.overlap(slot.guard, self.reach))
        {
            return Err(Self::error(
                "E205",
                format!(
                    "result {} may be emitted twice",
                    name.as_ref()
                        .map(|name| format!("field `{name}`"))
                        .unwrap_or_else(|| "primary".into())
                ),
                span,
            ));
        }
        writes.push(Slot {
            ty,
            mutable,
            guard: self.reach,
            order: self.writes,
            list,
        });
        self.writes += 1;
        Ok(())
    }
}
