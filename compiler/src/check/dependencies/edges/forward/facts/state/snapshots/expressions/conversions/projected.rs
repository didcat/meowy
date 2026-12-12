use super::super::super::capture::tests::{capture, capture_without_binary};
use super::*;
use crate::check::dependencies::ScalarKind;

mod histories;

#[test]
pub(crate) fn projected_nullable_values_keep_the_saved_domain_and_origin_across_writes() {
    let seven = Domain::integer(7, &mut Flow::new(), Span::default()).unwrap();
    for (target, first, next, domain) in [
        ("int32", "7", "9", seven),
        ("boolean", "true", "false", Domain::boolean(true)),
        ("uint64", "null", "null", Domain::NULL),
    ] {
        let source = format!(
            "x:={first};r:{{->x;->tag:false;x={next}}};copy:((r));v<{target}><null>:copy;held:v;v;held;x"
        );
        let (checker, _, _, snapshots) = capture(&source);
        let (&point, op) = checker.coercions.iter().find(|(_, op)| op.primary).unwrap();
        let port = Port::Projection { point, step: 0 };
        let value = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(value.domain, domain);
        assert!(value.origin.is_some());
        assert_eq!((value.local, value.version), (None, None));
        assert_eq!(snapshots.expressions[&point], snapshots.projections[&port]);
        assert!(!snapshots.expressions.contains_key(&op.input));
        assert_eq!(
            snapshots.after(port),
            snapshots.after(Port::Operation(point))
        );
        assert_eq!(snapshots.after(port), snapshots.after(Port::Normal(point)));

        for suffix in [";v;held;x", ";held;x", ";x"] {
            let offset = source.rfind(suffix).unwrap() + 1;
            let read = checker
                .local_reads
                .keys()
                .find(|&&id| checker.points[id].span.start == offset)
                .unwrap();
            let copy = snapshots.expressions[read].value.as_ref().unwrap();
            if suffix == ";x" {
                assert_ne!(copy.origin, value.origin);
            } else {
                assert_eq!(copy.domain, value.domain);
                assert_eq!(copy.origin, value.origin);
            }
        }
    }
}

#[test]
pub(crate) fn projected_nullable_arguments_preserve_values_and_declared_call_results() {
    let source = "take<int32>:(n<int32><null>){->3};x:=7;take(({->x;->tag:false;x=9}~<{-><int32>;tag<boolean>}>))";
    let (mut checker, _, _, snapshots) = capture(source);
    let call = checker.invocations.values().next().unwrap();
    let arg = snapshots.expressions[&call.args[0]].value.as_ref().unwrap();
    let result = snapshots.expressions[&call.point].value.as_ref().unwrap();
    assert_eq!(
        arg.domain,
        Domain::integer(7, &mut checker.flow, Span::default()).unwrap()
    );
    let kind = ScalarKind::Int {
        bits: 32,
        signed: true,
    };
    assert_eq!(
        result.domain,
        Domain::scalar(kind, &mut checker.flow, Span::default())
            .unwrap()
            .unwrap()
    );
    assert_ne!(result.origin, arg.origin);
}

#[test]
pub(crate) fn projected_nullable_values_distinguish_bottom_missing_and_unobserved_paths() {
    for (source, expected) in [
        (
            "f:(n<never>){r:{->7;->tag:false};v<int32><null>:r}",
            Some(Some(Domain::BOTTOM)),
        ),
        ("r:{->7;->tag:false};1*3;v<int32><null>:r", Some(None)),
        (
            "r:{->7;->tag:false};d:@\"debug\";d.panic(\"stop\");v<int32><null>:r",
            None,
        ),
        ("r:={->7;->tag:false};v<int32><null>:r", None),
        ("r:{->7;->tag:\"cat\"};v<int32><null>:r", None),
    ] {
        let (checker, _, _, snapshots) = capture_without_binary(source, "*");
        let point = checker
            .coercions
            .iter()
            .find(|(_, op)| op.primary)
            .unwrap()
            .0;
        let domain = snapshots
            .expressions
            .get(point)
            .map(|fact| fact.value.as_ref().map(|v| v.domain.clone()));
        assert_eq!(domain, expected, "{source}");
    }
}
