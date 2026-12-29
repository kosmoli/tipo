use std::fmt;

use serde::{Deserialize, Serialize};

use crate::proof_core::{
    has_type, step, ProofConfig, ProofCont, ProofExpr, ProofRun, ProofSlot, ProofState, ProofType,
    ProofTypeError, ProofValue,
};
use crate::proof_core_correspondence::{
    render_events, render_expr, render_state, render_type, render_value, ProofCoreError,
};
use crate::trace::TraceEvent;

pub const PROOF_CORE_CERTIFICATE_VERSION: u32 = 1;
pub const PROOF_CORE_CERTIFICATE_THEOREM: &str = "m226CertificateCorrect";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofCoreCommitment {
    pub expr: ProofExpr,
    pub result_type: ProofType,
    pub events: Vec<TraceEvent>,
    pub value: ProofValue,
    pub final_state: ProofState,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofRunRecord {
    pub steps: Vec<ProofConfig>,
    pub step_events: Vec<Vec<TraceEvent>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofCoreCertificate {
    pub version: u32,
    pub commitment: ProofCoreCommitment,
    pub run: ProofRunRecord,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofCoreCertificateReport {
    pub step_count: usize,
    pub event_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofCoreCertificateError {
    VersionMismatch {
        expected: u32,
        found: u32,
    },
    EmptyRun,
    ShapeMismatch {
        steps: usize,
        step_events: usize,
    },
    InitialConfiguration,
    TerminalConfiguration,
    Typing(ProofTypeError),
    UnsupportedEvent(TraceEvent),
    FlattenedEventsMismatch,
    StepMismatch {
        index: usize,
        error: Option<crate::proof_core::ProofStepError>,
    },
    Encoding(ProofCoreError),
    SourceMismatch,
    TheoremMismatch,
}

impl fmt::Display for ProofCoreCertificateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VersionMismatch { expected, found } => {
                write!(f, "proof-core certificate version mismatch: expected {expected}, found {found}")
            }
            Self::EmptyRun => write!(f, "proof-core certificate run is empty"),
            Self::ShapeMismatch { steps, step_events } => write!(
                f,
                "proof-core certificate shape mismatch: {steps} steps and {step_events} step-event lists"
            ),
            Self::InitialConfiguration => write!(f, "proof-core certificate initial configuration mismatch"),
            Self::TerminalConfiguration => write!(f, "proof-core certificate terminal configuration mismatch"),
            Self::Typing(error) => write!(f, "proof-core certificate typing error: {error}"),
            Self::UnsupportedEvent(event) => write!(f, "unsupported proof-core event: {event:?}"),
            Self::FlattenedEventsMismatch => write!(f, "proof-core certificate flattened events mismatch"),
            Self::StepMismatch { index, error } => {
                write!(f, "proof-core certificate step {index} mismatch: {error:?}")
            }
            Self::Encoding(error) => write!(f, "proof-core certificate encoding error: {error}"),
            Self::SourceMismatch => write!(f, "proof-core certificate source does not match canonical regeneration"),
            Self::TheoremMismatch => write!(f, "unexpected proof-core certificate theorem"),
        }
    }
}

impl std::error::Error for ProofCoreCertificateError {}

fn supported_event(event: &TraceEvent) -> bool {
    matches!(
        event,
        TraceEvent::Allocate(_)
            | TraceEvent::BorrowStart { .. }
            | TraceEvent::BorrowEnd { .. }
            | TraceEvent::ReadBorrow { .. }
            | TraceEvent::Delete(_)
            | TraceEvent::Drop(_)
    )
}

pub fn check_proof_core_certificate(
    certificate: &ProofCoreCertificate,
) -> Result<ProofCoreCertificateReport, ProofCoreCertificateError> {
    if certificate.version != PROOF_CORE_CERTIFICATE_VERSION {
        return Err(ProofCoreCertificateError::VersionMismatch {
            expected: PROOF_CORE_CERTIFICATE_VERSION,
            found: certificate.version,
        });
    }
    if certificate.run.steps.is_empty() {
        return Err(ProofCoreCertificateError::EmptyRun);
    }
    if certificate.run.steps.len() != certificate.run.step_events.len() + 1 {
        return Err(ProofCoreCertificateError::ShapeMismatch {
            steps: certificate.run.steps.len(),
            step_events: certificate.run.step_events.len(),
        });
    }
    has_type(
        &[],
        &certificate.commitment.expr,
        certificate.commitment.result_type,
    )
    .map_err(ProofCoreCertificateError::Typing)?;
    let initial = ProofConfig::Eval {
        ctx: Vec::new(),
        expr: certificate.commitment.expr.clone(),
        state: ProofState::initial(),
        kont: Vec::new(),
    };
    if certificate.run.steps[0] != initial {
        return Err(ProofCoreCertificateError::InitialConfiguration);
    }
    let terminal = ProofConfig::Done {
        ctx: Vec::new(),
        value: certificate.commitment.value.clone(),
        state: certificate.commitment.final_state.clone(),
        kont: Vec::new(),
    };
    if certificate.run.steps.last().unwrap() != &terminal {
        return Err(ProofCoreCertificateError::TerminalConfiguration);
    }
    for events in certificate
        .commitment
        .events
        .iter()
        .chain(certificate.run.step_events.iter().flatten())
    {
        if !supported_event(events) {
            return Err(ProofCoreCertificateError::UnsupportedEvent(events.clone()));
        }
    }
    let flattened: Vec<TraceEvent> = certificate
        .run
        .step_events
        .iter()
        .flatten()
        .cloned()
        .collect();
    if flattened != certificate.commitment.events {
        return Err(ProofCoreCertificateError::FlattenedEventsMismatch);
    }
    for (index, (before, events)) in certificate
        .run
        .steps
        .windows(2)
        .zip(certificate.run.step_events.iter())
        .enumerate()
    {
        let next = &before[1];
        let computed =
            step(&before[0]).map_err(|error| ProofCoreCertificateError::StepMismatch {
                index,
                error: Some(error),
            })?;
        if computed != (events.clone(), next.clone()) {
            return Err(ProofCoreCertificateError::StepMismatch { index, error: None });
        }
    }
    Ok(ProofCoreCertificateReport {
        step_count: certificate.run.step_events.len(),
        event_count: certificate.commitment.events.len(),
    })
}

pub fn proof_core_certificate_from_run(
    initial: &ProofConfig,
    result_type: ProofType,
    run: &ProofRun,
) -> Result<ProofCoreCertificate, ProofCoreCertificateError> {
    let (value, final_state) = match &run.config {
        ProofConfig::Done {
            ctx,
            value,
            state,
            kont,
        } if ctx.is_empty() && kont.is_empty() => (value.clone(), state.clone()),
        _ => return Err(ProofCoreCertificateError::TerminalConfiguration),
    };
    let certificate = ProofCoreCertificate {
        version: PROOF_CORE_CERTIFICATE_VERSION,
        commitment: ProofCoreCommitment {
            expr: match initial {
                ProofConfig::Eval { expr, .. } => expr.clone(),
                ProofConfig::Done { .. } => {
                    return Err(ProofCoreCertificateError::InitialConfiguration)
                }
            },
            result_type,
            events: run.events.clone(),
            value,
            final_state,
        },
        run: ProofRunRecord {
            steps: run.steps.clone(),
            step_events: run.step_events.clone(),
        },
    };
    check_proof_core_certificate(&certificate)?;
    Ok(certificate)
}

fn nat(value: u64) -> String {
    if value == 0 {
        "zero".into()
    } else {
        format!("(suc {})", nat(value - 1))
    }
}

fn render_bool(value: bool) -> &'static str {
    if value {
        "b-true"
    } else {
        "b-false"
    }
}

