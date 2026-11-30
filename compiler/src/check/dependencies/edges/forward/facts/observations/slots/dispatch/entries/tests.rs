use super::*;
use crate::check::dependencies::edges::forward::facts::observations::tests::context;

#[test]
pub(crate) fn only_a_direct_stopping_dispatch_qualifies_root_entry_control() {
    let source = concat!(
        "f<never>:(){true.{@\"debug\".panic(\"stop\")};7};",
        "g<never>:(flag<boolean>){|flag|true.{@\"debug\".panic(\"stop\")};@\"debug\".panic(\"tail\")};",
        "h<never>:(){true.{};@\"debug\".panic(\"tail\")}"
    );
    let (mut checker, reports, ports) = context(source);
    let span = Span::default();
    let (graph, _) = checker
        .scalar_graph(&reports, ports, span, MAX_EDGES)
        .unwrap();
    let defs = definitions::Definitions::default();
    let mut obs = Observations::new(&defs);
    let mut room = MAX_EDGES;
    let start = checker.flow.work;
    checker
        .scalar_dispatch_entries(&reports, &graph, &mut obs, span, &mut room)
        .unwrap();
    let used = MAX_EDGES - room;
    let work = checker.flow.work - start;
    let point = *checker
        .dispatch_ops
        .iter()
        .find(|(_, op)| op.owner == 1)
        .unwrap()
        .0;
    assert_eq!(
        obs.stopped_roots,
        HashMap::from([(reports.entries[&1].0, point)])
    );

    for (mut room, short, pass) in [(used, 0, true), (used - 1, 0, false), (used, 1, false)] {
        checker.flow.work = crate::flow::MAX_PROOF_WORK - work + short;
        checker.flow.full = false;
        let mut obs = Observations::new(&defs);
        let result = checker.scalar_dispatch_entries(&reports, &graph, &mut obs, span, &mut room);
        if pass {
            result.unwrap();
            assert_eq!(room, 0);
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
        }
    }
}

#[test]
pub(crate) fn a_stopping_dispatch_rejects_a_stale_root_site_or_fabricated_result() {
    let source = "7.{@\"debug\".panic(\"stop\")}";
    for result in [false, true] {
        let (mut checker, reports, ports) = context(source);
        let span = Span::default();
        let root = reports.entries[&0].0;
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, span, MAX_EDGES)
            .unwrap();
        let entry = graph.nodes.get_mut(&Port::BlockEntry(root)).unwrap();
        if result {
            let site = entry.site;
            graph.nodes.insert(
                Port::BlockResult(root),
                graph::Node {
                    site,
                    incoming: vec![],
                    outgoing: vec![],
                },
            );
        } else {
            entry.site.span.end += 1;
        }
        let defs = definitions::Definitions::default();
        let mut obs = Observations::new(&defs);
        let mut room = MAX_EDGES;
        let error = checker
            .scalar_dispatch_entries(&reports, &graph, &mut obs, span, &mut room)
            .unwrap_err();
        assert!(error.message.contains("identity"));
        assert!(obs.stopped_roots.is_empty());
    }
}

#[test]
pub(crate) fn primitive_entry_qualification_cost_is_independent_of_result_observation() {
    let mut costs = Vec::new();
    for returned in [false, true] {
        let (mut checker, mut reports, ports) = context("n:=7;out:n.{a:$;b:a;n=9;->b;n=11}");
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let block = op.block;
        let (_, Effect::Dispatch(op)) = reports.effects.get_mut(&point).unwrap() else {
            panic!()
        };
        op.result = returned;
        if !returned {
            reports.results.remove(&block);
        }
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
            .unwrap();
        if !returned {
            graph.nodes.remove(&Port::Normal(point));
        }
        let defs = definitions::Definitions::default();
        let mut obs = Observations::new(&defs);
        let mut parts = MAX_EDGES;
        let start = checker.flow.work;
        checker
            .scalar_dispatch_entries(&reports, &graph, &mut obs, Span::default(), &mut parts)
            .unwrap();
        assert_eq!(obs.dispatch_inputs[&block].point, point);
        costs.push((checker.flow.work - start, MAX_EDGES - parts));
    }
    assert_eq!(costs[0], costs[1]);
}

#[test]
pub(crate) fn primitive_dispatch_entries_keep_initialization_and_scalar_results_independent() {
    for (initialized, returned) in [(true, true), (true, false), (false, true), (false, false)] {
        let (mut checker, mut reports, ports) = context("n:=7;out:n.{n=9;->$}");
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let block = op.block;
        let (_, Effect::Dispatch(op)) = reports.effects.get_mut(&point).unwrap() else {
            panic!()
        };
        op.initialized = initialized;
        op.result = returned;
        if !returned {
            reports.results.remove(&block);
        }
        let (mut graph, _) = checker
            .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
            .unwrap();
        for (stage, seen) in [
            (Port::Operation(point), initialized),
            (Port::Normal(point), returned),
        ] {
            if !seen {
                graph.nodes.remove(&stage);
            }
        }
        let defs = definitions::Definitions::default();
        let (obs, _) = checker
            .scalar_slot_observations(
                &reports,
                &graph,
                Observations::new(&defs),
                Span::default(),
                MAX_EDGES,
            )
            .unwrap();
        assert_eq!(obs.dispatch_inputs.contains_key(&block), initialized);
        assert_eq!(
            obs.sources.contains_key(&Port::Operation(point)),
            initialized
        );
        assert_eq!(obs.slots.contains_key(&block), initialized && returned);
        assert_eq!(
            obs.forwarded.contains_key(&Port::Normal(point)),
            initialized && returned
        );
        assert!(!obs.records.contains_key(&point));
    }
}

