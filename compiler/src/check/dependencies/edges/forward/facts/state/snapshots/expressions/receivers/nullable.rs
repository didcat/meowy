use super::super::super::capture::tests::{capture, capture_without_binary};
use super::*;

#[test]
pub(crate) fn nullable_receiver_reads_preserve_the_saved_alternatives_across_writes() {
    let span = Span::default();
    let mut flow = Flow::new();
    let seven = Domain::integer(7, &mut flow, span).unwrap();
    for (ty, first, next, present, written) in [
        (
            "boolean",
            "false",
            "true",
            Domain::boolean(false),
            Domain::boolean(true),
        ),
        (
            "int8",
            "-128",
            "7",
            Domain::integer(-128, &mut flow, span).unwrap(),
            seven.clone(),
        ),
        (
            "uint64",
            "18446744073709551615",
            "7",
            Domain::integer(u64::MAX.into(), &mut flow, span).unwrap(),
            seven,
        ),
    ] {
        for (guard, expected) in [
            ("true", present.clone()),
            ("false", Domain::NULL),
            (
                "flag",
                present.join(&Domain::NULL, &mut flow, span).unwrap(),
            ),
        ] {
            let code = format!(
                "f:(flag<boolean>){{v<{ty}>:{first};n<{ty}><null>:={{|{guard}|->v}};saved:n.{{n={next};a:$;->$}};saved;n}}"
            );
            let (checker, _, _, snapshots) = capture(&code);
            let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
            assert!(op.scalar.unwrap().nullable);
            let input = snapshots.expressions[&op.input].value.as_ref().unwrap();
            assert_eq!(input.domain, expected, "{ty} {guard}");
            if guard != "flag" {
                assert!(input.origin.is_some());
            }
            let reads: Vec<_> = checker
                .local_reads
                .iter()
                .filter(|(_, read)| read.local == op.local)
                .map(|(&read, _)| read)
                .collect();
            assert_eq!(reads.len(), 2);
            for id in reads.into_iter().chain([point]) {
                let value = snapshots
                    .expressions
                    .get(&id)
                    .and_then(|fact| fact.value.as_ref())
                    .expect("saved nullable receiver");
                assert_eq!(value.domain, expected, "{ty} {guard}");
                assert_eq!(value.origin, input.origin);
                assert_eq!(value.control, input.control);
                assert_eq!((value.local, value.version), (None, None));
            }
            let last = checker
                .local_reads
                .iter()
                .find(|(_, read)| read.span.start == code.rfind('n').unwrap())
                .unwrap()
                .0;
            let value = snapshots.expressions[last].value.as_ref().unwrap();
            assert_eq!(value.domain, written);
        }
    }
}

#[test]
pub(crate) fn nullable_receivers_distinguish_a_stopped_body_from_an_unknown_input() {
    let code = "f:(flag<boolean>){n<boolean><null>:=null;|flag|n.{n=true;a:$;@\"debug\".panic(\"stop\");b:$};n}";
    let (checker, _, _, snapshots) = capture(code);
    let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
    assert!(op.scalar.unwrap().nullable);
    let reads: Vec<_> = checker
        .local_reads
        .iter()
        .filter(|(_, read)| read.local == op.local)
        .collect();
    assert_eq!(reads.len(), 2);
    for (read, source) in reads {
        if source.span.start == code.find('$').unwrap() {
            let value = snapshots.expressions[read].value.as_ref().unwrap();
            assert_eq!(value.domain, Domain::NULL);
            assert_eq!(
                value.origin,
                snapshots.expressions[&op.input]
                    .value
                    .as_ref()
                    .unwrap()
                    .origin
            );
        } else {
            assert!(!snapshots.expressions.contains_key(read));
        }
    }
    assert!(!snapshots.expressions.contains_key(&point));

    let (checker, _, _, snapshots) = capture("get<boolean><null>:(){->true};out:get().{->$}");
    let point = checker.dispatch_ops.first_key_value().unwrap().0;
    let value = snapshots.expressions[point].value.as_ref().unwrap();
    assert!(value.domain.null);
    assert_eq!(value.domain.values, Some(domain::Values::Bool(3)));

    let (checker, _, _, snapshots) = capture_without_binary(
        "get<boolean><null>:(x<int32>){->true};out:get(1*3).{->$}",
        "*",
    );
    let point = checker.dispatch_ops.first_key_value().unwrap().0;
    assert!(snapshots.expressions[point].value.is_none());
}