fn render_list(items: &[String]) -> String {
    match items.split_first() {
        None => "nil".into(),
        Some((head, [])) => format!("(cons {head} nil)"),
        Some((head, tail)) => format!("(cons {head} {})", render_list(tail)),
    }
}

fn render_slot(slot: &ProofSlot) -> String {
    match slot {
        ProofSlot::Unit => "ts-unit".into(),
        ProofSlot::Bool(value) => format!("(ts-bool {})", render_bool(*value)),
        ProofSlot::Int(value) => format!("(ts-int {})", nat(*value)),
        ProofSlot::Owned(resource) => format!("(ts-owned {})", nat(resource.0)),
        ProofSlot::BorrowedOwner(resource) => format!("(ts-borrowed-owner {})", nat(resource.0)),
        ProofSlot::Moved(resource) => format!("(ts-moved {})", nat(resource.0)),
        ProofSlot::Deleted(resource) => format!("(ts-deleted {})", nat(resource.0)),
        ProofSlot::Borrowed { resource, loan } => {
            format!("(ts-borrowed {} {})", nat(resource.0), nat(loan.0))
        }
    }
}

fn render_slots(slots: &[ProofSlot]) -> String {
    render_list(&slots.iter().map(render_slot).collect::<Vec<_>>())
}

fn render_cont(cont: &ProofCont) -> String {
    match cont {
        ProofCont::Let { ctx, ty, body } => format!(
            "(k-let {} {} {})",
            render_slots(ctx),
            render_type(*ty),
            render_expr(body)
        ),
        ProofCont::LetBody { ctx, ty, body } => format!(
            "(k-let-body {} {} {})",
            render_slots(ctx),
            render_type(*ty),
            render_expr(body)
        ),
        ProofCont::Begin { ctx, body } => {
            format!("(k-begin {} {})", render_slots(ctx), render_expr(body))
        }
        ProofCont::If {
            ctx,
            then_expr,
            else_expr,
        } => format!(
            "(k-if {} {} {})",
            render_slots(ctx),
            render_expr(then_expr),
            render_expr(else_expr)
        ),
        ProofCont::Borrow {
            outer,
            inner_outer,
            resource,
            loan,
        } => format!(
            "(k-borrow {} {} {} {})",
            render_slots(outer),
            render_slots(inner_outer),
            nat(resource.0),
            nat(loan.0)
        ),
    }
}

