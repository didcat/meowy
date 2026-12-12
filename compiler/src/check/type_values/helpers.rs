use crate::ast::{Expr, ExprKind, Span};
use crate::check::{Checker, Result, Scope, Spec, Value, helpers::Helper};
use crate::hir::Type;
use std::sync::Arc;

impl Helper {
    pub(self) fn check_arity(&self, args: &[Expr], span: Span) -> Result<()> {
        if args.len() != self.params.len() {
            return Err(Checker::error(
                "E212",
                format!(
                    "type helper argument count mismatch, expected {}, found {}",
                    self.params.len(),
                    args.len()
                ),
                span,
            ));
        }
        Ok(())
    }
}

impl Checker {
    pub(in crate::check) fn helper_callee(&self, mut callee: &Expr) -> Option<Arc<Helper>> {
        while let ExprKind::Group(inner) = &callee.kind {
            callee = inner;
        }
        let name = self.value_name(callee)?;
        let Value::Helper(helper) = self.value(name, callee.span).ok()? else {
            return None;
        };
        Some(helper)
    }

    pub(super) fn helper_form(
        &mut self,
        helper: &Helper,
        args: &[Expr],
        span: Span,
        depth: usize,
        count: &mut usize,
    ) -> Result<()> {
        helper.check_arity(args, span)?;
        for ((_, param), arg) in helper.params.iter().zip(args) {
            let mut form = arg;
            let mut level = depth;
            while let ExprKind::Group(inner) = &form.kind {
                self.form_work(form, level, count)?;
                level += 1;
                form = inner;
            }
            if let ExprKind::Block(block) = &form.kind {
                self.form_work(form, level, count)?;
                self.required_block_form(block, "type helper argument", level, count)?;
                continue;
            }
            let meta = self.type_operand_form(form, level, count)?;
            if meta != matches!(param, Spec::Meta) {
                return Err(Self::error(
                    "E212",
                    "type helper argument kind mismatch",
                    arg.span,
                ));
            }
            if let Spec::Data(ty) = param
                && self
                    .block_integer_form(form, Some(ty), level, count)?
                    .as_ref()
                    .is_some_and(|actual| actual != ty)
            {
                return Err(Self::error(
                    "E212",
                    format!("expected argument of type {ty:?}"),
                    arg.span,
                ));
            }
        }
        Ok(())
    }

