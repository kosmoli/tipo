use std::fmt;

use serde::{Deserialize, Serialize};

use crate::trace::{resource_safe as validate_trace_safe, LoanId, ResourceId, Trace, TraceEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProofType {
    Unit,
    Bool,
    Int,
    Handle,
    Ref,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProofValue {
    Unit,
    Bool(bool),
    Int(u64),
    Handle(ResourceId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofBinding {
    Unit,
    Bool,
    Int,
    Owned,
    BorrowedOwner,
    Moved,
    Deleted,
    Borrowed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProofSlot {
    Unit,
    Bool(bool),
    Int(u64),
    Owned(ResourceId),
    BorrowedOwner(ResourceId),
    Moved(ResourceId),
    Deleted(ResourceId),
    Borrowed { resource: ResourceId, loan: LoanId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProofExpr {
    Unit,
    Bool(bool),
    Int(u64),
    NewHandle,
    Var(usize),
    Let {
        ty: ProofType,
        value: Box<ProofExpr>,
        body: Box<ProofExpr>,
    },
    Begin(Box<ProofExpr>, Box<ProofExpr>),
    If(Box<ProofExpr>, Box<ProofExpr>, Box<ProofExpr>),
    Move(usize),
    Delete(usize),
    WithBorrow {
        owner: usize,
        body: Box<ProofExpr>,
    },
    Read(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofLoan {
    pub resource: ResourceId,
    pub loan: LoanId,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofState {
    pub next_id: u64,
    pub next_loan: u64,
    pub allocated: Vec<ResourceId>,
    pub deleted: Vec<ResourceId>,
    pub active: Vec<ProofLoan>,
    pub seen: Vec<ProofLoan>,
}

impl ProofState {
    pub fn initial() -> Self {
        Self::default()
    }

    fn live(&self, resource: ResourceId) -> bool {
        self.allocated.contains(&resource) && !self.deleted.contains(&resource)
    }

    fn no_active_loan(&self, resource: ResourceId) -> bool {
        !self.active.iter().any(|loan| loan.resource == resource)
    }

    fn loan_active(&self, loan: LoanId) -> bool {
        self.active.iter().any(|active| active.loan == loan)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProofCont {
    Let {
        ctx: Vec<ProofSlot>,
        ty: ProofType,
        body: ProofExpr,
    },
    LetBody {
        ctx: Vec<ProofSlot>,
        ty: ProofType,
        body: ProofExpr,
    },
    Begin {
        ctx: Vec<ProofSlot>,
        body: ProofExpr,
    },
    If {
        ctx: Vec<ProofSlot>,
        then_expr: ProofExpr,
        else_expr: ProofExpr,
    },
    Borrow {
        outer: Vec<ProofSlot>,
        inner_outer: Vec<ProofSlot>,
        resource: ResourceId,
        loan: LoanId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProofConfig {
    Eval {
        ctx: Vec<ProofSlot>,
        expr: ProofExpr,
        state: ProofState,
        kont: Vec<ProofCont>,
    },
    Done {
        ctx: Vec<ProofSlot>,
        value: ProofValue,
        state: ProofState,
        kont: Vec<ProofCont>,
    },
}

impl ProofConfig {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Done { kont, .. } if kont.is_empty())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofTypeError {
    UnboundVariable(usize),
    ExpectedOwned(usize),
    ExpectedBorrow(usize),
    ExpectedMove(usize),
    TypeMismatch {
        expected: ProofType,
        found: ProofType,
    },
    BorrowEscape,
}

impl fmt::Display for ProofTypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnboundVariable(index) => write!(f, "unbound variable {index}"),
            Self::ExpectedOwned(index) => write!(f, "expected owned handle at {index}"),
            Self::ExpectedBorrow(index) => write!(f, "expected borrow at {index}"),
            Self::ExpectedMove(index) => write!(f, "handle at {index} requires move"),
            Self::TypeMismatch { expected, found } => {
                write!(f, "type mismatch: expected {expected:?}, found {found:?}")
            }
            Self::BorrowEscape => write!(f, "borrow escapes its region"),
        }
    }
}

impl std::error::Error for ProofTypeError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofStepError {
    AlreadyDone,
    UnboundVariable(usize),
    ExpectedOwned(usize),
    ExpectedBorrow(usize),
    ExpectedMove(usize),
    TypeMismatch {
        expected: ProofType,
        found: ProofType,
    },
    DeadResource(ResourceId),
    DuplicateResource(ResourceId),
    ActiveLoan(ResourceId),
    UnknownLoan(LoanId),
    DuplicateLoan(LoanId),
    InvalidContext,
    StepLimit,
}

impl fmt::Display for ProofStepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyDone => write!(f, "configuration is already done"),
            Self::UnboundVariable(index) => write!(f, "unbound variable {index}"),
            Self::ExpectedOwned(index) => write!(f, "expected owned handle at {index}"),
            Self::ExpectedBorrow(index) => write!(f, "expected borrow at {index}"),
            Self::ExpectedMove(index) => write!(f, "handle at {index} requires move"),
            Self::TypeMismatch { expected, found } => {
                write!(f, "type mismatch: expected {expected:?}, found {found:?}")
            }
            Self::DeadResource(resource) => write!(f, "dead resource {resource:?}"),
            Self::DuplicateResource(resource) => write!(f, "duplicate resource {resource:?}"),
            Self::ActiveLoan(resource) => write!(f, "active loan on {resource:?}"),
            Self::UnknownLoan(loan) => write!(f, "unknown loan {loan:?}"),
            Self::DuplicateLoan(loan) => write!(f, "duplicate loan {loan:?}"),
            Self::InvalidContext => write!(f, "invalid runtime context"),
            Self::StepLimit => write!(f, "step limit exceeded"),
        }
    }
}

impl std::error::Error for ProofStepError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeadResourceReason {
    Unallocated,
    Deleted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DuplicateResourceReason {
    Allocated,
    Deleted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofStepFailure {
    NewDuplicateResource {
        resource: ResourceId,
        reason: DuplicateResourceReason,
    },
    VarUnbound {
        index: usize,
    },
    VarOwned {
        index: usize,
        resource: ResourceId,
    },
    VarBorrowedOwner {
        index: usize,
        resource: ResourceId,
    },
    VarMoved {
        index: usize,
        resource: ResourceId,
    },
    VarDeleted {
        index: usize,
        resource: ResourceId,
    },
    VarBorrowed {
        index: usize,
        resource: ResourceId,
        loan: LoanId,
    },
    MoveUnbound {
        index: usize,
    },
    MoveNotOwned {
        index: usize,
        slot: ProofSlot,
    },
    MoveDeadResource {
        resource: ResourceId,
        reason: DeadResourceReason,
    },
    DeleteUnbound {
        index: usize,
    },
    DeleteNotOwned {
        index: usize,
        slot: ProofSlot,
    },
    DeleteDeadResource {
        resource: ResourceId,
        reason: DeadResourceReason,
    },
    DeleteActiveLoan {
        resource: ResourceId,
    },
    LetReturnNoBinding {
        ty: ProofType,
    },
    LetReturnValueMismatch {
        expected: ProofType,
        found: ProofType,
    },
    LetReturnBorrowedOwner {
        resource: ResourceId,
    },
    LetBodyNoContext,
    LetBodyCleanupInvalidSlot {
        slot: ProofSlot,
        value: ProofValue,
    },
    LetBodyCleanupDeadResource {
        resource: ResourceId,
        reason: DeadResourceReason,
    },
    LetBodyCleanupActiveLoan {
        resource: ResourceId,
    },
    BeginDiscardDeadResource {
        resource: ResourceId,
        reason: DeadResourceReason,
    },
    BeginDiscardActiveLoan {
        resource: ResourceId,
    },
    IfNonBool {
        found: ProofType,
    },
    BorrowStartUnbound {
        index: usize,
    },
    BorrowStartNotOwnable {
        index: usize,
        slot: ProofSlot,
    },
    BorrowStartDeadResource {
        resource: ResourceId,
        reason: DeadResourceReason,
    },
    BorrowStartDuplicateLoan {
        loan: LoanId,
    },
    ReadUnbound {
        index: usize,
    },
    ReadNotBorrow {
        index: usize,
        slot: ProofSlot,
    },
    ReadDeadResource {
        resource: ResourceId,
        reason: DeadResourceReason,
    },
    ReadUnknownLoan {
        loan: LoanId,
    },
    BorrowReturnNoContext,
    BorrowReturnInvalidHead {
        actual: ProofSlot,
    },
    BorrowReturnWrongResource {
        expected: ResourceId,
        actual: ResourceId,
    },
    BorrowReturnWrongLoan {
        expected: LoanId,
        actual: LoanId,
    },
    BorrowReturnWrongInnerContext {
        expected: Vec<ProofSlot>,
        actual: Vec<ProofSlot>,
    },
    BorrowReturnUnknownLoan {
        loan: LoanId,
    },
    Legacy(ProofStepError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofStepFails {
    AlreadyDone,
    Failure(ProofStepFailure),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofStepResult {
    Step {
        events: Vec<TraceEvent>,
        next: ProofConfig,
    },
    Stuck,
}

impl ProofStepResult {
    pub fn is_stuck(&self) -> bool {
        matches!(self, Self::Stuck)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofRun {
    pub events: Vec<TraceEvent>,
    pub step_events: Vec<Vec<TraceEvent>>,
    pub steps: Vec<ProofConfig>,
    pub config: ProofConfig,
}

pub const PROOF_CORE_RUN_FUEL: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProofRunRecord {
    pub steps: Vec<ProofConfig>,
    pub step_events: Vec<Vec<TraceEvent>>,
}

impl ProofRunRecord {
    pub fn initial(&self) -> Option<&ProofConfig> {
        self.steps.first()
    }

    pub fn current(&self) -> Option<&ProofConfig> {
        self.steps.last()
    }

    pub fn count(&self) -> usize {
        self.step_events.len()
    }

    pub fn configs(&self) -> &[ProofConfig] {
        &self.steps
    }

    pub fn step_events(&self) -> &[Vec<TraceEvent>] {
        &self.step_events
    }

    pub fn events(&self) -> Vec<TraceEvent> {
        self.step_events.iter().flatten().cloned().collect()
    }

    pub fn is_well_formed(&self) -> bool {
        !self.steps.is_empty() && self.steps.len() == self.step_events.len() + 1
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ProofRunResult {
    Done(ProofRunRecord),
    Stuck(ProofRunRecord),
    Limit(ProofRunRecord),
}

impl ProofRunResult {
    pub fn record(&self) -> &ProofRunRecord {
        match self {
            Self::Done(record) | Self::Stuck(record) | Self::Limit(record) => record,
        }
    }

    pub fn events(&self) -> Vec<TraceEvent> {
        self.record().events()
    }

    pub fn is_done(&self) -> bool {
        matches!(self, Self::Done(_))
    }

    pub fn is_stuck(&self) -> bool {
        matches!(self, Self::Stuck(_))
    }

    pub fn is_limit(&self) -> bool {
        matches!(self, Self::Limit(_))
    }
}

enum RecordedRunExit {
    Done(ProofRunRecord),
    Stuck {
        failure: ProofStepFails,
        error: ProofStepError,
        record: ProofRunRecord,
    },
    Limit(ProofRunRecord),
}

fn record_run(fuel: usize, config: ProofConfig) -> RecordedRunExit {
    let mut config = config;
    let mut record = ProofRunRecord {
        steps: vec![config.clone()],
        step_events: Vec::new(),
    };
    for _ in 0..fuel {
        if config.is_terminal() {
            return RecordedRunExit::Done(record);
        }
        let (events, next) = match step(&config) {
            Ok(step) => step,
            Err(error) => {
                let failure = classify_step_failure(&config, &error);
                return RecordedRunExit::Stuck {
                    failure,
                    error,
                    record,
                };
            }
        };
        record.step_events.push(events);
        config = next;
        record.steps.push(config.clone());
    }
    RecordedRunExit::Limit(record)
}

pub fn run_f(fuel: usize, config: ProofConfig) -> ProofRunResult {
    match record_run(fuel, config) {
        RecordedRunExit::Done(record) => ProofRunResult::Done(record),
        RecordedRunExit::Stuck {
            failure, record, ..
        } => {
            let _ = failure;
            ProofRunResult::Stuck(record)
        }
        RecordedRunExit::Limit(record) => ProofRunResult::Limit(record),
    }
}

fn binding_at(bindings: &[ProofBinding], index: usize) -> Result<ProofBinding, ProofTypeError> {
    bindings
        .get(index)
        .copied()
        .ok_or(ProofTypeError::UnboundVariable(index))
}

fn slot_at(ctx: &[ProofSlot], index: usize) -> Result<&ProofSlot, ProofStepError> {
    ctx.get(index).ok_or(ProofStepError::UnboundVariable(index))
}

fn set_slot(ctx: &[ProofSlot], index: usize, slot: ProofSlot) -> Vec<ProofSlot> {
    let mut updated = ctx.to_vec();
    if let Some(target) = updated.get_mut(index) {
        *target = slot;
    }
    updated
}

pub(crate) fn slot_binding(slot: &ProofSlot) -> ProofBinding {
    match slot {
        ProofSlot::Unit => ProofBinding::Unit,
        ProofSlot::Bool(_) => ProofBinding::Bool,
        ProofSlot::Int(_) => ProofBinding::Int,
        ProofSlot::Owned(_) => ProofBinding::Owned,
        ProofSlot::BorrowedOwner(_) => ProofBinding::BorrowedOwner,
        ProofSlot::Moved(_) => ProofBinding::Moved,
        ProofSlot::Deleted(_) => ProofBinding::Deleted,
        ProofSlot::Borrowed { .. } => ProofBinding::Borrowed,
    }
}

pub(crate) fn runtime_bindings(ctx: &[ProofSlot]) -> Vec<ProofBinding> {
    ctx.iter().map(slot_binding).collect()
}

pub(crate) fn binding_type(binding: ProofBinding) -> ProofType {
    match binding {
        ProofBinding::Unit => ProofType::Unit,
        ProofBinding::Bool => ProofType::Bool,
        ProofBinding::Int => ProofType::Int,
        ProofBinding::Owned
        | ProofBinding::BorrowedOwner
        | ProofBinding::Moved
        | ProofBinding::Deleted => ProofType::Handle,
        ProofBinding::Borrowed => ProofType::Ref,
    }
}

pub(crate) fn let_binding(ty: ProofType) -> Result<ProofBinding, ProofTypeError> {
    match ty {
        ProofType::Unit => Ok(ProofBinding::Unit),
        ProofType::Bool => Ok(ProofBinding::Bool),
        ProofType::Int => Ok(ProofBinding::Int),
        ProofType::Handle => Ok(ProofBinding::Owned),
        ProofType::Ref => Err(ProofTypeError::BorrowEscape),
    }
}

pub(crate) fn ownable(binding: ProofBinding) -> bool {
    matches!(binding, ProofBinding::Owned | ProofBinding::BorrowedOwner)
}

pub(crate) fn infer(
    bindings: &[ProofBinding],
    expr: &ProofExpr,
) -> Result<ProofType, ProofTypeError> {
    match expr {
        ProofExpr::Unit => Ok(ProofType::Unit),
        ProofExpr::Bool(_) => Ok(ProofType::Bool),
        ProofExpr::Int(_) => Ok(ProofType::Int),
        ProofExpr::NewHandle => Ok(ProofType::Handle),
        ProofExpr::Var(index) => {
            let binding = binding_at(bindings, *index)?;
            match binding {
                ProofBinding::Unit | ProofBinding::Bool | ProofBinding::Int => {
                    Ok(binding_type(binding))
                }
                ProofBinding::Borrowed => Err(ProofTypeError::ExpectedBorrow(*index)),
                ProofBinding::Owned
                | ProofBinding::BorrowedOwner
                | ProofBinding::Moved
                | ProofBinding::Deleted => Err(ProofTypeError::ExpectedMove(*index)),
            }
        }
        ProofExpr::Let { ty, value, body } => {
            let value_ty = infer(bindings, value)?;
            if value_ty != *ty {
                return Err(ProofTypeError::TypeMismatch {
                    expected: *ty,
                    found: value_ty,
                });
            }
            let binding = let_binding(*ty)?;
            let mut body_bindings = bindings.to_vec();
            body_bindings.insert(0, binding);
            infer(&body_bindings, body)
        }
        ProofExpr::Begin(first, second) => {
            infer(bindings, first)?;
            infer(bindings, second)
        }
        ProofExpr::If(cond, then_expr, else_expr) => {
            let cond_ty = infer(bindings, cond)?;
            if cond_ty != ProofType::Bool {
                return Err(ProofTypeError::TypeMismatch {
                    expected: ProofType::Bool,
                    found: cond_ty,
                });
            }
            let then_ty = infer(bindings, then_expr)?;
            let else_ty = infer(bindings, else_expr)?;
            if then_ty != else_ty {
                return Err(ProofTypeError::TypeMismatch {
                    expected: then_ty,
                    found: else_ty,
                });
            }
            Ok(then_ty)
        }
        ProofExpr::Move(index) | ProofExpr::Delete(index) => {
            let binding = binding_at(bindings, *index)?;
            if binding != ProofBinding::Owned {
                return Err(ProofTypeError::ExpectedOwned(*index));
            }
            Ok(match expr {
                ProofExpr::Move(_) => ProofType::Handle,
                ProofExpr::Delete(_) => ProofType::Unit,
                _ => unreachable!(),
            })
        }
        ProofExpr::WithBorrow { owner, body } => {
            let binding = binding_at(bindings, *owner)?;
            if !ownable(binding) {
                return Err(ProofTypeError::ExpectedOwned(*owner));
            }
            let mut body_bindings = bindings.to_vec();
            body_bindings[*owner] = ProofBinding::BorrowedOwner;
            body_bindings.insert(0, ProofBinding::Borrowed);
            let body_ty = infer(&body_bindings, body)?;
            if body_ty == ProofType::Ref {
                return Err(ProofTypeError::BorrowEscape);
            }
            Ok(body_ty)
        }
        ProofExpr::Read(index) => {
            let binding = binding_at(bindings, *index)?;
            if binding != ProofBinding::Borrowed {
                return Err(ProofTypeError::ExpectedBorrow(*index));
            }
            Ok(ProofType::Unit)
        }
    }
}

pub fn has_type(
    bindings: &[ProofBinding],
    expr: &ProofExpr,
    expected: ProofType,
) -> Result<(), ProofTypeError> {
    let found = infer(bindings, expr)?;
    if found == expected {
        Ok(())
    } else {
        Err(ProofTypeError::TypeMismatch { expected, found })
    }
}

pub(crate) fn value_type(value: &ProofValue) -> ProofType {
    match value {
        ProofValue::Unit => ProofType::Unit,
        ProofValue::Bool(_) => ProofType::Bool,
        ProofValue::Int(_) => ProofType::Int,
        ProofValue::Handle(_) => ProofType::Handle,
    }
}

fn cont_has_type(
    cont: &ProofCont,
    input: ProofType,
    output: ProofType,
) -> Result<(), ProofTypeError> {
    match cont {
        ProofCont::Let { ctx, ty, body } => {
            if input != *ty {
                return Err(ProofTypeError::TypeMismatch {
                    expected: *ty,
                    found: input,
                });
            }
            let binding = let_binding(*ty)?;
            let mut body_bindings = runtime_bindings(ctx);
            body_bindings.insert(0, binding);
            let found = infer(&body_bindings, body)?;
            if found == output {
                Ok(())
            } else {
                Err(ProofTypeError::TypeMismatch {
                    expected: output,
                    found,
                })
            }
        }
        ProofCont::LetBody { ctx, ty, body } => {
            let binding = let_binding(*ty)?;
            let mut body_bindings = runtime_bindings(ctx);
            body_bindings.insert(0, binding);
            let found = infer(&body_bindings, body)?;
            if found == input && input == output {
                Ok(())
            } else {
                Err(ProofTypeError::TypeMismatch {
                    expected: input,
                    found,
                })
            }
        }
        ProofCont::Begin { ctx, body } => {
            let found = infer(&runtime_bindings(ctx), body)?;
            if found == output {
                Ok(())
            } else {
                Err(ProofTypeError::TypeMismatch {
                    expected: output,
                    found,
                })
            }
        }
        ProofCont::If {
            ctx,
            then_expr,
            else_expr,
        } => {
            if input != ProofType::Bool {
                return Err(ProofTypeError::TypeMismatch {
                    expected: ProofType::Bool,
                    found: input,
                });
            }
            let bindings = runtime_bindings(ctx);
            let then_ty = infer(&bindings, then_expr)?;
            let else_ty = infer(&bindings, else_expr)?;
            if then_ty == output && else_ty == output {
                Ok(())
            } else {
                Err(ProofTypeError::TypeMismatch {
                    expected: output,
                    found: then_ty,
                })
            }
        }
        ProofCont::Borrow { .. } => {
            if input == ProofType::Ref {
                Err(ProofTypeError::BorrowEscape)
            } else if input == output {
                Ok(())
            } else {
                Err(ProofTypeError::TypeMismatch {
                    expected: input,
                    found: output,
                })
            }
        }
    }
}

pub(crate) fn cont_result_type(
    cont: &ProofCont,
    input: ProofType,
) -> Result<ProofType, ProofTypeError> {
    match cont {
        ProofCont::Let { ctx, ty, body } => {
            if input != *ty {
                return Err(ProofTypeError::TypeMismatch {
                    expected: *ty,
                    found: input,
                });
            }
            let binding = let_binding(*ty)?;
            let mut body_bindings = runtime_bindings(ctx);
            body_bindings.insert(0, binding);
            infer(&body_bindings, body)
        }
        ProofCont::LetBody { ctx, ty, body } => {
            let binding = let_binding(*ty)?;
            let mut body_bindings = runtime_bindings(ctx);
            body_bindings.insert(0, binding);
            let found = infer(&body_bindings, body)?;
            if found == input {
                Ok(input)
            } else {
                Err(ProofTypeError::TypeMismatch {
                    expected: input,
                    found,
                })
            }
        }
        ProofCont::Begin { ctx, body } => infer(&runtime_bindings(ctx), body),
        ProofCont::If {
            ctx,
            then_expr,
            else_expr,
        } => {
            if input != ProofType::Bool {
                return Err(ProofTypeError::TypeMismatch {
                    expected: ProofType::Bool,
                    found: input,
                });
            }
            let bindings = runtime_bindings(ctx);
            let then_ty = infer(&bindings, then_expr)?;
            let else_ty = infer(&bindings, else_expr)?;
            if then_ty == else_ty {
                Ok(then_ty)
            } else {
                Err(ProofTypeError::TypeMismatch {
                    expected: then_ty,
                    found: else_ty,
                })
            }
        }
        ProofCont::Borrow { .. } => {
            if input == ProofType::Ref {
                Err(ProofTypeError::BorrowEscape)
            } else {
                Ok(input)
            }
        }
    }
}

fn cont_stack_has_type(
    kont: &[ProofCont],
    input: ProofType,
    output: ProofType,
) -> Result<(), ProofTypeError> {
    let Some((cont, rest)) = kont.split_first() else {
        return if input == output {
            Ok(())
        } else {
            Err(ProofTypeError::TypeMismatch {
                expected: input,
                found: output,
            })
        };
    };
    let next = cont_result_type(cont, input)?;
    cont_has_type(cont, input, next)?;
    cont_stack_has_type(rest, next, output)
}

pub fn config_has_type(config: &ProofConfig, result: ProofType) -> bool {
    match config {
        ProofConfig::Eval {
            ctx, expr, kont, ..
        } => {
            let Ok(input) = infer(&runtime_bindings(ctx), expr) else {
                return false;
            };
            cont_stack_has_type(kont, input, result).is_ok()
        }
        ProofConfig::Done { value, kont, .. } => {
            cont_stack_has_type(kont, value_type(value), result).is_ok()
        }
    }
}

pub fn ctx_consistent(ctx: &[ProofSlot], state: &ProofState) -> bool {
    ctx.iter().all(|slot| match slot {
        ProofSlot::Unit | ProofSlot::Bool(_) | ProofSlot::Int(_) => true,
        ProofSlot::Owned(resource) => state.live(*resource) && state.no_active_loan(*resource),
        ProofSlot::BorrowedOwner(resource) => state.live(*resource),
        ProofSlot::Moved(resource) => state.allocated.contains(resource),
        ProofSlot::Deleted(resource) => state.deleted.contains(resource),
        ProofSlot::Borrowed { resource, loan } => {
            state.live(*resource)
                && state
                    .active
                    .iter()
                    .any(|active| active.resource == *resource && active.loan == *loan)
        }
    })
}

fn value_slot(value: &ProofValue, binding: ProofBinding) -> Result<ProofSlot, ProofStepError> {
    match (value, binding) {
        (ProofValue::Unit, ProofBinding::Unit) => Ok(ProofSlot::Unit),
        (ProofValue::Bool(value), ProofBinding::Bool) => Ok(ProofSlot::Bool(*value)),
        (ProofValue::Int(value), ProofBinding::Int) => Ok(ProofSlot::Int(*value)),
        (ProofValue::Handle(resource), ProofBinding::Owned) => Ok(ProofSlot::Owned(*resource)),
        (ProofValue::Handle(_), ProofBinding::BorrowedOwner) => {
            Err(ProofStepError::ExpectedMove(0))
        }
        _ => Err(ProofStepError::TypeMismatch {
            expected: binding_type(binding),
            found: value_type(value),
        }),
    }
}

fn slot_value(slot: &ProofSlot) -> Result<ProofValue, ProofStepError> {
    match slot {
        ProofSlot::Unit => Ok(ProofValue::Unit),
        ProofSlot::Bool(value) => Ok(ProofValue::Bool(*value)),
        ProofSlot::Int(value) => Ok(ProofValue::Int(*value)),
        ProofSlot::Owned(_)
        | ProofSlot::BorrowedOwner(_)
        | ProofSlot::Moved(_)
        | ProofSlot::Deleted(_) => Err(ProofStepError::ExpectedMove(0)),
        ProofSlot::Borrowed { .. } => Err(ProofStepError::ExpectedBorrow(0)),
    }
}

fn ownable_slot_resource(slot: &ProofSlot) -> Result<ResourceId, ProofStepError> {
    match slot {
        ProofSlot::Owned(resource) | ProofSlot::BorrowedOwner(resource) => Ok(*resource),
        _ => Err(ProofStepError::ExpectedOwned(0)),
    }
}

fn different(resource: ResourceId, value: &ProofValue) -> bool {
    match value {
        ProofValue::Handle(other) => *other != resource,
        _ => true,
    }
}

fn drop_resource(
    resource: ResourceId,
    state: &ProofState,
) -> Result<(Vec<TraceEvent>, ProofState), ProofStepError> {
    if !state.live(resource) {
        return Err(ProofStepError::DeadResource(resource));
    }
    if !state.no_active_loan(resource) {
        return Err(ProofStepError::ActiveLoan(resource));
    }
    let mut next = state.clone();
    next.deleted.insert(0, resource);
    Ok((vec![TraceEvent::Drop(resource)], next))
}

fn discard_value(
    value: &ProofValue,
    state: &ProofState,
) -> Result<(Vec<TraceEvent>, ProofState), ProofStepError> {
    match value {
        ProofValue::Handle(resource) => drop_resource(*resource, state),
        _ => Ok((Vec::new(), state.clone())),
    }
}

fn let_clean(
    slot: &ProofSlot,
    value: &ProofValue,
    state: &ProofState,
) -> Result<(Vec<TraceEvent>, ProofState), ProofStepError> {
    match (slot, value) {
        (ProofSlot::Unit, _)
        | (ProofSlot::Bool(_), _)
        | (ProofSlot::Int(_), _)
        | (ProofSlot::Moved(_), _)
        | (ProofSlot::Deleted(_), _) => Ok((Vec::new(), state.clone())),
        (ProofSlot::Owned(resource), ProofValue::Handle(result)) if resource == result => {
            Ok((Vec::new(), state.clone()))
        }
        (ProofSlot::Owned(resource), _) => {
            if !different(*resource, value) {
                return Err(ProofStepError::InvalidContext);
            }
            drop_resource(*resource, state)
        }
        _ => Err(ProofStepError::InvalidContext),
    }
}

pub fn step(config: &ProofConfig) -> Result<(Vec<TraceEvent>, ProofConfig), ProofStepError> {
    match config {
        ProofConfig::Eval {
            ctx,
            expr,
            state,
            kont,
        } => match expr {
            ProofExpr::Unit => Ok((
                Vec::new(),
                ProofConfig::Done {
                    ctx: ctx.clone(),
                    value: ProofValue::Unit,
                    state: state.clone(),
                    kont: kont.clone(),
                },
            )),
            ProofExpr::Bool(value) => Ok((
                Vec::new(),
                ProofConfig::Done {
                    ctx: ctx.clone(),
                    value: ProofValue::Bool(*value),
                    state: state.clone(),
                    kont: kont.clone(),
                },
            )),
            ProofExpr::Int(value) => Ok((
                Vec::new(),
                ProofConfig::Done {
                    ctx: ctx.clone(),
                    value: ProofValue::Int(*value),
                    state: state.clone(),
                    kont: kont.clone(),
                },
            )),
            ProofExpr::NewHandle => {
                let resource = ResourceId(state.next_id);
                if state.allocated.contains(&resource) || state.deleted.contains(&resource) {
                    return Err(ProofStepError::DuplicateResource(resource));
                }
                let mut next = state.clone();
                next.next_id += 1;
                next.allocated.insert(0, resource);
                Ok((
                    vec![TraceEvent::Allocate(resource)],
                    ProofConfig::Done {
                        ctx: ctx.clone(),
                        value: ProofValue::Handle(resource),
                        state: next,
                        kont: kont.clone(),
                    },
                ))
            }
            ProofExpr::Var(index) => {
                let value = slot_value(slot_at(ctx, *index)?)?;
                Ok((
                    Vec::new(),
                    ProofConfig::Done {
                        ctx: ctx.clone(),
                        value,
                        state: state.clone(),
                        kont: kont.clone(),
                    },
                ))
            }
            ProofExpr::Let { ty, value, body } => {
                let mut next_kont = kont.clone();
                next_kont.insert(
                    0,
                    ProofCont::Let {
                        ctx: ctx.clone(),
                        ty: *ty,
                        body: (**body).clone(),
                    },
                );
                Ok((
                    Vec::new(),
                    ProofConfig::Eval {
                        ctx: ctx.clone(),
                        expr: (**value).clone(),
                        state: state.clone(),
                        kont: next_kont,
                    },
                ))
            }
            ProofExpr::Begin(first, second) => {
                let mut next_kont = kont.clone();
                next_kont.insert(
                    0,
                    ProofCont::Begin {
                        ctx: ctx.clone(),
                        body: (**second).clone(),
                    },
                );
                Ok((
                    Vec::new(),
                    ProofConfig::Eval {
                        ctx: ctx.clone(),
                        expr: (**first).clone(),
                        state: state.clone(),
                        kont: next_kont,
                    },
                ))
            }
            ProofExpr::If(cond, then_expr, else_expr) => {
                let mut next_kont = kont.clone();
                next_kont.insert(
                    0,
                    ProofCont::If {
                        ctx: ctx.clone(),
                        then_expr: (**then_expr).clone(),
                        else_expr: (**else_expr).clone(),
                    },
                );
                Ok((
                    Vec::new(),
                    ProofConfig::Eval {
                        ctx: ctx.clone(),
                        expr: (**cond).clone(),
                        state: state.clone(),
                        kont: next_kont,
                    },
                ))
            }
            ProofExpr::Move(index) => {
                let ProofSlot::Owned(resource) = slot_at(ctx, *index)? else {
                    return Err(ProofStepError::ExpectedOwned(*index));
                };
                if !state.live(*resource) {
                    return Err(ProofStepError::DeadResource(*resource));
                }
                Ok((
                    Vec::new(),
                    ProofConfig::Done {
                        ctx: set_slot(ctx, *index, ProofSlot::Moved(*resource)),
                        value: ProofValue::Handle(*resource),
                        state: state.clone(),
                        kont: kont.clone(),
                    },
                ))
            }
            ProofExpr::Delete(index) => {
                let ProofSlot::Owned(resource) = slot_at(ctx, *index)? else {
                    return Err(ProofStepError::ExpectedOwned(*index));
                };
                if !state.live(*resource) {
                    return Err(ProofStepError::DeadResource(*resource));
                }
                if !state.no_active_loan(*resource) {
                    return Err(ProofStepError::ActiveLoan(*resource));
                }
                let mut next = state.clone();
                next.deleted.insert(0, *resource);
                Ok((
                    vec![TraceEvent::Delete(*resource)],
                    ProofConfig::Done {
                        ctx: set_slot(ctx, *index, ProofSlot::Deleted(*resource)),
                        value: ProofValue::Unit,
                        state: next,
                        kont: kont.clone(),
                    },
                ))
            }
            ProofExpr::WithBorrow { owner, body } => {
                let resource = ownable_slot_resource(slot_at(ctx, *owner)?)?;
                if !state.live(resource) {
                    return Err(ProofStepError::DeadResource(resource));
                }
                let loan = LoanId(state.next_loan);
                if state.seen.iter().any(|seen| seen.loan == loan) {
                    return Err(ProofStepError::DuplicateLoan(loan));
                }
                let mut next = state.clone();
                next.next_loan += 1;
                next.active.insert(0, ProofLoan { resource, loan });
                next.seen.insert(0, ProofLoan { resource, loan });
                let inner_outer = set_slot(ctx, *owner, ProofSlot::BorrowedOwner(resource));
                let mut inner_ctx = Vec::with_capacity(inner_outer.len() + 1);
                inner_ctx.push(ProofSlot::Borrowed { resource, loan });
                inner_ctx.extend(inner_outer.clone());
                let mut next_kont = kont.clone();
                next_kont.insert(
                    0,
                    ProofCont::Borrow {
                        outer: ctx.clone(),
                        inner_outer,
                        resource,
                        loan,
                    },
                );
                Ok((
                    vec![TraceEvent::BorrowStart { resource, loan }],
                    ProofConfig::Eval {
                        ctx: inner_ctx,
                        expr: (**body).clone(),
                        state: next,
                        kont: next_kont,
                    },
                ))
            }
            ProofExpr::Read(index) => {
                let ProofSlot::Borrowed { resource, loan } = slot_at(ctx, *index)? else {
                    return Err(ProofStepError::ExpectedBorrow(*index));
                };
                if !state.live(*resource) {
                    return Err(ProofStepError::DeadResource(*resource));
                }
                if !state.loan_active(*loan) {
                    return Err(ProofStepError::UnknownLoan(*loan));
                }
                Ok((
                    vec![TraceEvent::ReadBorrow {
                        resource: *resource,
                        loan: *loan,
                    }],
                    ProofConfig::Done {
                        ctx: ctx.clone(),
                        value: ProofValue::Unit,
                        state: state.clone(),
                        kont: kont.clone(),
                    },
                ))
            }
        },
        ProofConfig::Done {
            ctx,
            value,
            state,
            kont,
        } => {
            let Some((cont, rest)) = kont.split_first() else {
                return Err(ProofStepError::AlreadyDone);
            };
            match cont {
                ProofCont::Let {
                    ctx: outer,
                    ty,
                    body,
                } => {
                    let binding = let_binding(*ty).map_err(|_| ProofStepError::InvalidContext)?;
                    let slot = value_slot(value, binding)?;
                    let mut next_kont = kont.to_vec();
                    next_kont[0] = ProofCont::LetBody {
                        ctx: outer.clone(),
                        ty: *ty,
                        body: body.clone(),
                    };
                    let mut inner_ctx = outer.clone();
                    inner_ctx.insert(0, slot);
                    Ok((
                        Vec::new(),
                        ProofConfig::Eval {
                            ctx: inner_ctx,
                            expr: body.clone(),
                            state: state.clone(),
                            kont: next_kont,
                        },
                    ))
                }
                ProofCont::LetBody { .. } => {
                    let Some((slot, actual_outer)) = ctx.split_first() else {
                        return Err(ProofStepError::InvalidContext);
                    };
                    let (events, next) = let_clean(slot, value, state)?;
                    Ok((
                        events,
                        ProofConfig::Done {
                            ctx: actual_outer.to_vec(),
                            value: value.clone(),
                            state: next,
                            kont: rest.to_vec(),
                        },
                    ))
                }
                ProofCont::Begin { ctx: outer, body } => {
                    let (events, next) = discard_value(value, state)?;
                    Ok((
                        events,
                        ProofConfig::Eval {
                            ctx: outer.clone(),
                            expr: body.clone(),
                            state: next,
                            kont: rest.to_vec(),
                        },
                    ))
                }
                ProofCont::If {
                    ctx: outer,
                    then_expr,
                    else_expr,
                } => {
                    let ProofValue::Bool(condition) = value else {
                        return Err(ProofStepError::TypeMismatch {
                            expected: ProofType::Bool,
                            found: value_type(value),
                        });
                    };
                    Ok((
                        Vec::new(),
                        ProofConfig::Eval {
                            ctx: outer.clone(),
                            expr: if *condition {
                                then_expr.clone()
                            } else {
                                else_expr.clone()
                            },
                            state: state.clone(),
                            kont: rest.to_vec(),
                        },
                    ))
                }
                ProofCont::Borrow {
                    outer,
                    inner_outer,
                    resource,
                    loan,
                } => {
                    let Some((
                        ProofSlot::Borrowed {
                            resource: actual_resource,
                            loan: actual_loan,
                        },
                        actual_inner,
                    )) = ctx.split_first()
                    else {
                        return Err(ProofStepError::InvalidContext);
                    };
                    if actual_resource != resource
                        || actual_loan != loan
                        || actual_inner != inner_outer
                    {
                        return Err(ProofStepError::InvalidContext);
                    }
                    if !state.loan_active(*loan) {
                        return Err(ProofStepError::UnknownLoan(*loan));
                    }
                    let mut next = state.clone();
                    next.active.retain(|active| active.loan != *loan);
                    Ok((
                        vec![TraceEvent::BorrowEnd {
                            resource: *resource,
                            loan: *loan,
                        }],
                        ProofConfig::Done {
                            ctx: outer.clone(),
                            value: value.clone(),
                            state: next,
                            kont: rest.to_vec(),
                        },
                    ))
                }
            }
        }
    }
}

fn dead_resource_reason(state: &ProofState, resource: ResourceId) -> DeadResourceReason {
    if state.deleted.contains(&resource) {
        DeadResourceReason::Deleted
    } else {
        DeadResourceReason::Unallocated
    }
}

fn duplicate_resource_reason(state: &ProofState, resource: ResourceId) -> DuplicateResourceReason {
    if state.allocated.contains(&resource) {
        DuplicateResourceReason::Allocated
    } else {
        DuplicateResourceReason::Deleted
    }
}

fn var_slot_failure(ctx: &[ProofSlot], index: usize) -> Option<ProofStepFailure> {
    let slot = ctx.get(index)?;
    match slot {
        ProofSlot::Owned(resource) => Some(ProofStepFailure::VarOwned {
            index,
            resource: *resource,
        }),
        ProofSlot::BorrowedOwner(resource) => Some(ProofStepFailure::VarBorrowedOwner {
            index,
            resource: *resource,
        }),
        ProofSlot::Moved(resource) => Some(ProofStepFailure::VarMoved {
            index,
            resource: *resource,
        }),
        ProofSlot::Deleted(resource) => Some(ProofStepFailure::VarDeleted {
            index,
            resource: *resource,
        }),
        ProofSlot::Borrowed { resource, loan } => Some(ProofStepFailure::VarBorrowed {
            index,
            resource: *resource,
            loan: *loan,
        }),
        _ => None,
    }
}

fn borrow_return_shape_failure(ctx: &[ProofSlot], cont: &ProofCont) -> Option<ProofStepFailure> {
    let ProofCont::Borrow {
        inner_outer,
        resource,
        loan,
        ..
    } = cont
    else {
        return None;
    };
    let Some((head, actual_inner)) = ctx.split_first() else {
        return Some(ProofStepFailure::BorrowReturnNoContext);
    };
    match head {
        ProofSlot::Borrowed {
            resource: actual_resource,
            loan: actual_loan,
        } => {
            if actual_resource != resource {
                Some(ProofStepFailure::BorrowReturnWrongResource {
                    expected: *resource,
                    actual: *actual_resource,
                })
            } else if actual_loan != loan {
                Some(ProofStepFailure::BorrowReturnWrongLoan {
                    expected: *loan,
                    actual: *actual_loan,
                })
            } else if actual_inner != inner_outer {
                Some(ProofStepFailure::BorrowReturnWrongInnerContext {
                    expected: inner_outer.clone(),
                    actual: actual_inner.to_vec(),
                })
            } else {
                None
            }
        }
        other => Some(ProofStepFailure::BorrowReturnInvalidHead {
            actual: other.clone(),
        }),
    }
}

fn classify_step_failure(config: &ProofConfig, error: &ProofStepError) -> ProofStepFails {
    if matches!(error, ProofStepError::AlreadyDone) {
        return ProofStepFails::AlreadyDone;
    }
    let failure = match (config, error) {
        (ProofConfig::Eval { ctx: _, expr, .. }, ProofStepError::UnboundVariable(_)) => {
            match expr {
                ProofExpr::Var(index) => ProofStepFailure::VarUnbound { index: *index },
                ProofExpr::Move(index) => ProofStepFailure::MoveUnbound { index: *index },
                ProofExpr::Delete(index) => ProofStepFailure::DeleteUnbound { index: *index },
                ProofExpr::WithBorrow { owner, .. } => {
                    ProofStepFailure::BorrowStartUnbound { index: *owner }
                }
                ProofExpr::Read(index) => ProofStepFailure::ReadUnbound { index: *index },
                _ => ProofStepFailure::Legacy(error.clone()),
            }
        }
        (ProofConfig::Eval { ctx, expr, .. }, ProofStepError::ExpectedOwned(_)) => {
            let slot = ctx
                .get(match expr {
                    ProofExpr::Move(index) | ProofExpr::Delete(index) => *index,
                    ProofExpr::WithBorrow { owner, .. } => *owner,
                    _ => usize::MAX,
                })
                .cloned()
                .unwrap_or(ProofSlot::Unit);
            match expr {
                ProofExpr::Move(index) => ProofStepFailure::MoveNotOwned {
                    index: *index,
                    slot,
                },
                ProofExpr::Delete(index) => ProofStepFailure::DeleteNotOwned {
                    index: *index,
                    slot,
                },
                ProofExpr::WithBorrow { owner, .. } => ProofStepFailure::BorrowStartNotOwnable {
                    index: *owner,
                    slot,
                },
                _ => ProofStepFailure::Legacy(error.clone()),
            }
        }
        (ProofConfig::Eval { ctx, expr, .. }, ProofStepError::ExpectedBorrow(_)) => match expr {
            ProofExpr::Var(index) => var_slot_failure(ctx, *index)
                .unwrap_or_else(|| ProofStepFailure::Legacy(error.clone())),
            ProofExpr::Read(index) => ProofStepFailure::ReadNotBorrow {
                index: *index,
                slot: ctx.get(*index).cloned().unwrap_or(ProofSlot::Unit),
            },
            _ => ProofStepFailure::Legacy(error.clone()),
        },
        (ProofConfig::Eval { ctx, expr, .. }, ProofStepError::ExpectedMove(_)) => match expr {
            ProofExpr::Var(index) => var_slot_failure(ctx, *index)
                .unwrap_or_else(|| ProofStepFailure::Legacy(error.clone())),
            _ => ProofStepFailure::Legacy(error.clone()),
        },
        (
            ProofConfig::Eval {
                expr: ProofExpr::NewHandle,
                state,
                ..
            },
            ProofStepError::DuplicateResource(resource),
        ) => ProofStepFailure::NewDuplicateResource {
            resource: *resource,
            reason: duplicate_resource_reason(state, *resource),
        },
        (ProofConfig::Eval { expr, state, .. }, ProofStepError::DeadResource(resource)) => {
            let reason = dead_resource_reason(state, *resource);
            match expr {
                ProofExpr::Move(_) => ProofStepFailure::MoveDeadResource {
                    resource: *resource,
                    reason,
                },
                ProofExpr::Delete(_) => ProofStepFailure::DeleteDeadResource {
                    resource: *resource,
                    reason,
                },
                ProofExpr::WithBorrow { .. } => ProofStepFailure::BorrowStartDeadResource {
                    resource: *resource,
                    reason,
                },
                ProofExpr::Read(_) => ProofStepFailure::ReadDeadResource {
                    resource: *resource,
                    reason,
                },
                _ => ProofStepFailure::Legacy(error.clone()),
            }
        }
        (
            ProofConfig::Eval {
                expr: ProofExpr::Delete(_),
                ..
            },
            ProofStepError::ActiveLoan(resource),
        ) => ProofStepFailure::DeleteActiveLoan {
            resource: *resource,
        },
        (
            ProofConfig::Eval {
                expr: ProofExpr::WithBorrow { .. },
                ..
            },
            ProofStepError::DuplicateLoan(loan),
        ) => ProofStepFailure::BorrowStartDuplicateLoan { loan: *loan },
        (
            ProofConfig::Eval {
                expr: ProofExpr::Read(_),
                ..
            },
            ProofStepError::UnknownLoan(loan),
        ) => ProofStepFailure::ReadUnknownLoan { loan: *loan },
        (ProofConfig::Done { kont, .. }, ProofStepError::TypeMismatch { expected, found }) => {
            match kont.first() {
                Some(ProofCont::Let { .. }) => ProofStepFailure::LetReturnValueMismatch {
                    expected: *expected,
                    found: *found,
                },
                Some(ProofCont::If { .. }) => ProofStepFailure::IfNonBool { found: *found },
                _ => ProofStepFailure::Legacy(error.clone()),
            }
        }
        (ProofConfig::Done { value, kont, .. }, ProofStepError::ExpectedMove(_)) => {
            match (kont.first(), value) {
                (Some(ProofCont::Let { .. }), ProofValue::Handle(resource)) => {
                    ProofStepFailure::LetReturnBorrowedOwner {
                        resource: *resource,
                    }
                }
                _ => ProofStepFailure::Legacy(error.clone()),
            }
        }
        (ProofConfig::Done { ctx, kont, .. }, ProofStepError::InvalidContext) => match kont.first()
        {
            Some(ProofCont::Let { ty, .. }) => ProofStepFailure::LetReturnNoBinding { ty: *ty },
            Some(ProofCont::LetBody { .. }) => {
                if ctx.is_empty() {
                    ProofStepFailure::LetBodyNoContext
                } else {
                    ProofStepFailure::LetBodyCleanupInvalidSlot {
                        slot: ctx[0].clone(),
                        value: match config {
                            ProofConfig::Done { value, .. } => value.clone(),
                            _ => unreachable!(),
                        },
                    }
                }
            }
            Some(ProofCont::Borrow { .. }) => borrow_return_shape_failure(ctx, &kont[0])
                .unwrap_or_else(|| ProofStepFailure::Legacy(error.clone())),
            _ => ProofStepFailure::Legacy(error.clone()),
        },
        (ProofConfig::Done { kont, state, .. }, ProofStepError::DeadResource(resource)) => {
            let reason = dead_resource_reason(state, *resource);
            match kont.first() {
                Some(ProofCont::LetBody { .. }) => ProofStepFailure::LetBodyCleanupDeadResource {
                    resource: *resource,
                    reason,
                },
                Some(ProofCont::Begin { .. }) => ProofStepFailure::BeginDiscardDeadResource {
                    resource: *resource,
                    reason,
                },
                _ => ProofStepFailure::Legacy(error.clone()),
            }
        }
        (ProofConfig::Done { kont, .. }, ProofStepError::ActiveLoan(resource)) => {
            match kont.first() {
                Some(ProofCont::LetBody { .. }) => ProofStepFailure::LetBodyCleanupActiveLoan {
                    resource: *resource,
                },
                Some(ProofCont::Begin { .. }) => ProofStepFailure::BeginDiscardActiveLoan {
                    resource: *resource,
                },
                _ => ProofStepFailure::Legacy(error.clone()),
            }
        }
        (ProofConfig::Done { kont, .. }, ProofStepError::UnknownLoan(loan)) => match kont.first() {
            Some(ProofCont::Borrow { .. }) => {
                ProofStepFailure::BorrowReturnUnknownLoan { loan: *loan }
            }
            _ => ProofStepFailure::Legacy(error.clone()),
        },
        _ => ProofStepFailure::Legacy(error.clone()),
    };
    ProofStepFails::Failure(failure)
}

pub fn step_f(config: &ProofConfig) -> ProofStepResult {
    match step(config) {
        Ok((events, next)) => ProofStepResult::Step { events, next },
        Err(_) => ProofStepResult::Stuck,
    }
}

pub fn step_fails(config: &ProofConfig) -> Option<ProofStepFails> {
    match step(config) {
        Ok(_) => None,
        Err(error) => Some(classify_step_failure(config, &error)),
    }
}

pub fn run(config: ProofConfig) -> Result<ProofRun, ProofStepError> {
    match record_run(PROOF_CORE_RUN_FUEL, config) {
        RecordedRunExit::Done(record) => {
            let config = record
                .current()
                .cloned()
                .expect("a completed proof-core record always has a current configuration");
            Ok(ProofRun {
                events: record.events(),
                step_events: record.step_events,
                steps: record.steps,
                config,
            })
        }
        RecordedRunExit::Stuck { error, .. } => Err(error),
        RecordedRunExit::Limit(_) => Err(ProofStepError::StepLimit),
    }
}

pub fn resource_safe(events: &[TraceEvent]) -> bool {
    validate_trace_safe(&Trace {
        events: events.to_vec(),
    })
}
