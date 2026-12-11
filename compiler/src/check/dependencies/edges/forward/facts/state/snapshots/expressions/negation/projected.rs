use super::super::super::capture::tests::capture;
use super::*;

mod boundaries;

#[test]
pub(crate) fn projected_boolean_negation_reads_the_saved_primary_across_source_writes() {
    for (source, saved) in [
        ("x:=true;v:!(({->x;->tag:7;x=false}));x;v", true),
        (
            "x:=false;r:{->x;->tag:7};copy:((r));x=true;v:!(copy~<{-><boolean>;tag<int32>}>);x;v",
            false,
        ),
    ] {
        let (checker, _, _, snapshots) = capture(source);
        let (&point, op) = checker.unaries.first_key_value().unwrap();
        assert!(op.primary, "{source}");
        let projection = Port::Projection { point, step: 0 };
        let operand = snapshots.projections[&projection].value.as_ref().unwrap();
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(operand.domain, Domain::boolean(saved));
        assert_eq!(result.domain, Domain::boolean(!saved));
        assert_ne!(result.origin, operand.origin);
        assert_eq!(result.origin, Some(Origin::Expression(op.owner, point)));
        assert_eq!((result.local, result.version), (None, None));
        assert!(!snapshots.expressions.contains_key(&op.input));

        let after = snapshots.after(projection);
        assert_eq!(snapshots.after(Port::Operation(point)), after);
        assert_eq!(snapshots.after(Port::Normal(point)), after);
        let mut reads = checker.local_reads.keys().rev();
        let result_read = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        let latest = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        assert_eq!(result_read.origin, result.origin);
        assert_eq!(result_read.domain, result.domain);
        assert_eq!(latest.domain, Domain::boolean(!saved));
        assert_ne!(latest.origin, operand.origin);
    }
}

#[test]
pub(crate) fn projected_integer_complement_preserves_saved_sets_and_intervals() {
    let max = i128::from(u64::MAX);
    for (source, input, expected) in [
        (
            concat!(
                r#"bits:@"bits";invert:bits.not;f:(b<boolean>){"#,
                "n<int8>:=-128;|b|n=3;v:invert({->n;->tag:true;n=7});n;v}"
            ),
            vec![-128, 3],
            vec![-4, 127],
        ),
        (
            concat!(
                r#"bits:@"bits";invert:bits.not;f:(x<uint64>){n:=x;|n<=31|{"#,
                "row:{->n;->tag:true};copy:row;n=7;",
                "v:invert(copy~<{-><uint64>;tag<boolean>}>);n;v}}"
            ),
            (0..=31).collect(),
            (max - 31..=max).collect(),
        ),
    ] {
        let (mut checker, _, _, snapshots) = capture(source);
        let (&point, op) = checker.unaries.first_key_value().unwrap();
        assert_eq!(op.kind, UnaryKind::BitsNot);
        assert!(op.primary, "{source}");
        let span = Span::default();
        let flow = &mut checker.flow;
        let mut domain = |values: Vec<i128>| {
            values.into_iter().fold(Domain::BOTTOM, |set, n| {
                let value = Domain::integer(n, flow, span).unwrap();
                set.join(&value, flow, span).unwrap()
            })
        };
        let projection = Port::Projection { point, step: 0 };
        let operand = snapshots.projections[&projection].value.as_ref().unwrap();
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(operand.domain, domain(input), "{source}");
        assert_eq!(result.domain, domain(expected), "{source}");
        assert_eq!(result.origin, Some(Origin::Expression(op.owner, point)));
        assert_ne!(result.origin, operand.origin);
        assert_eq!((result.local, result.version), (None, None));

        let after = snapshots.after(projection);
        assert_eq!(snapshots.after(Port::Operation(point)), after);
        assert_eq!(snapshots.after(Port::Normal(point)), after);
        let mut reads = checker.local_reads.keys().rev();
        let saved = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        let latest = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        assert_eq!(saved.domain, result.domain);
        assert_eq!(saved.origin, result.origin);
        assert_eq!(latest.domain, domain(vec![7]));
        assert_ne!(latest.origin, operand.origin);
    }
}

#[test]
pub(crate) fn projected_integer_complement_keeps_unqualified_primaries_unavailable() {
    for source in [
        r#"bits:@"bits";bits.not({->7;->tag:=false})"#,
        r#"bits:@"bits";bits.not({->7;->tag:"cat"})"#,
    ] {
        let (checker, _, _, snapshots) = capture(source);
        let (&point, op) = checker.unaries.first_key_value().unwrap();
        assert!(op.primary, "{source}");
        assert!(
            !snapshots
                .projections
                .contains_key(&Port::Projection { point, step: 0 })
        );
        assert!(!snapshots.expressions.contains_key(&point));
    }
}

#[test]
pub(crate) fn projected_boolean_negation_preserves_bottom_and_short_circuit_bypasses() {
    let (checker, _, _, snapshots) = capture("f:(n<never>){!({->true;->tag:7})}");
    let point = *checker.unaries.first_key_value().unwrap().0;
    let value = snapshots.expressions[&point].value.as_ref().unwrap();
    assert_eq!(value.domain, Domain::BOTTOM);
    assert_eq!(value.origin, None);
    assert!(!value.control);

    for (initial, op, expected) in [(false, "&&", 0), (true, "||", 1)] {
        let source = format!("flag:={initial};x:=0;|flag{op}!({{->true;->tag:7}})|x=1;after:x");
        let (mut checker, _, _, snapshots) = capture(&source);
        let (&point, unary) = checker.unaries.first_key_value().unwrap();
        assert!(unary.primary, "{source}");
        assert_eq!(
            snapshots.expressions[&point].value.as_ref().unwrap().domain,
            Domain::BOTTOM
        );
        let (&read, _) = checker.local_reads.last_key_value().unwrap();
        let value = snapshots.expressions[&read].value.as_ref().unwrap();
        assert_eq!(
            value.domain,
            Domain::integer(expected, &mut checker.flow, Span::default()).unwrap(),
            "{source}"
        );
    }
}

#[test]
pub(crate) fn projected_boolean_negation_does_not_assume_unsupported_primary_values() {
    for source in ["!({->true;->tag:=false})", "!({->true;->tag:\"cat\"})"] {
        let (checker, _, _, snapshots) = capture(source);
        let (&point, op) = checker.unaries.first_key_value().unwrap();
        assert!(op.primary, "{source}");
        assert!(
            !snapshots
                .projections
                .contains_key(&Port::Projection { point, step: 0 })
        );
        assert!(!snapshots.expressions.contains_key(&point));
    }
}
