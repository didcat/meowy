#[cfg(test)]
mod signatures;

use super::dependencies::Invocation;
use super::{Checker, Result, Scope, Spec, Value};
use crate::ast::{self, ExprKind, Span, StmtKind};
use crate::diagnostic::Diagnostic;
use crate::flow::TRUE;
use crate::hir::{self, Type};
use std::collections::BTreeMap;

#[derive(Debug)]
pub(crate) struct Forward {
    pub(crate) end: usize,
    pub(crate) functions: Vec<hir::FunctionId>,
    pub(crate) site: Option<hir::StatementId>,
}

impl Forward {
    pub(self) fn record(
        &mut self,
        id: hir::FunctionId,
        flow: &mut crate::flow::Flow,
        span: Span,
    ) -> Result<()> {
        if self.functions.len() >= crate::flow::MAX_NODES || !flow.spend(1) {
            return Err(Diagnostic::unsupported(
                "forward group identity budget exhausted",
                span,
            ));
        }
        self.functions.push(id);
        Ok(())
    }
}

impl Checker {
    pub(in crate::check) fn function_pointer(
        &mut self,
        item: &mut Value,
        annotation: &ast::TypeExpr,
        value: Span,
        span: Span,
    ) -> Result<hir::FunctionId> {
        let signature = self.construction_root(annotation.span, |checker| {
            checker.source_spec(annotation, true)
        })?;
        let Value::Function {
            id,
            params,
            result,
            erased,
        } = item
        else {
            return Err(Self::template_initializer(value));
        };
        if self.environments.contains_key(id) {
            return Err(Self::error(
                "E207",
                "a capturing function cannot become a function pointer",
                value,
            ));
        }
        if !matches!(signature,
            Spec::Function {params: ref expected, result: ref out}
                if params == expected && result.as_ref() == Some(out))
        {
            return Err(Self::error(
                "E207",
                "function pointer requires an identical parameter and result signature",
                span,
            ));
        }
        *erased = true;
        Ok(*id)
    }

    pub(crate) fn forward_point(
        &mut self,
        stmts: &[ast::Stmt],
        start: usize,
    ) -> Result<(hir::PointId, Forward)> {
        let first = stmts
            .get(start)
            .filter(|stmt| matches!(stmt.kind, StmtKind::Forward { .. }))
            .ok_or_else(|| {
                Diagnostic::unsupported("invalid forward group source", Span::default())
            })?;
        if self.statements >= 65_536 || !self.flow.spend(1) {
            return Err(Diagnostic::unsupported(
                "statement lifetime budget exhausted",
                first.span,
            ));
        }
        let id = self.statements;
        self.statements += 1;
        self.track_site(id, first.span)?;
        let site = self.site.replace(id);
        self.statement.push((id, false));
        let result = self.with_point_id(
            super::dependencies::PointKind::Stmt,
            first.span,
            |checker| checker.forward(stmts, start),
        );
        let (_, used) = self.statement.pop().expect("forward statement lifetime");
        self.site = site;
        let (point, mut group) = result?;
        let source = self.sites.get_mut(&id).expect("forward statement");
        source.complete = true;
        source.point = Some(point);
        group.site = used.then_some(id);
        Ok((point, group))
    }

    pub(crate) fn declare_function(
        &mut self,
        name: &str,
        annotation: Option<&ast::TypeExpr>,
        params: &[ast::Param],
        body: &ast::Block,
        span: Span,
    ) -> Result<hir::FunctionId> {
        let (args, result) =
            self.construction_root(Span::new(span.start, body.span.start), |checker| {
                let result = annotation
                    .map(|ty| checker.source_function(ty, true))
                    .transpose()?;
                let args: Vec<_> = params
                    .iter()
                    .map(|param| checker.source_function(&param.ty, true))
                    .collect::<Result<_>>()?;
                Ok((args, result))
            })?;
        let id = self.functions.len();
        self.functions.push(None);
        self.declare(
            name,
            Value::Function {
                id,
                erased: false,
                params: args.clone(),
                result: result.clone(),
            },
            span,
        )?;
        let params: Vec<_> = params.iter().zip(args).collect();
        let result = self.function(id, name, &params, body, result, span)?;
        if let Some(Value::Function { result: target, .. }) =
            self.scopes.last_mut().expect("scope").values.get_mut(name)
        {
            *target = Some(result);
        }
        Ok(id)
    }

