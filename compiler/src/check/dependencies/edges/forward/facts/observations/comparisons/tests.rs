use super::{super::tests::context, *};

pub(super) const CODE: &str = "a<boolean><null>:true;b<boolean><null>:null;a!=b";
const BITWISE: &str = r#"bits:@"bits";x<uint8>:3;combine:bits.xor;x.(combine,5)"#;
const PROJECTED_BITWISE: &str = r#"bits:@"bits";bits.xor({->7;->tag:true},{->4;->tag:false})"#;
const PROJECTED_ADDITION: &str = "{->7;->tag:false}+{->9;->tag:true}";
const PROJECTED_SUBTRACTION: &str = "{->7;->tag:false}-{->9;->tag:true}";
const CHECKED_ADDITION: &str = "f:(n<int8>){n+1}";
const CHECKED_SUBTRACTION: &str = "f:(n<int8>){n-1}";

#[test]
pub(crate) fn direct_bitwise_observations_check_partial_stages_and_atomic_budgets() {
    check_stale_edges(BITWISE);
    check_partial_stages(BITWISE);
    check_payload_limits(BITWISE);
}

#[test]
pub(crate) fn projected_bitwise_observations_keep_all_four_stages_independent() {
    check_projected_stages(PROJECTED_BITWISE);
}

#[test]
pub(crate) fn projected_addition_observations_keep_all_four_stages_independent() {
    check_projected_stages(PROJECTED_ADDITION);
}

#[test]
pub(crate) fn projected_subtraction_observations_keep_all_four_stages_independent() {
    check_projected_stages(PROJECTED_SUBTRACTION);
}

fn check_projected_stages(source: &str) {
    for mask in 1..16 {
        let [left, right, operation, result] = [1, 2, 4, 8].map(|bit| mask & bit != 0);
        let (mut checker, mut reports, ports) = context(source);
        let point = *checker.binaries.first_key_value().unwrap().0;
        let (_, Effect::Binary(op)) = reports.effects.get_mut(&point).unwrap() else {
            panic!()
        };
        assert_eq!(op.plan.primary, [true; 2]);
        let [left_port, right_port] = op.operand_ports(point);
        op.projected = [left, right];
        op.operation = operation;
        op.result = result;

        let span = Span::default();
        let operation_port = Port::Operation(point);
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, span, MAX_EDGES)
            .unwrap();
        for (port, reached) in [
            (left_port, left),
            (right_port, right),
            (operation_port, operation),
            (Port::Normal(point), result),
        ] {
            if !reached {
                omit_stage(&mut graph, port);
            }
        }

        let definitions = definitions::Definitions::default();
        let (obs, _) = checker
            .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
            .unwrap();
        assert_eq!(obs.primaries.contains_key(&left_port), left);
        assert_eq!(obs.primaries.contains_key(&right_port), right);
        assert_eq!(
            obs.sources.contains_key(&operation_port),
            left && right && operation
        );
        assert_eq!(
            obs.binary_results.contains_key(&point),
            left && right && result
        );
    }
}

#[test]
pub(crate) fn projected_bitwise_observations_validate_edges_and_reserve_payload_atomically() {
    check_stale_edges(PROJECTED_BITWISE);
    check_payload_limits(PROJECTED_BITWISE);
}

#[test]
pub(crate) fn projected_addition_observations_validate_edges_and_reserve_payload_atomically() {
    check_stale_edges(PROJECTED_ADDITION);
    check_payload_limits(PROJECTED_ADDITION);
}

#[test]
pub(crate) fn projected_subtraction_observations_validate_edges_and_reserve_payload_atomically() {
    check_stale_edges(PROJECTED_SUBTRACTION);
    check_payload_limits(PROJECTED_SUBTRACTION);
}

#[test]
pub(crate) fn projected_addition_observations_require_the_checked_completion_edge() {
    check_projected_completion_edge(PROJECTED_ADDITION);
}

#[test]
pub(crate) fn projected_subtraction_observations_require_the_checked_completion_edge() {
    check_projected_completion_edge(PROJECTED_SUBTRACTION);
}

#[test]
pub(crate) fn projected_multiplication_observations_validate_stages_edges_and_budgets() {
    let source = "{->7;->tag:false}*{->9;->tag:true}";
    check_projected_stages(source);
    check_stale_edges(source);
    check_payload_limits(source);
    check_projected_completion_edge(source);
}

#[test]
pub(crate) fn projected_division_observations_validate_stages_edges_and_budgets() {
    let source = "{->9;->tag:false}/{->2;->tag:true}";
    check_projected_stages(source);
    check_stale_edges(source);
    check_payload_limits(source);
    check_projected_completion_edge(source);
}

#[test]
pub(crate) fn projected_remainder_observations_validate_stages_edges_and_budgets() {
    let source = "{->9;->tag:false}%{->2;->tag:true}";
    check_projected_stages(source);
    check_stale_edges(source);
    check_payload_limits(source);
    check_projected_completion_edge(source);
}

