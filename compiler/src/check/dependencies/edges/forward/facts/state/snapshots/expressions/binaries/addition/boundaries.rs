use super::super::super::super::capture::tests::capture_with;
use super::*;

const OVERFLOW: &str = "n<int8>:=127;(n)+(1);after:n";
const UNDERFLOW: &str = "n<uint8>:=0;(n)-(1);after:n";
const PRODUCT_OVERFLOW: &str = "n<int8>:=64;(n)*(2);after:n";
const ZERO_DIVISOR: &str = "n<int8>:=7;(n)/(0);after:n";
const REMAINDER_ZERO: &str = "n<int8>:=7;(n)%(0);after:n";

#[test]
pub(crate) fn checked_addition_keeps_overflow_with_missing_or_dependent_operands_live() {
    check_partial_operands(OVERFLOW, "n<int8>:=126;n+1", 127);
}

#[test]
pub(crate) fn checked_subtraction_keeps_overflow_with_missing_or_dependent_operands_live() {
    check_partial_operands(UNDERFLOW, "n<uint8>:=1;n-1", 0);
}

#[test]
pub(crate) fn checked_multiplication_keeps_overflow_with_missing_or_dependent_operands_live() {
    check_partial_operands(PRODUCT_OVERFLOW, "n<int8>:=63;n*2", 126);
}

#[test]
pub(crate) fn checked_division_keeps_failure_with_missing_or_dependent_operands_live() {
    check_partial_operands(ZERO_DIVISOR, "n<int8>:=-7;n/2", -3);
}

#[test]
pub(crate) fn checked_remainder_keeps_failure_with_missing_or_dependent_operands_live() {
    check_partial_operands(REMAINDER_ZERO, "n<int8>:=-7;n%-3", -1);
}

fn check_partial_operands(failure: &str, success: &str, expected: i128) {
    for step in [0, 1] {
        for control in [None, Some(true)] {
            let (checker, _, _, snapshots) = capture_with(failure, |obs| {
                let input = obs.binary_results.values().next().unwrap();
                let (_, Effect::Binary(op)) = input.source else {
                    panic!()
                };
                let port = Port::Normal(op.inputs[step]);
                if let Some(control) = control {
                    obs.forwarded.get_mut(&port).unwrap().control = control;
                } else {
                    obs.forwarded.remove(&port).unwrap();
                }
            });
            let point = *checker.binaries.first_key_value().unwrap().0;
            let port = Port::Normal(point);
            assert!(snapshots.expressions[&point].value.is_none());
            assert_eq!(snapshots.rows[&port].control, control);
            assert!(
                matches!(snapshots.after(port), Some(View::Known(state)) if state.reach != FALSE)
            );
        }
    }

    let (mut checker, _, _, snapshots) = capture_with(success, |obs| {
        obs.binary_results.values_mut().next().unwrap().control = Some(true);
    });
    let point = *checker.binaries.first_key_value().unwrap().0;
    let result = snapshots.expressions[&point].value.as_ref().unwrap();
    assert!(result.control);
    assert_eq!(
        result.domain,
        Domain::integer(expected, &mut checker.flow, Span::default()).unwrap()
    );
}

fn capture_without_result(source: &str) -> (Checker, Reports, Snapshots, PointId) {
    let (checker, _, reports, snapshots) = capture_with(source, |obs| obs.binary_results.clear());
    let point = *checker.binaries.first_key_value().unwrap().0;
    (checker, reports, snapshots, point)
}

#[test]
pub(crate) fn checked_addition_keeps_a_result_without_its_operation_unavailable() {
    check_result_without_operation(OVERFLOW);
}

#[test]
pub(crate) fn checked_subtraction_keeps_a_result_without_its_operation_unavailable() {
    check_result_without_operation(UNDERFLOW);
}

#[test]
pub(crate) fn checked_multiplication_keeps_a_result_without_its_operation_unavailable() {
    check_result_without_operation(PRODUCT_OVERFLOW);
}

#[test]
pub(crate) fn checked_division_keeps_a_result_without_its_operation_unavailable() {
    check_result_without_operation(ZERO_DIVISOR);
}

#[test]
pub(crate) fn checked_remainder_keeps_a_result_without_its_operation_unavailable() {
    check_result_without_operation(REMAINDER_ZERO);
}