    pub(crate) fn forward(&mut self, stmts: &[ast::Stmt], start: usize) -> Result<Forward> {
        let mut index = start;
        let mut names = BTreeMap::new();
        let mut group = Forward {
            end: start,
            functions: Vec::new(),
            site: None,
        };
        while let Some(ast::Stmt {
            kind: StmtKind::Forward { name, ty },
            span,
        }) = stmts.get(index)
        {
            let Spec::Function { params, result } =
                self.construction_root(ty.span, |checker| checker.source_spec(ty, true))?
            else {
                return Err(Self::error(
                    "E221",
                    "forward declarations require a concrete function signature",
                    *span,
                ));
            };
            let id = self.functions.len();
            self.functions.push(None);
            self.declare(
                name,
                Value::Function {
                    id,
                    erased: false,
                    params: params.clone(),
                    result: Some(result.clone()),
                },
                *span,
            )?;
            names.insert(name.clone(), (id, params, result));
            group.record(id, &mut self.flow, *span)?;
            index += 1;
        }
        let count = names.len();
        if self.documentation.is_some() {
            for stmt in &stmts[start..index] {
                self.doc_stage(stmt.span.start)?;
            }
        }
        if let Some(model) = self.documentation.as_mut() {
            for stmt in stmts.iter().skip(index).take(count) {
                model.spend(1)?;
                let (StmtKind::Bind {
                    name,
                    mutable: false,
                    value,
                    ..
                }
                | StmtKind::Emit {
                    name: Some(name),
                    label: None,
                    mutable: false,
                    value,
                    ..
                }) = &stmt.kind
                else {
                    continue;
                };
                model.spend(name.len() + count.checked_ilog2().unwrap_or(0) as usize + 1)?;
                if names.contains_key(name) && matches!(value.kind, ExprKind::Function { .. }) {
                    self.scopes
                        .last_mut()
                        .expect("scope")
                        .doc_values
                        .insert(name.clone(), stmt.span.start);
                }
            }
        }
        let mut exports = Vec::new();
        for _ in 0..count {
            let stmt = stmts.get(index).ok_or_else(|| {
                Self::error(
                    "E221",
                    "forward function group is missing a definition",
                    stmts[start].span,
                )
            })?;
            let (name, ty, params, body, exported) = match &stmt.kind {
                StmtKind::Bind {
                    name,
                    ty,
                    mutable: false,
                    value:
                        ast::Expr {
                            kind: ExprKind::Function { params, body },
                            ..
                        },
                } => (name, ty, params, body, false),
                StmtKind::Emit {
                    label: None,
                    name: Some(name),
                    ty,
                    mutable: false,
                    value:
                        ast::Expr {
                            kind: ExprKind::Function { params, body },
                            ..
                        },
                } => (name, ty, params, body, true),
                _ => {
                    return Err(Self::error(
                        "E221",
                        "only the reserved function definitions may follow forward signatures",
                        stmt.span,
                    ));
                }
            };
            let (id, expected_params, expected_result) = names.remove(name).ok_or_else(|| {
                Self::error(
                    "E221",
                    format!("`{name}` is not a pending forward definition"),
                    stmt.span,
                )
            })?;
            if exported {
                if self.owner != 0
                    || self
                        .frames
                        .last()
                        .is_none_or(|frame| frame.id != self.module.block)
                {
                    return Err(Diagnostic::unsupported(
                        "non-top-level forward exports",
                        stmt.span,
                    ));
                }
                self.charge_function_export(name, exports.len(), stmt.span)?;
                self.check_function_export(name, false, stmt.span)?;
            }
            let (actual_params, actual_result) =
                self.construction_root(Span::new(stmt.span.start, body.span.start), |checker| {
                    let result = ty
                        .as_ref()
                        .map(|ty| checker.source_type(ty, true))
                        .transpose()?
                        .unwrap_or(expected_result.clone());
                    let args = params
                        .iter()
                        .map(|param| checker.source_function(&param.ty, true))
                        .collect::<Result<Vec<_>>>()?;
                    Ok((args, result))
                })?;
            if expected_params != actual_params || actual_result != expected_result {
                return Err(Self::error(
                    "E221",
                    format!("definition of `{name}` does not match its reserved signature"),
                    stmt.span,
                ));
            }
            let params: Vec<_> = params.iter().zip(actual_params).collect();
            self.function(id, name, &params, body, Some(expected_result), stmt.span)
                .map_err(|error| {
                    if error.code == "B001" && error.message.contains("captur") {
                        Self::error(
                            "E221",
                            "forward functions cannot capture enclosing locals",
                            error.span,
                        )
                    } else {
                        error
                    }
                })?;
            if exported {
                exports.push((name.clone(), self.value(name, stmt.span)?));
            }
            index += 1;
        }
        self.module.values.extend(exports);
        group.end = index;
        Ok(group)
    }