fn check_projected_completion_edge(source: &str) {
    let (mut checker, mut reports, ports) = context(source);
    let point = *checker.binaries.first_key_value().unwrap().0;
    let span = Span::default();
    let definitions = definitions::Definitions::default();
    let checked = Edge::new(Port::Operation(point), Port::Normal(point), Route::Checked);
    let (_, edge) = reports
        .index
        .edges
        .iter_mut()
        .find(|(_, edge)| *edge == checked)
        .unwrap();
    edge.route = Route::Next;

    let (graph, _) = checker
        .scalar_graph(&reports, ports, span, MAX_EDGES)
        .unwrap();
    let error = checker
        .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
        .unwrap_err();
    assert!(error.message.contains("identity"));
}

#[test]
pub(crate) fn checked_addition_observations_require_the_checked_completion_edge() {
    check_completion_edge(CHECKED_ADDITION);
}

#[test]
pub(crate) fn checked_subtraction_observations_require_the_checked_completion_edge() {
    check_completion_edge(CHECKED_SUBTRACTION);
}

#[test]
pub(crate) fn checked_multiplication_observations_require_the_checked_completion_edge() {
    check_completion_edge("f:(n<int8>){n*2}");
}

#[test]
pub(crate) fn checked_division_observations_require_the_checked_completion_edge() {
    check_completion_edge("f:(n<int8>){n/2}");
}

#[test]
pub(crate) fn checked_remainder_observations_require_the_checked_completion_edge() {
    check_completion_edge("f:(n<int8>){n%3}");
}

fn check_completion_edge(source: &str) {
    for (operation, result, route) in [
        (true, false, Route::Checked),
        (false, true, Route::Checked),
        (true, true, Route::Checked),
        (true, true, Route::Next),
    ] {
        let (mut checker, mut reports, ports) = context(source);
        let point = *checker.binaries.first_key_value().unwrap().0;
        let (_, Effect::Binary(op)) = reports.effects.get_mut(&point).unwrap() else {
            panic!()
        };
        assert!(op.plan.checked);
        op.operation = operation;
        op.result = result;

        let op_port = Port::Operation(point);
        let result_port = Port::Normal(point);
        let edge = Edge::new(op_port, result_port, Route::Checked);
        let (_, recorded) = reports
            .index
            .edges
            .iter_mut()
            .find(|(_, recorded)| *recorded == edge)
            .unwrap();
        recorded.route = route;
        let span = Span::default();
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, span, MAX_EDGES)
            .unwrap();
        for (port, seen) in [(op_port, operation), (result_port, result)] {
            if !seen {
                omit_stage(&mut graph, port);
            }
        }

        let definitions = definitions::Definitions::default();
        let mut obs = Observations::new(&definitions);
        let mut parts = 2;
        let observation = checker.scalar_binary_observation(
            &graph,
            (point, &reports.effects[&point]),
            &mut obs,
            span,
            &mut parts,
        );
        if route == Route::Checked {
            observation.unwrap();
            assert_eq!(obs.sources.contains_key(&op_port), operation);
            assert_eq!(obs.binary_results.contains_key(&point), result);
            assert_eq!(parts, 2 - usize::from(operation) - usize::from(result));
        } else {
            assert!(observation.unwrap_err().message.contains("identity"));
            assert!(obs.sources.is_empty() && obs.binary_results.is_empty());
            assert_eq!(parts, 2);
        }
    }
    check_payload_limits(source);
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
            .scalar_binary_edges(&graph, (point, owner), inputs, operands, Route::Next, span)
            .unwrap();
        let right = graph.nodes.get_mut(&Port::Entry(inputs[1])).unwrap();
        right.incoming[0].edge = usize::MAX;
        assert!(
            checker
                .scalar_binary_edges(&graph, (point, owner), inputs, operands, Route::Next, span)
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
    for step in 0..6 {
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
            Port::Projection { point, step: 0 },
            Port::Projection { point, step: 1 },
        ][step];
        let Some(node) = graph.nodes.get_mut(&port) else {
            assert!(matches!(port, Port::Projection { .. }));
            continue;
        };
        node.incoming[0].edge = usize::MAX;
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
                omit_stage(&mut graph, port);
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
            .scalar_binary_edges(&graph, (point, owner), inputs, operands, Route::Next, span)
            .unwrap();
        let cost = checker.flow.work - before;
        for short in [0, 1] {
            checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            checker.flow.full = false;
            let checked = checker.scalar_binary_edges(
                &graph,
                (point, owner),
                inputs,
                operands,
                Route::Next,
                span,
            );
            assert_eq!(checked.is_ok(), short == 0);
            if short != 0 {
                assert!(checked.unwrap_err().message.contains("budget"));
            }
        }
    }
}

fn omit_stage(graph: &mut graph::Graph<'_>, port: Port) {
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
    let (qualified, _) = checker
        .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
        .unwrap();
    let primaries = qualified.primaries;
    let mut observations = Observations::new(&definitions);
    observations.primaries = primaries.clone();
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
        observations.primaries = primaries.clone();
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        checker.flow.full = false;
        let result =
            checker.scalar_binary_observation(&graph, source, &mut observations, span, &mut room);
        assert_eq!(result.is_ok(), pass);
        assert_eq!(observations.sources.len(), usize::from(pass));
        assert_eq!(observations.binary_results.len(), usize::from(pass));
        assert_eq!(observations.primaries, primaries);
        assert_eq!(room, if pass { 0 } else { available });
    }
}
