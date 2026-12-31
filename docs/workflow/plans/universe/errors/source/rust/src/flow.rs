//! Decisions made after ordinary type checking, alias normalization,
//! selector resolution, proxy transformation and inference finalization.
use crate::{MemberId, TypeId, Witness};
use telos_ast::ast::SourceRange;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Proof {
    Static(Witness),
    CheckDynamic,
    Missing,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Send {
    pub declaration: MemberId,
    pub dispatch: Witness, // retained even when the terminal method is final
    pub returns_never: bool,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Use {
    Throw,
    Send,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Operation {
    Ordinary(Send),
    Raise { evidence: Proof, via: Send, site: SourceRange },
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Reject {
    NoErrorEvidence,
    HiddenRaise,
    ReturningRaise,
    HandlerShape,
    MissingTypeTest,
    NoZeroArgumentRoute,
    NonResult,
    SyntheticBoundary,
    NoConversion,
    AmbiguousConversion,
}

pub fn resolve(kind: Use, canonical: MemberId, exposed: Option<Send>, proof: Proof, site: SourceRange) -> Result<Operation, Reject> {
    let via = exposed.ok_or(Reject::HiddenRaise)?;
    if via.declaration != canonical {
        if kind == Use::Send {
            return Ok(Operation::Ordinary(via));
        }
        return Err(Reject::HiddenRaise);
    }
    if !via.returns_never {
        return Err(Reject::ReturningRaise);
    }
    if proof == Proof::Missing {
        return Err(Reject::NoErrorEvidence);
    }
    Ok(Operation::Raise { evidence: proof, via, site })
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Test {
    pub refined: TypeId,
    pub membership: Witness,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Handler {
    pub test: Test,
    pub bind_occurrence: bool,
}
pub fn handler(test: Option<Test>, params: &[TypeId], raised: TypeId, accepts: impl Fn(TypeId, TypeId) -> bool) -> Result<Handler, Reject> {
    let test = test.ok_or(Reject::MissingTypeTest)?;
    if !matches!(params.len(), 1 | 2) || !accepts(params[0], test.refined) || params.get(1).is_some_and(|&second| !accepts(second, raised)) {
        return Err(Reject::HandlerShape);
    }
    Ok(Handler {
        test,
        bind_occurrence: params.len() == 2,
    })
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ResultShape {
    pub ok: TypeId,
    pub error: TypeId,
}
pub fn attempt(zero_argument_result: Option<TypeId>, capture: bool, any_error: TypeId, raised: TypeId) -> Result<ResultShape, Reject> {
    Ok(ResultShape {
        ok: zero_argument_result.ok_or(Reject::NoZeroArgumentRoute)?,
        error: if capture { raised } else { any_error },
    })
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Conversion {
    Identity,
    Pack(Witness),
    Report(Witness),
    FromError(Witness),
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Target {
    Callable { id: MemberId, result: ResultShape },
    Other,
    SyntheticTry,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Propagate {
    pub owner: MemberId,
    pub value: TypeId,
    pub destination: ResultShape,
    pub conversion: Conversion,
}

pub fn propagation(
    input: Option<ResultShape>,
    target: Target,
    any_error: TypeId,
    report: TypeId,
    proof: Option<Witness>,
    direct: &[Witness],
) -> Result<Propagate, Reject> {
    let input = input.ok_or(Reject::NonResult)?;
    let (owner, destination) = match target {
        Target::Callable { id, result } => (id, result),
        Target::Other => return Err(Reject::NonResult),
        Target::SyntheticTry => return Err(Reject::SyntheticBoundary),
    };
    let conversion = if input.error == destination.error {
        Conversion::Identity
    } else if destination.error == any_error {
        Conversion::Pack(proof.ok_or(Reject::NoErrorEvidence)?)
    } else if destination.error == report {
        Conversion::Report(proof.ok_or(Reject::NoErrorEvidence)?)
    } else {
        match direct {
            [] => return Err(Reject::NoConversion),
            [one] => Conversion::FromError(*one),
            _ => return Err(Reject::AmbiguousConversion),
        }
    };
    Ok(Propagate {
        owner,
        value: input.ok,
        destination,
        conversion,
    })
}

/// The lowering backend owns real block IDs and value rooting. A failure
/// returns from this callable, including when the success type changes.
pub trait Backend {
    type Value;
    type Block: Copy;
    fn split_result(&mut self, operand: Self::Value) -> (Self::Block, Self::Block);
    fn enter_and_unpack(&mut self, block: Self::Block) -> Self::Value;
    fn convert(&mut self, how: Conversion, value: Self::Value) -> Self::Value;
    fn return_error(&mut self, owner: MemberId, result: ResultShape, value: Self::Value);
}
impl Propagate {
    pub fn lower<B: Backend>(&self, emitter: &mut B, operand: B::Value) -> B::Value {
        let (ok, err) = emitter.split_result(operand);
        let payload = emitter.enter_and_unpack(err);
        let converted = if self.conversion == Conversion::Identity {
            payload
        } else {
            emitter.convert(self.conversion, payload)
        };
        emitter.return_error(self.owner, self.destination, converted);
        emitter.enter_and_unpack(ok)
    }
}
