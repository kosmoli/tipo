use tipo_core::proof_core::{
    ProofBinding, ProofConfig, ProofCont, ProofExpr, ProofLoan, ProofRun, ProofRunRecord,
    ProofRunResult, ProofSlot, ProofState, ProofStepError, ProofType, ProofTypeError, ProofValue,
};
use tipo_core::{LoanId, ResourceId, TraceEvent};

fn lookup_binding(bindings: &[ProofBinding], index: usize) -> Result<ProofBinding, ProofTypeError> {
    bindings
        .get(index)
        .copied()
        .ok_or(ProofTypeError::UnboundVariable(index))
}

fn binding_type(binding: ProofBinding) -> ProofType {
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

fn let_binding(ty: ProofType) -> Result<ProofBinding, ProofTypeError> {
    match ty {
        ProofType::Unit => Ok(ProofBinding::Unit),
        ProofType::Bool => Ok(ProofBinding::Bool),
        ProofType::Int => Ok(ProofBinding::Int),
        ProofType::Handle => Ok(ProofBinding::Owned),
        ProofType::Ref => Err(ProofTypeError::BorrowEscape),
    }
}

fn ownable(binding: ProofBinding) -> bool {
    matches!(binding, ProofBinding::Owned | ProofBinding::BorrowedOwner)
}

pub fn oracle_infer(
    bindings: &[ProofBinding],
    expr: &ProofExpr,
) -> Result<ProofType, ProofTypeError> {
    match expr {
        ProofExpr::Unit => Ok(ProofType::Unit),
        ProofExpr::Bool(_) => Ok(ProofType::Bool),
        ProofExpr::Int(_) => Ok(ProofType::Int),
        ProofExpr::NewHandle => Ok(ProofType::Handle),
        ProofExpr::Var(index) => {
            let binding = lookup_binding(bindings, *index)?;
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
            let found = oracle_infer(bindings, value)?;
            if found != *ty {
                return Err(ProofTypeError::TypeMismatch {
                    expected: *ty,
                    found,
                });
            }
            let binding = let_binding(*ty)?;
            let mut body_bindings = vec![binding];
            body_bindings.extend_from_slice(bindings);
            oracle_infer(&body_bindings, body)
        }
        ProofExpr::Begin(first, second) => {
            oracle_infer(bindings, first)?;
            oracle_infer(bindings, second)
        }
        ProofExpr::If(cond, then_expr, else_expr) => {
            let cond_ty = oracle_infer(bindings, cond)?;
            if cond_ty != ProofType::Bool {
                return Err(ProofTypeError::TypeMismatch {
                    expected: ProofType::Bool,
                    found: cond_ty,
                });
            }
            let then_ty = oracle_infer(bindings, then_expr)?;
            let else_ty = oracle_infer(bindings, else_expr)?;
            if then_ty != else_ty {
                return Err(ProofTypeError::TypeMismatch {
                    expected: then_ty,
                    found: else_ty,
                });
            }
            Ok(then_ty)
        }
        ProofExpr::Move(index) | ProofExpr::Delete(index) => {
            if lookup_binding(bindings, *index)? != ProofBinding::Owned {
                return Err(ProofTypeError::ExpectedOwned(*index));
            }
            Ok(match expr {
                ProofExpr::Move(_) => ProofType::Handle,
                ProofExpr::Delete(_) => ProofType::Unit,
                _ => unreachable!(),
            })
        }
        ProofExpr::WithBorrow { owner, body } => {
            if !ownable(lookup_binding(bindings, *owner)?) {
                return Err(ProofTypeError::ExpectedOwned(*owner));
            }
            let mut body_bindings = bindings.to_vec();
            body_bindings[*owner] = ProofBinding::BorrowedOwner;
            body_bindings.insert(0, ProofBinding::Borrowed);
            let found = oracle_infer(&body_bindings, body)?;
            if found == ProofType::Ref {
                Err(ProofTypeError::BorrowEscape)
            } else {
                Ok(found)
            }
        }
        ProofExpr::Read(index) => {
            if lookup_binding(bindings, *index)? != ProofBinding::Borrowed {
                return Err(ProofTypeError::ExpectedBorrow(*index));
            }
            Ok(ProofType::Unit)
        }
    }
}

pub fn oracle_has_type(
    bindings: &[ProofBinding],
    expr: &ProofExpr,
    expected: ProofType,
) -> Result<(), ProofTypeError> {
    let found = oracle_infer(bindings, expr)?;
    if found == expected {
        Ok(())
    } else {
        Err(ProofTypeError::TypeMismatch { expected, found })
    }
}

fn lookup_slot(ctx: &[ProofSlot], index: usize) -> Result<&ProofSlot, ProofStepError> {
    ctx.get(index).ok_or(ProofStepError::UnboundVariable(index))
}

fn set_slot(ctx: &[ProofSlot], index: usize, slot: ProofSlot) -> Vec<ProofSlot> {
    let mut updated = ctx.to_vec();
    if let Some(target) = updated.get_mut(index) {
        *target = slot;
    }
    updated
}

fn value_type(value: &ProofValue) -> ProofType {
    match value {
        ProofValue::Unit => ProofType::Unit,
        ProofValue::Bool(_) => ProofType::Bool,
        ProofValue::Int(_) => ProofType::Int,
        ProofValue::Handle(_) => ProofType::Handle,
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

fn ownable_resource(slot: &ProofSlot) -> Result<ResourceId, ProofStepError> {
    match slot {
        ProofSlot::Owned(resource) | ProofSlot::BorrowedOwner(resource) => Ok(*resource),
        _ => Err(ProofStepError::ExpectedOwned(0)),
    }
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

fn live(state: &ProofState, resource: ResourceId) -> bool {
    state.allocated.contains(&resource) && !state.deleted.contains(&resource)
}

fn no_active_loan(state: &ProofState, resource: ResourceId) -> bool {
    !state.active.iter().any(|loan| loan.resource == resource)
}

fn loan_active(state: &ProofState, loan: LoanId) -> bool {
    state.active.iter().any(|active| active.loan == loan)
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
    if !live(state, resource) {
        return Err(ProofStepError::DeadResource(resource));
    }
    if !no_active_loan(state, resource) {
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

pub fn oracle_step(config: &ProofConfig) -> Result<(Vec<TraceEvent>, ProofConfig), ProofStepError> {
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
                let value = slot_value(lookup_slot(ctx, *index)?)?;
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
                let ProofSlot::Owned(resource) = lookup_slot(ctx, *index)? else {
                    return Err(ProofStepError::ExpectedOwned(*index));
                };
                if !live(state, *resource) {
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
                let ProofSlot::Owned(resource) = lookup_slot(ctx, *index)? else {
                    return Err(ProofStepError::ExpectedOwned(*index));
                };
                if !live(state, *resource) {
                    return Err(ProofStepError::DeadResource(*resource));
                }
                if !no_active_loan(state, *resource) {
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
                let resource = ownable_resource(lookup_slot(ctx, *owner)?)?;
                if !live(state, resource) {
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
                let ProofSlot::Borrowed { resource, loan } = lookup_slot(ctx, *index)? else {
                    return Err(ProofStepError::ExpectedBorrow(*index));
                };
                if !live(state, *resource) {
                    return Err(ProofStepError::DeadResource(*resource));
                }
                if !loan_active(state, *loan) {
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
                    if !loan_active(state, *loan) {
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

pub fn oracle_run(config: ProofConfig) -> Result<ProofRun, ProofStepError> {
    let mut config = config;
    let mut events = Vec::new();
    let mut step_events = Vec::new();
    let mut steps = vec![config.clone()];
    for _ in 0..1024 {
        if matches!(&config, ProofConfig::Done { kont, .. } if kont.is_empty()) {
            return Ok(ProofRun {
                events,
                step_events,
                steps,
                config,
            });
        }
        let (events_for_step, next) = oracle_step(&config)?;
        events.extend(events_for_step.iter().cloned());
        step_events.push(events_for_step);
        config = next;
        steps.push(config.clone());
    }
    Err(ProofStepError::StepLimit)
}

#[allow(dead_code)]
pub fn oracle_run_f(fuel: usize, config: ProofConfig) -> ProofRunResult {
    let mut config = config;
    let mut record = ProofRunRecord {
        steps: vec![config.clone()],
        step_events: Vec::new(),
    };
    for _ in 0..fuel {
        if matches!(&config, ProofConfig::Done { kont, .. } if kont.is_empty()) {
            return ProofRunResult::Done(record);
        }
        let (events, next) = match oracle_step(&config) {
            Ok(step) => step,
            Err(_) => return ProofRunResult::Stuck(record),
        };
        record.step_events.push(events);
        config = next;
        record.steps.push(config.clone());
    }
    ProofRunResult::Limit(record)
}
