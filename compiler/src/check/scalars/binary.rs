use super::*;

pub(crate) fn value(ty: Type) -> hir::Expr {
    hir::Expr {
        kind: hir::ExprKind::Local(0),
        ty,
        span: Span::default(),
    }
}

pub(crate) fn record(primary: Type) -> Type {
    Type::Record {
        primary: Box::new(primary),
        fields: vec![hir::Field {
            name: "tag".into(),
            ty: Type::Bool,
            mutable: false,
        }],
    }
}

#[test]
pub(crate) fn binary_plans_capture_actual_primary_projections_without_reclassifying_inner_hir() {
    let int = Type::Int {
        bits: 32,
        signed: true,
    };
    let mut checker = Checker::new();
    for (op, a, b, primary) in [
        ("+", record(int.clone()), int.clone(), [true, false]),
        ("==", int.clone(), record(int.clone()), [false, true]),
        (
            "==",
            record(int.clone()),
            record(int.clone()),
            [false, false],
        ),
    ] {
        let (plan, result) = checker
            .binary_plan_values(op, value(a), value(b), Span::default())
            .unwrap();
        assert_eq!(plan.primary, primary);
        assert_eq!(plan.normal, [true, true]);
        let hir::ExprKind::Binary { left, right, .. } = result.kind else {
            panic!()
        };
        assert_eq!(matches!(left.kind, hir::ExprKind::Primary(_)), primary[0]);
        assert_eq!(matches!(right.kind, hir::ExprKind::Primary(_)), primary[1]);
    }
    let (changed, projected) = Checker::projected(value(record(int.clone())));
    assert!(changed);
    let (plan, result) = checker
        .binary_plan_values("+", projected, value(int), Span::default())
        .unwrap();
    assert_eq!(plan.primary, [false, false]);
    let hir::ExprKind::Binary { left, .. } = result.kind else {
        panic!()
    };
    assert!(matches!(left.kind, hir::ExprKind::Primary(_)));
    assert!(checker.points.is_empty());
    assert!(checker.sequences.is_empty());
}

#[test]
pub(crate) fn shift_plans_keep_value_widths_and_check_independent_counts() {
    let mut checker = Checker::new();
    let span = Span::new(3, 25);
    let count = |n| hir::Expr {
        kind: hir::ExprKind::Int(n),
        ty: Checker::SHIFT_COUNT,
        span,
    };

    for bits in [8, 16, 32, 64] {
        for signed in [true, false] {
            let ty = Type::Int { bits, signed };
            let last = i128::from(bits - 1);
            let high = 1i128 << last;
            let top = if signed { -high } else { high };
            for (op, input, shift, expected) in [
                ("shl", 1, last, top),
                ("shl", top, 1, 0),
                ("shr", top, last, if signed { -1 } else { 1 }),
                ("shr", top, 0, top),
            ] {
                let left = hir::Expr {
                    kind: hir::ExprKind::Int(input),
                    ty: ty.clone(),
                    span,
                };
                let (plan, result) = checker
                    .binary_plan_values(op, left, count(shift), span)
                    .unwrap();
                assert!(plan.checked && !plan.equality);
                assert_eq!(result.ty, ty);
                assert!(
                    matches!(checker.constant(&result), Some(Constant::Int(n)) if n == expected)
                );
            }
            for bad in [i128::from(bits), i128::from(u64::MAX)] {
                let error = checker
                    .binary_values("shr", value(ty.clone()), count(bad), span)
                    .unwrap_err();
                assert_eq!((error.code, error.span), ("E108", span));
            }
        }
    }

    let int = Type::Int {
        bits: 8,
        signed: true,
    };
    let (plan, result) = checker
        .binary_plan_values(
            "shl",
            value(record(int.clone())),
            value(record(Checker::SHIFT_COUNT)),
            span,
        )
        .unwrap();
    assert_eq!(plan.primary, [true, true]);
    assert_eq!(result.ty, int);
    assert!(plan.checked);
    for (a, b, code) in [
        (int.clone(), int, "E212"),
        (Type::Bool, Checker::SHIFT_COUNT, "E222"),
    ] {
        let error = checker
            .binary_values("shl", value(a), value(b), span)
            .unwrap_err();
        assert_eq!(error.code, code);
    }
}

#[test]
pub(crate) fn binary_plans_distinguish_checked_integer_success_and_stopped_projections() {
    let int = Type::Int {
        bits: 32,
        signed: true,
    };
    let mut checker = Checker::new();
    for op in [
        "+", "-", "*", "/", "%", "&", "|", "^", "==", "!=", "<", "<=", ">", ">=",
    ] {
        let (plan, _) = checker
            .binary_plan_values(op, value(int.clone()), value(int.clone()), Span::default())
            .unwrap();
        assert_eq!(plan.checked, matches!(op, "+" | "-" | "*" | "/" | "%"));
    }
    for ty in [
        Type::Float { bits: 64 },
        Type::String,
        Type::Reference(Box::new(int.clone())),
    ] {
        let (plan, _) = checker
            .binary_plan_values("==", value(ty.clone()), value(ty), Span::default())
            .unwrap();
        assert!(!plan.checked);
    }
    let (plan, _) = checker
        .binary_plan_values(
            "/",
            value(Type::Float { bits: 64 }),
            value(Type::Float { bits: 64 }),
            Span::default(),
        )
        .unwrap();
    assert!(!plan.checked);
    let (plan, result) = checker
        .binary_plan_values("+", value(record(Type::Never)), value(int), Span::default())
        .unwrap();
    assert_eq!(plan.primary, [true, false]);
    assert_eq!(plan.normal, [false, true]);
    assert!(!plan.checked);
    assert_eq!(result.ty, Type::Never);
}

#[test]
pub(crate) fn binary_plans_preserve_errors_and_required_only_value_construction() {
    let int = Type::Int {
        bits: 32,
        signed: true,
    };
    let mut checker = Checker::new();
    assert_eq!(
        checker
            .binary_plan_values("+", value(int.clone()), value(Type::Bool), Span::default())
            .unwrap_err()
            .code,
        "E222"
    );
    let mut a = value(int.clone());
    a.kind = hir::ExprKind::Int(7);
    let mut b = value(int);
    b.kind = hir::ExprKind::Int(0);
    assert_eq!(
        checker
            .binary_plan_values("/", a.clone(), b, Span::default())
            .unwrap_err()
            .code,
        "E107"
    );
    let value = checker
        .binary_values("+", a.clone(), a, Span::default())
        .unwrap();
    assert!(matches!(
        value.kind,
        hir::ExprKind::Binary { point: None, .. }
    ));
    assert!(checker.points.is_empty());
    assert!(checker.sequences.is_empty());
    crate::compile("<T>:{n:1+2;-><uint8[n]>};v<T>:[7]").unwrap();
}

#[test]
pub(crate) fn long_binary_chains_preserve_context_and_the_failing_subexpression() {
    let sum = ["2"; 64].join("+");
    crate::compile(&format!("result<uint8>:{sum}")).unwrap();
    let source = format!("result<int8>:{sum}-1");
    let error = &crate::compile(&source).unwrap_err()[0];
    assert_eq!(error.code, "E107");
    assert_eq!(&source[error.span.start..error.span.end], sum);
}
