use super::super::super::tests::context;
use super::*;

pub(super) const SOURCE: &str = "r:7.{->3;->tag:true}";

#[test]
pub(crate) fn dispatch_record_slots_require_receiver_initialization_and_body_completion() {
    for missing in 0..6 {
        let (mut checker, mut reports, ports) = context(SOURCE);
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let (block, input, local) = (op.block, op.input, op.local);
        let omitted = match missing {
            0 => None,
            1 => {
                let (_, Effect::Dispatch(op)) = reports.effects.get_mut(&point).unwrap() else {
                    panic!()
                };
                op.initialized = false;
                Some(Port::Operation(point))
            }
            2 => Some(Port::Normal(input)),
            3 => Some(Port::BlockNormal(block)),
            4 => Some(Port::BlockResult(block)),
            5 => {
                reports.receivers.remove(&local);
                None
            }
            _ => unreachable!(),
        };
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
            .unwrap();
        if let Some(port) = omitted {
            graph.nodes.remove(&port);
        }
        let defs = definitions::Definitions::default();
        let (obs, _) = checker
            .scalar_slot_observations(
                &reports,
                &graph,
                Observations::new(&defs),
                Span::default(),
                MAX_EDGES,
            )
            .unwrap();
        assert_eq!(obs.slots.contains_key(&block), missing == 0);
        assert_eq!(
            obs.records.get(&point).copied(),
            (missing == 0).then_some(block)
        );
        assert_eq!(
            obs.sources.contains_key(&Port::Operation(point)),
            matches!(missing, 0 | 3 | 4)
        );
    }
}

#[test]
pub(crate) fn dispatch_record_slots_reject_wrong_receiver_and_graph_edges() {
    for fault in 0..3 {
        let (mut checker, mut reports, ports) = context(SOURCE);
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let (block, local) = (op.block, op.local);
        if fault == 0 {
            reports.receivers.get_mut(&local).unwrap().1 = usize::MAX;
        }
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
            .unwrap();
        if fault == 1 {
            let op = graph.nodes.get_mut(&Port::Operation(point)).unwrap();
            op.incoming[0].edge = usize::MAX;
        } else if fault == 2 {
            let result = graph.nodes.get_mut(&Port::BlockResult(block)).unwrap();
            result.incoming[0].source.owner += 1;
        }
        let defs = definitions::Definitions::default();
        let error = checker
            .scalar_slot_observations(
                &reports,
                &graph,
                Observations::new(&defs),
                Span::default(),
                MAX_EDGES,
            )
            .unwrap_err();
        assert!(error.message.contains("identity"));
    }
}

#[test]
pub(crate) fn dispatch_record_slots_and_receiver_reads_share_exact_limits() {
    let (mut checker, reports, ports) = context(
        "r:7.{->$;->tag:true};r.{v<int32>:$;->v;->mark:false};a<boolean><null>:false.{->$};b:7.{}",
    );
    let (graph, _) = checker
        .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
        .unwrap();
    let defs = definitions::Definitions::default();
    let start = checker.flow.work;
    let (expected, left) = checker
        .scalar_slot_observations(
            &reports,
            &graph,
            Observations::new(&defs),
            Span::default(),
            MAX_EDGES,
        )
        .unwrap();
    let work = checker.flow.work - start;
    let used = MAX_EDGES - left;
    assert_eq!(expected.slots.len(), 4);
    assert_eq!(expected.dispatch_inputs.len(), 4);
    assert_eq!(
        expected
            .dispatch_inputs
            .values()
            .filter(|entry| matches!(entry.receiver, Receiver::Record(_)))
            .count(),
        1
    );
    assert_eq!(expected.forwarded.len(), 5);
    for (room, short, pass) in [(used - 1, 0, false), (used, 1, false), (used, 0, true)] {
        checker.flow.work = crate::flow::MAX_PROOF_WORK - work + short;
        checker.flow.full = false;
        let result = checker.scalar_slot_observations(
            &reports,
            &graph,
            Observations::new(&defs),
            Span::default(),
            room,
        );
        if pass {
            let (actual, left) = result.unwrap();
            assert_eq!(left, 0);
            assert_eq!(actual.records, expected.records);
            assert_eq!(actual.forwarded, expected.forwarded);
            assert_eq!(actual.sources, expected.sources);
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
        }
    }
}

#[test]
pub(crate) fn empty_dispatch_joins_require_both_original_edge_families() {
    for family in [Family::Dispatch, Family::Endpoint] {
        let (mut checker, reports, ports) = context("out:true.{}");
        let block = checker.dispatch_ops.first_key_value().unwrap().1.block;
        let mut edges = reports.index.edges.clone();
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
            .unwrap();
        let incoming = &graph.nodes[&Port::BlockNormal(block)].incoming;
        assert_eq!(incoming.len(), 2);
        let edge = incoming
            .iter()
            .find(|input| edges[input.edge].0 == family)
            .unwrap()
            .edge;
        edges[edge].0 = if family == Family::Dispatch {
            Family::Endpoint
        } else {
            Family::Dispatch
        };
        graph.edges = &edges;
        let defs = definitions::Definitions::default();
        let saved = format!("{reports:?}{graph:?}");
        let error = checker
            .scalar_slot_observations(
                &reports,
                &graph,
                Observations::new(&defs),
                Span::default(),
                MAX_EDGES,
            )
            .unwrap_err();
        assert!(error.message.contains("identity"));
        assert_eq!(format!("{reports:?}{graph:?}"), saved);
    }
}
