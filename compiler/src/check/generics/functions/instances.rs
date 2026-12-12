use super::{
    Argument, Checker, Diagnostic, Function, Pattern, Result, Span, Spec, Type, TypeExpr, Value,
};
use crate::check::Scope;

impl Function {
    pub(super) fn check_argument(&self, index: usize, ty: &Type, span: Span) -> Result<()> {
        let bounds = &self.signature.bounds[index];
        if !bounds.is_empty() {
            Pattern::concrete(ty).require(&self.binders[index], bounds, None, span)?;
        }
        Ok(())
    }
}

impl Checker {
    pub(super) fn explicit_arguments(
        &mut self,
        function: &Function,
        types: &[TypeExpr],
        values: &[&crate::ast::Expr],
    ) -> Result<Vec<Argument>> {
        let mut arguments = Vec::new();
        for (index, ty) in types.iter().enumerate() {
            let spec = self.source_spec(ty, true)?;
            let argument = match spec {
                Spec::Function { params, result } => {
                    Self::require_pointer(
                        &function.binders[index],
                        &function.signature.bounds[index],
                        &params,
                        &result,
                        ty.span,
                    )?;
                    Argument::Callable {
                        targets: Default::default(),
                        erased: true,
                        params,
                        result,
                    }
                }
                Spec::Capability(_) => {
                    return Err(Self::error(
                        "E212",
                        "expected a type argument, found a capability",
                        ty.span,
                    ));
                }
                spec => {
                    if let Spec::Data(data) = &spec {
                        function.check_argument(index, data, ty.span)?;
                    }
                    Argument::Data(self.spec_type(spec, ty.span)?)
                }
            };
            arguments.push(argument);
        }
        for (position, (pattern, value)) in function.signature.params.iter().zip(values).enumerate()
        {
            let Some((slot, mode)) = function.callback(pattern) else {
                continue;
            };
            let actual = self.callback_argument(function, slot, position, mode, value, true)?;
            if !arguments[slot].combine(actual) {
                return Err(Self::error(
                    "E212",
                    "callback does not match the explicit function type",
                    value.span,
                ));
            }
        }
        Ok(arguments)
    }

    pub(in crate::check) fn explicit_instance(
        &mut self,
        function: &Function,
        types: &[TypeExpr],
        args: &mut Vec<&crate::ast::Expr>,
        span: Span,
    ) -> Result<Value> {
        if function.binders.len() != types.len() || function.params.len() != args.len() {
            return Err(Self::error(
                "E212",
                format!(
                    "`{}` expects {} type arguments and {} value arguments, found {} and {}",
                    function.name,
                    function.binders.len(),
                    function.params.len(),
                    types.len(),
                    args.len()
                ),
                span,
            ));
        }
        self.construction_root(span, |checker| {
            let arguments = checker.explicit_arguments(function, types, args)?;
            checker.apply_arguments(function, args, arguments, span)
        })
    }

    pub(super) fn generic_instance(
        &mut self,
        function: &Function,
        types: Vec<Argument>,
        span: Span,
    ) -> Result<Value> {
        let mut scope = Scope::default();
        for (param, argument) in function.binders.iter().zip(&types) {
            let spec = match argument {
                Argument::Data(ty) => Spec::Data(ty.clone()),
                Argument::Callable { params, result, .. } => Spec::Function {
                    params: params.clone(),
                    result: result.clone(),
                },
            };
            Self::charge_spec(&spec, &mut self.flow, span)?;
            scope.types.insert(param.name.clone(), spec);
        }
        for (name, spec) in &function.signature.types {
            Self::charge_spec(spec, &mut self.flow, span)?;
            scope.types.insert(name.clone(), spec.clone());
        }

        let mut runtime = Vec::new();
        for (position, (param, pattern)) in function
            .params
            .iter()
            .zip(&function.signature.params)
            .enumerate()
        {
            let Some((slot, _)) = function.callback(pattern) else {
                runtime.push(param);
                continue;
            };
            let Argument::Callable {
                targets,
                erased,
                params,
                result,
            } = &types[slot]
            else {
                return Err(Diagnostic::unsupported("generic callback arguments", span));
            };
            let pure = function.signature.bounds[slot].contains(&super::Capability::Pure);
            scope.values.insert(
                param.name.clone(),
                Value::Function {
                    id: targets[&position],
                    erased: *erased || !pure,
                    params: params.clone(),
                    result: Some(result.clone()),
                },
            );
        }
        let caller = std::mem::replace(&mut self.scopes, vec![scope]);
        let docs = self.documentation.take();
        let control = std::mem::replace(&mut self.control, false);
        let owner = self.owner;
        let reach = self.reach;
        let depth = self.frames.len();
        let result = self.instantiate(function, types, &runtime, span);
        self.frames.truncate(depth);
        self.reach = reach;
        self.owner = owner;
        self.control = control;
        self.documentation = docs;
        self.scopes = caller;
        result
    }

