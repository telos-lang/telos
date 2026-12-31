use telos_error_reference::{MemberId, TypeId, Witness, flow::*};

const ANY: TypeId = TypeId(1);
const REPORT: TypeId = TypeId(2);
const RAISED: TypeId = TypeId(3);
const WIRE: TypeId = TypeId(4);
const INPUT: ResultShape = ResultShape { ok: TypeId(10), error: WIRE };
fn target(error: TypeId) -> Target {
    Target::Callable {
        id: MemberId(8),
        result: ResultShape { ok: TypeId(11), error },
    }
}

#[test]
fn raise_uses_exact_member_and_keeps_mediation() {
    let canonical = MemberId(1);
    let proxy = Send {
        declaration: canonical,
        dispatch: Witness(42),
        returns_never: true,
    };
    let proof = Proof::Static(Witness(2));
    let site = (13..25).into();
    let call = |kind, via, proof| resolve(kind, canonical, Some(via), proof, site);
    let direct = call(Use::Send, proxy, proof).unwrap();
    assert_eq!(call(Use::Throw, proxy, proof), Ok(direct));
    assert!(matches!(
        direct,
        Operation::Raise {
            via: Send { dispatch: Witness(42), .. },
            ..
        }
    ));
    let fake = Send {
        declaration: MemberId(9),
        ..proxy
    };
    assert_eq!(call(Use::Send, fake, Proof::Missing), Ok(Operation::Ordinary(fake)));
    assert_eq!(call(Use::Throw, fake, proof), Err(Reject::HiddenRaise));
    assert_eq!(call(Use::Throw, proxy, Proof::Missing), Err(Reject::NoErrorEvidence));
    assert_eq!(call(Use::Throw, Send { returns_never: false, ..proxy }, proof), Err(Reject::ReturningRaise));
    assert!(matches!(
        call(Use::Throw, proxy, Proof::CheckDynamic),
        Ok(Operation::Raise {
            evidence: Proof::CheckDynamic,
            ..
        })
    ));
}
#[test]
fn handlers_validate_the_second_parameter_and_attempt_retains_the_result_type() {
    let test = Some(Test {
        refined: WIRE,
        membership: Witness(9),
    });
    let bind = |args: &[TypeId]| handler(test, args, RAISED, |a, b| a == b);
    assert!(!bind(&[WIRE]).unwrap().bind_occurrence);
    assert!(bind(&[WIRE, RAISED]).unwrap().bind_occurrence);
    for args in [&[][..], &[WIRE, REPORT], &[WIRE, RAISED, ANY]] {
        assert_eq!(bind(args), Err(Reject::HandlerShape));
    }
    assert_eq!(handler(None, &[ANY], RAISED, |_, _| true), Err(Reject::MissingTypeTest));
    assert_eq!(attempt(None, false, ANY, RAISED), Err(Reject::NoZeroArgumentRoute));
    assert_eq!(attempt(Some(WIRE), true, ANY, RAISED).unwrap(), ResultShape { ok: WIRE, error: RAISED });
}

#[test]
fn propagation_has_a_unique_local_target_and_no_chaining() {
    let plan = |dest, proof, choices: &[Witness]| propagation(Some(INPUT), dest, ANY, REPORT, proof, choices);
    let first = Witness(1);
    let second = Witness(2);
    assert_eq!(plan(target(WIRE), None, &[first, second]).unwrap().conversion, Conversion::Identity);
    assert_eq!(plan(target(ANY), Some(first), &[second]).unwrap().conversion, Conversion::Pack(first));
    assert_eq!(plan(target(REPORT), Some(first), &[]).unwrap().conversion, Conversion::Report(first));
    assert_eq!(plan(target(REPORT), None, &[second]), Err(Reject::NoErrorEvidence));
    assert_eq!(plan(Target::SyntheticTry, None, &[]), Err(Reject::SyntheticBoundary));
    assert_eq!(plan(Target::Other, None, &[]), Err(Reject::NonResult));
    assert_eq!(propagation(None, target(WIRE), ANY, REPORT, None, &[]), Err(Reject::NonResult));
    let dest = target(TypeId(7));
    assert_eq!(plan(dest, None, &[]), Err(Reject::NoConversion));
    assert_eq!(plan(dest, None, &[first, second]), Err(Reject::AmbiguousConversion));
    assert_eq!(plan(dest, None, &[first]).unwrap().conversion, Conversion::FromError(first));
}

