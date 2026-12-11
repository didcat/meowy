use super::{super::tests::context, *};

pub(super) const CODE: &str = "a<boolean><null>:true;b<boolean><null>:null;a!=b";
const BITWISE: &str = r#"bits:@"bits";x<uint8>:3;combine:bits.xor;x.(combine,5)"#;

#[test]
pub(crate) fn direct_bitwise_observations_check_partial_stages_and_atomic_budgets() {
    check_stale_edges(BITWISE);
    check_partial_stages(BITWISE);
    check_payload_limits(BITWISE);
}

#[test]
pub(crate) fn integer_ordering_has_the_same_direct_operand_and_result_edges() {
    for op in ["<", "<=", ">", ">="] {
        let code = format!("f:(a<int16>,b<int16>){{a {op} b}}");
        let (mut checker, reports, ports) = context(&code);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        let owner = binary.owner;
        let inputs = binary.inputs;
        let operands = inputs.map(Port::Normal);
        let span = Span::default();
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, span, MAX_EDGES)
            .unwrap();

        checker
            .scalar_binary_edges(&graph, owner, point, inputs, operands, span)
            .unwrap();
        let right = graph.nodes.get_mut(&Port::Entry(inputs[1])).unwrap();
        right.incoming[0].edge = usize::MAX;
        assert!(
            checker
                .scalar_binary_edges(&graph, owner, point, inputs, operands, span)
                .unwrap_err()
                .message
                .contains("identity")
        );
    }
}

#[test]
pub(crate) fn boolean_equality_observations_reject_stale_input_operation_and_result_edges() {
    check_stale_edges(CODE);
}

fn check_stale_edges(code: &str) {
    for step in 0..4 {
        let (mut checker, reports, ports) = context(code);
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
    check_partial_stages(CODE);
}

fn check_partial_stages(code: &str) {
    for (operation, result) in [(true, false), (false, true), (true, true)] {
        let (mut checker, mut reports, ports) = context(code);
        let (&point, op) = checker.binaries.first_key_value().unwrap();
        let inputs = op.inputs;
        let operands = inputs.map(Port::Normal);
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
        let (observations, _) = checker
            .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
            .unwrap();
        assert_eq!(
            observations.sources.contains_key(&Port::Operation(point)),
            operation
        );
        assert_eq!(observations.binary_results.contains_key(&point), result);
        if let Some(input) = observations.binary_results.get(&point) {
            assert_eq!((input.point, input.control), (point, Some(false)));
            assert!(std::ptr::eq(input.source, &reports.effects[&point]));
        }
        let before = checker.flow.work;
        checker
            .scalar_binary_edges(&graph, owner, point, inputs, operands, span)
            .unwrap();
        let cost = checker.flow.work - before;
        for short in [0, 1] {
            checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            checker.flow.full = false;
            let checked = checker.scalar_binary_edges(&graph, owner, point, inputs, operands, span);
            assert_eq!(checked.is_ok(), short == 0);
            if short != 0 {
                assert!(checked.unwrap_err().message.contains("budget"));
            }
        }
    }
}

#[test]
pub(crate) fn boolean_equality_observations_reserve_both_stages_before_publishing() {
    check_payload_limits(CODE);
}

fn check_payload_limits(code: &str) {
    let (mut checker, reports, ports) = context(code);
    let point = *checker.binaries.first_key_value().unwrap().0;
    let source = (point, &reports.effects[&point]);
    let span = Span::default();
    let definitions = definitions::Definitions::default();
    let (graph, _) = checker
        .scalar_graph(&reports, ports, span, MAX_EDGES)
        .unwrap();
    let mut observations = Observations::new(&definitions);
    let mut parts = 2;
    let start = checker.flow.work;
    checker
        .scalar_binary_observation(&graph, source, &mut observations, span, &mut parts)
        .unwrap();
    let cost = checker.flow.work - start;
    assert_eq!(parts, 0);
    for (available, short, pass) in [(1, 0, false), (2, 1, false), (2, 0, true)] {
        let mut room = available;
        let mut observations = Observations::new(&definitions);
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        checker.flow.full = false;
        let result =
            checker.scalar_binary_observation(&graph, source, &mut observations, span, &mut room);
        assert_eq!(result.is_ok(), pass);
        assert_eq!(observations.sources.len(), usize::from(pass));
        assert_eq!(observations.binary_results.len(), usize::from(pass));
        assert_eq!(room, if pass { 0 } else { available });
    }
}