#[test]
pub(crate) fn record_entries_require_the_receiver_but_admit_it_before_a_stopped_tail() {
    for (tail, record) in [
        ("->3;->mark:false", Some(true)),
        ("->3", Some(false)),
        ("d.panic(\"stop\")", None),
    ] {
        let source = format!("d:@\"debug\";r:{{->7;->tag:true}};out:r.{{{tail}}}");
        for reached in [false, true] {
            let (mut checker, mut reports, ports) = context(&source);
            let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
            let block = op.block;
            let (_, Effect::Dispatch(op)) = reports.effects.get_mut(&point).unwrap() else {
                panic!()
            };
            assert_eq!(op.result, record.is_some());
            op.initialized = reached;
            let (mut graph, _) = checker
                .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
                .unwrap();
            let init = Port::Operation(point);
            if !reached {
                graph.nodes.remove(&init);
            }
            let defs = definitions::Definitions::default();
            let (obs, _) = checker
                .scalar_slot_observations(
                    &reports,
                    &graph,
                    Observations::new(&defs),
                    Span::default(),
                    MAX_EDGES,
                )
                .unwrap();
            assert_eq!(obs.dispatch_inputs.contains_key(&block), reached);
            assert_eq!(obs.sources.contains_key(&init), reached);
            assert_eq!(
                obs.records.contains_key(&point),
                reached && record == Some(true)
            );
            assert_eq!(
                obs.forwarded.contains_key(&Port::Normal(point)),
                reached && record == Some(false)
            );
        }
    }
}

#[test]
pub(crate) fn record_entries_reject_a_different_producer_even_if_its_layout_matches() {
    let (mut checker, mut reports, ports) =
        context("a:{->7;->tag:false};b:{->9;->tag:false};a.{->3;->mark:false};b.{->5;->mark:true}");
    let other = reports.record_receivers.last_key_value().unwrap().1.block;
    let mut first = reports.record_receivers.first_entry().unwrap();
    assert_ne!(first.get().block, other);
    first.get_mut().block = other;
    let (graph, _) = checker
        .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
        .unwrap();
    let defs = definitions::Definitions::default();
    let error = checker
        .scalar_slot_observations(
            &reports,
            &graph,
            Observations::new(&defs),
            Span::default(),
            MAX_EDGES,
        )
        .unwrap_err();
    assert!(error.message.contains("identity"));
}

#[test]
pub(crate) fn dispatch_entries_reject_record_metadata_attached_to_a_primitive() {
    let (mut checker, mut reports, ports) = context("r:{->7;->tag:false};r.{->3};5.{->4}");
    let record = *reports.record_receivers.values().next().unwrap();
    let point = *checker
        .dispatch_ops
        .iter()
        .find(|(_, op)| matches!(op.receiver, Shape::Scalar(_)))
        .unwrap()
        .0;
    reports.record_receivers.insert(point, record);
    let (graph, _) = checker
        .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
        .unwrap();
    let defs = definitions::Definitions::default();
    let error = checker
        .scalar_slot_observations(
            &reports,
            &graph,
            Observations::new(&defs),
            Span::default(),
            MAX_EDGES,
        )
        .unwrap_err();
    assert!(error.message.contains("identity"));
}

#[test]
pub(crate) fn stopped_dispatch_entries_reject_a_fabricated_normal_result() {
    let (mut checker, mut reports, ports) = context("d:@\"debug\";out:7.{d.panic(\"stop\")}");
    let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
    let owner = op.owner;
    let (_, Effect::Dispatch(op)) = reports.effects.get_mut(&point).unwrap() else {
        panic!()
    };
    assert!(op.initialized && !op.normal && !op.result);
    op.result = true;
    let (mut graph, _) = checker
        .scalar_graph(&reports, ports, Span::default(), MAX_EDGES)
        .unwrap();
    let port = Port::Normal(point);
    let site = checker
        .scalar_port_site(port, owner, Span::default())
        .unwrap();
    graph.nodes.insert(
        port,
        graph::Node {
            site,
            incoming: Vec::new(),
            outgoing: Vec::new(),
        },
    );
    let defs = definitions::Definitions::default();
    let error = checker
        .scalar_slot_observations(
            &reports,
            &graph,
            Observations::new(&defs),
            Span::default(),
            MAX_EDGES,
        )
        .unwrap_err();
    assert!(error.message.contains("identity"));
}
