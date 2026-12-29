use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use tipo_core::proof_core::{
    has_type as proof_core_has_type, run as run_proof_core, ProofConfig, ProofRun, ProofState,
};
use tipo_core::proof_core_certificate::{
    check_proof_core_certificate_source, emit_proof_core_certificate_source,
    proof_core_certificate_from_run, PROOF_CORE_CERTIFICATE_THEOREM,
};
use tipo_core::proof_core_correspondence::{
    check_proof_core_source, emit_proof_core_proof, encode_proof_core_run, ProofCoreRequest,
};
use tipo_core::proof_core_receipt::{
    generate_proof_core_certificate_receipt, verify_proof_core_certificate_receipt,
};
use tipo_core::{
    check, check_antt_proof, check_certificate, check_certificate_resolved,
    check_certificate_with_antt, check_certificate_with_correspondence, check_contract,
    check_module, check_module_certificate, check_module_correspondence_source, check_resolved,
    check_resolved_expected, check_typed_proof_core_source, emit_borrow_correspondence_proof,
    emit_borrow_lowering_proof, emit_correspondence_proof, emit_module_correspondence_source,
    emit_typed_proof_core_source, encode_borrow_correspondence, encode_borrow_lowering,
    encode_correspondence, eval, eval_module, eval_typed, eval_typed_module, find_project_root,
    forge_certificate, generate_certificate, generate_certificate_resolved,
    generate_certificate_with_antt, generate_certificate_with_correspondence,
    generate_module_certificate, no_double_delete, parse_contract, parse_module,
    parse_module_contract, parse_program, resolve, resolve_module, resource_safe,
    validate_execution, verify_erasure, verify_erasure_resolved, verify_erasure_with_antt,
    verify_erasure_with_correspondence, verify_module_erasure, AnttConfig, AuthorityBundle,
    Certificate, Env, EvalOutcome, Forgery, ModuleCertificate, ResolvedExpr, Type,
    ANTT_EXPECTED_COMMIT, BORROW_CORRESPONDENCE_THEOREM, BORROW_LOWERING_THEOREM,
    CORRESPONDENCE_THEOREM, MODULE_CORRESPONDENCE_THEOREM,
};

fn read_input(path: Option<&str>) -> Result<String, String> {
    match path {
        Some(path) => fs::read_to_string(path).map_err(|error| format!("{path}: {error}")),
        None => {
            let mut input = String::new();
            io::stdin()
                .read_to_string(&mut input)
                .map_err(|error| format!("stdin: {error}"))?;
            Ok(input)
        }
    }
}

fn print_outcome(outcome: &EvalOutcome) {
    for event in &outcome.trace.events {
        println!("{event:?}");
    }
    println!("result={:?}", outcome.result);
    println!("no_double_delete={}", no_double_delete(&outcome.trace));
    println!("resource_safe={}", resource_safe(&outcome.trace));
}

fn raw_execute(outcome: EvalOutcome) -> Result<(), String> {
    print_outcome(&outcome);
    Ok(())
}

fn checked_execute(outcome: EvalOutcome, ty: &Type) -> Result<(), String> {
    print_outcome(&outcome);
    let replayed = validate_execution(&outcome, ty)?;
    println!("runtime_type_safe=true");
    println!("trace_replay_consistent=true");
    println!("terminal_resources_match=true");
    println!("replayed_live_resources={:?}", replayed.live_resources());
    Ok(())
}