    pub(crate) fn function(
        &mut self,
        id: usize,
        name: &str,
        params: &[(&ast::Param, Type)],
        body: &ast::Block,
        result: Option<Type>,
        span: Span,
    ) -> Result<Type> {
        let reach = std::mem::replace(&mut self.reach, TRUE);
        let owner = self.owner;
        self.owner = id + 1;
        if self.documentation.is_some() {
            self.scopes
                .last_mut()
                .expect("scope")
                .doc_values
                .insert(name.into(), span.start);
        }
        self.scopes.push(Scope::default());
        let mut ids = Vec::new();
        for (param, ty) in params {
            let id = self.local(ty.clone());
            self.places.insert(id);
            self.declare(
                &param.name,
                Value::Local {
                    id,
                    ty: ty.clone(),
                    mutable: false,
                    owner: self.owner,
                    constant: None,
                },
                param.span,
            )?;
            ids.push(id);
        }
        self.environment_parameters(id, &mut ids)?;
        let block = self.block(body, result.clone(), None)?;
        let result = result.unwrap_or_else(|| block.ty.clone());
        self.capture_parameters(id, &ids, span)?;
        self.functions[id] = Some(hir::Function {
            id,
            name: name.into(),
            params: ids,
            result: result.clone(),
            body: block,
        });
        self.doc_stage(span.start)?;
        self.scopes.pop();
        self.owner = owner;
        self.reach = reach;
        Ok(result)
    }

    pub(in crate::check) fn argument_error(error: Diagnostic) -> Diagnostic {
        if error.code == "E207" {
            Self::error("E212", error.message, error.span)
        } else {
            error
        }
    }

