use super::super::super::capture::tests::capture;
use super::*;
use crate::check::dependencies::ScalarKind;

mod boundaries;

const PROJECTED_PAIR: &str = concat!(
    r#"bits:@"bits";n<int8>:=-128;row:{->n;->tag:true};copy:((row));n=3;"#,
    "v:bits.xor(copy~<{-><int8>;tag<boolean>}>,{->n;->tag:false;n=7});n;v"
);

#[test]
pub(crate) fn direct_bitwise_results_use_both_saved_operands_across_writes() {
    for (name, expected) in [
        ("and", vec![0, 1]),
        ("or", vec![-127, -123, 3, 7]),
        ("xor", vec![-127, -123, 2, 6]),
    ] {
        let code = format!(
            concat!(
                "bits:@\"bits\";apply:bits.{};f:(b<boolean>,c<boolean>){{",
                "n<int8>:=-128;|b|n=3;mask<int8>:=1;|c|mask=5;",
                "saved:n.(apply,{{n=7;->mask}});n;saved}}"
            ),
            name,
        );
        let (mut checker, _, reports, snapshots) = capture(&code);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        let (_, Effect::Binary(op)) = &reports.effects[&point] else {
            panic!()
        };
        assert!(op.integer_bitwise().is_some());

        let flow = &mut checker.flow;
        let span = Span::default();
        let mut set = |values: &[i128]| {
            values.iter().fold(Domain::BOTTOM, |set, &n| {
                let value = Domain::integer(n, flow, span).unwrap();
                set.join(&value, flow, span).unwrap()
            })
        };
        let [left, right] = binary.inputs;
        let left = snapshots.expressions[&left].value.as_ref().unwrap();
        let right_value = snapshots.expressions[&right].value.as_ref().unwrap();
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(left.domain, set(&[-128, 3]));
        assert_eq!(right_value.domain, set(&[1, 5]));
        assert_eq!(result.domain, set(&expected));
        assert_eq!(result.origin, Some(Origin::Expression(binary.owner, point)));
        assert_eq!((result.local, result.version), (None, None));

        let after = snapshots.after(Port::Normal(right));
        assert_eq!(snapshots.after(Port::Operation(point)), after);
        assert_eq!(snapshots.after(Port::Normal(point)), after);
        let mut reads = checker.local_reads.keys().rev();
        let saved = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        let latest = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        assert_eq!(saved.domain, result.domain);
        assert_eq!(saved.origin, result.origin);
        assert_eq!(latest.domain, set(&[7]));
    }
}

#[test]
pub(crate) fn direct_bitwise_results_use_declared_width_for_interval_operands() {
    let (mut checker, _, _, snapshots) = capture("bits:@\"bits\";f:(n<uint64>){bits.and(n,0)}");
    let (&point, _) = checker.binaries.first_key_value().unwrap();
    let full = Domain::scalar(
        ScalarKind::Int {
            bits: 64,
            signed: false,
        },
        &mut checker.flow,
        Span::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        snapshots.expressions[&point].value.as_ref().unwrap().domain,
        full
    );
}

#[test]
pub(crate) fn projected_bitwise_results_use_the_saved_operand_in_each_position() {
    let high = 1i128 << 63;
    for (source, projected, operands, latest, expected) in [
        (
            concat!(
                r#"bits:@"bits";combine:bits.and;n<int8>:=7;row:{->n;->tag:true};copy:row;n=10;"#,
                "v:copy.(combine,n);n;v"
            ),
            [true, false],
            [7, 10],
            10,
            2,
        ),
        (
            concat!(
                r#"bits:@"bits";n<uint64>:=9223372036854775808;row:{->n;->tag:false};copy:row;n=9;"#,
                "mask<uint64>:3;v:bits.or(mask,copy~<{-><uint64>;tag<boolean>}>);n;v"
            ),
            [false, true],
            [3, high],
            9,
            high + 3,
        ),
        (PROJECTED_PAIR, [true, true], [-128, 3], 7, -125),
    ] {
        let (mut checker, _, reports, snapshots) = capture(source);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        let (_, Effect::Binary(op)) = &reports.effects[&point] else {
            panic!()
        };
        assert_eq!(op.plan.primary, projected, "{source}");
        assert_eq!(op.projected, projected, "{source}");
        let ports = op.operand_ports(point);
        let mut integer = |n| Domain::integer(n, &mut checker.flow, Span::default()).unwrap();
        let value = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(value.domain, integer(expected), "{source}");
        assert_eq!(value.origin, Some(Origin::Expression(binary.owner, point)));
        assert_eq!((value.local, value.version), (None, None));
        for (step, port) in ports.into_iter().enumerate() {
            let operand = snapshots
                .scalar_operand(binary.owner, port, Span::default())
                .unwrap()
                .unwrap();
            assert_eq!(operand.domain, integer(operands[step]), "{source}");
            assert_ne!(operand.origin, value.origin);
            if projected[step] {
                assert_eq!((operand.local, operand.version), (None, None));
            }
        }
        assert_eq!(
            snapshots.after(ports[0]),
            snapshots.before(Port::Entry(op.inputs[1]))
        );
        assert_eq!(
            snapshots.after(ports[1]),
            snapshots.after(Port::Operation(point))
        );
        assert_eq!(
            snapshots.after(ports[1]),
            snapshots.after(Port::Normal(point))
        );
        let mut reads = checker.local_reads.keys().rev();
        let saved = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        let current = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        assert_eq!(saved.domain, value.domain);
        assert_eq!(saved.origin, value.origin);
        assert_eq!(current.domain, integer(latest));
    }
}
