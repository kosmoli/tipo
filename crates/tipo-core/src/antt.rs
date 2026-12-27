use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha2Digest, Sha256};

pub const ANTT_EXPECTED_VERSION: &str =
    "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.";
pub const ANTT_EXPECTED_COMMIT: &str = "3237c1496bb7566637d2bacf51c67d8c984d4e56";
pub const ANTT_SAFETY_THEOREM_FRAGMENT: &str = "SemanticSafety";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnttConfig {
    pub binary: PathBuf,
    pub expected_version: String,
    pub source: Option<PathBuf>,
    pub expected_commit: Option<String>,
    pub env: HashMap<String, String>,
}

impl AnttConfig {
    pub fn new(binary: impl Into<PathBuf>) -> Self {
        Self {
            binary: binary.into(),
            expected_version: ANTT_EXPECTED_VERSION.into(),
            source: None,
            expected_commit: None,
            env: HashMap::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnttReceipt {
    pub source_digest: [u8; 32],
    pub theorem_name: String,
    pub theorem_type: String,
    pub theorem_type_digest: [u8; 32],
    pub admitted: usize,
    pub rejected: usize,
    pub holes: usize,
    pub checker_version: String,
    pub source_commit: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnttError {
    Io(String),
    InvalidTheorem(String),
    VersionMismatch { expected: String, actual: String },
    CommitMismatch { expected: String, actual: String },
    CheckFailed(String),
    TheoremCheckFailed(String),
    CountsMismatch(String),
    ReceiptMismatch(String),
}

impl fmt::Display for AnttError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnttError::Io(message) => write!(f, "AnTT facade I/O error: {message}"),
            AnttError::InvalidTheorem(name) => write!(f, "invalid AnTT theorem name: {name}"),
            AnttError::VersionMismatch { expected, actual } => {
                write!(
                    f,
                    "AnTT version mismatch: expected {expected}, actual {actual}"
                )
            }
            AnttError::CommitMismatch { expected, actual } => {
                write!(
                    f,
                    "AnTT source commit mismatch: expected {expected}, actual {actual}"
                )
            }
            AnttError::CheckFailed(message) => write!(f, "AnTT check failed: {message}"),
            AnttError::TheoremCheckFailed(message) => {
                write!(f, "AnTT theorem check failed: {message}")
            }
            AnttError::CountsMismatch(message) => write!(f, "AnTT count mismatch: {message}"),
            AnttError::ReceiptMismatch(message) => write!(f, "AnTT receipt mismatch: {message}"),
        }
    }
}

impl std::error::Error for AnttError {}

fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn run_command(
    command: &mut Command,
    config: &AnttConfig,
    cache: &Path,
) -> Result<String, AnttError> {
    command
        .env("ANTT_CACHE_DIR", cache)
        .current_dir(cache.parent().expect("cache parent"));
    for (key, value) in &config.env {
        command.env(key, value);
    }
    let output = command
        .output()
        .map_err(|error| AnttError::Io(error.to_string()))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    if output.status.success() {
        Ok(format!("{stdout}{stderr}"))
    } else {
        Err(AnttError::Io(format!(
            "command failed with {}: {}{}",
            output.status, stdout, stderr
        )))
    }
}

fn checker_version(config: &AnttConfig, cache: &Path) -> Result<String, AnttError> {
    let output = run_command(Command::new(&config.binary).arg("--version"), config, cache)?;
    let version = output.lines().next().unwrap_or("").trim().to_string();
    if !version.starts_with(&config.expected_version) {
        return Err(AnttError::VersionMismatch {
            expected: config.expected_version.clone(),
            actual: version,
        });
    }
    Ok(version)
}

fn source_commit(config: &AnttConfig, cache: &Path) -> Result<Option<String>, AnttError> {
    let Some(source) = &config.source else {
        return Ok(None);
    };
    let output = run_command(
        Command::new("git")
            .arg("-C")
            .arg(source)
            .args(["rev-parse", "HEAD"]),
        config,
        cache,
    )?;
    let commit = output.trim().to_string();
    if let Some(expected) = &config.expected_commit {
        if &commit != expected {
            return Err(AnttError::CommitMismatch {
                expected: expected.clone(),
                actual: commit,
            });
        }
    }
    Ok(Some(commit))
}

fn parse_counts(output: &str) -> Result<(usize, usize, usize), AnttError> {
    for line in output.lines() {
        if !line.contains("declaration(s) admitted") {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let admitted = parts
            .get(1)
            .and_then(|value| value.parse().ok())
            .ok_or_else(|| AnttError::CountsMismatch(line.into()))?;
        let rejected = parts
            .get(4)
            .and_then(|value| value.parse().ok())
            .ok_or_else(|| AnttError::CountsMismatch(line.into()))?;
        let holes = parts
            .get(6)
            .and_then(|value| value.parse().ok())
            .ok_or_else(|| AnttError::CountsMismatch(line.into()))?;
        return Ok((admitted, rejected, holes));
    }
    Err(AnttError::CountsMismatch(format!(
        "missing declaration counts in output: {output}"
    )))
}

fn fresh_temp_dir() -> Result<PathBuf, AnttError> {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("tipo-antt-{}-{counter}", std::process::id()));
    fs::create_dir_all(&path).map_err(|error| AnttError::Io(error.to_string()))?;
    Ok(path)
}

pub fn check_antt_proof(
    config: &AnttConfig,
    source: &str,
    theorem: &str,
) -> Result<AnttReceipt, AnttError> {
    if theorem.is_empty() || theorem.starts_with('-') || theorem.contains('/') {
        return Err(AnttError::InvalidTheorem(theorem.into()));
    }
    let temp = fresh_temp_dir()?;
    let result = (|| {
        let cache = temp.join("cache");
        fs::create_dir_all(&cache).map_err(|error| AnttError::Io(error.to_string()))?;
        fs::write(
            temp.join("antt-project.json"),
            "{\"name\":\"tipo-facade\",\"src\":\".\"}",
        )
        .map_err(|error| AnttError::Io(error.to_string()))?;
        fs::write(temp.join("Lib.antt"), source)
            .map_err(|error| AnttError::Io(error.to_string()))?;

        let version = checker_version(config, &cache)?;
        let commit = source_commit(config, &cache)?;
        let check_output = run_command(
            Command::new(&config.binary).args(["check", "--no-cache", "Lib.antt"]),
            config,
            &cache,
        )
        .map_err(|error| AnttError::CheckFailed(error.to_string()))?;
        let (admitted, rejected, holes) = parse_counts(&check_output)?;
        if admitted == 0 || rejected != 0 || holes != 0 {
            return Err(AnttError::CheckFailed(format!(
                "admitted={admitted}, rejected={rejected}, holes={holes}"
            )));
        }
        let theorem_type = run_command(
            Command::new(&config.binary).args(["type", "--no-cache", "Lib.antt", theorem]),
            config,
            &cache,
        )
        .map_err(|error| AnttError::TheoremCheckFailed(error.to_string()))?
        .trim()
        .to_string();
        if theorem_type.is_empty() {
            return Err(AnttError::TheoremCheckFailed("empty theorem type".into()));
        }
        Ok(AnttReceipt {
            source_digest: digest(source.as_bytes()),
            theorem_name: theorem.into(),
            theorem_type_digest: digest(theorem_type.as_bytes()),
            theorem_type,
            admitted,
            rejected,
            holes,
            checker_version: version,
            source_commit: commit,
        })
    })();
    let _ = fs::remove_dir_all(&temp);
    result
}

pub fn verify_antt_receipt(
    config: &AnttConfig,
    source: &str,
    theorem: &str,
    receipt: &AnttReceipt,
) -> Result<(), AnttError> {
    let actual = check_antt_proof(config, source, theorem)?;
    if &actual != receipt {
        return Err(AnttError::ReceiptMismatch(format!(
            "expected {receipt:?}, actual {actual:?}"
        )));
    }
    Ok(())
}
