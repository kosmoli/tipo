use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct ResourceId(pub u64);

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct LoanId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TraceEvent {
    Allocate(ResourceId),
    Move(ResourceId),
    BorrowStart { resource: ResourceId, loan: LoanId },
    BorrowEnd { resource: ResourceId, loan: LoanId },
    ReadBorrow { resource: ResourceId, loan: LoanId },
    Delete(ResourceId),
    Drop(ResourceId),
    DoubleDelete(ResourceId),
    UseAfterFree(ResourceId),
    DeleteWhileBorrowed(ResourceId),
    DropWhileBorrowed(ResourceId),
    MoveWhileBorrowed(ResourceId),
    UseAfterMove(ResourceId),
    InvalidDelete(ResourceId),
    InvalidRead(ResourceId),
    UseAfterBorrowEnd { resource: ResourceId, loan: LoanId },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Trace {
    pub events: Vec<TraceEvent>,
}

impl Trace {
    pub fn push(&mut self, event: TraceEvent) {
        self.events.push(event);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraceValidationError {
    DuplicateAllocation(ResourceId),
    UnknownResource(ResourceId),
    DeletedResource(ResourceId),
    ActiveBorrow {
        resource: ResourceId,
        loan: LoanId,
    },
    UnknownLoan(LoanId),
    DuplicateLoan(LoanId),
    LoanResourceMismatch {
        loan: LoanId,
        expected: ResourceId,
        found: ResourceId,
    },
    ActiveLoanAtEnd(LoanId),
    ErrorEvent(TraceEvent),
}

impl fmt::Display for TraceValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TraceValidationError::DuplicateAllocation(id) => {
                write!(f, "duplicate allocation of {id:?}")
            }
            TraceValidationError::UnknownResource(id) => write!(f, "unknown resource {id:?}"),
            TraceValidationError::DeletedResource(id) => write!(f, "deleted resource {id:?}"),
            TraceValidationError::ActiveBorrow { resource, loan } => {
                write!(f, "active loan {loan:?} on resource {resource:?}")
            }
            TraceValidationError::UnknownLoan(id) => write!(f, "unknown loan {id:?}"),
            TraceValidationError::DuplicateLoan(id) => write!(f, "duplicate loan {id:?}"),
            TraceValidationError::LoanResourceMismatch {
                loan,
                expected,
                found,
            } => write!(f, "loan {loan:?} belongs to {expected:?}, not {found:?}"),
            TraceValidationError::ActiveLoanAtEnd(id) => {
                write!(f, "loan {id:?} still active at end of trace")
            }
            TraceValidationError::ErrorEvent(event) => write!(f, "error event {event:?}"),
        }
    }
}

impl std::error::Error for TraceValidationError {}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValidatedTrace {
    pub allocated: HashSet<ResourceId>,
    pub freed: HashSet<ResourceId>,
    pub active_loans: HashMap<LoanId, ResourceId>,
}

impl ValidatedTrace {
    pub fn live_resources(&self) -> HashSet<ResourceId> {
        self.allocated.difference(&self.freed).copied().collect()
    }
}

#[derive(Default)]
struct ValidationState {
    allocated: HashSet<ResourceId>,
    deleted: HashSet<ResourceId>,
    loans: HashMap<LoanId, ResourceId>,
    active_by_resource: HashMap<ResourceId, HashSet<LoanId>>,
    seen_loans: HashSet<LoanId>,
}

impl ValidationState {
    fn require_live(&self, resource: ResourceId) -> Result<(), TraceValidationError> {
        if !self.allocated.contains(&resource) {
            return Err(TraceValidationError::UnknownResource(resource));
        }
        if self.deleted.contains(&resource) {
            return Err(TraceValidationError::DeletedResource(resource));
        }
        Ok(())
    }

