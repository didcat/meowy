use super::super::super::capture::tests::capture;
use super::*;

#[test]
pub(crate) fn integer_complement_snapshots_preserve_the_full_declared_range() {
    for bits in [8, 16, 32, 64] {
        for (ty, signed) in [("int", true), ("uint", false)] {
            let source = format!("bits:@\"bits\";f:(n<{ty}{bits}>){{bits.not(n)}}");
            let (mut checker, _, _, snapshots) = capture(&source);
            let (&point, op) = checker.unaries.first_key_value().unwrap();
            assert_eq!(op.kind, UnaryKind::BitsNot);
            assert!(!op.primary);

            let full = Domain::scalar(
                ScalarKind::Int { bits, signed },
                &mut checker.flow,
                Span::default(),
            )
            .unwrap()
            .unwrap();
            let operand = snapshots.expressions[&op.input].value.as_ref().unwrap();
            let result = snapshots.expressions[&point].value.as_ref().unwrap();
            assert_eq!(operand.domain, full);
            assert_eq!(result.domain, full);
            assert_eq!(result.origin, Some(Origin::Expression(op.owner, point)));
            assert_eq!((result.local, result.version), (None, None));
            assert_eq!(
                snapshots.after(Port::Normal(point)),
                snapshots.after(Port::Operation(point))
            );
        }
    }
}

#[test]
pub(crate) fn integer_complement_snapshots_keep_resolved_results_after_source_writes() {
    let max = i128::from(u64::MAX);
    for (ty, min, mapped, call) in [
        ("int8", -128, [-4, 127], "invert(n)"),
        ("uint64", 0, [max - 3, max], "n.(invert)"),
    ] {
        let source = format!(
            "bits:@\"bits\";invert:bits.not;f:(b<boolean>){{n<{ty}>:={min};|b|n=3;saved:{call};n=7;n;saved}}"
        );
        let (mut checker, _, _, snapshots) = capture(&source);
        let (&point, op) = checker.unaries.first_key_value().unwrap();
        assert_eq!(op.kind, UnaryKind::BitsNot);
        assert!(!op.primary);

        let span = Span::default();
        let flow = &mut checker.flow;
        let mut set = |[a, b]: [i128; 2]| {
            let a = Domain::integer(a, flow, span).unwrap();
            let b = Domain::integer(b, flow, span).unwrap();
            a.join(&b, flow, span).unwrap()
        };
        let input = set([min, 3]);
        let expected = set(mapped);
        let latest = Domain::integer(7, flow, span).unwrap();

        let operand = snapshots.expressions[&op.input].value.as_ref().unwrap();
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(operand.domain, input);
        assert_eq!(result.domain, expected);
        assert_eq!(result.origin, Some(Origin::Expression(op.owner, point)));
        assert_ne!(result.origin, operand.origin);
        let mut reads = checker.local_reads.keys().rev();
        let copy = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        let current = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        assert_eq!(copy.domain, expected);
        assert_eq!(copy.origin, result.origin);
        assert_eq!(current.domain, latest);
    }
}
