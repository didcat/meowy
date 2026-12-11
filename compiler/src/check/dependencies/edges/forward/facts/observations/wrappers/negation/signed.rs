use super::super::super::tests::context;
use super::tests::omit_stage;
use super::*;

pub(super) const SOURCE: &str = "f:(n<int8>){-n}";
pub(super) const PROJECTED_SIGNED: &str = "-({->7;->tag:true})";

#[test]
pub(crate) fn signed_negation_observations_keep_operation_and_checked_result_stages_distinct() {
    for (operation, result) in [(true, false), (false, true), (true, true)] {
        let (mut checker, mut reports, ports) = context(SOURCE);
        let point = *checker.unaries.first_key_value().unwrap().0;
        let (_, Effect::Unary(op)) = reports.effects.get_mut(&point).unwrap() else {
            panic!()
        };
        assert!(op.checked);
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
        if result {
            let input = &graph.nodes[&Port::Normal(point)].incoming[0];
            assert_eq!(graph.edges[input.edge].1.route, Route::Checked);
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
pub(crate) fn signed_negation_observations_reject_an_unchecked_result_edge_atomically() {
    for code in [SOURCE, PROJECTED_SIGNED] {
        reject_unchecked_result(code);
    }
}

pub(super) fn reject_unchecked_result(code: &str) {
    let (mut checker, mut reports, ports) = context(code);
    let point = *checker.unaries.first_key_value().unwrap().0;
    let edge = Edge::new(Port::Operation(point), Port::Normal(point), Route::Checked);
    let (_, recorded) = reports
        .index
        .edges
        .iter_mut()
        .find(|(_, candidate)| *candidate == edge)
        .unwrap();
    recorded.route = Route::Next;

    let span = Span::default();
    let (graph, _) = checker
        .scalar_graph(&reports, ports, span, MAX_EDGES)
        .unwrap();
    let definitions = definitions::Definitions::default();
    let mut observed = Observations::new(&definitions);
    let mut parts = MAX_EDGES;
    let source = (point, &reports.effects[&point]);
    checker
        .scalar_primary_observation(&reports, &graph, source, &mut observed, span, &mut parts)
        .unwrap();
    let before = format!("{observed:?}");
    let room = parts;
    let error = checker
        .scalar_negation_observation(&graph, source, &mut observed, span, &mut parts)
        .unwrap_err();
    assert!(error.message.contains("identity"));
    assert_eq!(parts, room);
    assert_eq!(format!("{observed:?}"), before);
}
