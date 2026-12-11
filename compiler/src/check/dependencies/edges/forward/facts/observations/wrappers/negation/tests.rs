use super::super::super::tests::context;
use super::signed::{PROJECTED_SIGNED, SOURCE as SIGNED};
use super::*;

pub(super) const CODE: &str = "f:(b<boolean>){!b}";
pub(super) const PROJECTED: &str = "!({->true;->tag:7})";
const COMPLEMENT: &str = "bits:@\"bits\";f:(n<uint8>){bits.not(n)}";
const PROJECTED_COMPLEMENT: &str = "bits:@\"bits\";n<uint8>:7;bits.not({->n;->tag:true})";

pub(super) fn omit_stage(graph: &mut graph::Graph<'_>, port: Port) {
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
pub(crate) fn boolean_negation_observations_validate_independent_stages() {
    check_direct_stages(CODE);
}

#[test]
pub(crate) fn integer_complement_observations_validate_independent_stages() {
    check_direct_stages(COMPLEMENT);
    check_direct_edges(COMPLEMENT);
}

fn check_direct_stages(code: &str) {
    for (operation, result) in [(true, false), (false, true), (true, true)] {
        let (mut checker, mut reports, ports) = context(code);
        let point = *checker.unaries.first_key_value().unwrap().0;
        assert_eq!(
            checker.unaries[&point].edges.last().copied(),
            Some(Edge::new(
                Port::Operation(point),
                Port::Normal(point),
                Route::Next
            ))
        );
        let (_, Effect::Unary(op)) = reports.effects.get_mut(&point).unwrap() else {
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
        let (observed, _) = checker
            .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
            .unwrap();
        let source = observed.sources.get(&Port::Operation(point));
        assert_eq!(source.is_some(), operation);
        if let Some(source) = source {
            assert!(std::ptr::eq(*source, &reports.effects[&point]));
        }
        let negation = observed.negations.get(&point);
        assert_eq!(negation.is_some(), result);
        if let Some(negation) = negation {
            assert_eq!((negation.point, negation.control), (point, Some(false)));
            assert!(std::ptr::eq(negation.source, &reports.effects[&point]));
        }
    }
}

#[test]
pub(crate) fn negation_observations_exclude_other_unary_operations() {
    let source = "bits:@\"bits\";f:(b<boolean>,n<int32>,u<uint64>,x<float32>){!b;-n;bits.not(u);-x;!({->b;->tag:3});-({->n;->tag:true});-({->x;->tag:true});bits.not({->u;->tag:true})}";
    let (mut checker, reports, ports) = context(source);
    let span = Span::default();
    let (graph, _) = checker
        .scalar_graph(&reports, ports, span, MAX_EDGES)
        .unwrap();
    let definitions = definitions::Definitions::default();
    let (observed, _) = checker
        .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
        .unwrap();
    let points = checker.unaries.keys().copied().collect::<Vec<_>>();
    let [
        direct,
        signed,
        bits,
        _,
        projected,
        projected_signed,
        _,
        projected_bits,
    ] = points.as_slice()
    else {
        panic!()
    };
    assert!(checker.unaries[projected_bits].primary);
    let expected = [
        *direct,
        *signed,
        *bits,
        *projected,
        *projected_signed,
        *projected_bits,
    ];
    for &id in checker.unaries.keys() {
        assert_eq!(
            observed.sources.contains_key(&Port::Operation(id)),
            expected.contains(&id)
        );
        assert_eq!(observed.negations.contains_key(&id), expected.contains(&id));
    }
}

#[test]
pub(crate) fn projected_negation_observations_check_independent_stages() {
    for (code, route) in [
        (PROJECTED, Route::Next),
        (PROJECTED_SIGNED, Route::Checked),
        (PROJECTED_COMPLEMENT, Route::Next),
    ] {
        check_projected_stages(code, route);
    }
}

pub(super) fn check_projected_stages(code: &str, route: Route) {
    for (projected, operation, result) in [
        (true, false, false),
        (true, true, false),
        (true, false, true),
        (true, true, true),
        (false, true, false),
        (false, false, true),
        (false, true, true),
    ] {
        let (mut checker, mut reports, ports) = context(code);
        let point = *checker.unaries.first_key_value().unwrap().0;
        let (_, Effect::Unary(op)) = reports.effects.get_mut(&point).unwrap() else {
            panic!()
        };
        assert!(op.primary);
        op.projected = projected;
        op.operation = operation;
        op.result = result;
        let span = Span::default();
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, span, MAX_EDGES)
            .unwrap();
        let port = Port::Projection { point, step: 0 };
        for (stage, seen) in [
            (port, projected),
            (Port::Operation(point), operation),
            (Port::Normal(point), result),
        ] {
            if !seen {
                omit_stage(&mut graph, stage);
            }
        }
        if result {
            let input = &graph.nodes[&Port::Normal(point)].incoming[0];
            assert_eq!(
                graph.edges[input.edge].1,
                Edge::new(Port::Operation(point), Port::Normal(point), route)
            );
        }

        let definitions = definitions::Definitions::default();
        let (observed, _) = checker
            .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
            .unwrap();
        assert_eq!(observed.primaries.contains_key(&port), projected);
        let source = observed.sources.get(&Port::Operation(point));
        assert_eq!(source.is_some(), projected && operation);
        if let Some(source) = source {
            assert!(std::ptr::eq(*source, &reports.effects[&point]));
        }
        let negation = observed.negations.get(&point);
        assert_eq!(negation.is_some(), projected && result);
        if let Some(negation) = negation {
            assert!(std::ptr::eq(negation.source, &reports.effects[&point]));
        }
    }
}

#[test]
pub(crate) fn projected_boolean_negation_observations_reject_stale_primary_evidence_and_edges() {
    for fault in 0..6 {
        let (mut checker, reports, ports) = context(PROJECTED);
        let point = *checker.unaries.first_key_value().unwrap().0;
        let source = (point, &reports.effects[&point]);
        let span = Span::default();
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, span, MAX_EDGES)
            .unwrap();
        let definitions = definitions::Definitions::default();
        let mut observed = Observations::new(&definitions);
        let mut parts = MAX_EDGES;
        checker
            .scalar_primary_observation(&reports, &graph, source, &mut observed, span, &mut parts)
            .unwrap();
        let port = Port::Projection { point, step: 0 };
        let primary = observed.primaries.get_mut(&port).unwrap();
        match fault {
            0 => primary.owner += 1,
            1 => primary.input = point,
            2 => primary.control = !primary.control,
            3..=5 => {
                let stage = [port, Port::Operation(point), Port::Normal(point)][fault - 3];
                graph.nodes.get_mut(&stage).unwrap().incoming[0].edge = usize::MAX;
            }
            _ => unreachable!(),
        }
        let saved = format!("{observed:?}");
        let room = parts;
        let error = checker
            .scalar_negation_observation(&graph, source, &mut observed, span, &mut parts)
            .unwrap_err();
        assert!(error.message.contains("identity"), "{fault}");
        assert_eq!(parts, room);
        assert_eq!(format!("{observed:?}"), saved);
    }
}

