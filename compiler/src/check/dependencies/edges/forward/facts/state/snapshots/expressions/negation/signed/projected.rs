use super::*;

mod boundaries;

#[test]
pub(crate) fn projected_signed_negation_uses_saved_representable_values_after_writes() {
    for (bits, stored) in [(8, false), (16, true), (32, false), (64, true)] {
        let min = -(1i128 << (bits - 1));
        let saved = min + 1;
        let source = if stored {
            format!(
                "n<int{bits}>:={saved};row:{{->n;->tag:true}};copy:row;n={min};v:-(copy~<{{-><int{bits}>;tag<boolean>}}>);n;v"
            )
        } else {
            format!("n<int{bits}>:={saved};v:-({{->n;->tag:true;n={min}}});n;v")
        };
        let (mut checker, _, _, snapshots) = capture(&source);
        let (&point, op) = checker.unaries.iter().find(|(_, op)| op.primary).unwrap();
        let projection = Port::Projection { point, step: 0 };
        let operand = snapshots.projections[&projection].value.as_ref().unwrap();
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        let mut integer = |n| Domain::integer(n, &mut checker.flow, Span::default()).unwrap();
        assert_eq!(operand.domain, integer(saved), "{source}");
        assert_eq!(result.domain, integer(-saved), "{source}");
        assert_eq!(result.origin, Some(Origin::Expression(op.owner, point)));
        assert_ne!(result.origin, operand.origin);
        assert_eq!((result.local, result.version), (None, None));
        assert!(!snapshots.expressions.contains_key(&op.input));

        let after = snapshots.after(projection);
        assert_eq!(snapshots.after(Port::Operation(point)), after);
        assert_eq!(snapshots.after(Port::Normal(point)), after);
        let mut reads = checker.local_reads.keys().rev();
        let stored = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        let latest = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        assert_eq!(stored.domain, result.domain);
        assert_eq!(stored.origin, result.origin);
        assert_eq!(latest.domain, integer(min));
        assert_ne!(latest.origin, operand.origin);
    }
}

#[test]
pub(crate) fn projected_signed_negation_overflows_on_the_saved_minimum_after_writes() {
    for (source, min) in [
        ("n<int8>:=-128;-({->n;->tag:true;n=7});after:n", -128),
        (
            "n<int64>:=-9223372036854775808;r:{->n;->tag:true};n=7;-(r~<{-><int64>;tag<boolean>}>);after:n",
            i128::from(i64::MIN),
        ),
    ] {
        let (mut checker, _, _, snapshots) = capture(source);
        let (&point, _) = checker.unaries.iter().find(|(_, op)| op.primary).unwrap();
        let projection = Port::Projection { point, step: 0 };
        let operand = snapshots.projections[&projection].value.as_ref().unwrap();
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(
            operand.domain,
            Domain::integer(min, &mut checker.flow, Span::default()).unwrap()
        );
        assert_eq!(result.domain, Domain::BOTTOM);
        assert_eq!(result.origin, None);
        let operation = snapshots.after(Port::Operation(point));
        let normal = snapshots.after(Port::Normal(point));
        assert_eq!(snapshots.after(projection), operation);
        assert!(matches!(operation, Some(View::Known(state)) if state.reach != FALSE));
        assert!(matches!(normal, Some(View::Known(state)) if state.reach == FALSE));
        assert_eq!(snapshots.before(Port::Normal(point)), normal);
        let read = checker.local_reads.last_key_value().unwrap().0;
        assert_eq!(
            snapshots.expressions[read].value.as_ref().unwrap().domain,
            Domain::BOTTOM
        );
    }
}

#[test]
pub(crate) fn projected_signed_negation_keeps_unqualified_primary_layouts_unavailable() {
    for source in ["-({->7;->tag:=false})", "-({->7;->tag:\"cat\"})"] {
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
