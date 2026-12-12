use super::{Checker, Result, Scope};
use crate::ast::{Expr, ExprKind, Span};
use crate::diagnostic::Diagnostic;

impl Checker {
    pub(crate) fn numeric_name<'a>(&self, expr: &'a Expr) -> Option<&'a str> {
        let (ExprKind::Int(name) | ExprKind::Float(name)) = &expr.kind else {
            return None;
        };
        if name.literal || name.contains('.') {
            return None;
        }
        self.scopes
            .iter()
            .rev()
            .any(|scope| scope.values.contains_key(name.as_str()))
            .then_some(name)
    }

    pub(crate) fn numeric_expression(&self, expr: &Expr) -> Option<Box<Expr>> {
        Self::numeric_form(&self.scopes, expr)
    }

    pub(crate) fn numeric_receiver(&self, expr: &Expr) -> Result<Option<Box<Expr>>> {
        let mut root = expr;
        for _ in 0..=crate::list::MAX_WRITE_PATH {
            match &root.kind {
                ExprKind::Group(value)
                | ExprKind::Field { value, .. }
                | ExprKind::Index { value, .. } => root = value,
                _ => return Ok(self.numeric_expression(root)),
            }
        }
        Err(Diagnostic::unsupported(
            "numeric receiver path budget exhausted",
            expr.span,
        ))
    }

    pub(crate) fn numeric_form(scopes: &[Scope], expr: &Expr) -> Option<Box<Expr>> {
        Self::numeric_lookup(expr, |name| {
            scopes
                .iter()
                .rev()
                .any(|scope| scope.values.contains_key(name))
        })
    }

    pub(super) fn numeric_lookup(
        expr: &Expr,
        bound: impl FnOnce(&str) -> bool,
    ) -> Option<Box<Expr>> {
        let (ExprKind::Int(number) | ExprKind::Float(number)) = &expr.kind else {
            return None;
        };
        if number.literal {
            return None;
        }
        let (name, field) = number
            .split_once('.')
            .map_or((number.as_str(), None), |(name, field)| (name, Some(field)));
        if !bound(name) {
            return None;
        }
        let mut value = Box::new(Expr {
            kind: ExprKind::Name(name.into()),
            span: Span::new(expr.span.start, expr.span.start + name.len()),
        });
        if let Some(name) = field {
            value = Box::new(Expr {
                kind: ExprKind::Field {
                    value,
                    name: name.into(),
                },
                span: expr.span,
            });
        } else {
            value.span = expr.span;
        }
        Some(value)
    }

    pub(crate) fn value_name<'a>(&self, expr: &'a Expr) -> Option<&'a str> {
        if let ExprKind::Name(name) = &expr.kind {
            Some(name)
        } else {
            self.numeric_name(expr)
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    pub(crate) fn numeric_fields_preserve_storage_and_borrow_permissions() {
        for source in [
            "10:{->4:=7};10.4=8;x:10.4",
            "10:{->4:{->5:=7}};10.4.5=8;x:10.4.5",
            "10:{->4:=7};r:&(10.4);x:*r;10.4=8",
            "10:{->4:=7};r:&!(10.4);*r=8;x:10.4",
            "10:{->4:{->5:=7}};r:&!(10.4.5);*r=8",
            "10:{->4<int32[2]>:=[7,8]};10.4[1]=9;r:&!(10.4[2]);*r=11",
            "row:{->4:{->5:7}};10:&row;r:&(10.4.5);x:*r",
            "row:{->10:{->4:=7}};row.10.4=8;r:&!(row.10.4);*r=9",
        ] {
            crate::compile(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
        }
        for (source, code) in [
            ("10:{->4:7};10.4=8", "E305"),
            ("10:{->4:7};r:&!(10.4)", "E305"),
            ("10:{->4:=7};r:&(10.4);10.4=8;x:*r", "E302"),
            ("10:{->4:=7};10.5=8", "E201"),
            ("10:{->4:=7};r:&!(10.5)", "E201"),
        ] {
            let errors = crate::compile(source).unwrap_err();
            assert_eq!(errors[0].code, code, "{source}: {errors:?}");
        }
    }

    #[test]
    pub(crate) fn numeric_fields_follow_bound_roots_and_literal_escape() {
        for source in [
            r#"10:{->4:{->"4"}};x<string>:10.4"#,
            "10:{->4:{->5<uint8>:7}};x<uint8>:10.4.5",
            "10:{->4e2<uint8>:7};x<uint8>:10.4e2",
            "x<float64>:11.4;y<int32>:11",
            "10:{->4<uint8>:7};x<uint8>:10.4;y:10.4+1;<T>:10.4<>;z<T>:8",
            "x:10.4;{10:{->4:true};y<boolean>:10.4};z<float64>:10.4",
            r#"10:{->4:true};x<float32>:@"core".literal(10.4)"#,
            r#"10:{->4:true};literal:@"core".literal;x<float32>:literal(10.4)"#,
        ] {
            crate::compile(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
        }
        for (source, code) in [
            ("10:{->4:7};x:10.5", "E201"),
            ("10:7;x:10.4", "E201"),
            ("10:{4:7};x:10.4", "E201"),
            ("10:{->4:7};{10:false;x:10.4}", "E201"),
            ("10:{->4<uint8>:7};x<int32>:10.4", "E207"),
            ("10:{->4:7};f:(){->10.4}", "B001"),
        ] {
            let errors = crate::compile(source).unwrap_err();
            assert_eq!(errors[0].code, code, "{source}: {errors:?}");
        }
    }

    #[test]
    pub(crate) fn numeric_bindings_keep_types_scope_and_intrinsic_boundaries() {
        for source in [
            "1:2;x:1+1;{1:3;y:1};z:1",
            "1:1;01:2;0x1:3;0b1:4;1e0:6.0",
            "1<uint8>:2;x<uint8>:1;y:1+3",
            "1:true;|1|x:7",
            "1:@\"debug\";(1).print(7)",
            "1<int32>:(2<int32>){->2+3};x:1(4)",
            "1:2;f:(){->1}",
            "1:2;f:(){c:@\"core\";lit:c.literal;->lit(1)};ptr<()->int32>:f",
            "1<(int32)->int32>;1<int32>:(2<int32>){->1(2)}",
            "128<int8>:7;x<int8>:-128",
            "x<int8>:-128",
            "1<(int32)->int32>;1<int32>:(2<int32>)'done{|2==0|{'done->0;'done.leave()};->1(2-01)}",
            "1:=2;r:&1;x:*r;1=3;q:&!1;*q=4",
            "1:({->n:=7});(1).n=8;r:(1).&n;x:*r",
            "1<int32[2]>:=[7,8];1[01]=9",
            "1<null><int32>:=null;|1<int32>|x:1~<int32>",
        ] {
            crate::compile(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
        }
        for (source, code) in [
            ("1:2;1:3", "E203"),
            ("1:2;1=3", "E305"),
            ("1:2;r:&!1", "E305"),
            ("1:=2;r:&1;1=3;x:*r", "E302"),
            ("1<uint8>:2;x<int32>:1", "E207"),
            ("1<uint8>:2;x:-1", "E222"),
            ("1:true;x:1+2", "E222"),
            ("1:2;f:(){->1};ptr<()->int32>:f", "E207"),
            ("1<int8>:7;x<int8>:-129", "E216"),
        ] {
            let errors = crate::compile(source).unwrap_err();
            assert_eq!(errors[0].code, code, "{source}: {errors:?}");
        }
    }
}

#[cfg(test)]
mod required {
    #[test]
    pub(crate) fn numeric_required_scalars_keep_values_types_and_input_gates() {
        for source in [
            "<T>:{1<uint8>:3;n<uint8>:1+2;flag:1==3;-><int32[n]>};v<T>:[0,0,0,0,0]",
            "1:false;<T>:{flag:1||true;copy:1;->flag<>};v<T>:true",
            "1:3;v<int32[1]>:[0,0,0]",
            "128<int8>:7;<T>:{n:-128;->n<>};v<T>:-8",
            "<T>:{1:2;flag:1<({->3});->flag<>};v<T>:true",
        ] {
            crate::compile(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
        }
        for (source, code) in [
            ("1:=2;<T>:{n:1;->n<>}", "E211"),
            ("1<uint8>:2;<T>:{n<int32>:1;->n<>}", "E207"),
            ("1<uint8>:2;<T>:{n:-1;->n<>}", "E222"),
        ] {
            let errors = crate::compile(source).unwrap_err();
            assert_eq!(errors[0].code, code, "{source}: {errors:?}");
        }
    }
}

#[cfg(test)]
mod identities {
    #[test]
    pub(crate) fn numeric_required_records_and_type_values_follow_ordinary_lookup() {
        for source in [
            "1:<uint8>;<T>:1;v<T>:7",
            "<T>:{1:<uint8>;same:1==<uint8>;->1};v<T>:7",
            "<T>:{1:{->n:3};copy:1;-><int32[copy.n]>};v<T>:[0,0,0]",
            "<T>:{1:{->n:3};copy<{n<int32>}>:{->1};-><int32[copy.n]>};v<T>:[0,0,0]",
            "1:({->n:3});<T>:{n:(1).n;-><int32[n]>};v<T>:[0,0,0]",
        ] {
            crate::compile(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
        }
        let source = "1:({->n:=3});<T>:{n:(1).n;->n<>}";
        assert!(crate::compile(source).is_err());
    }
}

#[cfg(test)]
mod lists {
    #[test]
    pub(crate) fn numeric_list_inputs_keep_their_bound_type_and_storage() {
        for source in [
            "1<uint8>:2;v:[1,3];x<uint8>:v[01]",
            "1<uint8>:2;v:[3,1];x<uint8>:v[01]",
            "1<uint8>:2;v<uint8[2]><uint16[2]>:[1,3]",
            "1<float32>:2.5;v:[1,3.5];x<float32>:v[01]",
            "1:=7;v:[1,2];1=8;x:v[01]",
            "1:({->n<uint8>:2});v:[1,{->n<uint8>:3}]",
            "1<int32[2]>:=[7,8];r:&(1[01]);x:*r",
        ] {
            crate::compile(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
        }
        for (source, code) in [
            ("1<int32>:2;v<uint8[2]>:[1,3]", "E207"),
            ("1<uint8>:2;v<int32[2]>:[-1,3]", "E222"),
        ] {
            let errors = crate::compile(source).unwrap_err();
            assert_eq!(errors[0].code, code, "{source}: {errors:?}");
        }
    }
}

#[cfg(test)]
mod queries {
    #[test]
    pub(crate) fn numeric_pending_copies_keep_the_original_query_identity() {
        let block =
            crate::parser::parse(r#"p:@"proof";1:p.can_copy<int32>();copy:1;<Kind>:1<>"#).unwrap();
        let mut checker = crate::check::Checker::new();
        for stmt in &block.stmts {
            checker.stmt(stmt).unwrap();
        }
        assert_eq!(checker.queries.len(), 1);
        assert!(matches!(
            checker.value("copy", block.span).unwrap(),
            crate::check::Value::Pending(0)
        ));
    }

    #[test]
    pub(crate) fn numeric_nondata_queries_do_not_fall_back_to_literal_types() {
        for (numeric, ordinary) in [
            ("1:<uint8>;x:1<>", "n:<uint8>;x:n<>"),
            ("1:(){->7};x:1<>", "n:(){->7};x:n<>"),
        ] {
            let a = crate::compile(numeric).unwrap_err();
            let b = crate::compile(ordinary).unwrap_err();
            assert_eq!((&a[0].code, &a[0].message), (&b[0].code, &b[0].message));
        }
    }
}
