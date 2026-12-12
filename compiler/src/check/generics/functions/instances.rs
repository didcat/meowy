use super::{Checker, Diagnostic, Function, Result, Span, Spec, Type, TypeExpr, Value};
use crate::check::Scope;

impl Checker {
    pub(in crate::check) fn explicit_instance(
        &mut self,
        function: &Function,
        args: &[TypeExpr],
        arity: usize,
        span: Span,
    ) -> Result<Value> {
        if function.binders.len() != args.len() || function.params.len() != arity {
            return Err(Self::error(
                "E212",
                format!(
                    "`{}` expects {} type arguments and {} value arguments, found {} and {arity}",
                    function.name,
                    function.binders.len(),
                    function.params.len(),
                    args.len()
                ),
                span,
            ));
        }
        let types = self.construction_root(span, |checker| {
            args.iter()
                .map(|ty| checker.source_type(ty, true))
                .collect::<Result<_>>()
        })?;
        self.generic_instance(function, types, span)
    }

    pub(super) fn generic_instance(
        &mut self,
        function: &Function,
        types: Vec<Type>,
        span: Span,
    ) -> Result<Value> {
        let mut scope = Scope::default();
        for (param, ty) in function.binders.iter().zip(&types) {
            crate::borrow_contract::type_weight(ty, &mut self.flow, span)?;
            scope
                .types
                .insert(param.name.clone(), Spec::Data(ty.clone()));
        }
        for (name, spec) in &function.signature.types {
            Self::charge_spec(spec, &mut self.flow, span)?;
            scope.types.insert(name.clone(), spec.clone());
        }

        let caller = std::mem::replace(&mut self.scopes, vec![scope]);
        let docs = self.documentation.take();
        let control = std::mem::replace(&mut self.control, false);
        let owner = self.owner;
        let reach = self.reach;
        let depth = self.frames.len();
        let result = self.instantiate(function, types, span);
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
        types: Vec<Type>,
        span: Span,
    ) -> Result<Value> {
        let (params, expected) = self.construction_root(span, |checker| {
            let result = match &function.result {
                Some(ty) => Some(checker.source_function(ty, true)?),
                None if types.len() == 1 => {
                    checker
                        .type_work
                        .as_mut()
                        .unwrap()
                        .logical_type(&types[0])?;
                    Some(types[0].clone())
                }
                None => None,
            };
            let params = function
                .params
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
            self.functions.push(None);
            let inputs = function
                .params
                .iter()
                .zip(params.iter().cloned())
                .collect::<Vec<_>>();
            self.function(
                id,
                &function.name,
                &inputs,
                &function.body,
                expected,
                self.points[function.point].span,
            )?;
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
            params,
            result: Some(result),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::tests::{accepts, rejects};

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