fn render_konts(kont: &[ProofCont]) -> String {
    render_list(&kont.iter().map(render_cont).collect::<Vec<_>>())
}

fn render_config(config: &ProofConfig) -> String {
    match config {
        ProofConfig::Eval {
            ctx,
            expr,
            state,
            kont,
        } => format!(
            "(tc-eval {} {} {} {})",
            render_slots(ctx),
            render_expr(expr),
            render_state(state),
            render_konts(kont)
        ),
        ProofConfig::Done {
            ctx,
            value,
            state,
            kont,
        } => format!(
            "(tc-done {} {} {} {})",
            render_slots(ctx),
            render_value(value),
            render_state(state),
            render_konts(kont)
        ),
    }
}

fn render_commitment(
    commitment: &ProofCoreCommitment,
) -> Result<String, ProofCoreCertificateError> {
    Ok(format!(
        "(mk-proof-core-commitment {} {} {} {} {})",
        render_expr(&commitment.expr),
        render_type(commitment.result_type),
        render_events(&commitment.events).map_err(|error| match error {
            ProofCoreError::UnsupportedEvent(event) =>
                ProofCoreCertificateError::UnsupportedEvent(event),
            other => ProofCoreCertificateError::Encoding(other),
        })?,
        render_value(&commitment.value),
        render_state(&commitment.final_state)
    ))
}