    pub(super) fn helper_call(
        &mut self,
        helper: &Helper,
        args: &[Expr],
        span: Span,
    ) -> Result<Type> {
        helper.check_arity(args, span)?;

        let mut scope = Scope::default();
        for ((name, spec), arg) in helper.params.iter().zip(args) {
            let value = match spec {
                Spec::Meta => {
                    let value = self.type_binding(arg, None)?;
                    if !matches!(value, Value::Type(_)) {
                        return Err(Self::error(
                            "E212",
                            "expected a core.Type argument",
                            arg.span,
                        ));
                    }
                    value
                }
                Spec::Data(ty @ Type::Int { .. }) => {
                    if self.type_operand_form(arg, 0, &mut 0)?
                        || self.required_hint(arg).is_some_and(|actual| actual != *ty)
                        || self
                            .literal_default(arg)
                            .is_some_and(|literal| !matches!(literal, Type::Int { .. }))
                    {
                        return Err(Self::error(
                            "E212",
                            format!("expected argument of type {ty:?}"),
                            arg.span,
                        ));
                    }
                    self.integer_arithmetic(arg, Some(ty))?
                }
                _ => unreachable!("checked type helper signature"),
            };
            scope.values.insert(name.clone(), value);
        }

        for (name, spec) in &helper.types {
            Self::charge_spec(spec, &mut self.flow, span)?;
            scope.types.insert(name.clone(), spec.clone());
        }
        let budget = &mut self.type_work.as_mut().unwrap().logical;
        budget.calls.push(span);
        let caller = std::mem::replace(&mut self.scopes, vec![scope]);
        let result = self.type_block(&helper.body);
        self.scopes = caller;
        self.type_work.as_mut().unwrap().logical.calls.pop();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::required::{MAX_CALLS, MAX_STEPS};
    use crate::check::tests::{accepts, rejects};

    const BOUNDED: &str = "bounded<Type>:(t<Type>,n<usize>){-><(t)[n]>}";

    #[test]
    pub(crate) fn type_helpers_capture_generic_aliases_without_capturing_caller_types() {
        let definition = r#"c:@"core";<Row<:K,:V>>:<{key<K>;value<V>}>;make<Type>:(t<Type>){-><Row<c.int8,(t)>>}"#;
        for body in [
            "item<(make(<boolean>))>:{->key:1;->value:true}",
            "{<Row<:K,:V>>:<string>;c:1;item<(make(<uint8>))>:{->key:1;->value:2}}",
            "<X>:{same:make(<uint8>)==<Row<int8,uint8>>;|same|-><int32>};x<X>:7",
            "list<Type>:(t<Type>,n<usize>){-><Row<int8,(t)>[n]>};v<(list(<boolean>,1))>:[{->key:1;->value:true}]",
            "nested<Type>:(t<Type>){-><Row<int8,Row<uint8,(t)>>>};v<(nested(<boolean>))>:{->key:1;->value:{->key:2;->value:true}}",
            "<X>:{skip:true||(make(<Missing>)==<int8>);|skip|-><int32>};x<X>:7",
        ] {
            accepts(&format!("{definition};{body}"));
        }
        let result = crate::compile(&format!("{definition};<R>:make(<uint8>)")).unwrap();
        assert!(
            result.functions.is_empty() && result.locals.is_empty() && result.body.stmts.is_empty()
        );
    }

    #[test]
    pub(crate) fn type_helper_alias_applications_check_arity_and_parameter_kinds_at_definition() {
        for (body, code) in [
            ("f<Type>:(t<Type>){-><Row<(t)>>}", "E212"),
            ("f<Type>:(t<Type>){-><Row>}", "E212"),
            ("f<Type>:(n<usize>){-><Row<int8,(n)>>}", "E207"),
            ("f<Type>:(t<Type>){-><Row<int8,Missing>>}", "E202"),
            ("f<Type>:(t<Type>){-><Row<int8,(other)>>}", "E201"),
        ] {
            rejects(&format!("<Row<:K,:V>>:<{{key<K>;value<V>}}>;{body}"), code);
        }
    }

    #[test]
    pub(crate) fn helper_calls_substitute_values_and_preserve_definition_scope() {
        for source in [
            "<List>:bounded(<uint8>,2+1);xs<List>:[7,8,9]",
            "make:bounded;xs<(make(<int32>,2))>:[7,8]",
            "<T>:bounded(bounded(<int8>,1),2);xs<T>:[[1],[2]]",
            "rows<Type>:bounded(<uint8>,{->2});v<(rows)>:[7,9]",
            "<T>:{xs:bounded(<uint8>,2);->xs};v<T>:[7,9]",
            "<Alias>:<uint8>;use<Type>:(n<usize>){-><Alias[n]>};{<Alias>:<string>;n:1;v<(use(2))>:[7,9]}",
            "two<Type>:(t<Type>){-><(t)[2]>};{2:1;v<(two(<uint8>))>:[7,9]}",
            "id<Type>:(t<Type>){->t};x<(id(<int8>))>:-128",
            "maybe<Type>:(t<Type>){-><(t)><null>};x<(maybe(<int8>))>:null",
        ] {
            accepts(&format!("{BOUNDED};{source}"));
        }
        let program = crate::compile(&format!("{BOUNDED};<T>:bounded(<int32>,2)")).unwrap();
        assert!(program.body.stmts.is_empty());
        assert!(program.functions.is_empty() && program.locals.is_empty());
    }

    #[test]
    pub(crate) fn helper_results_enter_bindings_and_type_operations_without_runtime_calls() {
        for body in [
            "kind:bounded(<uint8>,3);copy:kind;v<(copy)>:[1,2,3]",
            "alias:bounded;kind:((alias)(<int8>,1));v<(kind)>:[7]",
            "<T>:{ok:bounded(<uint8>,3)==<uint8[3]>;|ok|-><int8>};x<T>:7",
            "<T>:{ok:bounded(<int8>,{->1})!=bounded(<int8>,2);|ok|-><int8>};x<T>:7",
            "maybe<Type>:(t<Type>){-><(t)><null>};<T>:maybe(<int8>)!<null>;x<T>:7",
            "<T>:{ok:true||(bounded(<Missing>,1/0)==<int32>);|ok|-><uint8>};x<T>:7",
            "{bounded<int32>:(n<int32>){->n};x:bounded(7);v<int32>:x}",
        ] {
            accepts(&format!("{BOUNDED};{body}"));
        }
        let program = crate::compile(&format!("{BOUNDED};kind:bounded(<int32>,2)")).unwrap();
        assert!(
            program.functions.is_empty()
                && program.locals.is_empty()
                && program.body.stmts.is_empty()
        );

        for (body, code) in [
            (
                "<T>:{ok:false&&(bounded(<int8>)==<int32>);-><int32>}",
                "E212",
            ),
            ("<T>:{ok:bounded(<int8>,1/0)==<int32>;-><int32>}", "E107"),
            ("<T>:{ok:bounded(<int8>,1)==3;-><int32>}", "E222"),
            (
                "<T>:{ok:false&&(bounded(<int8>,missing)==<int32>);-><int32>}",
                "E201",
            ),
            ("f:(k<usize>){kind:bounded(<int8>,k)}", "E211"),
        ] {
            rejects(&format!("{BOUNDED};{body}"), code);
        }
    }

    #[test]
    pub(crate) fn helper_calls_reject_runtime_inputs_and_preserve_failure_order() {
        for (source, code) in [
            ("f:(k<usize>){v<(bounded(<int8>,k))>:[]}", "E211"),
            ("k<usize>:=3;<T>:bounded(<int8>,k)", "E211"),
            ("<T>:bounded(<int8>)", "E212"),
            ("<T>:bounded(2,3)", "E212"),
            ("<T>:bounded(<uint8>,true)", "E212"),
            ("<T>:bounded(<uint8>,3.0)", "E212"),
            ("<T>:bounded(<uint8>,<usize>)", "E212"),
            ("n<uint8>:2;<T>:bounded(<uint8>,n)", "E212"),
            ("<T>:bounded(<Missing>,1/0)", "E202"),
            ("<T>:bounded(<int8>,1/0)", "E107"),
            ("<T>:bounded(<int8>,1);xs<T>:[7,8]", "E103"),
            ("f<Type>:(n<uint8>){-><int32[n]>};<T>:f(256)", "E216"),
            ("f<Type>:(n<int8>){-><int32[n]>};<T>:f(-1)", "E104"),
        ] {
            rejects(&format!("{BOUNDED};{source}"), code);
        }
    }

    #[test]
    pub(crate) fn helper_calls_restore_scopes_and_share_the_enclosing_root() {
        let mut checker = Checker::new();
        let definition = crate::parser::parse(BOUNDED).unwrap();
        checker.stmt(&definition.stmts[0]).unwrap();
        let call = crate::parser::parse("bounded(<int32>,3)").unwrap();
        let crate::ast::StmtKind::Expr(expr) = &call.stmts[0].kind else {
            panic!()
        };
        let root = Span::new(100, 150);
        let depth = checker.scopes.len();

        for (calls, steps, limit) in [
            (MAX_CALLS - 1, 0, None),
            (MAX_CALLS, 0, Some("active source-helper calls")),
            (0, MAX_STEPS - 4, Some("evaluation steps")),
        ] {
            let result = checker.required_root(root, |checker| {
                let budget = &mut checker.type_work.as_mut().unwrap().logical;
                budget.calls.resize(calls, root);
                budget.steps = steps;
                let result = checker.type_value(expr);
                assert_eq!(
                    checker.type_work.as_ref().unwrap().logical.calls.len(),
                    calls
                );
                assert_eq!(checker.scopes.len(), depth);
                assert!(matches!(
                    checker.value("bounded", root),
                    Ok(Value::Helper(_))
                ));
                result
            });
            if let Some(limit) = limit {
                let error = result.unwrap_err();
                assert_eq!((error.code, error.span), ("E220", root));
                assert!(error.message.contains(limit));
                assert!(
                    error
                        .message
                        .contains(&format!("{}..{}", expr.span.start, expr.span.end))
                );
            } else {
                assert!(matches!(result.unwrap(), Type::List { capacity: 3, .. }));
            }
            assert!(!checker.required && checker.type_work.is_none());
        }
    }
}