#[derive(Default)]
struct Code(Vec<&'static str>);
impl Backend for Code {
    type Value = i32;
    type Block = bool;
    fn split_result(&mut self, value: i32) -> (bool, bool) {
        assert_eq!(value, 9);
        self.0.push("split");
        (true, false)
    }
    fn enter_and_unpack(&mut self, ok: bool) -> i32 {
        self.0.push(if ok { "ok" } else { "err" });
        if ok { 20 } else { 30 }
    }
    fn convert(&mut self, how: Conversion, x: i32) -> i32 {
        assert_eq!(how, Conversion::FromError(Witness(5)));
        assert_eq!(x, 30);
        self.0.push("convert");
        31
    }
    fn return_error(&mut self, owner: MemberId, shape: ResultShape, x: i32) {
        assert_eq!(owner, MemberId(8));
        assert_eq!(shape.ok, TypeId(11));
        assert_eq!(x, 31);
        self.0.push("return");
    }
}
#[test]
fn lowering_splits_once_and_converts_only_in_the_failure_block() {
    let mut code = Code::default();
    let p = propagation(Some(INPUT), target(TypeId(7)), ANY, REPORT, None, &[Witness(5)]).unwrap();
    assert_eq!(p.lower(&mut code, 9), 20);
    assert_eq!(code.0, ["split", "err", "convert", "return", "ok"]);
}

#[test]
fn a_dynamic_receiver_crosses_the_boundary_once_before_normal_dispatch() {
    use telos_error_reference::{bridge::*, control::*};
    struct Vm {
        checks: usize,
        sends: usize,
    }
    impl Dispatch<u32> for Vm {
        fn check_dynamic(&mut self, receiver: &u32) -> Result<Checked<u32>, Stop> {
            self.checks += 1;
            match receiver {
                0 => Ok(Checked::Rejected(Payload {
                    handle: 1000,
                    evidence: Witness(100),
                })),
                1 => Err(Stop::HardBudget),
                _ => Ok(Checked::Admitted(Witness(7))),
            }
        }
        fn origin(&self, _: telos_ast::ast::SourceRange) -> Origin {
            Origin::Native("call".into())
        }
        fn enter_raise(&mut self, via: Send, receiver: Payload<u32>) -> Exit<Payload<u32>, u32> {
            assert_eq!(via.dispatch, Witness(5));
            self.sends += 1;
            if receiver.handle == 5 {
                return Exit::Host(Stop::Cancelled);
            }
            Exit::Return(receiver)
        }
    }
    let mut vm = Vm { checks: 0, sends: 0 };
    let via = Send {
        declaration: MemberId(5),
        dispatch: Witness(5),
        returns_never: true,
    };
    let op = resolve(Use::Throw, MemberId(5), Some(via), Proof::CheckDynamic, (2..4).into()).unwrap();
    assert!(matches!(raise(&mut vm,op,0),Exit::Raise(r) if r.payload().handle==1000));
    assert!(matches!(raise(&mut vm, op, 1), Exit::Host(Stop::HardBudget)));
    assert!(matches!(raise(&mut vm, op, 5), Exit::Host(Stop::Cancelled)));
    assert!(matches!(raise(&mut vm,op,8),Exit::Raise(r) if r.payload().handle==8 && r.payload().evidence==Witness(7)));
    assert_eq!((vm.checks, vm.sends), (4, 2));
}