fn render_linked_run(record: &ProofRunRecord) -> Result<String, ProofCoreCertificateError> {
    fn go(
        steps: &[ProofConfig],
        step_events: &[Vec<TraceEvent>],
    ) -> Result<String, ProofCoreCertificateError> {
        match steps.split_first() {
            None => Err(ProofCoreCertificateError::EmptyRun),
            Some((before, [])) => {
                if !step_events.is_empty() {
                    return Err(ProofCoreCertificateError::ShapeMismatch {
                        steps: steps.len(),
                        step_events: step_events.len(),
                    });
                }
                Ok(format!("(tr-init {})", render_config(before)))
            }
            Some((before, after_rest)) => {
                let (events, rest_events) =
                    step_events
                        .split_first()
                        .ok_or(ProofCoreCertificateError::ShapeMismatch {
                            steps: steps.len(),
                            step_events: step_events.len(),
                        })?;
                let after = after_rest.first().unwrap();
                let tail = go(after_rest, rest_events)?;
                Ok(format!(
                    "(tr-cons {} {} {} {})",
                    render_config(before),
                    render_events(events).map_err(|error| match error {
                        ProofCoreError::UnsupportedEvent(event) => {
                            ProofCoreCertificateError::UnsupportedEvent(event)
                        }
                        other => ProofCoreCertificateError::Encoding(other),
                    })?,
                    render_config(after),
                    tail
                ))
            }
        }
    }
    go(&record.steps, &record.step_events)
}

fn render_run_record(record: &ProofRunRecord) -> Result<String, ProofCoreCertificateError> {
    let steps = render_list(&record.steps.iter().map(render_config).collect::<Vec<_>>());
    let step_events = render_list(
        &record
            .step_events
            .iter()
            .map(|events| {
                render_events(events).map_err(|error| match error {
                    ProofCoreError::UnsupportedEvent(event) => {
                        ProofCoreCertificateError::UnsupportedEvent(event)
                    }
                    other => ProofCoreCertificateError::Encoding(other),
                })
            })
            .collect::<Result<Vec<_>, _>>()?,
    );
    Ok(format!("(mk-r-proof-run-record {steps} {step_events})"))
}

