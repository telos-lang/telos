use std::{
    cell::Cell,
    io::{self, Write},
    sync::Arc,
};
use telos_common::selector::{SelectorBase, SelectorKind, SelectorSlot};
use telos_error_reference::{MAX_BYTES, MAX_DISPLACED, MAX_FRAMES, Witness, control::*, native::*, render::*};

type Outcome = Exit<i32, Id>;
fn raise(id: u64) -> Raised<Id> {
    Raised::new(
        Payload {
            handle: Id(id),
            evidence: Witness(7),
        },
        Origin::Unavailable,
        None,
        Some(Arc::from("review the setting")),
        None,
    )
}
fn frame(token: u64) -> Frame {
    Frame {
        token,
        kind: FrameKind::Await,
        at: Origin::Native("await".into()),
    }
}
#[test]
fn native_decode_is_strict_and_keeps_byte_offsets() {
    assert_eq!(utf8(&[0xc3, 0xa9]), Ok("é"));
    let mut bytes = vec![0xc3, 0xa9, 0xff];
    let failure = utf8(&bytes).unwrap_err();
    bytes.clear();
    assert_eq!(
        failure,
        Utf8Error {
            valid_up_to: 2,
            error_length: Some(1)
        }
    );
    assert_eq!(
        utf8(&[0xc3, 0xa9, 0xe2, 0x82]).unwrap_err(),
        Utf8Error {
            valid_up_to: 2,
            error_length: None
        }
    );
    assert_eq!(TextPosition::at("é\nß", 5), Some(TextPosition { offset: 5, line: 2, column: 2 }));
    assert!(TextPosition::at("é", 1).is_none());
    let boxed = box_result(utf8(&[0xff]), |_| Ok(3), |_| Err(Stop::HardBudget));
    assert_eq!(boxed, Err(Stop::HardBudget));
}
#[test]
fn selector_uses_the_exact_decoder_without_echoing_invalid_input() {
    assert!(parse_selector("move(_,to)").is_ok());
    assert_eq!(parse_selector("").unwrap_err().position.unwrap().offset, 0);
    let bad = parse_selector("[private-input").unwrap_err();
    assert_eq!(bad.position, None);
    assert!(!bad.reason.contains("private"));
    assert_eq!(
        form_selector(
            SelectorBase::Named("x".into()),
            SelectorKind::Method,
            &[SelectorSlot::Label("a".into()), SelectorSlot::Positional]
        ),
        Err(FormationFailure::SlotOrder { slot: 1 })
    );
}

#[test]
fn misses_preserve_identity_and_only_an_outer_handler_sees_the_new_raise() {
    let original = raise(1);
    let other = raise(2);
    let calls = Cell::new(0);
    let value: Outcome = original.rethrow();
    let result = value
        .on(|p| p.handle == Id(7), |_| panic!("wrong handler"))
        .on(
            |p| p.handle == Id(1),
            |r| {
                assert!(r.same_occurrence(&original));
                other.rethrow()
            },
        )
        .on(
            |p| p.handle == Id(2),
            |r| {
                assert!(r.same_occurrence(&other));
                Exit::Return(42)
            },
        )
        .ensure(|| {
            calls.set(calls.get() + 1);
            Exit::Return(88)
        });
    assert!(matches!(result, Exit::Return(42)));
    assert_eq!(calls.get(), 1);
    let nested: Exit<Result<i32, i32>, Id> = Exit::Return(Err(3));
    assert!(matches!(nested.attempt(), Exit::Return(Ok(Err(3)))));
    let Exit::Return(Err(r)) = original.rethrow::<()>().attempt_raised() else {
        panic!("lost occurrence")
    };
    assert!(r.same_occurrence(&original));
}