fn check_result_without_operation(source: &str) {
    let (mut checker, mut reports, mut snapshots, point) = capture_without_result(source);
    let (_, Effect::Binary(op)) = reports.effects.get_mut(&point).unwrap() else {
        panic!()
    };
    op.operation = false;
    snapshots.rows.remove(&Port::Operation(point)).unwrap();
    let port = Port::Normal(point);
    let row = snapshots.rows.get_mut(&port).unwrap();
    row.before = Value::Missing;
    row.after = Value::Missing;
    row.control = None;

    let input = observations::BinaryResult {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let definitions = definitions::Definitions::default();
    let obs = observations::Observations::new(&definitions);
    let len = snapshots.states.len();
    let control = snapshots
        .binary_expression(point, &input, &obs, &mut checker.flow, Span::default())
        .unwrap();
    assert_eq!(control, None);
    assert!(snapshots.expressions[&point].value.is_none());
    assert_eq!(snapshots.after(port), Some(View::Missing));
    assert_eq!(snapshots.states.len(), len);
}

#[test]
pub(crate) fn checked_addition_reserves_bottom_and_result_together() {
    check_bottom_reservation(OVERFLOW);
}

#[test]
pub(crate) fn checked_subtraction_reserves_bottom_and_result_together() {
    check_bottom_reservation(UNDERFLOW);
}

#[test]
pub(crate) fn checked_multiplication_reserves_bottom_and_result_together() {
    check_bottom_reservation(PRODUCT_OVERFLOW);
}

#[test]
pub(crate) fn checked_division_reserves_bottom_and_result_together() {
    check_bottom_reservation(ZERO_DIVISOR);
}

#[test]
pub(crate) fn checked_remainder_reserves_bottom_and_result_together() {
    check_bottom_reservation(REMAINDER_ZERO);
}

fn check_bottom_reservation(source: &str) {
    let (mut checker, reports, mut snapshots, point) = capture_without_result(source);
    let span = Span::default();
    let definitions = definitions::Definitions::default();
    let input = observations::BinaryResult {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let mut obs = observations::Observations::new(&definitions);
    obs.sources.insert(Port::Operation(point), input.source);
    let start = checker.flow.work;
    let room = snapshots.room();
    snapshots
        .binary_expression(point, &input, &obs, &mut checker.flow, span)
        .unwrap();
    let cost = checker.flow.work - start;
    let used = room - snapshots.room();
    assert_eq!(used, snapshots.expressions[&point].weight() + 1);

    for (room, short, pass) in [(used - 1, 0, false), (used, 1, false), (used, 0, true)] {
        let (mut checker, reports, mut snapshots, point) = capture_without_result(source);
        let input = observations::BinaryResult {
            point,
            source: &reports.effects[&point],
            control: Some(false),
        };
        let mut obs = observations::Observations::new(&definitions);
        obs.sources.insert(Port::Operation(point), input.source);
        snapshots.parts = room;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        checker.flow.full = false;
        let before = format!("{snapshots:?}");
        let operation = snapshots.rows[&Port::Operation(point)].after;
        let len = snapshots.states.len();
        let result = snapshots.binary_expression(point, &input, &obs, &mut checker.flow, span);
        if pass {
            assert_eq!(result.unwrap(), None);
            assert_eq!(
                snapshots.expressions[&point].value.as_ref().unwrap().domain,
                Domain::BOTTOM
            );
            assert!(
                matches!(snapshots.after(Port::Normal(point)), Some(View::Known(state)) if state.reach == FALSE)
            );
            assert_eq!(snapshots.rows[&Port::Operation(point)].after, operation);
            assert_eq!(snapshots.states.len(), len + 1);
            assert_eq!(snapshots.room(), 0);
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
            assert_eq!(format!("{snapshots:?}"), before);
        }
    }
}

#[test]
pub(crate) fn checked_arithmetic_observations_exclude_unsupported_and_stopped_forms() {
    for source in [
        "f:(n<float32>){n+1.0}",
        "row:{->7.0;->tag:true};row+1.0",
        "row:{->7;->tag:=true};row+1",
        "row:{->7;->tag:\"cat\"};row+1",
        r#"stop<never>:(){@"debug".panic("stop")};7+stop()"#,
        "f:(n<float32>){n-1.0}",
        "row:{->7.0;->tag:true};row-1.0",
        "row:{->1;->tag:=true};7-row",
        r#"stop<never>:(){@"debug".panic("stop")};7-stop()"#,
        "f:(n<float32>){n*2.0}",
        "row:{->7.0;->tag:true};row*2.0",
        "row:{->2;->tag:=true};7*row",
        r#"stop<never>:(){@"debug".panic("stop")};7*stop()"#,
        "f:(n<float32>){n/2.0}",
        "row:{->7.0;->tag:true};row/2.0",
        "row:{->2;->tag:=true};7/row",
        r#"stop<never>:(){@"debug".panic("stop")};7/stop()"#,
        "row:{->7;->tag:\"cat\"};row%3",
        "row:{->3;->tag:=true};7%row",
        r#"stop<never>:(){@"debug".panic("stop")};7%stop()"#,
    ] {
        let (checker, _, _, snapshots) = capture(source);
        let point = *checker.binaries.first_key_value().unwrap().0;
        assert!(!snapshots.expressions.contains_key(&point), "{source}");
    }
}
