use super::{Argument, Checker, Function, Pattern, Result, Span, Type, Value};
use crate::ast::{Expr, ExprKind};
use crate::check::type_values::Work;

mod inputs;
use inputs::Input;

struct Choice {
    ty: Argument,
    input: usize,
    literal: bool,
}

impl Checker {
    pub(in crate::check) fn inferred_instance(
        &mut self,
        function: &Function,
        args: &mut Vec<&Expr>,
        span: Span,
        inputs: &mut Vec<Input>,
    ) -> Result<Value> {
        let types = self.infer_arguments(function, args, span, Some(inputs))?;
        self.apply_arguments(function, args, types, span)
    }

    pub(super) fn apply_arguments(
        &mut self,
        function: &Function,
        args: &mut Vec<&Expr>,
        types: Vec<Argument>,
        span: Span,
    ) -> Result<Value> {
        let mut runtime = 0;
        for (index, param) in function.signature.params.iter().enumerate() {
            let Some((slot, _)) = function.callback(param) else {
                args[runtime] = args[index];
                runtime += 1;
                continue;
            };
            if function.signature.bounds[slot].contains(&super::Capability::Pure)
                && let Argument::Callable { targets, .. } = &types[slot]
            {
                let binder = &function.binders[slot].name;
                if !self.flow.spend(binder.len() + 1) {
                    return Err(super::Diagnostic::unsupported(
                        "callback proof budget exhausted",
                        span,
                    ));
                }
                self.purity.push(crate::check::purity::Requirement {
                    target: targets[&index],
                    context: crate::check::purity::Context::Callback(binder.clone()),
                    span: args[index].span,
                });
            }
        }
        args.truncate(runtime);
        self.generic_instance(function, types, span)
    }

    pub(super) fn infer_arguments(
        &mut self,
        function: &Function,
        args: &[&Expr],
        span: Span,
        inputs: Option<&mut Vec<Input>>,
    ) -> Result<Vec<Argument>> {
        if function.params.len() != args.len() {
            return Err(Self::error(
                "E212",
                format!(
                    "function expects {} arguments, found {}",
                    function.params.len(),
                    args.len()
                ),
                span,
            ));
        }
        let mut choices: Vec<Option<Choice>> = function.binders.iter().map(|_| None).collect();
        let mut literals = Vec::new();
        let mut unknown = false;
        let mut unavailable = None;
        for (index, (param, arg)) in function.signature.params.iter().zip(args).enumerate() {
            if let Some((slot, mode)) = function.callback(param) {
                let ty = self.callback_argument(function, slot, index, mode, arg, false)?;
                if let Some(choice) = &mut choices[slot] {
                    if choice.ty.combine(ty) {
                        continue;
                    }
                    return Err(Self::error(
                        "E212",
                        format!(
                            "conflicting callback types for `{}`",
                            function.binders[slot].name
                        ),
                        arg.span,
                    ));
                }
                choices[slot] = Some(Choice {
                    ty,
                    input: index,
                    literal: false,
                });
                continue;
            }
            if self.scalar_literal(arg) {
                literals.push((index, param, *arg));
                continue;
            }
            if let Some(ty) = self.hint(arg) {
                crate::borrow_contract::type_weight(&ty, &mut self.flow, arg.span)?;
                function.match_input(param, &ty, &mut choices, index, false, arg.span)?;
            } else {
                if let ExprKind::Name(name) = &arg.kind {
                    self.value(name, arg.span)?;
                }
                unknown = true;
            }
        }
        if unknown && choices.iter().any(Option::is_none) {
            let Some(inputs) = inputs else {
                return Err(super::Diagnostic::unsupported(
                    "generic argument type probe",
                    span,
                ));
            };
            for (index, (param, arg)) in function.signature.params.iter().zip(args).enumerate() {
                if function.callback(param).is_some() {
                    continue;
                }
                if self.scalar_literal(arg) {
                    inputs.push(Input::Literal(self.reach));
                    continue;
                }
                let expected = param.hint(
                    &|i| choices[i].as_ref().and_then(|choice| choice.ty.data()),
                    &mut Work::default(),
                    arg.span,
                );
                let skipped = self.reach == crate::flow::FALSE;
                let input = self
                    .generic_input(arg, expected.as_ref())
                    .map_err(Self::argument_error)?;
                if let Some(ty) = input.evidence(skipped) {
                    crate::borrow_contract::type_weight(ty, &mut self.flow, arg.span)?;
                    function.match_input(param, ty, &mut choices, index, false, arg.span)?;
                } else {
                    unavailable = Some(arg.span);
                }
                inputs.push(input);
            }
        }
        for (index, param, arg) in literals {
            if let Some(ty) = self.literal_default(arg) {
                function.match_input(param, &ty, &mut choices, index, true, arg.span)?;
            }
        }
        choices
            .into_iter()
            .zip(&function.binders)
            .enumerate()
            .map(|(index, (choice, binder))| {
                let choice = choice.ok_or_else(|| {
                    if let Some(span) = unavailable {
                        return super::Diagnostic::unsupported(
                            "generic inference from skipped block structure",
                            span,
                        );
                    }
                    Self::error(
                        "E212",
                        format!(
                            "cannot infer type parameter `{}` of `{}`",
                            binder.name, function.name
                        ),
                        span,
                    )
                })?;
                if let Some(ty) = choice.ty.data() {
                    function.check_argument(index, ty, args[choice.input].span)?;
                }
                Ok(choice.ty)
            })
            .collect()
    }
}

