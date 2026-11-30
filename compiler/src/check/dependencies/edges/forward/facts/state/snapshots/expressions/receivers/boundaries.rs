use super::super::super::capture::tests::capture;
use super::*;

pub(super) fn replay(
    check: impl FnOnce(
        &mut Checker,
        &mut Snapshots,
        PointId,
        observations::Forward,
        &mut observations::Observations<'_, '_>,
    ),
) {
    let (mut checker, _, reports, mut snapshots) = capture("n:=7;r:n.{n=9;->$;->tag:true}");
    let (&dispatch, op) = checker.dispatch_ops.first_key_value().unwrap();
    let read = *checker
        .local_reads
        .iter()
        .find(|(_, read)| read.local == op.local)
        .unwrap()
        .0;
    let (_, Effect::Read { control, .. }) = reports.effects[&read] else {
        panic!()
    };
    let forward = observations::Forward {
        owner: op.owner,
        input: Port::Operation(dispatch),
        control,
    };
    let defs = definitions::Definitions::default();
    let mut obs = observations::Observations::new(&defs);
    obs.records.insert(dispatch, op.block);
    for point in [dispatch, read] {
        obs.sources
            .insert(Port::Operation(point), &reports.effects[&point]);
    }
    snapshots.parts += snapshots.expressions.remove(&read).unwrap().weight();
    check(&mut checker, &mut snapshots, read, forward, &mut obs);
}

#[test]
pub(crate) fn dispatch_receiver_publication_reserves_exact_work_and_payload() {
    replay(|checker, snapshots, read, forward, obs| {
        let start = checker.flow.work;
        snapshots
            .receiver_expression(read, &forward, obs, &mut checker.flow, Span::default())
            .unwrap();
        let work = checker.flow.work - start;
        let expected = snapshots.expressions.remove(&read).unwrap();
        let weight = expected.weight();
        for (room, short, pass) in [
            (weight - 1, 0, false),
            (weight, 1, false),
            (weight, 0, true),
        ] {
            checker.flow.work = crate::flow::MAX_PROOF_WORK - work + short;
            checker.flow.full = false;
            snapshots.parts = room;
            let saved = format!("{snapshots:?}");
            let result = snapshots.receiver_expression(
                read,
                &forward,
                obs,
                &mut checker.flow,
                Span::default(),
            );
            if pass {
                result.unwrap();
                assert_eq!(snapshots.expressions[&read], expected);
                assert_eq!(snapshots.parts, 0);
            } else {
                assert!(result.unwrap_err().message.contains("budget"));
                assert_eq!(format!("{snapshots:?}"), saved);
            }
        }
    });
}

#[test]
pub(crate) fn dispatch_receiver_publication_rejects_stale_histories() {
    for fault in 0..5 {
        replay(|checker, snapshots, read, mut forward, obs| {
            match fault {
                0 => forward.owner += 1,
                1 => forward.control = !forward.control,
                2 => obs.records.clear(),
                3 => snapshots.rows.get_mut(&forward.input).unwrap().control = None,
                4 => {
                    snapshots
                        .rows
                        .get_mut(&Port::Operation(read))
                        .unwrap()
                        .after = Value::Missing
                }
                _ => unreachable!(),
            }
            let saved = format!("{snapshots:?}");
            let error = snapshots
                .receiver_expression(read, &forward, obs, &mut checker.flow, Span::default())
                .unwrap_err();
            assert!(error.message.contains("identity"));
            assert_eq!(format!("{snapshots:?}"), saved);
        });
    }
}

#[test]
pub(crate) fn dispatch_record_primaries_distinguish_stopped_paths_opaque_layouts_and_bottom() {
    for body in [
        "stop().{->7;->tag:true}",
        "7.{->$;->tag:true;stop()}",
        "7.{->$;->tag:=true}",
        "7.{->$;->tag:\"cat\"}",
        "(&n).{->7;->tag:true}",
    ] {
        let source = format!("d:@\"debug\";stop<never>:(){{d.panic(\"stop\")}};n:7;r:{body}");
        let (checker, _, _, snapshots) = capture(&source);
        let point = checker.dispatch_ops.first_key_value().unwrap().0;
        assert!(!snapshots.records.contains_key(point), "{body}");
    }
    let (checker, _, _, snapshots) = capture("f:(n<never>){r:7.{->$;->tag:false};v<int32>:r}");
    let point = checker
        .coercions
        .iter()
        .find(|(_, op)| op.primary)
        .unwrap()
        .0;
    let value = snapshots.expressions[point].value.as_ref().unwrap();
    assert_eq!(value.domain, Domain::BOTTOM);
    assert_eq!(
        (value.local, value.version, value.origin),
        (None, None, None)
    );
}
