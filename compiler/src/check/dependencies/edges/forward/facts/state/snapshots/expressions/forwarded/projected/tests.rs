use super::super::super::super::capture::tests::{capture, capture_without_binary};
use super::*;
use crate::check::dependencies::CoercionKind;

#[test]
pub(crate) fn projected_forward_values_preserve_saved_origins_through_bindings_and_writes() {
    for (ty, first, next) in [
        ("int32", "7", "9"),
        ("boolean", "true", "false"),
        ("null", "null", "null"),
    ] {
        for input in [
            "({->x;->tag:false;x=NEXT}~<{-><TYPE>;tag<boolean>}>)",
            "copy",
        ] {
            let source =
                format!("x:={first};r:{{->x;->tag:false}};copy:((r));v<{ty}>:{input};x={next};v;r")
                    .replace("NEXT", next)
                    .replace("TYPE", ty);
            let (checker, _, _, snapshots) = capture(&source);
            let (&point, op) = checker
                .coercions
                .iter()
                .find(|(_, op)| op.primary && op.kind == CoercionKind::Forward)
                .unwrap();
            let port = Port::Projection { point, step: 0 };
            let fact = &snapshots.expressions[&point];
            assert_eq!(fact, &snapshots.projections[&port]);
            let value = fact.value.as_ref().unwrap();
            assert!(value.origin.is_some());
            assert_eq!(value.local, None);
            assert_eq!(value.version, None);
            assert_eq!(snapshots.after(port), snapshots.after(Port::Normal(point)));
            let read = checker
                .local_reads
                .iter()
                .find(|&(&id, _)| {
                    checker.points[id].span.start == source.rfind(";v;r").unwrap() + 1
                })
                .unwrap()
                .0;
            let copied = snapshots.expressions[read].value.as_ref().unwrap();
            assert_eq!(copied.domain, value.domain);
            assert_eq!(copied.origin, value.origin);
            assert!(!snapshots.expressions.contains_key(&op.input));
            assert!(snapshots.records.contains_key(&op.input));
        }
    }
}

#[test]
pub(crate) fn projected_forward_values_feed_calls_without_specializing_callee_results() {
    let (mut checker, _, _, snapshots) =
        capture("take<int32>:(n<int32>){->3};r:{->7;->tag:false};take(r)");
    let call = checker.invocations.values().next().unwrap();
    let value = snapshots.expressions[&call.args[0]].value.as_ref().unwrap();
    assert_eq!(
        value.domain,
        Domain::integer(7, &mut checker.flow, Span::default()).unwrap()
    );
    let result = snapshots.expressions[&call.point].value.as_ref().unwrap();
    assert_ne!(result.domain, value.domain);
    assert_ne!(result.origin, value.origin);
}

#[test]
pub(crate) fn projected_forward_values_distinguish_bottom_unavailable_and_stopped_histories() {
    for (source, bottom) in [
        ("f:(n<never>){r:{->7;->tag:false};v<int32>:r}", true),
        ("r:{->7;->tag:false};1*3;v<int32>:r", false),
    ] {
        let (checker, _, _, snapshots) = capture_without_binary(source, "*");
        let point = checker
            .coercions
            .iter()
            .find(|(_, op)| op.primary)
            .unwrap()
            .0;
        let value = &snapshots.expressions[point].value;
        if bottom {
            let value = value.as_ref().unwrap();
            assert_eq!(value.domain, Domain::BOTTOM);
            assert_eq!(value.origin, None);
        } else {
            assert!(value.is_none());
        }
    }
    for source in [
        "r:{->7;->tag:false};d:@\"debug\";d.panic(\"stop\");v<int32>:r",
        "f<boolean>:(r<{-><never>;tag<boolean>}>){->r}",
        "r:={->7;->tag:false};v<int32>:r",
        "f<int32>:(r<{-><int32>;tag<boolean>}>){->r}",
    ] {
        let (checker, _, _, snapshots) = capture(source);
        let point = checker
            .coercions
            .iter()
            .find(|(_, op)| op.primary)
            .unwrap()
            .0;
        assert!(!snapshots.expressions.contains_key(point), "{source}");
    }
}