#[test]
fn pending_cleanup_is_traced_and_survives_suspension() {
    let original = raise(1);
    let saved = original.rethrow::<i32>().begin_cleanup().unwrap();
    let mut roots = vec![];
    saved.trace_roots(|_| panic!(), |h| roots.push(*h));
    assert_eq!(roots, [Id(1)]);
    let Exit::Raise(now) = saved.resume(raise(2).rethrow::<()>()) else { panic!() };
    assert!(now.displaced().unwrap().same_occurrence(&original));
    assert!(original.displaced().is_none());
    let mut visits = vec![];
    now.trace_roots(|p| visits.push(p.handle));
    assert_eq!(visits, [Id(2), Id(1)]);
}
#[test]
fn displacement_appends_existing_history_without_cycles_or_mutation() {
    let a = raise(1);
    let b = raise(2);
    let c = raise(3);
    let before = c.clone().displacing(b.clone());
    let after = before.clone().displacing(a);
    let mut roots = vec![];
    after.trace_roots(|p| roots.push(p.handle));
    assert_eq!(roots, [Id(3), Id(2), Id(1)]);
    assert!(before.displaced().unwrap().displaced().is_none());
    let same = b.clone().displacing(b);
    assert!(same.displaced().is_none());
    let mut chain = after;
    for id in 4..30 {
        chain = raise(id).displacing(chain);
    }
    let mut cursor = &chain;
    for _ in 0..MAX_DISPLACED {
        cursor = cursor.displaced().unwrap();
    }
    assert!(cursor.displaced_cut() && cursor.displaced().is_none());
}
#[test]
fn cleanup_preserves_private_and_nonlocal_transfers_but_skips_host_stops() {
    for stop in [Stop::Fatal, Stop::Cancelled, Stop::ProcessExit(4), Stop::HardBudget] {
        let state = Outcome::Host(stop).ensure::<()>(|| panic!("no guest cleanup")).attempt();
        assert!(matches!(state,Exit::Host(s) if s==stop));
    }
    let branch = Outcome::Decline { probe: 19 }.ensure(|| Exit::Return(()));
    assert!(matches!(branch, Exit::Decline { probe: 19 }));
    let branch = Outcome::NonLocal { destination: 1, value: Id(2) }.ensure(|| raise(3).rethrow::<()>());
    assert!(matches!(branch,Exit::Raise(r) if r.displaced().is_none()));
    let fatal = raise(1).rethrow::<i32>().ensure::<()>(|| Exit::Host(Stop::Fatal));
    assert!(matches!(fatal, Exit::Host(Stop::Fatal)));
}
#[test]
fn repeated_awaiters_get_private_trace_views() {
    let original = raise(1).crossing([frame(1), frame(1)]);
    let first = original.clone().crossing([frame(2)]);
    let second = original.clone().crossing([frame(3)]);
    assert!(first.same_occurrence(&second));
    assert_eq!(original.frames().len(), 1);
    assert_eq!(first.frames()[1].token, 2);
    assert_eq!(second.frames()[1].token, 3);
    let long = original.crossing((0..1000).map(frame));
    assert!(long.trace_cut());
    assert_eq!(long.frames().len(), MAX_FRAMES);
}

fn manifest() -> Frozen {
    let failure = utf8(&[0xc3, 0xa9, 0xff]).unwrap_err();
    let mut leaf = Node::leaf(format!("invalid UTF-8 sequence at byte {}", failure.valid_up_to));
    leaf.code = Some(Code {
        package: 8,
        value: "E_TEXT_UTF8".into(),
    });
    leaf.help = Some("check the input encoding".into());
    let mut report = Node::leaf("reading deploy.toml");
    report.cause = Some(Id(1));
    report.report_hint = Some("save deploy.toml as UTF-8 and retry".into());
    Frozen::from([(Id(0), report), (Id(1), Node::forward(Id(2))), (Id(2), leaf)])
}
#[test]
fn context_forwarding_and_hint_precedence_match_the_cli_contract() {
    let snapshot = manifest();
    let options = Options::default();
    let d = collect(Input::Frozen(&snapshot), Id(0), Some(&raise(1)), options).unwrap();
    assert_eq!(d.primary.code.as_ref().unwrap().package, 8);
    assert_eq!(d.primary.hints.len(), 3);
    assert_eq!(
        d.format(options, Destination::String),
        "error[E_TEXT_UTF8]: reading deploy.toml\n  caused by: invalid UTF-8 sequence at byte 2\n  help: save deploy.toml as UTF-8 and retry"
    );
    let inline = Options {
        style: Style::Inline,
        color: Color::Always,
        ..options
    };
    assert_eq!(
        d.format(inline, Destination::Stderr { terminal: true }),
        "[E_TEXT_UTF8] reading deploy.toml: invalid UTF-8 sequence at byte 2"
    );
    let mut sink = Vec::new();
    d.emit(&mut sink, options, false).unwrap();
    assert_eq!(String::from_utf8(sink).unwrap(), d.format(options, Destination::String) + "\n");
    assert!(d.format(options, Destination::Stderr { terminal: true }).contains("\x1b[0m"));
    assert!(!d.format(inline, Destination::Machine).contains('\x1b'));
}

