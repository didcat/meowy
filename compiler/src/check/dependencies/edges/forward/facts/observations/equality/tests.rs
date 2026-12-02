use super::{super::tests::context, *};

pub(super) const CODE: &str = "a<boolean><null>:true;b<boolean><null>:null;a!=b";

#[test]
pub(crate) fn boolean_equality_observations_reject_stale_input_operation_and_result_edges() {
    for step in 0..4 {
        let (mut checker, reports, ports) = context(CODE);
        let (&point, op) = checker.binaries.first_key_value().unwrap();
        let [left, right] = op.inputs;
        let definitions = definitions::Definitions::default();
        let span = Span::default();
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, span, MAX_EDGES)
            .unwrap();
        checker
            .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
            .unwrap();
        let port = [
            Port::Entry(left),
            Port::Entry(right),
            Port::Operation(point),
            Port::Normal(point),
        ][step];
        graph.nodes.get_mut(&port).unwrap().incoming[0].edge = usize::MAX;
        let error = checker
            .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
            .unwrap_err();
        assert!(error.message.contains("identity"), "{port:?}");
    }
}

#[test]
pub(crate) fn boolean_equality_observations_validate_partial_stages_and_exact_work() {
    for (operation, result) in [(true, false), (false, true), (true, true)] {
        let (mut checker, mut reports, ports) = context(CODE);
        let (&point, op) = checker.binaries.first_key_value().unwrap();
        let inputs = op.inputs;
        let owner = op.owner;
        let (_, Effect::Binary(op)) = reports.effects.get_mut(&point).unwrap() else {
            panic!()
        };
        op.operation = operation;
        op.result = result;
        let span = Span::default();
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, span, MAX_EDGES)
            .unwrap();
        for (port, seen) in [
            (Port::Operation(point), operation),
            (Port::Normal(point), result),
        ] {
            if !seen {
                let node = graph.nodes.remove(&port).unwrap();
                graph.external.insert(port, node.site);
                for target in graph.nodes.values_mut() {
                    for input in &mut target.incoming {
                        if graph.edges[input.edge].1.from == port {
                            input.reached = false;
                        }
                    }
                }
            }
        }
        let definitions = definitions::Definitions::default();
        checker
            .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
            .unwrap();
        let before = checker.flow.work;
        checker
            .scalar_equality_edges(&graph, owner, point, inputs, span)
            .unwrap();
        let cost = checker.flow.work - before;
        for short in [0, 1] {
            checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            checker.flow.full = false;
            let checked = checker.scalar_equality_edges(&graph, owner, point, inputs, span);
            assert_eq!(checked.is_ok(), short == 0);
            if short != 0 {
                assert!(checked.unwrap_err().message.contains("budget"));
            }
        }
    }
}