#[test]
pub(crate) fn nullable_reads_survive_a_nonreturning_program_or_function() {
    let body = "n<boolean><null>:=null;n.{n=true;a:$;@\"debug\".panic(\"stop\");b:$}";
    for code in [body.to_owned(), format!("f<never>:(){{{body}}}")] {
        let (checker, _, reports, snapshots) = capture(&code);
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let root = reports.entries[&op.owner].0;
        assert!(!checker.bodies[&root].completion.normal);
        assert_eq!(snapshots.rows[&Port::BlockEntry(root)].control, Some(false));
        assert!(!snapshots.rows.contains_key(&Port::BlockResult(root)));
        let input = snapshots.expressions[&op.input].value.as_ref().unwrap();
        assert_eq!(input.domain, Domain::NULL);
        assert!(input.origin.is_some());
        let mut reads: Vec<_> = checker
            .local_reads
            .iter()
            .filter(|(_, read)| read.local == op.local)
            .collect();
        reads.sort_by_key(|(_, read)| read.span.start);
        assert_eq!(reads.len(), 2);
        let saved = snapshots.expressions[reads[0].0].value.as_ref().unwrap();
        assert_eq!(saved.domain, Domain::NULL);
        assert_eq!(saved.origin, input.origin);
        assert!(!saved.control);
        assert!(!snapshots.expressions.contains_key(reads[1].0));
        assert!(!snapshots.expressions.contains_key(&point));
    }
}

#[test]
pub(crate) fn a_stopped_argument_never_initializes_a_nullable_dispatch_receiver() {
    let code =
        "get<boolean><null>:(x<boolean>){->x};out:get(@\"debug\".panic(\"stop\")).{a:$;->true}";
    let (checker, _, _, snapshots) = capture(code);
    let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
    assert!(op.scalar.unwrap().nullable);
    assert!(snapshots.after(Port::Operation(point)).is_none());
    assert!(!snapshots.expressions.contains_key(&point));
    let read = checker
        .local_reads
        .iter()
        .find(|(_, read)| read.local == op.local)
        .unwrap()
        .0;
    assert!(!snapshots.expressions.contains_key(read));
}

#[test]
pub(crate) fn nested_nullable_call_receivers_keep_each_call_origin_across_a_write() {
    let source = "echo<uint8><null>:(n<uint8><null>){->n};n<uint8><null>:=255;saved:echo(n).{before:$;n=null;later:echo(n).{->$};after:$;->$};saved;n";
    let (mut checker, program, _, snapshots) = capture(source);
    let span = Span::default();
    let declared = Domain::declared(&program.functions[0].result, &mut checker.flow, span)
        .unwrap()
        .unwrap();
    let present = Domain::integer(255, &mut checker.flow, span).unwrap();
    let outer = checker
        .invocations
        .values()
        .min_by_key(|call| call.span.start)
        .unwrap();
    let origin = Some(Origin::Expression(outer.owner, outer.point));
    assert_eq!(checker.invocations.len(), 2);
    assert_eq!(checker.dispatch_ops.len(), 2);
    for (&point, op) in &checker.dispatch_ops {
        let call = checker
            .invocations
            .values()
            .find(|call| call.point == op.input)
            .unwrap();
        let first = call.point == outer.point;
        let arg = snapshots.expressions[&call.args[0]].value.as_ref().unwrap();
        assert_eq!(&arg.domain, if first { &present } else { &Domain::NULL });
        let input = snapshots.expressions[&op.input].value.as_ref().unwrap();
        assert_eq!(input.domain, declared);
        assert_eq!(
            input.origin,
            Some(Origin::Expression(call.owner, call.point))
        );
        let reads: Vec<_> = checker
            .local_reads
            .iter()
            .filter(|(_, read)| read.local == op.local)
            .map(|(&read, _)| read)
            .collect();
        assert_eq!(reads.len(), if first { 3 } else { 1 });
        for read in reads.into_iter().chain([point]) {
            assert_eq!(snapshots.expressions[&read].value.as_ref(), Some(input));
        }
    }
    let saved = checker
        .local_reads
        .iter()
        .find(|(_, read)| read.span.start == source.rfind("saved").unwrap())
        .unwrap()
        .0;
    let value = snapshots.expressions[saved].value.as_ref().unwrap();
    assert_eq!(value.origin, origin);
    assert_eq!(value.domain, declared);
}

#[test]
pub(crate) fn nullable_parameter_dispatches_retain_each_integer_width_and_boolean_domain() {
    for ty in [
        "boolean", "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64",
    ] {
        let (mut checker, program, _, snapshots) =
            capture(&format!("f:(n<{ty}><null>){{n.{{->$}}}}"));
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let expected = Domain::declared(
            &program.locals[op.local],
            &mut checker.flow,
            Span::default(),
        )
        .unwrap()
        .unwrap();
        assert!(expected.null && expected.values.is_some());
        let result = snapshots
            .expressions
            .get(&point)
            .and_then(|fact| fact.value.as_ref())
            .expect("nullable parameter dispatch result");
        assert_eq!(result.domain, expected, "{ty}");
        assert_eq!(
            result.origin,
            snapshots.expressions[&op.input]
                .value
                .as_ref()
                .unwrap()
                .origin
        );
    }
}