#[test]
fn displacement_never_donates_the_primary_code_or_help() {
    let mut snapshot = manifest();
    snapshot.insert(Id(4), Node::leaf("closing the stream"));
    let top = raise(4).displacing(raise(2));
    let o = Options::default();
    let text = render_diagnostic(Input::Frozen(&snapshot), Id(4), Some(&top), o, Destination::String).unwrap();
    assert_eq!(
        text,
        "error: closing the stream\n  displaced: invalid UTF-8 sequence at byte 2\n  help: review the setting"
    );
}

#[test]
fn render_stops_cycles_and_reuses_a_projection_for_a_shared_tail() {
    let mut data = manifest();
    data.insert(Id(3), Node::forward(Id(2)));
    data.get_mut(&Id(2)).unwrap().cause = Some(Id(1));
    let mut calls = [0; 4];
    let mut get = |id: Id, _: Options| {
        calls[id.0 as usize] += 1;
        Ok(data[&id].clone())
    };
    let r = raise(1).displacing(raise(3));
    let d = collect(Input::Live(&mut get), Id(0), Some(&r), Options::default()).unwrap();
    assert_eq!(d.primary.end, End::Cycle);
    assert_eq!(d.displaced[0].summaries.len(), 1);
    assert_eq!(calls, [1, 1, 1, 1]);
    let mut infinite = |id: Id, _: Options| Ok(Node::forward(Id(id.0 + 1)));
    let d = collect(Input::Live(&mut infinite), Id(0), None, Options::default()).unwrap();
    assert_eq!(d.primary.end, End::Truncated);
}

#[test]
fn escape_data_before_layout_and_truncate_on_utf8_boundaries() {
    let snapshot = Frozen::from([(Id(0), Node::leaf(format!("x\n\u{1b}[m\r{}", "🦀".repeat(18000))))]);
    let text = render_diagnostic(
        Input::Frozen(&snapshot),
        Id(0),
        None,
        Options {
            color: Color::Always,
            ..Default::default()
        },
        Destination::String,
    )
    .unwrap();
    assert!(text.len() <= MAX_BYTES && text.ends_with('…'));
    assert!(text.contains(r"x\n\u{1b}[m\r"));
    assert_eq!(text.matches('\x1b').count(), 2);
    assert_eq!(text.lines().count(), 1);
}
#[test]
fn formatting_and_sink_faults_have_different_owners() {
    let opts = Options::default();
    let mut get = |_: Id, _: Options| Err(Fault::GuestFormatter);
    let d = collect(Input::Live(&mut get), Id(0), None, opts).unwrap();
    assert_eq!(d.format(opts, Destination::String), "error: <error formatting failed>");
    let mut stop = |_: Id, _: Options| Err(Fault::Host(Stop::HardBudget));
    assert_eq!(collect(Input::Live(&mut stop), Id(0), None, opts).unwrap_err(), Stop::HardBudget);
    struct Broken(usize);
    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            self.0 += 1;
            Err(io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            panic!("failed write")
        }
    }
    let mut sink = Broken(0);
    assert_eq!(d.emit(&mut sink, opts, false).unwrap_err().kind(), io::ErrorKind::BrokenPipe);
    assert_eq!(sink.0, 1);
}
