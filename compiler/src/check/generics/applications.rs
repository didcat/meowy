use super::functions::Pattern;
use super::{Alias, Checker, Result, Span, Spec, TypeExpr};
use crate::check::Scope;

impl Checker {
    pub(in crate::check) fn apply_alias(
        &mut self,
        name: &str,
        args: &[TypeExpr],
        span: Span,
        charge: bool,
    ) -> Result<Spec> {
        let alias = self.generic_alias(name, args.len(), span)?;
        self.construction_root(span, |checker| {
            checker.type_work.as_mut().unwrap().enter(span)?;
            let result = checker.substitute_alias(&alias, args, span, charge);
            checker.type_work.as_mut().unwrap().depth -= 1;
            result
        })
    }

    pub(self) fn substitute_alias(
        &mut self,
        alias: &Alias,
        args: &[TypeExpr],
        span: Span,
        charge: bool,
    ) -> Result<Spec> {
        let mut scope = Scope::default();
        for ((param, arg), bounds) in alias.params.iter().zip(args).zip(&alias.bounds) {
            let spec = self.source_spec(arg, charge)?;
            Self::charge_spec(&spec, &mut self.flow, arg.span)?;
            if !bounds.is_empty() || matches!(spec, Spec::Capability(_)) {
                match &spec {
                    Spec::Data(ty) => {
                        Pattern::concrete(ty).require(param, bounds, None, arg.span)?
                    }
                    Spec::Function { params, result } => {
                        Self::require_pointer(param, bounds, params, result, arg.span)?
                    }
                    _ => {
                        return Err(Self::error(
                            "E212",
                            "expected a concrete runtime type",
                            arg.span,
                        ));
                    }
                }
            }
            scope.types.insert(param.name.clone(), spec);
        }
        for (name, spec) in &alias.types {
            Self::charge_spec(spec, &mut self.flow, span)?;
            scope.types.insert(name.clone(), spec.clone());
        }

        let caller = std::mem::replace(&mut self.scopes, vec![scope]);
        let docs = self.documentation.take();
        let result = self.source_spec(&alias.body, charge);
        self.documentation = docs;
        self.scopes = caller;

        let spec = result?;
        Self::charge_spec(&spec, &mut self.flow, span)?;
        Ok(spec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::StmtKind;
    use crate::check::{
        required::MAX_TYPES,
        tests::{accepts, rejects},
    };
    use crate::hir::Type;

    const PAIR: &str = "<Pair<:T>>:<{first<T>;second<T>}>";

    #[test]
    pub(crate) fn generic_aliases_substitute_positional_types_in_structural_records() {
        for body in [
            "x<Pair<uint8>>:{->first:1;->second:2};y<uint8>:x.first",
            "x<Pair<uint8>>:{->first:1;->second:2};y<{second<uint8>;first<uint8>}>:x",
            "<Row<:A,:B,:C,:D>>:<{a<A>;b<B>;c<C>;d<D>}>;x<Row<string,uint32,boolean,string>>:{->a:\"a\";->b:7;->c:true;->d:\"d\"}",
            "<Maybe>:<int8><null>;x<Pair<Maybe>>:{->first:7};n<Maybe>:x.second",
            "<List<:X>>:<Pair<X>[2]>;v<List<uint8>>:[{->first:3;->second:4}]",
            "<Box<:X>>:<{-><X>;tag<boolean>}>;v<Box<int8>>:{->7;->tag:true};x<int8>:v+1",
            "f<Pair<uint8>>:(x<Pair<uint8>>){->x};v:f({->first:2;->second:3})",
            "v<Pair<uint8>>:{->first:7;->second:3};x:v~<Pair<uint8>>;ok:v<Pair<uint8>>",
            "<T>:{<Wrap<:Y>>:<Pair<Y>>;same:<Wrap<int32>> == <Pair<int32>>;|same|-><int32>};v<T>:7",
            "n:1;v<Pair<&int32>>:{->first:&n;->second:&n};x:v.*first;y:*(v.second)",
        ] {
            accepts(&format!("{PAIR};{body}"));
        }
        let program = crate::compile(&format!("{PAIR};<Data>:<Pair<Pair<int32>>>")).unwrap();
        assert!(
            program.functions.is_empty()
                && program.locals.is_empty()
                && program.body.stmts.is_empty()
        );
    }

    #[test]
    pub(crate) fn generic_aliases_use_caller_arguments_and_definition_site_free_names() {
        for source in [
            "<T>:<uint8>;<A<:X>>:<{a<X>;b<T>}>;{<T>:<boolean>;x<A<T>>:{->a:true;->b:7}}",
            "<X<:A>>:<A>;<Y<:B>>:<X<B>>;{<X<:A>>:<string>;v<Y<int32>>:42}",
            "c:@\"core\";<X<:T>>:<{a<c.int8>;b<T>}>;{c:9;x<X<boolean>>:{->a:3;->b:true}}",
            "<X<:T>>:<T[2]>;{2:1;v<X<int32>>:[7,9]}",
            "<Swap<:K,:V>>:<{key<V>;value<K>}>;<K>:<boolean>;v<Swap<uint8,K>>:{->key:true;->value:7}",
        ] {
            accepts(source);
        }
        for (body, code) in [
            ("<Bad>:<Pair<int8,int8>>", "E212"),
            ("<Bad>:<uint8<string>>", "E212"),
            ("<Bad>:<Pair<Missing>>", "E202"),
            ("x<Pair<uint8>>:{->first:256;->second:7}", "E216"),
            ("x<Pair<int8>>:{->first:7}", "E204"),
            (
                "n:1;v<Pair<&int32>>:{->first:&n;->second:&n};x:*v.first",
                "E222",
            ),
            (
                "x<Pair<uint8>>:{->first:1;->second:2};y<Pair<uint16>>:x",
                "E207",
            ),
        ] {
            rejects(&format!("{PAIR};{body}"), code);
        }
    }

    #[test]
    pub(crate) fn generic_alias_expansion_limits_preserve_the_outer_root_and_scope() {
        let source = format!(
            "{PAIR};<Expanded>:<{}int8{}>",
            "Pair<".repeat(16),
            ">".repeat(16),
        );
        let tree = crate::parser::parse(&source).unwrap();
        let StmtKind::TypeAlias { ty, .. } = &tree.stmts[1].kind else {
            panic!()
        };
        let mut checker = Checker::new();
        checker.stmt(&tree.stmts[0]).unwrap();
        let depth = checker.scopes.len();
        let error = checker.stmt(&tree.stmts[1]).unwrap_err();
        assert_eq!((error.code, error.span), ("E220", ty.span));
        assert!(error.message.contains("constructed type nodes"));
        assert!(checker.type_work.is_none());
        assert_eq!(checker.scopes.len(), depth);
        assert!(checker.named_spec("Expanded", ty.span).is_err());
        assert!(checker.named_spec("T", ty.span).is_err());
        let tail = crate::parser::parse("<Small>:<Pair<uint8>>").unwrap();
        checker.stmt(&tail.stmts[0]).unwrap();
        assert!(checker.named_spec("Small", ty.span).is_ok());
    }

    #[test]
    pub(crate) fn generic_alias_chains_keep_a_bounded_definition_graph() {
        let mut source = String::from("<A0<:T>>:<T>");
        for i in 1..super::super::MAX_DEPTH {
            source.push_str(&format!(";<A{i}<:T>>:<A{}<T>>", i - 1));
        }
        accepts(&source);
        let last = super::super::MAX_DEPTH - 1;
        rejects(&format!("{source};<Next<:T>>:<A{last}<T>>"), "B001");
        accepts(&format!("{source};v<A{last}<uint8>>:7"));
    }

    #[test]
    pub(crate) fn generic_alias_substitution_shares_type_work_and_restores_caller_scope() {
        let mut checker = Checker::new();
        checker
            .stmt(&crate::parser::parse(PAIR).unwrap().stmts[0])
            .unwrap();
        let tree = crate::parser::parse("<A>:<Pair<uint8>>").unwrap();
        let StmtKind::TypeAlias { ty, .. } = &tree.stmts[0].kind else {
            panic!()
        };
        let root = Span::new(100, 120);
        let depth = checker.scopes.len();

        for available in [5, 6] {
            let result = checker.required_root(root, |checker| {
                checker.type_work.as_mut().unwrap().logical.types = MAX_TYPES - available;
                let result = checker.source_type(ty, true);
                assert_eq!(checker.type_work.as_ref().unwrap().depth, 0);
                assert_eq!(checker.scopes.len(), depth);
                assert!(checker.named_spec("T", root).is_err());
                result
            });
            if available == 5 {
                let error = result.unwrap_err();
                assert_eq!((error.code, error.span), ("E220", root));
            } else {
                assert!(matches!(result.unwrap(), Type::Record { .. }));
            }
            assert!(checker.type_work.is_none());
        }
    }
}
