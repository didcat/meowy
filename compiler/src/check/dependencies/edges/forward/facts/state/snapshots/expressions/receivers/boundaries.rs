use super::super::super::capture::tests::capture;
use super::*;
use crate::check::dependencies::ScalarKind;

pub(super) const SCALAR: &str = "n:=7;r:n.{n=9;->$;->tag:true}";
pub(super) const RECORD: &str = "n:=7;r:{->n;->tag:false};r.{n=9;$;->3;->mark:true}";
pub(super) const NULLABLE: &str = "f:(flag<boolean>){n<int8><null>:={|flag|->7};n.{n=9;->$}}";

#[test]
pub(crate) fn primitive_receiver_reads_survive_a_later_stop_without_a_dispatch_result() {
    let code = "d:@\"debug\";f:(flag<boolean>){n:=7;|flag|n.{n=9;$;d.panic(\"stop\");$};n}";
    let (mut checker, _, _, snapshots) = capture(code);
    let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
    let mut reads: Vec<_> = checker
        .local_reads
        .iter()
        .filter(|(_, read)| read.local == op.local)
        .collect();
    reads.sort_by_key(|(_, read)| read.span.start);
    assert_eq!(reads.len(), 2);
    let first = snapshots.expressions[reads[0].0].value.as_ref().unwrap();
    assert_eq!(
        first.domain,
        Domain::integer(7, &mut checker.flow, Span::default()).unwrap()
    );
    assert_eq!(
        first.origin,
        snapshots.expressions[&op.input]
            .value
            .as_ref()
            .unwrap()
            .origin
    );
    assert!(!snapshots.expressions.contains_key(reads[1].0));
    assert!(!snapshots.expressions.contains_key(&point));

    let (checker, _, _, snapshots) =
        capture("d:@\"debug\";stop<never>:(){d.panic(\"stop\")};out:stop().{->7}");
    let point = *checker.dispatch_ops.first_key_value().unwrap().0;
    assert!(snapshots.after(Port::Operation(point)).is_none());
    assert!(!snapshots.expressions.contains_key(&point));
}

pub(super) fn take_fact(snapshots: &mut Snapshots, read: PointId) -> (Option<hir::BlockId>, Fact) {
    if let Some((block, fact)) = snapshots.records.remove(&read) {
        (Some(block), fact)
    } else {
        (None, snapshots.expressions.remove(&read).unwrap())
    }
}

pub(super) fn replay(
    source: &str,
    check: impl FnOnce(
        &mut Checker,
        &mut Snapshots,
        PointId,
        observations::Forward,
        &mut observations::Observations<'_, '_>,
    ),
) {
    let (mut checker, _, reports, mut snapshots) = capture(source);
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
    let receiver = match reports.record_receivers.get(&dispatch) {
        Some(record) => observations::Receiver::Record(record),
        None => observations::Receiver::Scalar(op.scalar.unwrap()),
    };
    obs.dispatch_inputs.insert(
        op.block,
        observations::DispatchEntry {
            point: dispatch,
            source: &reports.effects[&dispatch],
            receiver,
            control: Some(false),
        },
    );
    for point in [dispatch, read] {
        obs.sources
            .insert(Port::Operation(point), &reports.effects[&point]);
    }
    let (block, fact) = take_fact(&mut snapshots, read);
    snapshots.parts += fact.weight() + usize::from(block.is_some());
    check(&mut checker, &mut snapshots, read, forward, &mut obs);
}

#[test]
pub(crate) fn dispatch_receiver_publication_reserves_exact_work_and_payload() {
    for source in [SCALAR, RECORD, NULLABLE] {
        replay(source, |checker, snapshots, read, forward, obs| {
            let start = checker.flow.work;
            snapshots
                .receiver_expression(read, &forward, obs, &mut checker.flow, Span::default())
                .unwrap();
            let work = checker.flow.work - start;
            let expected = take_fact(snapshots, read);
            let weight = expected.1.weight() + usize::from(expected.0.is_some());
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
                    assert_eq!(take_fact(snapshots, read), expected);
                    assert_eq!(snapshots.parts, 0);
                } else {
                    assert!(result.unwrap_err().message.contains("budget"));
                    assert_eq!(format!("{snapshots:?}"), saved);
                }
            }
        });
    }
}

#[test]
pub(crate) fn dispatch_receiver_publication_rejects_stale_histories() {
    for source in [SCALAR, RECORD, NULLABLE] {
        for fault in 0..8 {
            replay(source, |checker, snapshots, read, mut forward, obs| {
                match fault {
                    0 => forward.owner += 1,
                    1 => forward.control = !forward.control,
                    2 => obs.dispatch_inputs.clear(),
                    3 => snapshots.rows.get_mut(&forward.input).unwrap().control = None,
                    4 => {
                        snapshots
                            .rows
                            .get_mut(&Port::Operation(read))
                            .unwrap()
                            .after = Value::Missing
                    }
                    5 => {
                        obs.sources.remove(&forward.input);
                    }
                    6 => {
                        obs.dispatch_inputs.values_mut().next().unwrap().receiver =
                            observations::Receiver::Scalar(ScalarType {
                                kind: ScalarKind::Bool,
                                nullable: source == NULLABLE,
                            })
                    }
                    7 => {
                        obs.dispatch_inputs.values_mut().next().unwrap().source =
                            obs.sources[&Port::Operation(read)]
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
}

#[test]
pub(crate) fn record_receiver_publication_checks_source_identity_and_value() {
    for fault in 0..4 {
        replay(RECORD, |checker, snapshots, read, forward, obs| {
            let entry = obs.dispatch_inputs.values().next().unwrap();
            let observations::Receiver::Record(record) = entry.receiver else {
                panic!()
            };
            let input = record.input;
            match fault {
                0 => {
                    snapshots.records.remove(&input);
                }
                1 => {
                    snapshots
                        .records
                        .get_mut(&input)
                        .unwrap()
                        .1
                        .value
                        .as_mut()
                        .unwrap()
                        .domain = Domain::boolean(true)
                }
                2 => snapshots.records.get_mut(&input).unwrap().0 = usize::MAX,
                3 => snapshots.records.get_mut(&input).unwrap().1.owner += 1,
                _ => unreachable!(),
            }
            let saved = format!("{snapshots:?}");
            let result = snapshots.receiver_expression(
                read,
                &forward,
                obs,
                &mut checker.flow,
                Span::default(),
            );
            if fault < 2 {
                result.unwrap();
                let (block, fact) = &snapshots.records[&read];
                assert_eq!(*block, record.block);
                assert!(fact.value.is_none());
                assert!(!snapshots.expressions.contains_key(&read));
            } else {
                assert!(result.unwrap_err().message.contains("identity"));
                assert_eq!(format!("{snapshots:?}"), saved);
            }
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
