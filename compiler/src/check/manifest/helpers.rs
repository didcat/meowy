use super::{Checker, Diagnostic, Evaluation, Kind, Mode, Node, Result, Span, Value};
use crate::ast::{Block, Param, TypeExpr};
use crate::check::{
    purity::{Context, Requirement},
    type_values::Work,
};
use crate::hir::{FunctionId, Type};

impl Evaluation {
    pub(super) fn checking<T>(
        &mut self,
        check: impl FnOnce(&mut Checker) -> Result<T>,
    ) -> Result<T> {
        let mode = std::mem::replace(&mut self.checker.manifest_mode, Mode::Required);
        let prior = self.checker.type_work.replace(Work {
            ordinary: true,
            logical: std::mem::take(&mut self.budget),
            ..Work::default()
        });
        let result = check(&mut self.checker);
        self.budget = std::mem::replace(&mut self.checker.type_work, prior)
            .expect("manifest helper budget")
            .logical;
        self.checker.manifest_mode = mode;
        result
    }

    pub(super) fn helper(
        &mut self,
        name: &str,
        ty: Option<&TypeExpr>,
        params: &[Param],
        body: &Block,
        span: Span,
    ) -> Result<Node> {
        self.budget.charge(1, 0)?;
        let first = self.checker.locals.len();
        let id = self.checking(|checker| checker.declare_function(name, ty, params, body, span))?;
        let function = self.checker.functions[id].as_ref().expect("checked helper");
        if self.checker.locals[first..]
            .iter()
            .chain([&function.result])
            .any(|ty| ty.has_reference() || ty.has_drop() || matches!(ty, Type::Foundation(_)))
            || !self.checker.queries.is_empty()
        {
            return Err(Diagnostic::unsupported(
                "manifest helper with references, resources or proof queries",
                span,
            ));
        }
        self.checker.purity.push(Requirement {
            target: id,
            context: Context::Manifest,
            span,
        });
        Ok(Node::new(Kind::Helper(id), span))
    }

    pub(super) fn helper_binding(&self, id: FunctionId) -> Value {
        let helper = self.checker.functions[id].as_ref().expect("checked helper");
        let params = helper
            .params
            .iter()
            .map(|id| self.checker.locals[*id].clone())
            .collect();
        Value::Function {
            id,
            erased: false,
            params,
            result: Some(helper.result.clone()),
        }
    }
}
