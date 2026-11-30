use super::{tests::omit_stage, *};
use crate::check::dependencies::edges::forward::facts::observations::tests::context;

pub(super) const SOURCE: &str = "v<int32><null>:({->7;->tag:false}~<{-><int32>;tag<boolean>}>)";

#[test]
pub(crate) fn projected_conversion_observations_keep_stages_independent() {
    for (projected, operation, result) in [
        (true, true, true),
        (true, true, false),
        (true, false, true),
        (true, false, false),
        (false, true, true),
        (false, true, false),
        (false, false, true),
    ] {
        let (mut checker, mut reports, ports) = context(SOURCE);
        let point = *checker
            .coercions
            .iter()
            .find(|(_, op)| op.primary)
            .unwrap()
            .0;
        let (_, Effect::Coercion(op)) = reports.effects.get_mut(&point).unwrap() else {
            panic!()
        };
        (op.projected, op.operation, op.result) = (projected, operation, result);
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
            .unwrap();
        let projection = Port::Projection { point, step: 0 };
        for (port, seen) in [
            (projection, projected),
            (Port::Operation(point), operation),
            (Port::Normal(point), result),
        ] {
            if !seen {
                omit_stage(&mut graph, port);
            }
        }

        let definitions = definitions::Definitions::default();
        let (obs, _) = checker
            .scalar_observations(&reports, &graph, &definitions, Span::default(), MAX_EDGES)
            .unwrap();
        assert_eq!(obs.primaries.contains_key(&projection), projected);
        assert_eq!(
            obs.sources.contains_key(&Port::Operation(point)),
            projected && operation
        );
        assert_eq!(
            obs.sources.contains_key(&Port::Normal(point)),
            projected && result
        );
        if projected && operation {
            assert!(std::ptr::eq(
                obs.sources[&Port::Operation(point)],
                &reports.effects[&point]
            ));
        }
        assert!(!obs.forwarded.contains_key(&Port::Normal(point)));
    }
}

#[test]
pub(crate) fn projected_conversion_observations_reject_bypassed_operation_and_result_edges() {
    for operation in [true, false] {
        let (mut checker, reports, ports) = context(SOURCE);
        let point = *checker
            .coercions
            .iter()
            .find(|(_, op)| op.primary)
            .unwrap()
            .0;
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
            .unwrap();
        let projection = Port::Projection { point, step: 0 };
        let port = if operation {
            Port::Operation(point)
        } else {
            Port::Normal(point)
        };
        let edge = graph.nodes[&projection].incoming[0].edge;
        graph.nodes.get_mut(&port).unwrap().incoming[0].edge = edge;

        let definitions = definitions::Definitions::default();
        let error = checker
            .scalar_observations(&reports, &graph, &definitions, Span::default(), MAX_EDGES)
            .unwrap_err();
        assert!(error.message.contains("identity"));
    }
}
