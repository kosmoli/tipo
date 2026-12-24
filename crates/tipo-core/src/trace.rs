#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResourceId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LoanId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraceEvent {
    Allocate(ResourceId),
    Move(ResourceId),
    BorrowStart { resource: ResourceId, loan: LoanId },
    BorrowEnd { resource: ResourceId, loan: LoanId },
    ReadBorrow { resource: ResourceId, loan: LoanId },
    Delete(ResourceId),
    DoubleDelete(ResourceId),
    UseAfterFree(ResourceId),
    DeleteWhileBorrowed(ResourceId),
    MoveWhileBorrowed(ResourceId),
    UseAfterMove(ResourceId),
    InvalidDelete(ResourceId),
    InvalidRead(ResourceId),
    UseAfterBorrowEnd { resource: ResourceId, loan: LoanId },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    pub events: Vec<TraceEvent>,
}

impl Trace {
    pub fn push(&mut self, event: TraceEvent) {
        self.events.push(event);
    }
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
    no_double_delete(trace)
        && !trace.events.iter().any(|event| {
            matches!(
                event,
                TraceEvent::DoubleDelete(_)
                    | TraceEvent::UseAfterFree(_)
                    | TraceEvent::DeleteWhileBorrowed(_)
                    | TraceEvent::MoveWhileBorrowed(_)
                    | TraceEvent::UseAfterMove(_)
                    | TraceEvent::InvalidDelete(_)
                    | TraceEvent::InvalidRead(_)
                    | TraceEvent::UseAfterBorrowEnd { .. }
            )
        })
}
