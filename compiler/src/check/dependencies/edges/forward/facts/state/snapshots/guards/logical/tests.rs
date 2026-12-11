use super::super::super::capture::tests::capture;
use super::*;

#[test]
pub(crate) fn compound_guards_reserve_the_selected_history_and_integer_constraint_together() {
    let (mut checker, _, reports, mut snapshots) = capture("f:(n<int32>){|n>=0&&n<=9|n}");
    let (&point, guard) = snapshots
        .guards
        .iter()
        .find(|(_, guard)| checker.points[guard.input.point].kind == PointKind::Match)
        .unwrap();
    let input = guard.input;
    let expected = guard.clone();
    let logical = Port::Normal(input.source.input);
    let (&condition, left) = snapshots
        .guards
        .iter()
        .find(|(_, guard)| guard.input.point == input.source.input)
        .unwrap();
    let Port::Entry(right) = checker.region_edges[&left.input.arms[0]][0].to else {
        panic!()
    };
    let bound = checker.binaries[&right].inputs[1];

    let definitions = definitions::Definitions::default();
    let mut observations = observations::Observations::new(&definitions);
    observations.reports = Some(&reports);
    observations.logical.insert(
        logical,
        observations::Logical {
            condition,
            right,
            or: false,
        },
    );
    observations.comparisons.insert(
        right,
        observations::Comparison {
            point: right,
            source: &reports.effects[&right],
            control: Some(false),
        },
    );
    observations
        .sources
        .insert(Port::Normal(bound), &reports.effects[&bound]);

    let port = Port::Normal(point);
    let span = Span::default();
    let start = checker.flow.work;
    snapshots.guards.remove(&point);
    snapshots.parts = 6;
    snapshots
        .observe_guard(port, &input, &observations, &mut checker.flow, span)
        .unwrap();
    let cost = checker.flow.work - start;
    assert_eq!(snapshots.guards[&point], expected);
    assert_eq!(snapshots.room(), 0);
    snapshots.guards.remove(&point);

    for (room, short, pass) in [(5, 0, false), (6, 1, false), (6, 0, true)] {
        snapshots.parts = room;
        checker.flow.full = false;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        let saved = format!("{snapshots:?}");

        let result = snapshots.observe_guard(port, &input, &observations, &mut checker.flow, span);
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
