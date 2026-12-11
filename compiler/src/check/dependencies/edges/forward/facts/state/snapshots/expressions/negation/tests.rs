use super::super::super::capture::tests::capture;
use super::*;

#[test]
pub(crate) fn boolean_negation_snapshots_complement_singleton_full_and_bottom_domains() {
    for (source, mask) in [
        ("!false", 2),
        ("!true", 1),
        ("f:(b<boolean>){!b}", 3),
        ("f:(n<never>){!false}", 0),
    ] {
        let (checker, _, _, snapshots) = capture(source);
        let (&point, unary) = checker.unaries.first_key_value().unwrap();
        let fact = &snapshots.expressions[&point];
        let value = fact.value.as_ref().unwrap();
        assert_eq!(
            value.domain.values,
            (mask != 0).then_some(Values::Bool(mask))
        );
        assert!(!value.domain.null);
        assert!(!value.control);
        assert_eq!((value.local, value.version), (None, None));
        assert_eq!(
            value.origin,
            (mask != 0).then_some(Origin::Expression(unary.owner, point))
        );
        assert_eq!(
            snapshots.after(Port::Normal(unary.input)),
            snapshots.after(Port::Normal(point))
        );
    }
}

#[test]
pub(crate) fn boolean_negation_snapshots_keep_computed_and_copied_origins_distinct() {
    let source = "f:(b<boolean>){x:=b;old:!x;copy:old;x=true;old==copy;!x}";
    let (checker, _, _, snapshots) = capture(source);
    let (&first, unary) = checker.unaries.first_key_value().unwrap();
    let result = snapshots.expressions[&first].value.as_ref().unwrap();
    let operand = snapshots.expressions[&unary.input].value.as_ref().unwrap();
    assert_eq!(result.domain.values, Some(Values::Bool(3)));
    assert_ne!(result.origin, operand.origin);
    let (&last, _) = checker.unaries.last_key_value().unwrap();
    let next = snapshots.expressions[&last].value.as_ref().unwrap();
    assert_eq!(next.domain, Domain::boolean(false));
    assert_ne!(next.origin, result.origin);
    let (&equal, comparison) = checker.binaries.first_key_value().unwrap();
    for input in comparison.inputs {
        let saved = snapshots.expressions[&input].value.as_ref().unwrap();
        assert_eq!(saved.origin, result.origin);
        assert_eq!(saved.domain, result.domain);
    }
    assert_eq!(
        snapshots.expressions[&equal].value.as_ref().unwrap().domain,
        Domain::boolean(true)
    );

    let (checker, _, _, snapshots) = capture("f:(b<boolean>){!b==!b}");
    let (&equal, comparison) = checker.binaries.first_key_value().unwrap();
    let [left, right] = comparison
        .inputs
        .map(|point| snapshots.expressions[&point].value.as_ref().unwrap());
    assert_ne!(left.origin, right.origin);
    assert_eq!(
        snapshots.expressions[&equal]
            .value
            .as_ref()
            .unwrap()
            .domain
            .values,
        Some(Values::Bool(3))
    );
}

#[test]
pub(crate) fn boolean_negation_snapshots_feed_branches_and_preserve_short_circuit_bypasses() {
    for (condition, expected) in [
        ("!false", 1),
        ("!true", 0),
        ("false&&!b", 0),
        ("true||!b", 1),
    ] {
        let source = format!("f:(b<boolean>){{x:=0;|{condition}|x=1;after:x}}");
        let (mut checker, _, _, snapshots) = capture(&source);
        let (&read, _) = checker.local_reads.last_key_value().unwrap();
        let value = snapshots.expressions[&read].value.as_ref().unwrap();
        assert_eq!(
            value.domain,
            Domain::integer(expected, &mut checker.flow, Span::default()).unwrap(),
            "{condition}"
        );
    }
}