#[test]
pub(crate) fn boolean_negation_observations_reject_changed_operand_and_result_edges() {
    check_direct_edges(CODE);
}

fn check_direct_edges(code: &str) {
    for step in 0..3 {
        let (mut checker, reports, ports) = context(code);
        let (&point, unary) = checker.unaries.first_key_value().unwrap();
        let port = [
            Port::Entry(unary.input),
            Port::Operation(point),
            Port::Normal(point),
        ][step];
        let span = Span::default();
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, span, MAX_EDGES)
            .unwrap();
        graph.nodes.get_mut(&port).unwrap().incoming[0].edge = usize::MAX;
        let definitions = definitions::Definitions::default();
        let error = checker
            .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
            .unwrap_err();
        assert!(error.message.contains("identity"), "{port:?}");
    }
}

#[test]
pub(crate) fn negation_observations_reserve_exact_work_and_payload_before_publication() {
    for code in [CODE, PROJECTED, SIGNED, PROJECTED_SIGNED, COMPLEMENT] {
        check_limits(code);
    }
}

pub(super) fn check_limits(code: &str) {
    let (mut checker, reports, ports) = context(code);
    let point = *checker.unaries.first_key_value().unwrap().0;
    let source = (point, &reports.effects[&point]);
    let span = Span::default();
    let (graph, _) = checker
        .scalar_graph(&reports, ports, span, MAX_EDGES)
        .unwrap();
    let definitions = definitions::Definitions::default();
    let mut observed = Observations::new(&definitions);
    let mut room = MAX_EDGES;
    checker
        .scalar_primary_observation(&reports, &graph, source, &mut observed, span, &mut room)
        .unwrap();
    let primaries = observed.primaries.clone();
    let mut parts = 2;
    let start = checker.flow.work;
    checker
        .scalar_negation_observation(&graph, source, &mut observed, span, &mut parts)
        .unwrap();
    let cost = checker.flow.work - start;
    assert_eq!(parts, 0);

    for (room, short, pass) in [(1, 0, false), (2, 1, false), (2, 0, true)] {
        let mut observed = Observations::new(&definitions);
        observed.primaries.clone_from(&primaries);
        let before = format!("{observed:?}");
        let mut parts = room;
        checker.flow.full = false;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        let result =
            checker.scalar_negation_observation(&graph, source, &mut observed, span, &mut parts);
        if pass {
            result.unwrap();
            assert_eq!(parts, 0);
            assert!(std::ptr::eq(
                observed.sources[&Port::Operation(point)],
                source.1
            ));
            assert!(std::ptr::eq(observed.negations[&point].source, source.1));
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
            assert_eq!(parts, room);
            assert_eq!(format!("{observed:?}"), before);
        }
    }
}
