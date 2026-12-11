use super::super::super::tests::context;
use super::*;

pub(super) const CODE: &str = "f:(b<boolean>){!b}";

#[test]
pub(crate) fn boolean_negation_observations_validate_independent_stages() {
    for (operation, result) in [(true, false), (false, true), (true, true)] {
        let (mut checker, mut reports, ports) = context(CODE);
        let point = *checker.unaries.first_key_value().unwrap().0;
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
pub(crate) fn boolean_negation_observations_exclude_projections_and_other_unary_operations() {
    let source =
        "bits:@\"bits\";f:(b<boolean>,n<int32>,u<uint64>){!b;-n;bits.not(u);!({->b;->tag:3})}";
    let (mut checker, reports, ports) = context(source);
    let span = Span::default();
    let (graph, _) = checker
        .scalar_graph(&reports, ports, span, MAX_EDGES)
        .unwrap();
    let definitions = definitions::Definitions::default();
    let (observed, _) = checker
        .scalar_observations(&reports, &graph, &definitions, span, MAX_EDGES)
        .unwrap();
    assert_eq!(checker.unaries.len(), 4);
    let point = *checker.unaries.first_key_value().unwrap().0;
    for &id in checker.unaries.keys() {
        assert_eq!(
            observed.sources.contains_key(&Port::Operation(id)),
            id == point
        );
        assert_eq!(observed.negations.contains_key(&id), id == point);
    }
}

#[test]
pub(crate) fn boolean_negation_observations_reject_changed_operand_and_result_edges() {
    for step in 0..3 {
        let (mut checker, reports, ports) = context(CODE);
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
pub(crate) fn boolean_negation_observations_reserve_exact_work_and_payload_before_publication() {
    let (mut checker, reports, ports) = context(CODE);
    let point = *checker.unaries.first_key_value().unwrap().0;
    let source = (point, &reports.effects[&point]);
    let span = Span::default();
    let (graph, _) = checker
        .scalar_graph(&reports, ports, span, MAX_EDGES)
        .unwrap();
    let definitions = definitions::Definitions::default();
    let mut observed = Observations::new(&definitions);
    let mut parts = 2;
    let start = checker.flow.work;
    checker
        .scalar_negation_observation(&graph, source, &mut observed, span, &mut parts)
        .unwrap();
    let cost = checker.flow.work - start;
    assert_eq!(parts, 0);

    for (room, short, pass) in [(1, 0, false), (2, 1, false), (2, 0, true)] {
        let mut observed = Observations::new(&definitions);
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
