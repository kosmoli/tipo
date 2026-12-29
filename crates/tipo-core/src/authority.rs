use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha256Digest, Sha256};

use crate::antt::AnttConfig;
use crate::certificate::{Digest, Env};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileCommitment {
    pub path: String,
    pub sha256: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KernelIdentity {
    pub version: String,
    pub kernel_build: String,
    pub source_commit: Option<String>,
    pub binary_sha256: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxiomSet {
    pub declared: Vec<String>,
    pub reached: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthorityBundle {
    pub commitment: Env,
    pub dependency_files: Vec<FileCommitment>,
    pub semantics_files: Vec<FileCommitment>,
    pub kernel: KernelIdentity,
    pub axioms: AxiomSet,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthorityError {
    Io(String),
    Json(String),
    Command(String),
    MissingFile(PathBuf),
    InvalidVersion(String),
    VersionMismatch { expected: String, actual: String },
    CommitMismatch { expected: String, actual: String },
    IdentityMismatch,
    ReportRejected(String),
}

impl fmt::Display for AuthorityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthorityError::Io(message) => write!(f, "authority I/O error: {message}"),
            AuthorityError::Json(message) => write!(f, "invalid AnTT report JSON: {message}"),
            AuthorityError::Command(message) => write!(f, "authority command failed: {message}"),
            AuthorityError::MissingFile(path) => {
                write!(f, "missing authority file: {}", path.display())
            }
            AuthorityError::InvalidVersion(version) => {
                write!(f, "invalid AnTT version output: {version}")
            }
            AuthorityError::VersionMismatch { expected, actual } => {
                write!(
                    f,
                    "AnTT version mismatch: expected {expected}, actual {actual}"
                )
            }
            AuthorityError::CommitMismatch { expected, actual } => {
                write!(
                    f,
                    "AnTT source commit mismatch: expected {expected}, actual {actual}"
                )
            }
            AuthorityError::IdentityMismatch => write!(f, "AnTT report identity mismatch"),
            AuthorityError::ReportRejected(message) => write!(f, "AnTT report rejected: {message}"),
        }
    }
}

#[derive(Debug, Deserialize)]
struct ReportIdentity {
    version: String,
    #[serde(rename = "kernel_build")]
    kernel_build: String,
}

#[derive(Debug, Deserialize)]
struct HoleCounts {
    declarations: u64,
    goals: u64,
}

#[derive(Debug, Deserialize)]
struct TrustReport {
    clean: bool,
    #[serde(default)]
    assumed: Vec<String>,
    #[serde(default)]
    on_trust: Vec<String>,
    #[serde(default)]
    native_extensions: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ModuleReport {
    holes: HoleCounts,
}

#[derive(Debug, Deserialize)]
struct Report {
    antt: ReportIdentity,
    verdict: String,
    holes: HoleCounts,
    #[serde(default)]
    axioms: Vec<String>,
    #[serde(default)]
    axioms_reached: Vec<String>,
    #[serde(default)]
    axioms_not_accepted: Vec<String>,
    trust: TrustReport,
    #[serde(default)]
    modules: Vec<ModuleReport>,
}

impl AuthorityBundle {
    pub fn fixture() -> Self {
        Self {
            commitment: Env::fixture(),
            dependency_files: Vec::new(),
            semantics_files: Vec::new(),
            kernel: KernelIdentity {
                version: "fixture".into(),
                kernel_build: "fixture".into(),
                source_commit: None,
                binary_sha256: [0; 32],
            },
            axioms: AxiomSet {
                declared: Vec::new(),
                reached: Vec::new(),
            },
        }
    }

    pub fn resolve(root: &Path, config: &AnttConfig) -> Result<Self, AuthorityError> {
        let dependency_files = collect_dependency_files(root)?;
        let semantics_files = collect_semantics_files(root)?;
        let binary_sha256 = sha256_file(&config.binary)?;
        let version_output = run_command(config, "--version", root)?;
        let version = version_output.trim().to_string();
        if !version.starts_with(&config.expected_version) {
            return Err(AuthorityError::VersionMismatch {
                expected: config.expected_version.clone(),
                actual: version,
            });
        }
        let kernel_build = version
            .split_once("(build ")
            .and_then(|(_, rest)| rest.strip_suffix(')'))
            .ok_or_else(|| AuthorityError::InvalidVersion(version.clone()))?
            .to_string();
        let version_number = version
            .split_whitespace()
            .nth(1)
            .ok_or_else(|| AuthorityError::InvalidVersion(version.clone()))?
            .to_string();
        let source_commit = match &config.source {
            Some(source) => {
                let output = Command::new("git")
                    .args(["rev-parse", "HEAD"])
                    .current_dir(source)
                    .output()
                    .map_err(|error| AuthorityError::Io(error.to_string()))?;
                if !output.status.success() {
                    return Err(AuthorityError::Command(format!(
                        "git rev-parse HEAD: {}",
                        String::from_utf8_lossy(&output.stderr)
                    )));
                }
                let commit = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if let Some(expected) = &config.expected_commit {
                    if expected != &commit {
                        return Err(AuthorityError::CommitMismatch {
                            expected: expected.clone(),
                            actual: commit,
                        });
                    }
                }
                Some(commit)
            }
            None => None,
        };

        let cache = fresh_cache_dir();
        let report_output = run_report(root, config, &cache)?;
        let _ = fs::remove_dir_all(&cache);
        let report: Report = serde_json::from_str(&report_output)
            .map_err(|error| AuthorityError::Json(error.to_string()))?;
        if report.antt.version != version_number || report.antt.kernel_build != kernel_build {
            return Err(AuthorityError::IdentityMismatch);
        }
        if report.verdict != "accepted"
            || report.holes.declarations != 0
            || report.holes.goals != 0
            || report
                .modules
                .iter()
                .any(|module| module.holes.declarations != 0 || module.holes.goals != 0)
            || !report.trust.clean
            || !report.trust.assumed.is_empty()
            || !report.trust.on_trust.is_empty()
            || !report.trust.native_extensions.is_empty()
            || !report.axioms.is_empty()
            || !report.axioms_not_accepted.is_empty()
        {
            return Err(AuthorityError::ReportRejected(report.verdict));
        }

        let mut declared = report.axioms;
        let mut reached = report.axioms_reached;
        declared.sort();
        declared.dedup();
        reached.sort();
        reached.dedup();
        let kernel = KernelIdentity {
            version,
            kernel_build,
            source_commit,
            binary_sha256,
        };
        let commitment = Env {
            dependency_digest: digest_files(b"tipo-dependencies/v2\0", &dependency_files),
            semantics_version: digest_files(b"tipo-semantics-bundle/v2\0", &semantics_files),
            axiom_set: digest_axioms(&AxiomSet {
                declared: declared.clone(),
                reached: reached.clone(),
            }),
            kernel_configuration: digest_kernel(&kernel),
        };
        Ok(Self {
            commitment,
            dependency_files,
            semantics_files,
            kernel,
            axioms: AxiomSet { declared, reached },
        })
    }

    pub fn commitment(&self) -> Env {
        self.commitment.clone()
    }

    pub fn digest(&self) -> Digest {
        digest_value(b"tipo-authority/v1\0", &self.commitment)
    }
}

pub fn find_project_root(start: &Path) -> Result<PathBuf, AuthorityError> {
    for ancestor in start.ancestors() {
        if ancestor.join("Cargo.lock").is_file()
            && ancestor.join("specs").is_dir()
            && ancestor.join("proofs/minimal/Lib.antt").is_file()
        {
            return Ok(ancestor.to_path_buf());
        }
    }
    Err(AuthorityError::Io(format!(
        "cannot find tipo project root from {}",
        start.display()
    )))
}

fn collect_dependency_files(root: &Path) -> Result<Vec<FileCommitment>, AuthorityError> {
    let mut paths = vec![root.join("Cargo.lock"), root.join("Cargo.toml")];
    for directory in ["crates", "protos"] {
        let base = root.join(directory);
        if !base.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&base).map_err(|error| AuthorityError::Io(error.to_string()))? {
            let entry = entry.map_err(|error| AuthorityError::Io(error.to_string()))?;
            let manifest = entry.path().join("Cargo.toml");
            if manifest.is_file() {
                paths.push(manifest);
            }
        }
    }
    paths.sort();
    commit_files(root, paths)
}

fn collect_semantics_files(root: &Path) -> Result<Vec<FileCommitment>, AuthorityError> {
    let specs = root.join("specs");
    let mut paths = Vec::new();
    for entry in fs::read_dir(&specs).map_err(|error| AuthorityError::Io(error.to_string()))? {
        let entry = entry.map_err(|error| AuthorityError::Io(error.to_string()))?;
        let path = entry.path();
        if path.is_file() && path.extension().is_some_and(|extension| extension == "md") {
            paths.push(path);
        }
    }
    paths.sort();
    commit_files(root, paths)
}

fn commit_files(root: &Path, paths: Vec<PathBuf>) -> Result<Vec<FileCommitment>, AuthorityError> {
    paths
        .into_iter()
        .map(|path| {
            let relative = path
                .strip_prefix(root)
                .map_err(|error| AuthorityError::Io(error.to_string()))?;
            Ok(FileCommitment {
                path: relative.to_string_lossy().replace('\\', "/"),
                sha256: sha256_file(&path)?,
            })
        })
        .collect()
}

fn sha256_file(path: &Path) -> Result<Digest, AuthorityError> {
    let bytes = fs::read(path).map_err(|_| AuthorityError::MissingFile(path.to_path_buf()))?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(hasher.finalize().into())
}

fn digest_files(domain: &[u8], files: &[FileCommitment]) -> Digest {
    let mut hasher = Sha256::new();
    hasher.update(domain);
    hasher.update(serde_json::to_vec(files).expect("file commitments must serialize"));
    hasher.finalize().into()
}

fn digest_axioms(axioms: &AxiomSet) -> Digest {
    digest_value(b"tipo-axiom-set/v2\0", axioms)
}

fn digest_kernel(kernel: &KernelIdentity) -> Digest {
    digest_value(b"tipo-kernel/v2\0", kernel)
}

fn digest_value<T: Serialize>(domain: &[u8], value: &T) -> Digest {
    let mut hasher = Sha256::new();
    hasher.update(domain);
    hasher.update(serde_json::to_vec(value).expect("authority value must serialize"));
    hasher.finalize().into()
}

fn fresh_cache_dir() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "tipo-authority-cache-{}-{}",
        std::process::id(),
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).expect("authority cache directory must be creatable");
    path
}

fn run_command(config: &AnttConfig, argument: &str, cwd: &Path) -> Result<String, AuthorityError> {
    let output = Command::new(&config.binary)
        .arg(argument)
        .current_dir(cwd)
        .envs(&config.env)
        .output()
        .map_err(|error| AuthorityError::Io(error.to_string()))?;
    if !output.status.success() {
        return Err(AuthorityError::Command(format!(
            "{argument}: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    String::from_utf8(output.stdout).map_err(|error| AuthorityError::Io(error.to_string()))
}

fn run_report(root: &Path, config: &AnttConfig, cache: &Path) -> Result<String, AuthorityError> {
    let output = Command::new(&config.binary)
        .args(["report", "--no-cache", "Lib.antt"])
        .current_dir(root.join("proofs/minimal"))
        .envs(&config.env)
        .env("ANTT_CACHE_DIR", cache)
        .output()
        .map_err(|error| AuthorityError::Io(error.to_string()))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        return Err(AuthorityError::ReportRejected(format!(
            "exit {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    if stdout.trim().is_empty() {
        return Err(AuthorityError::Json("empty report stdout".into()));
    }
    Ok(stdout.into_owned())
}