    pub(crate) fn call(
        &mut self,
        callee: &ast::Expr,
        args: &[ast::Expr],
        receiver: Option<&ast::Expr>,
        span: Span,
    ) -> Result<hir::Expr> {
        if receiver.is_none()
            && let ExprKind::Field { value, name } = &callee.kind
            && ["size", "add"].contains(&name.as_str())
            && self.symbol(value)?.is_none_or(|value| match value {
                Value::Local { .. }
                | Value::Constant(_)
                | Value::Static {
                    ty: Type::String, ..
                } => true,
                Value::Manifest(kind) => matches!(kind.as_ref(), super::manifest::Kind::List(_)),
                _ => false,
            })
        {
            return self.list_method(value, name, args, span);
        }
        let mut args: Vec<_> = receiver.into_iter().chain(args.iter()).collect();
        let mut inputs = Vec::new();
        let value = if let ExprKind::Specialize { value, types } = &callee.kind
            && let Some(Value::Generic(function)) = self.hint_symbol(value)
        {
            self.explicit_instance(&function, types, &mut args, span)?
        } else {
            let symbol = self.symbol(callee)?.ok_or_else(|| {
                Diagnostic::unsupported("indirect calls and callable fields", callee.span)
            })?;
            if let Value::Generic(function) = symbol {
                self.inferred_instance(&function, &mut args, span, &mut inputs)?
            } else {
                symbol
            }
        };
        let (kind, ty) = match value {
            Value::Foundation(item) => {
                return Err(Diagnostic::unsupported(
                    format!("runtime call to `{}`", item.name()),
                    callee.span,
                ));
            }
            Value::Print | Value::Panic => {
                if args.len() != 1 {
                    return Err(Self::error(
                        "E212",
                        "debug output operations take exactly one argument",
                        span,
                    ));
                }
                let mut parts = Vec::new();
                let points = self.format_parts(args[0], &mut parts)?;
                self.output_operation(
                    self.point.expect("output expression"),
                    matches!(value, Value::Panic),
                    &parts,
                    points,
                    span,
                )?;
                if matches!(value, Value::Print) {
                    (
                        hir::ExprKind::Print {
                            parts,
                            newline: true,
                        },
                        Type::Null,
                    )
                } else {
                    (hir::ExprKind::Panic { parts }, Type::Never)
                }
            }
            Value::Function {
                id,
                params,
                result,
                erased,
            } => {
                if params.len() != args.len() {
                    return Err(Self::error(
                        "E212",
                        format!(
                            "function expects {} arguments, found {}",
                            params.len(),
                            args.len()
                        ),
                        span,
                    ));
                }
                let result = result.ok_or_else(|| {
                    Diagnostic::unsupported(
                        "recursive functions without an explicit result annotation",
                        span,
                    )
                })?;
                let mutating = params.iter().any(|ty| matches!(ty, Type::Exclusive(_)));
                let mut values = Vec::new();
                let mut points = Vec::new();
                let mut prepared = inputs.into_iter();
                for (arg, ty) in args.into_iter().zip(params) {
                    let checked = match prepared.next() {
                        Some(input) => input.finish(self, arg, &ty),
                        None => self.expr_point(arg, Some(&ty)),
                    };
                    let (point, value) = checked.map_err(Self::argument_error)?;
                    points.push(point);
                    values.push(value);
                }
                self.environment_arguments(id, span, &mut points, &mut values)?;
                if self.manifest_check && self.owner == 0 {
                    if erased {
                        return Err(super::manifest::invalid(
                            "manifest calls require a proven pure target",
                            span,
                        ));
                    }
                    self.purity.push(super::purity::Requirement {
                        target: id,
                        context: super::purity::Context::Manifest,
                        span,
                    });
                }
                if mutating {
                    self.forget_mutable();
                }
                let site = self.calls;
                self.calls += 1;
                self.proofs.calls.insert(site, self.reach);
                self.invocation(Invocation {
                    point: self.point.expect("call expression"),
                    owner: self.owner,
                    function: id,
                    site,
                    args: points,
                    shape: Invocation::result_shape(&result),
                    may_return: result != Type::Never,
                    control: self.control,
                    span,
                    edges: Vec::new(),
                })?;
                if erased {
                    self.erased_calls.insert(site);
                }
                (
                    hir::ExprKind::Call {
                        id,
                        site,
                        args: values,
                    },
                    result,
                )
            }
            Value::Control { .. } => {
                return Err(Diagnostic::unsupported(
                    "scope control calls in value expressions",
                    span,
                ));
            }
            _ => return Err(Self::error("E212", "value is not callable", callee.span)),
        };
        Ok(hir::Expr { kind, ty, span })
    }
}

#[cfg(test)]
mod declarations;

#[cfg(test)]
mod forward;

#[cfg(test)]
mod forward_exports;