    fn require_no_active_loan(&self, resource: ResourceId) -> Result<(), TraceValidationError> {
        if let Some(loan) = self
            .active_by_resource
            .get(&resource)
            .and_then(|loans| loans.iter().next())
        {
            return Err(TraceValidationError::ActiveBorrow {
                resource,
                loan: *loan,
            });
        }
        Ok(())
    }

    fn require_loan(&self, resource: ResourceId, loan: LoanId) -> Result<(), TraceValidationError> {
        let Some(owner) = self.loans.get(&loan) else {
            return Err(TraceValidationError::UnknownLoan(loan));
        };
        if *owner != resource {
            return Err(TraceValidationError::LoanResourceMismatch {
                loan,
                expected: *owner,
                found: resource,
            });
        }
        self.require_live(resource)
    }
}

pub fn replay_trace(trace: &Trace) -> Result<ValidatedTrace, TraceValidationError> {
    let mut state = ValidationState::default();

    for event in &trace.events {
        match event {
            TraceEvent::Allocate(resource) => {
                if !state.allocated.insert(*resource) {
                    return Err(TraceValidationError::DuplicateAllocation(*resource));
                }
            }
            TraceEvent::Move(resource) => {
                state.require_live(*resource)?;
                state.require_no_active_loan(*resource)?;
            }
            TraceEvent::BorrowStart { resource, loan } => {
                state.require_live(*resource)?;
                if !state.seen_loans.insert(*loan) {
                    return Err(TraceValidationError::DuplicateLoan(*loan));
                }
                state.loans.insert(*loan, *resource);
                state
                    .active_by_resource
                    .entry(*resource)
                    .or_default()
                    .insert(*loan);
            }
            TraceEvent::BorrowEnd { resource, loan } => {
                state.require_loan(*resource, *loan)?;
                state.loans.remove(loan);
                if let Some(loans) = state.active_by_resource.get_mut(resource) {
                    loans.remove(loan);
                    if loans.is_empty() {
                        state.active_by_resource.remove(resource);
                    }
                }
            }
            TraceEvent::ReadBorrow { resource, loan } => {
                state.require_loan(*resource, *loan)?;
            }
            TraceEvent::Delete(resource) => {
                state.require_live(*resource)?;
                state.require_no_active_loan(*resource)?;
                state.deleted.insert(*resource);
            }
            TraceEvent::Drop(resource) => {
                state.require_live(*resource)?;
                state.require_no_active_loan(*resource)?;
                state.deleted.insert(*resource);
            }
            TraceEvent::DoubleDelete(_)
            | TraceEvent::UseAfterFree(_)
            | TraceEvent::DeleteWhileBorrowed(_)
            | TraceEvent::DropWhileBorrowed(_)
            | TraceEvent::MoveWhileBorrowed(_)
            | TraceEvent::UseAfterMove(_)
            | TraceEvent::InvalidDelete(_)
            | TraceEvent::InvalidRead(_)
            | TraceEvent::UseAfterBorrowEnd { .. } => {
                return Err(TraceValidationError::ErrorEvent(event.clone()));
            }
        }
    }

    if let Some(loan) = state.loans.keys().next() {
        return Err(TraceValidationError::ActiveLoanAtEnd(*loan));
    }
    Ok(ValidatedTrace {
        allocated: state.allocated,
        freed: state.deleted,
        active_loans: state.loans,
    })
}

pub fn validate_trace(trace: &Trace) -> Result<(), TraceValidationError> {
    replay_trace(trace).map(|_| ())
}

pub fn no_double_delete(trace: &Trace) -> bool {
    use std::collections::HashSet;
    let mut deleted = HashSet::new();
    for event in &trace.events {
        match event {
            TraceEvent::Delete(id) => {
                if !deleted.insert(*id) {
                    return false;
                }
            }
            TraceEvent::DoubleDelete(_) => return false,
            _ => {}
        }
    }
    true
}

pub fn resource_safe(trace: &Trace) -> bool {
    validate_trace(trace).is_ok()
}
