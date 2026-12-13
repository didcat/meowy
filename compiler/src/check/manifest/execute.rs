mod records;

use super::{Checker, Constant, Diagnostic, Evaluation, Fields, Kind, Node, Result, Span, Type};
use crate::ast;
use crate::hir::{Block, BlockId, Expr, ExprKind, Function, FunctionId, LocalId, Stmt};
use std::collections::BTreeMap;

struct Frame {
    start: usize,
    locals: BTreeMap<LocalId, Node>,
    aliases: BTreeMap<LocalId, (BlockId, String)>,
    span: Span,
}

struct Target<'a> {
    body: &'a Block,
    pending: usize,
    values: usize,
    primary: Option<Node>,
    fields: Fields,
    span: Span,
}

enum Step<'a> {
    Body(&'a [Stmt]),
    Value(&'a Expr, bool),
    Inputs(&'a [Expr], bool),
    Element,
    List(&'a Type, usize, Span),
    ElementAt(bool, Span),
    Size(Span),
    Append(&'a Type, Span),
    Store(LocalId),
    Project(&'a str, bool, Span),
    Emit(BlockId),
    Branch(&'a [Stmt], &'a [Stmt]),
    Close,
    Discard,
    Unary(&'a str, Span),
    Left(&'a str, &'a Expr, Span),
    Binary(&'a str, Span),
    Call(FunctionId, usize, Span),
    Finish,
}

struct Machine<'a, 'e> {
    eval: &'e mut Evaluation,
    functions: &'a [Option<Function>],
    frames: Vec<Frame>,
    targets: Vec<Target<'a>>,
    pending: Vec<Step<'a>>,
    values: Vec<Node>,
}

impl Evaluation {
    pub(super) fn invoke(
        &mut self,
        id: FunctionId,
        args: &[ast::Expr],
        span: Span,
    ) -> Result<Node> {
        let function = self.checker.functions[id].as_ref().expect("checked helper");
        if function.params.len() != args.len() {
            return Err(Checker::error(
                "E212",
                format!(
                    "{} expects {} arguments, found {}",
                    function.name,
                    function.params.len(),
                    args.len()
                ),
                span,
            ));
        }
        let params = function.params.clone();
        let mut values = Vec::with_capacity(args.len());
        for (arg, param) in args.iter().zip(params) {
            let ty = self.checker.locals[param].clone();
            values.push(self.typed(arg, &ty).map_err(Checker::argument_error)?);
        }
        self.checker.check_purity()?;
        self.checker.purity.clear();

        let depth = self.budget.calls.len();
        let functions = std::mem::take(&mut self.checker.functions);
        let result = Machine {
            eval: self,
            functions: &functions,
            frames: Vec::new(),
            targets: Vec::new(),
            pending: vec![Step::Call(id, args.len(), span)],
            values,
        }
        .run();
        self.checker.functions = functions;
        self.budget.calls.truncate(depth);
        result
    }
}

impl<'a> Machine<'a, '_> {
    pub(self) fn frame(&mut self) -> &mut Frame {
        self.frames.last_mut().expect("active helper")
    }

    pub(self) fn pop(&mut self) -> Node {
        self.values.pop().expect("checked helper operand")
    }

    pub(self) fn enter(&mut self, body: &'a Block, span: Span) {
        self.pending.push(Step::Close);
        self.targets.push(Target {
            body,
            pending: self.pending.len(),
            values: self.values.len(),
            primary: None,
            fields: Fields::new(),
            span,
        });
        self.pending.push(Step::Body(&body.stmts));
    }

    pub(self) fn target(&self, id: BlockId) -> usize {
        let start = self.frames.last().expect("active helper").start;
        start
            + self.targets[start..]
                .iter()
                .rposition(|target| target.body.id == id)
                .expect("active helper target")
    }

    pub(self) fn transfer(&mut self, id: BlockId, restart: bool) -> Result<()> {
        self.eval.budget.charge(1, 0)?;
        let index = self.target(id);
        self.targets.truncate(index + 1);
        let target = &mut self.targets[index];
        self.pending.truncate(target.pending);
        self.values.truncate(target.values);
        if restart {
            self.eval.budget.charge(1, 0)?;
            target.primary = None;
            target.fields.clear();
            self.pending.push(Step::Body(&target.body.stmts));
        }
        Ok(())
    }

    pub(self) fn run(mut self) -> Result<Node> {
        while let Some(step) = self.pending.pop() {
            match step {
                Step::Call(id, count, span) => {
                    self.eval.budget.calls.push(span);
                    self.eval.budget.charge(1, 0)?;
                    let function = self.functions[id].as_ref().expect("resolved call");
                    if function.params.len() != count {
                        return Err(Diagnostic::unsupported("manifest helper environment", span));
                    }
                    let args = self.values.split_off(self.values.len() - count);
                    self.frames.push(Frame {
                        start: self.targets.len(),
                        locals: function.params.iter().copied().zip(args).collect(),
                        aliases: BTreeMap::new(),
                        span,
                    });
                    self.pending.push(Step::Finish);
                    self.enter(&function.body, span);
                }
                Step::Finish => {
                    self.frames.pop().expect("returning helper");
                    self.eval.budget.calls.pop();
                }
                Step::Close => {
                    let target = self.targets.pop().expect("active block");
                    self.values.push(target.finish()?);
                }
                Step::Branch(yes, no) => {
                    let condition = self.pop();
                    let selected = if condition.boolean("helper condition")? {
                        yes
                    } else {
                        no
                    };
                    self.pending.push(Step::Body(selected));
                }
                Step::Body([]) => {}
                Step::Body([stmt, rest @ ..]) => {
                    self.pending.push(Step::Body(rest));
                    self.statement(stmt)?;
                }
                Step::Value(expr, own) => self.expression(expr, own)?,
                Step::Inputs([], _) => {}
                Step::Inputs([value, rest @ ..], elements) => {
                    self.pending.push(Step::Inputs(rest, elements));
                    if elements {
                        self.pending.push(Step::Element);
                    }
                    self.pending.push(Step::Value(value, true));
                }
                Step::Element => self.eval.budget.charge_all(0, 0, 1)?,
                Step::List(ty, count, span) => {
                    let items = self.values.split_off(self.values.len() - count);
                    let list = super::List {
                        items,
                        ty: Some(ty.clone()),
                    };
                    self.values.push(Node::new(Kind::List(list), span));
                }
                Step::ElementAt(own, span) => {
                    let position = self.pop();
                    let base = self.pop();
                    self.values
                        .push(self.eval.element(&base, &position, own, span)?);
                }
                Step::Size(span) => {
                    let input = self.pop();
                    self.values.push(input.size(span)?);
                }
                Step::Append(ty, span) => {
                    let item = self.pop();
                    let base = self.pop();
                    self.values.push(self.eval.append(base, item, ty, span)?);
                }
                Step::Store(id) => {
                    let node = self.pop();
                    self.store(id, node);
                }
                Step::Project(name, own, span) => {
                    let base = self.pop();
                    let value = self.eval.member(&base, name, own, span)?;
                    self.values.push(value);
                }
                Step::Emit(id) => {
                    let node = self.pop();
                    self.eval.budget.charge_all(0, 0, 1)?;
                    let index = self.target(id);
                    self.targets[index].primary = Some(node);
                }
                Step::Discard => {
                    self.pop();
                }
                Step::Unary(op, span) => {
                    let value = self.pop().scalar()?;
                    let result = self.eval.checker.unary_value(op, value, span)?;
                    self.values.push(self.eval.fold(result)?);
                }
                Step::Left(op, right, span) => {
                    let left = self.values.last().expect("left operand");
                    if !matches!(
                        (op, left.kind.as_ref()),
                        ("&&", Kind::Scalar(Constant::Bool(false), _))
                            | ("||", Kind::Scalar(Constant::Bool(true), _))
                    ) {
                        self.pending.push(Step::Binary(op, span));
                        self.pending.push(Step::Value(right, false));
                    }
                }
                Step::Binary(op, span) => {
                    let right = self.pop().scalar()?;
                    let left = self.pop().scalar()?;
                    let result = self.eval.checker.binary_values(op, left, right, span)?;
                    self.values.push(self.eval.fold(result)?);
                }
            }
        }
        Ok(self.pop())
    }

    pub(self) fn statement(&mut self, stmt: &'a Stmt) -> Result<()> {
        if let Stmt::Statement { stmts, .. } = stmt {
            self.pending.push(Step::Body(stmts));
            return Ok(());
        }
        if self.output(stmt)? {
            return Ok(());
        }
        self.eval.budget.charge(1, 0)?;
        let (action, expr, own) = match stmt {
            Stmt::Bind { id, value } => {
                self.frame().aliases.remove(id);
                (Step::Store(*id), value, true)
            }
            Stmt::Assign { id, value } => (Step::Store(*id), value, true),
            Stmt::Emit {
                target,
                field: None,
                value,
                ..
            } => (Step::Emit(*target), value, true),
            Stmt::If {
                condition,
                then,
                otherwise,
                ..
            } => (Step::Branch(then, otherwise), condition, false),
            Stmt::Leave { target, .. } => return self.transfer(*target, false),
            Stmt::Restart { target, .. } => return self.transfer(*target, true),
            Stmt::Expr(value) => (Step::Discard, value, false),
            _ => {
                return Err(Diagnostic::unsupported(
                    "manifest helper statement",
                    self.frame().span,
                ));
            }
        };
        self.pending.push(action);
        self.pending.push(Step::Value(expr, own));
        Ok(())
    }

    pub(self) fn expression(&mut self, expr: &'a Expr, own: bool) -> Result<()> {
        self.eval.budget.charge(1, 0)?;
        let span = expr.span;
        match &expr.kind {
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Bool(_)
            | ExprKind::Null
            | ExprKind::String(_) => {
                if let ExprKind::String(text) = &expr.kind {
                    self.eval.budget.materialize(0, 0, 0, text.len())?;
                }
                self.values.push(self.eval.fold(expr.clone())?);
            }
            ExprKind::Local(id) => {
                let local = self
                    .frame()
                    .locals
                    .get(id)
                    .cloned()
                    .ok_or_else(|| Diagnostic::unsupported("manifest helper local", span))?;
                self.values.push(self.eval.read(local, own, span)?);
            }
            ExprKind::Unary { op, value } => {
                self.pending.push(Step::Unary(op, span));
                self.pending.push(Step::Value(value, false));
            }
            ExprKind::Binary {
                op, left, right, ..
            } => {
                self.pending.push(Step::Left(op, right, span));
                self.pending.push(Step::Value(left, false));
            }
            ExprKind::Block(body) => self.enter(body, span),
            ExprKind::Field { value, index } => {
                let Type::Record { fields, .. } = &value.ty else {
                    return Err(Diagnostic::unsupported("manifest record projection", span));
                };
                self.pending
                    .push(Step::Project(&fields[*index].name, own, span));
                self.pending.push(Step::Value(value, false));
            }
            ExprKind::ListIndex { value, index } => {
                self.pending.push(Step::ElementAt(own, span));
                self.pending.push(Step::Value(index, false));
                self.pending.push(Step::Value(value, false));
            }
            ExprKind::ListSize(value) | ExprKind::StringSize(value) => {
                self.eval.budget.charge(1, 0)?;
                self.pending.push(Step::Size(span));
                self.pending.push(Step::Value(value, false));
            }
            ExprKind::ListAdd { value, item } => {
                self.eval.budget.charge(1, 0)?;
                self.pending.push(Step::Append(&expr.ty, span));
                self.pending.push(Step::Value(item, true));
                self.pending.push(Step::Value(value, true));
            }
            ExprKind::List { values, list } => {
                self.pending.push(Step::List(list, values.len(), span));
                self.pending.push(Step::Inputs(values, true));
            }
            ExprKind::Call { id, args, .. } => {
                self.eval.budget.charge(1, 0)?;
                self.pending.push(Step::Call(*id, args.len(), span));
                self.pending.push(Step::Inputs(args, false));
            }
            _ => return Err(Diagnostic::unsupported("manifest helper expression", span)),
        }
        Ok(())
    }
}