pub fn emit_proof_core_certificate_source(
    base: &str,
    certificate: &ProofCoreCertificate,
) -> Result<String, ProofCoreCertificateError> {
    check_proof_core_certificate(certificate)?;
    let commitment = render_commitment(&certificate.commitment)?;
    let run_record = render_run_record(&certificate.run)?;
    let linked_run = render_linked_run(&certificate.run)?;
    let mut source = String::new();
    source.push_str(base);
    source.push_str("\n-- M2.26 canonical Rust-shaped proof-core certificate.\n");
    source.push_str("abbrev m226RustCommitment : RProofCoreCommitment\n");
    source.push_str(&format!(
        "m226RustCommitment =\n  (mk-r-proof-core-commitment {} {} {} {} {})\n",
        render_expr(&certificate.commitment.expr),
        render_type(certificate.commitment.result_type),
        render_events(&certificate.commitment.events).map_err(|error| match error {
            ProofCoreError::UnsupportedEvent(event) =>
                ProofCoreCertificateError::UnsupportedEvent(event),
            other => ProofCoreCertificateError::Encoding(other),
        })?,
        render_value(&certificate.commitment.value),
        render_state(&certificate.commitment.final_state)
    ));
    source.push_str("abbrev m226RustRun : RProofRunRecord\n");
    source.push_str(&format!("m226RustRun = {run_record}\n"));
    source.push_str("abbrev m226ProofCoreCommitment : ProofCoreCommitment\n");
    source.push_str(&format!("m226ProofCoreCommitment = {commitment}\n"));
    source.push_str("abbrev m226RustCertificate : RProofCoreCertificate\n");
    source.push_str(
        "m226RustCertificate =\n  (mk-r-proof-core-certificate (suc zero) m226RustCommitment m226RustRun)\n",
    );
    source.push_str("abbrev m226LinkedRun : TRunRecord\n");
    source.push_str(&format!("m226LinkedRun = {linked_run}\n"));
    source.push_str("m226GeneratedCertificateChecked :\n");
    source
        .push_str("  Id (TOption ProofCoreCertificate) (rCheckCertificate m226RustCertificate)\n");
    source.push_str(
        "    (to-some (mk-proof-core-certificate m226ProofCoreCommitment m226LinkedRun))\n",
    );
    source.push_str(
        "unfolding rCheckCertificate rCertificateToAnTT rVersionedCertificateToAnTT rRecordToRun\n\
         \x20 rCheckTransitionsB rFlattenEvents tStepMatchesB tStepResultMatchesB tStepF\n\
         \x20 tInferCertB tOptionTypeEqB tInfer tConfigEqB tRunInitial tRunCurrent tRunEvents\n\
         \x20 pcInitial pcTerminal tSlotsEqB tExprEqB tStateEqB tNatEqB tNatListEqB\n\
         \x20 tLoansEqB tLoanEqB tContEqB tContsEqB tEventsEqB tEventEqB tValueEqB pcValue pcFinal\n\
         \x20 append pcEvents rCheckGateB tAndB rExpr tTypeEqB rResult rInitialMatchesB\n\
         \x20 rHeadMatchesB rHeadConfig rSteps pcExpr rCurrentMatchesB rLastConfig rValue rFinal\n\
         \x20 rStepEvents rEvents tOptionBind eqDec eqDecSuc rStepsTail rStepEventsTail\n\
         \x20 tTypeBoolCase tLetBindingF tBindingAt tOwnableB tBorrowedB tBorrowStartF\n\
         \x20 tBorrowReturnCtxF tBorrowReturnSlotF tBorrowSlotF tReadF tReadSlotF tReadableB\n\
         \x20 tWithBorrowF tReturnBeginF tLetBodyCtxF tLetReturnF tLetCleanSlotF\n\
         \x20 tDropResourceF tDeleteF tDeleteSlotF tDiscardValueF tValueSlotF tSlotAt\n\
         \x20 tSetAt tVarF tVarSlotF tStepBoolCase tStepOptionBindErr tValueType tSameHandleB\n\
         \x20 tLiveB tLoanActiveB tNoActiveLoanB tNotB tOrB tDuplicateAllocB tDuplicateLoanB\n\
         \x20 removeLoanId removeLoanIdCons memB memBCons eqSucInj tContReturnF tSlotEqB tOwnedB\n",
    );
    source.push_str("m226GeneratedCertificateChecked = Prim.refl\n");
    source.push_str("m226CertificateCorrect :\n");
    source.push_str(&format!(
        "  CommittedProofCoreSafety m226ProofCoreCommitment {} {} {} {} {}\n",
        render_expr(&certificate.commitment.expr),
        render_type(certificate.commitment.result_type),
        render_events(&certificate.commitment.events).map_err(|error| match error {
            ProofCoreError::UnsupportedEvent(event) =>
                ProofCoreCertificateError::UnsupportedEvent(event),
            other => ProofCoreCertificateError::Encoding(other),
        })?,
        render_value(&certificate.commitment.value),
        render_state(&certificate.commitment.final_state)
    ));
    source.push_str(
        "m226CertificateCorrect = rCheckCertificateCommittedSound m226GeneratedCertificateChecked\n",
    );
    Ok(source)
}

pub fn check_proof_core_certificate_source(
    base: &str,
    certificate: &ProofCoreCertificate,
    theorem: &str,
    proof: &str,
) -> Result<ProofCoreCertificateReport, ProofCoreCertificateError> {
    if theorem != PROOF_CORE_CERTIFICATE_THEOREM {
        return Err(ProofCoreCertificateError::TheoremMismatch);
    }
    let expected = emit_proof_core_certificate_source(base, certificate)?;
    if proof != expected {
        return Err(ProofCoreCertificateError::SourceMismatch);
    }
    check_proof_core_certificate(certificate)
}