impl Function {
    pub(self) fn match_input(
        &self,
        param: &Pattern,
        actual: &Type,
        choices: &mut [Option<Choice>],
        input: usize,
        literal: bool,
        span: Span,
    ) -> Result<()> {
        if *actual == Type::Never {
            return Ok(());
        }
        match (param, actual) {
            (Pattern::Param(index), _) => {
                if let Some(known) = &choices[*index] {
                    if (known.literal || !literal) && known.ty.data() != Some(actual) {
                        let name = &self.binders[*index].name;
                        return Err(Checker::error(
                            "E212",
                            format!(
                                "conflicting types for `{name}` from arguments {} and {}",
                                known.input + 1,
                                input + 1,
                            ),
                            span,
                        ));
                    }
                } else {
                    choices[*index] = Some(Choice {
                        ty: Argument::Data(actual.clone()),
                        input,
                        literal,
                    });
                }
            }
            (Pattern::Reference(inner, false), Type::Reference(ty))
            | (Pattern::Reference(inner, _), Type::Exclusive(ty)) => {
                self.match_input(inner, ty, choices, input, literal, span)?;
            }
            (Pattern::List(inner, size), Type::List { element, capacity }) if size == capacity => {
                self.match_input(inner, element, choices, input, literal, span)?;
            }
            (
                Pattern::Record { primary, fields },
                Type::Record {
                    primary: value,
                    fields: members,
                },
            ) if fields.len() == members.len() => {
                self.match_input(primary, value, choices, input, literal, span)?;
                for field in members {
                    if let Some((ty, mutable)) = fields.get(&field.name)
                        && *mutable == field.mutable
                    {
                        self.match_input(ty, &field.ty, choices, input, literal, span)?;
                    }
                }
            }
            _ => (),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::check::tests::{accepts, rejects};

    #[test]
    pub(crate) fn typed_arguments_determine_widths_before_literal_defaults() {
        let first = "first<:T>:(a<T>,b<T>){->a}";
        for source in [
            "n<uint8>:1;x:first(255,n);v<uint8>:x",
            "n<int8>:1;x:first(n,-128);v<int8>:x",
            "n<float32>:1.0;x:first(2.0,n);v<float32>:x",
            "n<uint64>:7;x:first(18446744073709551615,n);v<uint64>:x",
            "n<int8>:4;x:n.(first,3);v<int8>:x",
            "1<int8>:2;x:first(3,1);v<int8>:x",
            "n<uint16>:1;f:first;x:f(@\"core\".literal(4),n);v<uint16>:x",
            "x:first(1,2);v<int32>:x",
            "x:first(\"a\",\"b\");v<string>:x",
        ] {
            accepts(&format!("{first};{source}"));
        }
        for (source, code) in [
            ("a<int8>:1;b<int16>:2;v:first(a,b)", "E212"),
            ("n<int8>:1;x:first(128,n)", "E216"),
            ("v<uint8>:first(1,2)", "E207"),
            ("v:first(1,\"a\")", "E212"),
            ("v:first(1)", "E212"),
            ("v:first(1,missing)", "E201"),
        ] {
            rejects(&format!("{first};{source}"), code);
        }
    }

    #[test]
    pub(crate) fn structural_inference_uses_unique_occurrences_and_defers_union_evidence() {
        for source in [
            "<P<:T,:U>>:<{x<T>;y<U>}>;id<:T,:U><P<T,U>>:(p<P<T,U>>){->p};p:{->y:true;->x:7};x:id(p);v<P<int32,boolean>>:x",
            "f<:T><T[2]>:(x<T[2]>){->x};v:f([1,2]);z<int32[2]>:v",
            "id<:T><&T>:(x<&T>){->x};n<uint8>:7;p:id(&n);v<uint8>:*p",
            "second<:T>:(x<T><null>,y<T>){->y};v:second(null,\"Dev\");z<string>:v",
            "second<:T>:(x<T><null>,y<T>){->y};n<int8><null>:null;k<int8>:2;v:second(n,k);z<int8>:v",
            "<Any<:T>>:<int32>;f<:T><int32>:(x<Any<T>>){->x};v:f<string>(7)",
        ] {
            accepts(source);
        }
        for source in [
            "<Any<:T>>:<int32>;f<:T><int32>:(x<Any<T>>){->x};v:f(7)",
            "f<:T><T><null>:(x<T><null>){->x};n<string><null>:null;v:f(n)",
            "f<:T><T><null>:(x<T><null>){->x};v<string><null>:f(null)",
            "f<:A,:B><A>:(v<A>){->v};v:f(1)",
            "<P<:T>>:<{a<T>;b<T>}>;f<:T><P<T>>:(x<P<T>>){->x};r:{->a:1;->b:true};f(r)",
        ] {
            rejects(source, "E212");
        }
    }
}