fn flag_value(args: &[String], flag: &str) -> Result<String, String> {
    let index = args
        .iter()
        .position(|arg| arg == flag)
        .ok_or_else(|| format!("missing {flag}"))?;
    args.get(index + 1)
        .cloned()
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn parse_forgery(input: &str) -> Result<Forgery, String> {
    match input {
        "omit-drop" => Ok(Forgery::OmitDrop),
        "tamper-lowering" => Ok(Forgery::TamperLowering),
        "forged-coverage" => Ok(Forgery::ForgedCoverageDigest),
        "wrong-env" => Ok(Forgery::WrongEnv),
        "missing-obligation" => Ok(Forgery::MissingObligation),
        _ => Err(format!("unknown forgery kind: {input}")),
    }
}

fn antt_config_from_env() -> AnttConfig {
    let mut config = AnttConfig::new(env::var("ANTT_BIN").unwrap_or_else(|_| "antt".into()));
    if let Ok(source_path) = env::var("ANTT_SOURCE") {
        if !source_path.trim().is_empty() {
            config.source = Some(source_path.into());
            config.expected_commit = Some(ANTT_EXPECTED_COMMIT.into());
        }
    }
    config
}

fn authority_from_env() -> Result<AuthorityBundle, String> {
    let current = env::current_dir().map_err(|error| error.to_string())?;
    let root = find_project_root(&current).map_err(|error| error.to_string())?;
    AuthorityBundle::resolve(&root, &antt_config_from_env()).map_err(|error| error.to_string())
}

fn authority_env_from_env() -> Result<Env, String> {
    Ok(authority_from_env()?.commitment())
}

fn proof_core_request_from_path(path: &str) -> Result<ProofCoreRequest, String> {
    let input = read_input(Some(path))?;
    serde_json::from_str(&input)
        .map_err(|error| format!("invalid proof-core request JSON: {error}"))
}

fn execute_proof_core_request(
    request: &ProofCoreRequest,
) -> Result<(ProofConfig, ProofRun), String> {
    let initial = ProofConfig::Eval {
        ctx: Vec::new(),
        expr: request.expr.clone(),
        state: ProofState::initial(),
        kont: Vec::new(),
    };
    proof_core_has_type(&[], &request.expr, request.result_type)
        .map_err(|error| format!("proof-core typing failed: {error}"))?;
    let executed = run_proof_core(initial.clone()).map_err(|error| error.to_string())?;
    Ok((initial, executed))
}

fn resolved_function_from_module(path: &str) -> Result<(ResolvedExpr, Type), String> {
    let input = read_input(Some(path))?;
    let module = parse_module(&input)?;
    let typed = check_module(&module).map_err(|error| error.to_string())?;
    if typed.declarations.len() != 1 {
        return Err("quantified function contracts require exactly one module declaration".into());
    }
    let expected = typed.declarations[0].ty.clone();
    let resolved = resolve_module(&module).map_err(|error| error.to_string())?;
    Ok((
        resolved.declarations.into_iter().next().unwrap().value,
        expected,
    ))
}

fn antt_binding_from_args(args: &[String]) -> Result<Option<(AnttConfig, String, String)>, String> {
    let proof = args
        .iter()
        .position(|arg| arg == "--antt-proof")
        .map(|index| {
            args.get(index + 1)
                .cloned()
                .ok_or_else(|| "missing value for --antt-proof".to_string())
        })
        .transpose()?;
    let theorem = args
        .iter()
        .position(|arg| arg == "--theorem")
        .map(|index| {
            args.get(index + 1)
                .cloned()
                .ok_or_else(|| "missing value for --theorem".to_string())
        })
        .transpose()?;
    match (proof, theorem) {
        (None, None) => Ok(None),
        (Some(path), Some(theorem)) => {
            let source = read_input(Some(&path))?;
            Ok(Some((antt_config_from_env(), source, theorem)))
        }
        _ => Err("--antt-proof and --theorem must be supplied together".into()),
    }
}

fn correspondence_base_from_args(args: &[String]) -> Result<Option<(String, String)>, String> {
    if !args.iter().any(|arg| arg == "--correspondence") {
        return Ok(None);
    }
    if args.iter().any(|arg| arg == "--antt-proof") {
        return Err("--correspondence cannot be combined with --antt-proof".into());
    }
    let base_path = flag_value(args, "--base-proof")?;
    let theorem = flag_value(args, "--theorem")?;
    if theorem != CORRESPONDENCE_THEOREM
        && theorem != BORROW_CORRESPONDENCE_THEOREM
        && theorem != BORROW_LOWERING_THEOREM
    {
        return Err(format!(
            "expected theorem {CORRESPONDENCE_THEOREM}, {BORROW_CORRESPONDENCE_THEOREM}, or {BORROW_LOWERING_THEOREM}"
        ));
    }
    Ok(Some((read_input(Some(&base_path))?, theorem)))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        return Err(
            "usage: tipo <check|run|run-raw|check-module|run-module|run-raw-module|authority|certify|verify|verify-erasure|certify-function|verify-function|verify-function-erasure|certify-module|verify-module|verify-module-erasure|emit-typed-proof-core-proof|check-typed-proof-core|emit-module-correspondence-proof|check-module-correspondence|forge|check-antt|emit-correspondence-proof|emit-borrow-correspondence-proof|emit-borrow-lowering-proof|emit-proof-core-proof|check-proof-core|emit-proof-core-certificate|check-proof-core-certificate|emit-proof-core-receipt|check-proof-core-receipt> [args]".into(),
        );
    }
    let mode = args[0].as_str();

    if mode == "authority" {
        let bundle = authority_from_env()?;
        println!(
            "{}",
            serde_json::to_string_pretty(&bundle).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if mode == "check-antt" {
        let path = args
            .get(1)
            .ok_or_else(|| "missing proof file".to_string())?;
        let theorem = args
            .get(2)
            .ok_or_else(|| "missing theorem name".to_string())?;
        let source = read_input(Some(path))?;
        let receipt = check_antt_proof(&antt_config_from_env(), &source, theorem)
            .map_err(|error| error.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&receipt).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if mode == "emit-proof-core-proof" {
        let request_path = args
            .get(1)
            .ok_or_else(|| "missing proof-core request file".to_string())?;
        let base_path = args
            .get(2)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let request = proof_core_request_from_path(request_path)?;
        let base_proof = read_input(Some(base_path))?;
        let (initial, executed) = execute_proof_core_request(&request)?;
        let manifest = encode_proof_core_run(&initial, request.result_type, &executed)
            .map_err(|error| error.to_string())?;
        print!("{}", emit_proof_core_proof(&base_proof, &manifest));
        return Ok(());
    }

    if mode == "check-proof-core" {
        let request_path = args
            .get(1)
            .ok_or_else(|| "missing proof-core request file".to_string())?;
        let proof_path = args
            .get(2)
            .ok_or_else(|| "missing proof file".to_string())?;
        let base_path = args
            .get(3)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let theorem = args
            .get(4)
            .ok_or_else(|| "missing theorem name".to_string())?;
        let request = proof_core_request_from_path(request_path)?;
        let proof_source = read_input(Some(proof_path))?;
        let base_proof = read_input(Some(base_path))?;
        let (initial, executed) = execute_proof_core_request(&request)?;
        check_proof_core_source(
            &initial,
            request.result_type,
            &executed,
            &base_proof,
            theorem,
            &proof_source,
        )
        .map_err(|error| format!("proof-core canonical regeneration failed: {error}"))?;
        let receipt = check_antt_proof(&antt_config_from_env(), &proof_source, theorem)
            .map_err(|error| error.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&receipt).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if mode == "emit-proof-core-certificate" {
        let request_path = args
            .get(1)
            .ok_or_else(|| "missing proof-core request file".to_string())?;
        let base_path = args
            .get(2)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let request = proof_core_request_from_path(request_path)?;
        let base_proof = read_input(Some(base_path))?;
        let (initial, executed) = execute_proof_core_request(&request)?;
        let certificate = proof_core_certificate_from_run(&initial, request.result_type, &executed)
            .map_err(|error| error.to_string())?;
        print!(
            "{}",
            emit_proof_core_certificate_source(&base_proof, &certificate)
                .map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if mode == "check-proof-core-certificate" {
        let request_path = args
            .get(1)
            .ok_or_else(|| "missing proof-core request file".to_string())?;
        let proof_path = args
            .get(2)
            .ok_or_else(|| "missing proof file".to_string())?;
        let base_path = args
            .get(3)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let theorem = args
            .get(4)
            .cloned()
            .unwrap_or_else(|| PROOF_CORE_CERTIFICATE_THEOREM.to_string());
        let request = proof_core_request_from_path(request_path)?;
        let proof_source = read_input(Some(proof_path))?;
        let base_proof = read_input(Some(base_path))?;
        let (initial, executed) = execute_proof_core_request(&request)?;
        let certificate = proof_core_certificate_from_run(&initial, request.result_type, &executed)
            .map_err(|error| error.to_string())?;
        check_proof_core_certificate_source(&base_proof, &certificate, &theorem, &proof_source)
            .map_err(|error| {
                format!("proof-core certificate canonical regeneration failed: {error}")
            })?;
        let receipt = check_antt_proof(&antt_config_from_env(), &proof_source, &theorem)
            .map_err(|error| error.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&receipt).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if mode == "emit-proof-core-receipt" {
        let request_path = args
            .get(1)
            .ok_or_else(|| "missing proof-core request file".to_string())?;
        let base_path = args
            .get(2)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let request = proof_core_request_from_path(request_path)?;
        let base_proof = read_input(Some(base_path))?;
        let (initial, executed) = execute_proof_core_request(&request)?;
        let certificate = proof_core_certificate_from_run(&initial, request.result_type, &executed)
            .map_err(|error| error.to_string())?;
        let binding = generate_proof_core_certificate_receipt(
            &base_proof,
            &certificate,
            &antt_config_from_env(),
        )
        .map_err(|error| error.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&binding).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if mode == "check-proof-core-receipt" {
        let request_path = args
            .get(1)
            .ok_or_else(|| "missing proof-core request file".to_string())?;
        let base_path = args
            .get(2)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let receipt_path = args
            .get(3)
            .ok_or_else(|| "missing proof-core receipt file".to_string())?;
        let request = proof_core_request_from_path(request_path)?;
        let base_proof = read_input(Some(base_path))?;
        let binding: tipo_core::proof_core_receipt::ProofCoreCertificateReceipt =
            serde_json::from_slice(&read_input(Some(receipt_path))?.into_bytes())
                .map_err(|error| format!("invalid proof-core receipt: {error}"))?;
        let (initial, executed) = execute_proof_core_request(&request)?;
        let certificate = proof_core_certificate_from_run(&initial, request.result_type, &executed)
            .map_err(|error| error.to_string())?;
        if binding.certificate != certificate {
            return Err("proof-core receipt certificate does not match request".into());
        }
        verify_proof_core_certificate_receipt(&base_proof, &binding, &antt_config_from_env())
            .map_err(|error| format!("proof-core receipt verification failed: {error}"))?;
        println!(
            "{}",
            serde_json::to_string_pretty(&binding.receipt).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if mode == "emit-correspondence-proof" {
        let source = args
            .get(1)
            .ok_or_else(|| "missing source file".to_string())?;
        let contract_path = args
            .get(2)
            .ok_or_else(|| "missing contract file".to_string())?;
        let base_path = args
            .get(3)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let input = read_input(Some(source))?;
        let contract_input = read_input(Some(contract_path))?;
        let base_proof = read_input(Some(base_path))?;
        let program = parse_program(&input)?;
        let resolved = resolve(&program).map_err(|error| error.to_string())?;
        let typed = check_resolved(&resolved).map_err(|error| error.to_string())?;
        let contract = parse_contract(&contract_input).map_err(|error| error.to_string())?;
        let manifest =
            encode_correspondence(&typed, &contract).map_err(|error| error.to_string())?;
        print!("{}", emit_correspondence_proof(&base_proof, &manifest));
        return Ok(());
    }

    if mode == "emit-borrow-correspondence-proof" {
        let source = args
            .get(1)
            .ok_or_else(|| "missing source file".to_string())?;
        let contract_path = args
            .get(2)
            .ok_or_else(|| "missing contract file".to_string())?;
        let base_path = args
            .get(3)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let input = read_input(Some(source))?;
        let contract_input = read_input(Some(contract_path))?;
        let base_proof = read_input(Some(base_path))?;
        let program = parse_program(&input)?;
        let resolved = resolve(&program).map_err(|error| error.to_string())?;
        let typed = check_resolved(&resolved).map_err(|error| error.to_string())?;
        let contract = parse_contract(&contract_input).map_err(|error| error.to_string())?;
        let manifest =
            encode_borrow_correspondence(&typed, &contract).map_err(|error| error.to_string())?;
        print!(
            "{}",
            emit_borrow_correspondence_proof(&base_proof, &manifest)
        );
        return Ok(());
    }

    if mode == "emit-borrow-lowering-proof" {
        let source = args
            .get(1)
            .ok_or_else(|| "missing source file".to_string())?;
        let contract_path = args
            .get(2)
            .ok_or_else(|| "missing contract file".to_string())?;
        let base_path = args
            .get(3)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let input = read_input(Some(source))?;
        let contract_input = read_input(Some(contract_path))?;
        let base_proof = read_input(Some(base_path))?;
        let program = parse_program(&input)?;
        let resolved = resolve(&program).map_err(|error| error.to_string())?;
        let typed = check_resolved(&resolved).map_err(|error| error.to_string())?;
        let contract = parse_contract(&contract_input).map_err(|error| error.to_string())?;
        let manifest =
            encode_borrow_lowering(&typed, &contract).map_err(|error| error.to_string())?;
        print!("{}", emit_borrow_lowering_proof(&base_proof, &manifest));
        return Ok(());
    }

    if matches!(
        mode,
        "emit-typed-proof-core-proof" | "check-typed-proof-core"
    ) {
        let program_path = args
            .get(1)
            .ok_or_else(|| "missing program file".to_string())?;
        let base_path = args
            .get(2)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let input = read_input(Some(program_path))?;
        let program = parse_program(&input)?;
        let resolved = resolve(&program).map_err(|error| error.to_string())?;
        let typed = check_resolved(&resolved).map_err(|error| error.to_string())?;
        let base = read_input(Some(base_path))?;
        if mode == "emit-typed-proof-core-proof" {
            let source =
                emit_typed_proof_core_source(&base, &typed).map_err(|error| error.to_string())?;
            print!("{source}");
            return Ok(());
        }
        let proof_path = args
            .get(3)
            .ok_or_else(|| "missing proof file".to_string())?;
        let proof = read_input(Some(proof_path))?;
        check_typed_proof_core_source(
            &base,
            &typed,
            tipo_core::proof_core_correspondence::PROOF_CORE_THEOREM,
            &proof,
        )
        .map_err(|error| error.to_string())?;
        println!("{{\"theorem\":\"tipoProofRunCorrect\",\"canonical\":true}}");
        return Ok(());
    }

    if matches!(
        mode,
        "emit-module-correspondence-proof" | "check-module-correspondence"
    ) {
        let module_path = args
            .get(1)
            .ok_or_else(|| "missing module file".to_string())?;
        let contract_path = args
            .get(2)
            .ok_or_else(|| "missing module contract file".to_string())?;
        let certificate_path = args
            .get(3)
            .ok_or_else(|| "missing module certificate file".to_string())?;
        let base_path = args
            .get(4)
            .ok_or_else(|| "missing base proof file".to_string())?;
        let module = parse_module(&read_input(Some(module_path))?)?;
        let contract = parse_module_contract(&read_input(Some(contract_path))?)
            .map_err(|error| error.to_string())?;
        let certificate: ModuleCertificate = serde_json::from_str(
            &fs::read_to_string(certificate_path)
                .map_err(|error| format!("{certificate_path}: {error}"))?,
        )
        .map_err(|error| format!("invalid module certificate JSON: {error}"))?;
        let base = read_input(Some(base_path))?;
        let env = authority_env_from_env()?;
        if mode == "emit-module-correspondence-proof" {
            let source =
                emit_module_correspondence_source(&base, &module, &env, &contract, &certificate)
                    .map_err(|error| error.to_string())?;
            print!("{source}");
            return Ok(());
        }
        let proof_path = args
            .get(5)
            .ok_or_else(|| "missing proof file".to_string())?;
        let proof = read_input(Some(proof_path))?;
        let manifest = check_module_correspondence_source(
            &base,
            &module,
            &env,
            &contract,
            &certificate,
            MODULE_CORRESPONDENCE_THEOREM,
            &proof,
        )
        .map_err(|error| error.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&manifest).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if mode == "certify-module" {
        let module_path = args
            .get(1)
            .ok_or_else(|| "missing module file".to_string())?;
        let contract_path = args
            .get(2)
            .ok_or_else(|| "missing module contract file".to_string())?;
        let module = parse_module(&read_input(Some(module_path))?)?;
        let contract = parse_module_contract(&read_input(Some(contract_path))?)
            .map_err(|error| error.to_string())?;
        let certificate =
            generate_module_certificate(&module, &authority_env_from_env()?, &contract)
                .map_err(|error| error.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&certificate).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if matches!(mode, "verify-module" | "verify-module-erasure") {
        let module_path = args
            .get(1)
            .ok_or_else(|| "missing module file".to_string())?;
        let certificate_path = args
            .get(2)
            .ok_or_else(|| "missing certificate file".to_string())?;
        let contract_path = args
            .get(3)
            .ok_or_else(|| "missing module contract file".to_string())?;
        let module = parse_module(&read_input(Some(module_path))?)?;
        let contract = parse_module_contract(&read_input(Some(contract_path))?)
            .map_err(|error| error.to_string())?;
        let certificate: ModuleCertificate = serde_json::from_str(
            &fs::read_to_string(certificate_path)
                .map_err(|error| format!("{certificate_path}: {error}"))?,
        )
        .map_err(|error| format!("invalid module certificate JSON: {error}"))?;
        let env = authority_env_from_env()?;
        let value = if mode == "verify-module" {
            let correct = check_module_certificate(&module, &env, &contract, &certificate)
                .map_err(|error| error.to_string())?;
            serde_json::to_value(correct.report).map_err(|error| error.to_string())?
        } else {
            let report = verify_module_erasure(&module, &env, &contract, &certificate)
                .map_err(|error| error.to_string())?;
            serde_json::to_value(report).map_err(|error| error.to_string())?
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if mode == "certify-function" {
        let module_path = args
            .get(1)
            .ok_or_else(|| "missing module file".to_string())?;
        let contract_path = args
            .get(2)
            .ok_or_else(|| "missing contract file".to_string())?;
        let (resolved, expected) = resolved_function_from_module(module_path)?;
        let typed =
            check_resolved_expected(&resolved, &expected).map_err(|error| error.to_string())?;
        let contract_input = read_input(Some(contract_path))?;
        let contract = parse_contract(&contract_input).map_err(|error| error.to_string())?;
        if contract.parameter.is_none() {
            return Err("certify-function requires a quantified contract".into());
        }
        let env = authority_env_from_env()?;
        let certificate = generate_certificate(&typed, &env, &contract);
        println!(
            "{}",
            serde_json::to_string_pretty(&certificate).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if matches!(mode, "verify-function" | "verify-function-erasure") {
        let module_path = args
            .get(1)
            .ok_or_else(|| "missing module file".to_string())?;
        let certificate_path = args
            .get(2)
            .ok_or_else(|| "missing certificate file".to_string())?;
        let contract_path = args
            .get(3)
            .ok_or_else(|| "missing contract file".to_string())?;
        let (resolved, expected) = resolved_function_from_module(module_path)?;
        let typed =
            check_resolved_expected(&resolved, &expected).map_err(|error| error.to_string())?;
        let contract_input = read_input(Some(contract_path))?;
        let contract = parse_contract(&contract_input).map_err(|error| error.to_string())?;
        if contract.parameter.is_none() {
            return Err("function verification requires a quantified contract".into());
        }
        let env = authority_env_from_env()?;
        let certificate: Certificate = serde_json::from_str(
            &fs::read_to_string(certificate_path)
                .map_err(|error| format!("{certificate_path}: {error}"))?,
        )
        .map_err(|error| format!("invalid certificate JSON: {error}"))?;
        let value = if mode == "verify-function" {
            let report = check_certificate(&typed, &env, &contract, &certificate)
                .map_err(|error| error.to_string())?;
            serde_json::to_value(report).map_err(|error| error.to_string())?
        } else {
            let report = verify_erasure(&typed, &env, &contract, &certificate)
                .map_err(|error| error.to_string())?;
            serde_json::to_value(report).map_err(|error| error.to_string())?
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if matches!(mode, "certify" | "forge") {
        let path = args
            .get(1)
            .ok_or_else(|| "missing source file".to_string())?;
        let contract_path = args
            .get(2)
            .ok_or_else(|| "missing contract file".to_string())?;
        let input = read_input(Some(path))?;
        let contract_input = read_input(Some(contract_path))?;
        let program = parse_program(&input)?;
        let resolved = resolve(&program).map_err(|error| error.to_string())?;
        let typed = check_resolved(&resolved).map_err(|error| error.to_string())?;
        let contract = parse_contract(&contract_input).map_err(|error| error.to_string())?;
        let env = authority_env_from_env()?;
        let certificate = if mode == "forge" {
            let kind = parse_forgery(&flag_value(&args, "--kind")?)?;
            forge_certificate(&typed, &env, &contract, kind)
        } else {
            check_contract(&typed, &contract).map_err(|error| error.to_string())?;
            if let Some((base_proof, theorem)) = correspondence_base_from_args(&args)? {
                generate_certificate_with_correspondence(
                    &typed,
                    &env,
                    &contract,
                    &antt_config_from_env(),
                    &base_proof,
                    &theorem,
                )
                .map_err(|error| error.to_string())?
            } else {
                match antt_binding_from_args(&args)? {
                    Some((config, proof_source, theorem)) => generate_certificate_with_antt(
                        &typed,
                        &env,
                        &contract,
                        &config,
                        &proof_source,
                        &theorem,
                    )
                    .map_err(|error| error.to_string())?,
                    None => generate_certificate_resolved(&resolved, &env, &contract)
                        .map_err(|error| error.to_string())?,
                }
            }
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&certificate).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    if matches!(mode, "verify" | "verify-erasure") {
        let source = args
            .get(1)
            .ok_or_else(|| "missing source file".to_string())?;
        let certificate_path = args
            .get(2)
            .ok_or_else(|| "missing certificate file".to_string())?;
        let contract_path = args
            .get(3)
            .ok_or_else(|| "missing contract file".to_string())?;
        let input = read_input(Some(source))?;
        let contract_input = read_input(Some(contract_path))?;
        let program = parse_program(&input)?;
        let resolved = resolve(&program).map_err(|error| error.to_string())?;
        let typed = check_resolved(&resolved).map_err(|error| error.to_string())?;
        let contract = parse_contract(&contract_input).map_err(|error| error.to_string())?;
        let certificate: Certificate = serde_json::from_str(
            &fs::read_to_string(certificate_path)
                .map_err(|error| format!("{certificate_path}: {error}"))?,
        )
        .map_err(|error| format!("invalid certificate JSON: {error}"))?;
        let correspondence = correspondence_base_from_args(&args)?;
        let binding = if correspondence.is_some() {
            None
        } else {
            antt_binding_from_args(&args)?
        };
        let env = authority_env_from_env()?;
        let value = if mode == "verify" {
            let report = if let Some((base_proof, theorem)) = correspondence {
                check_certificate_with_correspondence(
                    &typed,
                    &env,
                    &contract,
                    &certificate,
                    &antt_config_from_env(),
                    &base_proof,
                    &theorem,
                )
            } else {
                match binding {
                    Some((config, proof_source, theorem)) => check_certificate_with_antt(
                        &typed,
                        &env,
                        &contract,
                        &certificate,
                        &config,
                        &proof_source,
                        &theorem,
                    ),
                    None => check_certificate_resolved(&resolved, &env, &contract, &certificate),
                }
            }
            .map_err(|error| error.to_string())?;
            serde_json::to_value(report)
        } else {
            let report = if let Some((base_proof, theorem)) = correspondence {
                verify_erasure_with_correspondence(
                    &typed,
                    &env,
                    &contract,
                    &certificate,
                    &antt_config_from_env(),
                    &base_proof,
                    &theorem,
                )
            } else {
                match binding {
                    Some((config, proof_source, theorem)) => verify_erasure_with_antt(
                        &typed,
                        &env,
                        &contract,
                        &certificate,
                        &config,
                        &proof_source,
                        &theorem,
                    ),
                    None => verify_erasure_resolved(&resolved, &env, &contract, &certificate),
                }
            }
            .map_err(|error| error.to_string())?;
            serde_json::to_value(report)
        }
        .map_err(|error| error.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    let path = args.get(1).map(String::as_str);
    let input = read_input(path)?;

    match mode {
        "check" => {
            let program = parse_program(&input)?;
            check(&program).map_err(|error| error.to_string())?;
            println!("ok");
            Ok(())
        }
        "run" => {
            let program = parse_program(&input)?;
            let resolved = resolve(&program).map_err(|error| error.to_string())?;
            let typed = check_resolved(&resolved).map_err(|error| error.to_string())?;
            checked_execute(eval_typed(&typed), &typed.ty)
        }
        "run-raw" => raw_execute(eval(&parse_program(&input)?)),
        "check-module" => {
            let module = parse_module(&input)?;
            check_module(&module).map_err(|error| error.to_string())?;
            println!("ok");
            Ok(())
        }
        "run-module" => {
            let module = parse_module(&input)?;
            let typed = check_module(&module).map_err(|error| error.to_string())?;
            checked_execute(eval_typed_module(&typed), &typed.body.ty)
        }
        "run-raw-module" => raw_execute(eval_module(&parse_module(&input)?)),
        _ => Err(
            "usage: tipo <check|run|run-raw|check-module|run-module|run-raw-module|authority|certify|verify|verify-erasure|certify-function|verify-function|verify-function-erasure|certify-module|verify-module|verify-module-erasure|emit-typed-proof-core-proof|check-typed-proof-core|emit-module-correspondence-proof|check-module-correspondence|forge|check-antt|emit-correspondence-proof|emit-borrow-correspondence-proof|emit-borrow-lowering-proof|emit-proof-core-proof|check-proof-core|emit-proof-core-certificate|check-proof-core-certificate|emit-proof-core-receipt|check-proof-core-receipt> [args]".into(),
        ),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
