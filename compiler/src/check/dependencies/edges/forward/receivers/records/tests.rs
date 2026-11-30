use super::*;
use crate::check::dependencies::edges::forward::entries::tests::checked;

#[test]
pub(crate) fn record_receiver_inputs_link_the_checked_layout_across_copies_and_stopped_bodies() {
    for source in [
        "n:=7;r:{->n;->tag:true};copy:r;x:copy.{->3;->mark:false}",
        "n:=7;r:n.{->$;->tag:true};x:r.{->3;->mark:false}",
        "d:@\"debug\";r:{->7;->tag:true};x:r.{d.panic(\"stop\")}",
    ] {
        let (mut checker, program) = checked(source);
        let reports = checker.entry_reports(&program, Span::default()).unwrap();
        let (&point, record) = reports.record_receivers.first_key_value().unwrap();
        let op = &checker.dispatch_ops[&point];
        assert_eq!(reports.record_receivers.len(), 1);
        assert_eq!(
            (record.owner, record.local, record.input),
            (op.owner, op.local, op.input)
        );
        assert_eq!(
            record.kind,
            ScalarKind::Int {
                bits: 32,
                signed: true
            }
        );
        assert_ne!(record.block, op.block);
        assert!(
            checker.bodies[&record.block]
                .layout
                .matches(&program.locals[op.local])
        );
    }
}

#[test]
pub(crate) fn record_receiver_inputs_exclude_mutable_reference_and_unavailable_sources() {
    for source in [
        "r:={->7;->tag:true};r.{->3;->mark:false}",
        "r:{->7;->tag:=true};r.{->3;->mark:false}",
        "n:7;r:{->7;->tag:&n};r.{->3;->mark:false}",
        "r:{->7;->tag:\"cat\"};r.{->3;->mark:false}",
        "f:(r<{-><int32>;tag<boolean>}>){r.{->3;->mark:false}}",
    ] {
        let (mut checker, program) = checked(source);
        let reports = checker.entry_reports(&program, Span::default()).unwrap();
        assert!(reports.record_receivers.is_empty(), "{source}");
    }
}

#[test]
pub(crate) fn record_receiver_inputs_check_the_unread_suffix_against_program_locals() {
    for fault in 0..3 {
        let (mut checker, mut program) = checked("r:{->7;->a:true;->b:8};r.{->3;->mark:false}");
        let reports = checker.entry_reports(&program, Span::default()).unwrap();
        let record = reports.record_receivers.first_key_value().unwrap().1;
        let hir::Type::Record { fields, .. } = &mut program.locals[record.local] else {
            panic!()
        };
        let suffix = fields.last_mut().unwrap();
        match fault {
            0 => suffix.name.push('z'),
            1 => {
                suffix.ty = hir::Type::Int {
                    bits: 32,
                    signed: false,
                }
            }
            2 => suffix.mutable = true,
            _ => unreachable!(),
        }
        let error = checker
            .record_receiver_index(&program, &reports, Span::default(), MAX_EDGES)
            .unwrap_err();
        assert!(error.message.contains("identity"));
    }
}
