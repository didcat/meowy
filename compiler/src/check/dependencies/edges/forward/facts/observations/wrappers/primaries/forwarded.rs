use super::super::super::tests::context;
use super::*;

pub(super) const SOURCE: &str = "v<int32>:({->7;->tag:false}~<{-><int32>;tag<boolean>}>)";

#[test]
pub(crate) fn projected_forward_observations_require_independent_projection_and_result_stages() {
    for (projected, result) in [(true, true), (true, false), (false, true)] {
        let (mut checker, mut reports, ports) = context(SOURCE);
        let point = *checker
            .coercions
            .iter()
            .find(|(_, op)| op.primary)
            .unwrap()
            .0;
        let Effect::Coercion(op) = &mut reports.effects.get_mut(&point).unwrap().1 else {
            panic!()
        };
        op.projected = projected;
        op.result = result;
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
            .unwrap();
        let port = Port::Projection { point, step: 0 };
        for (port, seen) in [(port, projected), (Port::Normal(point), result)] {
            if !seen {
                let node = graph.nodes.remove(&port).unwrap();
                graph.external.insert(port, node.site);
                for node in graph.nodes.values_mut() {
                    for input in &mut node.incoming {
                        if graph.edges[input.edge].1.from == port {
                            input.reached = false;
                        }
                    }
                }
            }
        }
        let definitions = definitions::Definitions::default();
        let (obs, _) = checker
            .scalar_observations(&reports, &graph, &definitions, Span::default(), MAX_EDGES)
            .unwrap();
        assert_eq!(obs.primaries.contains_key(&port), projected);
        assert_eq!(
            obs.forwarded.contains_key(&Port::Normal(point)),
            projected && result
        );
        if projected && result {
            assert_eq!(obs.forwarded[&Port::Normal(point)].input, port);
        }
        assert!(!obs.forwarded.contains_key(&Port::Operation(point)));
    }
}

#[test]
pub(crate) fn projected_forward_observations_reject_stale_result_edges_and_control() {
    for fault in 0..7 {
        let (mut checker, mut reports, ports) = context(SOURCE);
        let point = *checker
            .coercions
            .iter()
            .find(|(_, op)| op.primary)
            .unwrap()
            .0;
        if fault == 6 {
            let Effect::Coercion(op) = &mut reports.effects.get_mut(&point).unwrap().1 else {
                panic!()
            };
            op.control = !op.control;
        }
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
            .unwrap();
        let node = graph.nodes.get_mut(&Port::Normal(point)).unwrap();
        match fault {
            0 => node.incoming[0].edge = usize::MAX,
            1 => node.site.owner += 1,
            2 => node.incoming[0].source.owner += 1,
            3 => node.incoming[0].reached = false,
            4 => node.incoming[0].source.block += 1,
            5 => {
                checker
                    .coercions
                    .get_mut(&point)
                    .unwrap()
                    .edges
                    .last_mut()
                    .unwrap()
                    .from = Port::Normal(point)
            }
            6 => (),
            _ => unreachable!(),
        }
        let saved = format!("{reports:?}{graph:?}");
        let definitions = definitions::Definitions::default();
        assert!(
            checker
                .scalar_observations(&reports, &graph, &definitions, Span::default(), MAX_EDGES)
                .unwrap_err()
                .message
                .contains("identity"),
            "{fault}"
        );
        assert_eq!(format!("{reports:?}{graph:?}"), saved);
    }
}

#[test]
pub(crate) fn projected_forward_observations_share_exact_work_and_payload_limits() {
    let (mut checker, reports, ports) = context(SOURCE);
    let point = *checker
        .coercions
        .iter()
        .find(|(_, op)| op.primary)
        .unwrap()
        .0;
    let (graph, _) = checker
        .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
        .unwrap();
    let definitions = definitions::Definitions::default();
    let start = checker.flow.work;
    let (expected, left) = checker
        .scalar_observations(&reports, &graph, &definitions, Span::default(), MAX_EDGES)
        .unwrap();
    let cost = checker.flow.work - start;
    let used = MAX_EDGES - left;
    assert!(expected.forwarded.contains_key(&Port::Normal(point)));
    let saved = format!("{reports:?}{graph:?}");
    for (room, extra, pass) in [(used - 1, 0, false), (used, 1, false), (used, 0, true)] {
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + extra;
        checker.flow.full = false;
        let result =
            checker.scalar_observations(&reports, &graph, &definitions, Span::default(), room);
        assert_eq!(result.is_ok(), pass);
        if let Ok((obs, left)) = result {
            assert_eq!(left, 0);
            assert_eq!(obs.primaries, expected.primaries);
            assert_eq!(obs.forwarded, expected.forwarded);
        }
        assert_eq!(format!("{reports:?}{graph:?}"), saved);
    }
}
