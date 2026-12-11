use super::super::super::capture::tests::capture;
use super::*;

pub(super) fn logical_info(
    checker: &Checker,
    snapshots: &Snapshots,
) -> (PointId, Port, observations::Logical) {
    let (&point, guard) = snapshots
        .guards
        .iter()
        .find(|(_, guard)| checker.points[guard.input.point].kind == PointKind::Match)
        .unwrap();
    let input = guard.input;
    let logical = Port::Normal(input.source.input);
    let (&condition, left) = snapshots
        .guards
        .iter()
        .find(|(_, guard)| guard.input.point == input.source.input)
        .unwrap();
    let Port::Entry(right) = checker.region_edges[&left.input.arms[0]][0].to else {
        panic!()
    };
    (
        point,
        logical,
        observations::Logical {
            condition,
            right,
            or: false,
        },
    )
}

pub(super) fn check_limits(
    checker: &mut Checker,
    snapshots: &mut Snapshots,
    point: PointId,
    observations: &observations::Observations<'_, '_>,
    parts: usize,
) {
    let port = Port::Normal(point);
    let span = Span::default();
    let start = checker.flow.work;
    let expected = snapshots.guards.remove(&point).unwrap();
    let input = expected.input;
    snapshots.parts = parts;
    snapshots
        .observe_guard(port, &input, observations, &mut checker.flow, span)
        .unwrap();
    let cost = checker.flow.work - start;
    assert_eq!(snapshots.guards[&point], expected);
    assert_eq!(snapshots.room(), 0);
    snapshots.guards.remove(&point);

    for (room, short, pass) in [(parts - 1, 0, false), (parts, 1, false), (parts, 0, true)] {
        snapshots.parts = room;
        checker.flow.full = false;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        let saved = format!("{snapshots:?}");

        let result = snapshots.observe_guard(port, &input, observations, &mut checker.flow, span);
        if pass {
            result.unwrap();
            assert_eq!(snapshots.guards[&point], expected);
            assert_eq!(snapshots.room(), 0);
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
            assert_eq!(format!("{snapshots:?}"), saved);
        }
    }
}

#[test]
pub(crate) fn compound_guards_reserve_the_selected_history_and_integer_constraint_together() {
    let (mut checker, _, reports, mut snapshots) = capture("f:(n<int32>){|n>=0&&n<=9|n}");
    let (point, port, logical) = logical_info(&checker, &snapshots);
    let right = logical.right;
    let bound = checker.binaries[&right].inputs[1];
    let definitions = definitions::Definitions::default();
    let mut observations = observations::Observations::new(&definitions);
    observations.reports = Some(&reports);
    observations.logical.insert(port, logical);
    observations.binary_results.insert(
        right,
        observations::BinaryResult {
            point: right,
            source: &reports.effects[&right],
            control: Some(false),
        },
    );
    observations
        .sources
        .insert(Port::Normal(bound), &reports.effects[&bound]);
    check_limits(&mut checker, &mut snapshots, point, &observations, 6);
}

#[test]
pub(crate) fn scalar_logical_boolean_reads_reserve_both_selected_histories() {
    let (mut checker, _, _, mut snapshots) = capture("f:(b<boolean>){|true&&b|b}");
    let (point, port, logical) = logical_info(&checker, &snapshots);
    let guard = &snapshots.guards[&point];
    for selected in &guard.selected {
        assert_eq!(
            selected.as_ref().unwrap().refinement,
            Some(Refinement::Boolean(logical.right))
        );
    }

    let definitions = definitions::Definitions::default();
    let mut observations = observations::Observations::new(&definitions);
    observations.logical.insert(port, logical);
    check_limits(&mut checker, &mut snapshots, point, &observations, 5);
}