    pub(self) fn instantiate(
        &mut self,
        function: &Function,
        types: Vec<Argument>,
        runtime: &[&super::Param],
        span: Span,
    ) -> Result<Value> {
        let (params, expected) = self.construction_root(span, |checker| {
            let result = match &function.result {
                Some(ty) => Some(checker.source_function(ty, true)?),
                None if types.len() == 1 => {
                    let ty = types[0].data().ok_or_else(|| {
                        Diagnostic::unsupported("callable template results", span)
                    })?;
                    checker.type_work.as_mut().unwrap().logical_type(ty)?;
                    Some(ty.clone())
                }
                None => None,
            };
            for pattern in &function.signature.params {
                if let Some((index, mode)) = function.callback(pattern) {
                    let work = checker.type_work.as_mut().unwrap();
                    if mode.is_some() {
                        work.logical.charge(1, 1)?;
                    }
                    work.logical_spec(&checker.scopes[0].types[&function.binders[index].name])?;
                }
            }
            let params = runtime
                .iter()
                .map(|param| checker.source_function(&param.ty, true))
                .collect::<Result<Vec<_>>>()?;
            Ok((params, result))
        })?;

        let key = (function.point, types);
        if !self
            .flow
            .spend(self.instances.len().checked_ilog2().unwrap_or(0) as usize + 1)
        {
            return Err(Diagnostic::unsupported(
                "generic specialization budget exhausted",
                span,
            ));
        }
        let id = if let Some(id) = self.instances.get(&key) {
            *id
        } else {
            let id = self.functions.len();
            self.forward_captures(id, &key.1, span)?;
            self.functions.push(None);
            let inputs = runtime
                .iter()
                .copied()
                .zip(params.iter().cloned())
                .collect::<Vec<_>>();
            let work = self.type_work.take();
            let result = self.function(
                id,
                &function.name,
                &inputs,
                &function.body,
                expected,
                self.points[function.point].span,
            );
            self.type_work = work;
            result?;
            self.instances.insert(key, id);
            id
        };
        let result = self.functions[id]
            .as_ref()
            .expect("checked specialization")
            .result
            .clone();
        Ok(Value::Function {
            id,
            erased: false,
            params,
            result: Some(result),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::required::MAX_TYPES;
    use crate::check::tests::{accepts, rejects};

    #[test]
    pub(crate) fn inferred_and_explicit_data_arguments_share_ordered_specialization_keys() {
        let source = r#"
second <:T, :U><U> : (x <T>, y <U>) { -> y }
second<int32, string>(1, "a")
second(2, "b")
second("c", 3)
"#;
        let mut checker = Checker::new();
        checker
            .block(&crate::parser::parse(source).unwrap(), None, None)
            .unwrap();
        let ids = checker
            .invocations
            .values()
            .map(|call| call.function)
            .collect::<Vec<_>>();
        assert_eq!(ids, [0, 0, 1]);
        let int = Argument::Data(Type::Int {
            bits: 32,
            signed: true,
        });
        let string = Argument::Data(Type::String);
        for ((_, key), id) in &checker.instances {
            let expected = if *id == 0 {
                [&int, &string]
            } else {
                [&string, &int]
            };
            assert!(key.iter().eq(expected));
        }
    }

    #[test]
    pub(crate) fn function_bounds_apply_per_binder_at_declaration_and_at_the_call() {
        let prelude = r#"m:@"memory";t:@"tasks";<Dup>:<m.Copy>;<Two<:T:Dup>>:<{a<T>;b<T>}>;"#;
        for body in [
            "twice<:K:Dup><Two<K>>:(k<K>){->a:k;->b:k};s:twice(1);d:twice<boolean>(true)",
            "dup<:T:Dup>:(x<T>){y:x;->x};{<Dup>:<int32>;v:dup(7)}",
            "f<:K:Dup&t.Send,:V><K>:(x<K>,y<V>){a:x;->x};n:=1;v:f(7,&!n)",
            "f<:K:Dup,:V><K[2]>:(x<K[2]>,y<V>){a:x;->x};v:f([1,2],true)",
            "f<:K:Dup><K><null>:(x<K><null>){a:x;->x};v:f<string>(null)",
            "f<:T:t.Send>:(x<T>){->x};n:=7;p:f(&!n);*p=8",
            "f<:T:t.Send>:(x<T>){->x};n:=7;p:&!n;q:f(p);*q=8",
            "f<:T:t.Sync><&T>:(x<&T>){->x};n:=7;p:f(&!n);v:*p;n=8",
        ] {
            accepts(&format!("{prelude}{body}"));
        }
        for (body, code) in [
            ("f<:T:t.Send>:(x<T>){a:x;->x}", "E210"),
            ("f<:K:Dup,:V><V>:(x<K>,y<V>){a:y;->y}", "E210"),
            ("f<:A,:B:Dup><A>:(x<A>,y<B>){a:x;->x}", "E210"),
            ("f<:K:Dup><int32>:(x<int32>){->x};v:f<&!int32>(7)", "E210"),
            ("f<:T:t.Sync>:(x<T>){->x};n:=7;p:f(&!n)", "E210"),
            ("f<:T:Dup>:(x<T>){->x};n:=7;p:&!n;q:f(p)", "E210"),
            ("f<:T:Dup>:(x<T>){->x};n:=7;q:f(&!n)", "E210"),
            (
                "f<:T:m.Copy>:(x<T>){->x};s:@\"strings\";v:f<s.Owned>(1)",
                "E210",
            ),
            ("f<:T:t.Send>:(x<T>){->x};v:f<m.Copy>(7)", "E212"),
            ("f<:T:t.Send><int32>:(x<int32>){->x};v:f(7)", "E212"),
            ("f<:T:int32>:(x<T>){->x}", "E210"),
            ("f<:T:Missing>:(x<T>){->x}", "E202"),
        ] {
            rejects(&format!("{prelude}{body}"), code);
        }
    }

    #[test]
    pub(crate) fn invalid_capabilities_publish_no_invocation_or_function() {
        for (input, at) in [("id(&!n)", "&!n"), ("id<&!int32>(&!n)", "&!int32")] {
            let source = format!(r#"m:@"memory";id<:T:m.Copy>:(x<T>){{->x}};n:=1;{input}"#);
            let mut checker = Checker::new();
            let error = checker
                .block(&crate::parser::parse(&source).unwrap(), None, None)
                .unwrap_err();
            assert_eq!(error.code, "E210");
            assert!(
                error
                    .message
                    .contains("`&!int32` for `T` must satisfy memory.Copy")
            );
            assert_eq!(&source[error.span.start..error.span.end], at);
            assert!(checker.functions.is_empty() && checker.instances.is_empty());
            assert!(checker.invocations.is_empty() && checker.type_work.is_none());
        }
    }

    #[test]
    pub(crate) fn explicit_arguments_and_specialized_signatures_share_one_construction_limit() {
        let prefix = "<Pair<:T>>:<{a<T>;b<T>}>;id<:T>:(x<T>){->x};";
        let source = |depth| {
            format!(
                r#"{prefix}id<{}int8{}>(@"debug".panic("never"))"#,
                "Pair<".repeat(depth),
                ">".repeat(depth)
            )
        };
        accepts(&source(12));
        let program = source(13);
        let error = crate::compile(&program).unwrap_err().remove(0);
        assert_eq!(error.code, "E220");
        assert_eq!(error.span, Span::new(prefix.len(), program.len()));
        assert!(error.message.contains("constructed type nodes"));
    }

    #[test]
    pub(crate) fn specialization_cache_hits_charge_the_full_header_before_runtime_arguments() {
        let tree = crate::parser::parse("id<:T>:(x<T>){->x};id<uint8>(7);id<uint8>(8)").unwrap();
        let root = Span::new(100, 190);
        for cached in [false, true] {
            for remaining in [2, 3] {
                let mut checker = Checker::new();
                checker.stmt(&tree.stmts[0]).unwrap();
                if cached {
                    checker.stmt(&tree.stmts[1]).unwrap();
                }
                let depth = checker.scopes.len();
                let result = checker.required_root(root, |checker| {
                    checker.type_work.as_mut().unwrap().logical.types = MAX_TYPES - remaining;
                    checker.stmt(&tree.stmts[2])?;
                    let work = checker.type_work.as_ref().unwrap();
                    assert_eq!(work.logical.types, MAX_TYPES);
                    assert_eq!(work.logical.steps, 3);
                    Ok(())
                });
                if remaining == 2 {
                    let error = result.unwrap_err();
                    assert_eq!((error.code, error.span), ("E220", root));
                    assert_eq!(checker.instances.len(), usize::from(cached));
                } else {
                    result.unwrap();
                    assert_eq!(checker.instances.len(), 1);
                }
                assert!(checker.type_work.is_none());
                assert_eq!(
                    checker.invocations.len(),
                    usize::from(cached) + usize::from(remaining == 3)
                );
                assert_eq!(checker.scopes.len(), depth);
                assert!(checker.named_spec("T", root).is_err());
            }
        }
    }

    #[test]
    pub(crate) fn explicit_calls_reuse_each_checked_declaration_and_substitution() {
        let source = "id<:T>:(x<T>){->x};alias:id;<Byte>:<uint8>;a:id<uint8>(1);b:alias<Byte>(2);c:id<int16>(3);{id<:T>:(x<T>){->x};d:id<uint8>(4)}";
        let program = crate::compile(source).unwrap();
        assert_eq!(program.functions.len(), 3);
        let mut checker = Checker::new();
        checker
            .block(&crate::parser::parse(source).unwrap(), None, None)
            .unwrap();
        assert_eq!(checker.instances.len(), 3);
        assert_eq!(checker.invocations.len(), 4);
        assert_eq!(checker.parameters.len(), 3);
        assert_eq!(checker.owner, 0);
        assert!(checker.frames.is_empty() && checker.type_work.is_none());
    }

    #[test]
    pub(crate) fn explicit_types_control_literals_results_and_lexical_names() {
        for source in [
            "id<:T>:(x<T>){->x};x:id<uint64>(18446744073709551615);v<uint64>:x",
            "second<:A,:B><B>:(x<A>,y<B>){->y};v:second<string,int8>(\"a\",-128);x<int8>:v",
            "second<:A,:B>:(x<A>,y<B>){->y};v:second<string,int8>(\"a\",-128);x<int8>:v",
            "<P<:A,:B>>:<{a<A>;b<B>}>;make<:T,:U><P<T,U>>:(a<T>,b<U>){->{->a:a;->b:b}};x:make<uint8,string>(1,\"b\");y<uint8>:x.a",
            "<Alias>:<int8>;f<:T><Alias>:(x<T>,y<Alias>){->y};{<Alias>:<string>;v:f<Alias>(\"a\",7);y<int8>:v}",
            "id<:T>:(x<T>){->x};f<uint8>:(x<uint8>){->id<uint8>(x)};v:f(1)",
            "id<:T>:(x<T>){->x};n:1;p:id<&int32>(&n);v:*p",
            "id<:T>:(x<T>){->x};v:id<int32[2]>([1,2]);x:v[1]",
            "id<:T>:(x<T>){->x};<N>:<int32><null>;v:id<N>(null)",
        ] {
            accepts(source);
        }
        for (body, code) in [
            ("id<int8,int8>(1)", "E212"),
            ("id<int8>(1,2)", "E212"),
            ("id<int8>(128)", "E216"),
            ("id<Missing>(1/0)", "E202"),
            ("a<uint8>:7;id<int16>(a)", "E212"),
            ("x<uint16>:id<uint8>(7)", "E207"),
        ] {
            rejects(&format!("id<:T>:(x<T>){{->x}};{body}"), code);
        }
    }
}
