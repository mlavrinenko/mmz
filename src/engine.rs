//! Orchestration: discover the manifest, match the command, and either skip a
//! fresh command or run it and record the outcome.
//!
//! Fail-closed by default. A missing or unparseable manifest always errors. The
//! runtime cases — no matching rule, an empty input set — error too unless the
//! manifest's `strict` list relaxes them, in which case they fall back to
//! running the command unmemoized. mmz never wrongly skips a command it claims
//! is fresh; the asymmetry it protects is silent under-skipping, not loud
//! refusal.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, ExitStatus};

use crate::clock::Clock;
use crate::config::Config;
use crate::disable::{self, Disable};
use crate::error::{Error, Result};
use crate::manifest::{Command as Rule, Manifest, StrictCase};
use crate::report::{Decision, Report};
use crate::{cache, hashing, notice, outputs, parametric, probe, resolve, signals, ttl};

/// A rule's resolved input digest and the probe digests that fed it.
///
/// The record stores both: a stale verdict can only name the probe that moved
/// when the last run's per-probe digests sit beside its input digest.
struct Digested {
    digest: String,
    probes: BTreeMap<String, String>,
}

/// One invocation's ambient facts: the command line, the directory it runs in,
/// the clock any record it writes is stamped from, whether `MMZ_DISABLE`
/// forces the run, and where `MMZ_REPORT` says to report the decision.
///
/// Bundled rather than passed as four parameters because they are constant for
/// the whole run and travel together down every path through the engine — and
/// because the clock, the switch and the report must be the values [`run`]
/// resolved, not something a callee could be tempted to read for itself.
struct Invocation<'a> {
    argv: &'a [String],
    cwd: &'a Path,
    config: &'a Config,
    clock: Clock,
    disable: Disable,
    report: Report,
}

/// Runs `argv` (a program and its arguments) with memoization, from `cwd`.
///
/// Returns the exit code to propagate. Input globs resolve relative to the
/// manifest's directory; the command itself runs in `cwd` with inherited stdio.
/// The manifest is the one `MMZ_CONFIG` names when set, otherwise the nearest
/// `.mmz/config.yaml` above `cwd`.
///
/// # Errors
///
/// Returns [`Error::NoManifest`] when no manifest is found, a manifest error
/// when one cannot be loaded, [`Error::NoMatch`] / [`Error::NoInputs`] when the
/// relevant strict case is enforced, [`Error::EmptyCommand`] if `argv` is
/// empty, [`Error::InvalidNow`] if `MMZ_NOW` is set to something that is not a
/// Unix epoch, [`Error::InvalidDisable`] if `MMZ_DISABLE` is set to something
/// other than `1` or `0`, or [`Error::Spawn`] if the command cannot be launched.
///
/// With `MMZ_DISABLE=1` the command always runs and its outcome is recorded as
/// usual; only the skip is gone. With `MMZ_REPORT` set, the decision is written
/// to that file, and [`Error::ReportWrite`] stops the run when it cannot be.
pub fn run(argv: &[String], cwd: &Path) -> Result<u8> {
    run_with_config(argv, cwd, &Config::resolve(None))
}

/// Like [`run`], with the manifest selection resolved by the caller — how the
/// CLI passes `--config` so it wins over `MMZ_CONFIG`, and how a library caller
/// names a manifest directly.
///
/// # Errors
///
/// Same as [`run`], with [`Error::ManifestUnreadable`] when an explicit config
/// path cannot be read.
pub fn run_with_config(argv: &[String], cwd: &Path, config: &Config) -> Result<u8> {
    // Resolved before anything else, and once: a record this invocation writes
    // is stamped from the clock, and a malformed pin or switch is a
    // misconfigured invocation — caught before the wrapped command runs rather
    // than after, when the stamp would be all that is left to refuse.
    let call = Invocation {
        argv,
        cwd,
        config,
        clock: Clock::resolve()?,
        disable: Disable::resolve()?,
        report: Report::resolve(),
    };
    execute(&call)
}

/// Everything [`run`] does once the ambient facts are resolved. Split out so a
/// unit test can hand in a [`Disable`] of its own: the process environment is
/// the only other way to set it, and a test that read it would change verdict
/// whenever its runner happened to export `MMZ_DISABLE`.
fn execute(call: &Invocation) -> Result<u8> {
    let located = call.config.locate(call.cwd)?;
    let manifest = &located.manifest;
    let base = located.root.as_path();
    let matches = parametric::resolve_matches(manifest, base, call.argv)?;
    parametric::detect_collision(&matches)?;
    match matches.first() {
        Some(hit) => memoized(manifest, hit, base, call),
        None => no_match(manifest, call),
    }
}

/// Handles an unmatched command: error under `no_match` strictness, else run.
fn no_match(manifest: &Manifest, call: &Invocation) -> Result<u8> {
    if manifest.strict.enforces(StrictCase::NoMatch) {
        return Err(Error::NoMatch {
            command: call.argv.join(" "),
        });
    }
    log::debug!("mmz: no rule matches; running unmemoized");
    exec(call)
}

/// Memoizes a matched expansion: skip when fresh, otherwise run and record. The
/// cache identity is the expansion's concrete name; a parametric expansion also
/// folds its bound file into the inputs, so the record busts on that file alone.
fn memoized(
    manifest: &Manifest,
    hit: &parametric::Match,
    base: &Path,
    call: &Invocation,
) -> Result<u8> {
    let identity = hit.exp.identity.as_str();
    let rule = hit.rule;
    let Some(resolved) = digest_inputs(manifest, rule, hit.exp.file.as_deref(), base)? else {
        if manifest.strict.enforces(StrictCase::NoInputs) {
            return Err(Error::NoInputs {
                rule: identity.to_owned(),
            });
        }
        log::warn!("mmz: `{identity}` matched no input files; running unmemoized");
        return exec(call);
    };
    let digest = resolved.digest;
    let cache_dir = base.join(&manifest.cache_dir);
    if call.disable.is_on() {
        log::info!(
            "mmz: `{identity}` runs regardless of its record ({} is set)",
            disable::VAR
        );
    } else if let Some(cached) = cache::read(&cache_dir, identity) {
        let voided = outputs::first_missing(base, &rule.outputs);
        let expired = ttl::outlived(rule.ttl.as_ref(), cached.ok, cached.ran_at, call.clock);
        if cached.ok && cached.digest == digest && voided.is_none() && expired.is_none() {
            log::info!("mmz: skip `{identity}` (inputs unchanged)");
            call.report.write(call.cwd, Decision::Skipped)?;
            announce_hit(manifest, rule, &cached);
            return Ok(0);
        }
        if let Some(path) = voided {
            log::info!("mmz: `{identity}` declared output `{path}` is missing; the record is void");
        } else if let Some(ttl) = expired {
            log::info!("mmz: `{identity}` last passed longer ago than its ttl `{ttl}`; re-running");
        }
    }
    let ran = exec_watched(call)?;
    let code = exit_code(ran.status);
    confirm_outputs(rule, identity, base, code)?;
    cache::write(
        &cache_dir,
        identity,
        call.clock,
        &cache::Outcome {
            digest: &digest,
            // A run a signal cut short is no pass, even if the command's trap
            // exited 0, so a failure is recorded and the next run re-runs it.
            ok: code == 0 && !ran.interrupted,
            outputs: &rule.outputs,
            probes: resolved.probes,
        },
    );
    Ok(code)
}

/// Confirms a successful run produced every artifact its rule declared.
///
/// A command that exits 0 without writing its output is a hard error, not a
/// silent skip of the record: recording it would claim an artifact that is not
/// there, and recording nothing at all would leave a rule that quietly never
/// hits again. A failing run is left alone — its own exit code is the story,
/// and its record is written as a failure exactly as before.
///
/// # Errors
///
/// Returns [`Error::MissingOutput`] naming the first missing artifact.
fn confirm_outputs(rule: &Rule, identity: &str, base: &Path, code: u8) -> Result<()> {
    if code != 0 {
        return Ok(());
    }
    match outputs::first_missing(base, &rule.outputs) {
        Some(path) => Err(Error::MissingOutput {
            rule: identity.to_owned(),
            path,
        }),
        None => Ok(()),
    }
}

/// Prints the resolved cache-hit notice to stderr, if one is configured. A
/// rule's own `on_hit` overrides the manifest default; an empty template at
/// either level suppresses the line. The notice goes to stderr so it never
/// pollutes a pipeline reading the wrapped command's stdout.
fn announce_hit(manifest: &Manifest, rule: &Rule, cached: &cache::Cached) {
    let Some(template) = rule.on_hit.as_deref().or(manifest.on_hit.as_deref()) else {
        return;
    };
    if template.is_empty() {
        return;
    }
    eprintln!("{}", notice::expand(template, &cached.fields));
}

/// Resolves a rule's whole input set — its scopes, its probes, plus an optional
/// bound file for a parametric expansion — to a content digest, or `None` when
/// nothing resolves at all. A glob, probe, or I/O failure propagates
/// (fail-closed), so a probe that failed stops the run before the command is
/// spawned and before any record is written.
///
/// A rule that names only probes still has inputs: `None` means no files *and*
/// no probes, never "no files". So does a time-only rule (a `ttl` and no
/// declared `inputs`), whose digest is that of the empty set.
fn digest_inputs(
    manifest: &Manifest,
    rule: &Rule,
    extra: Option<&str>,
    base: &Path,
) -> Result<Option<Digested>> {
    let probes = probe::Resolver::new(manifest, base).for_rule(rule)?;
    let groups = manifest.glob_groups(rule)?;
    let mut files = resolve::expand_groups(&groups, base)?;
    if let Some(file) = extra {
        files.push(file.to_owned());
        files.sort();
        files.dedup();
    }
    if files.is_empty() && probes.is_empty() && !ttl::time_only(rule) {
        return Ok(None);
    }
    Ok(Some(Digested {
        digest: hashing::digest_with(base, &files, &probes)?,
        probes,
    }))
}

/// Spawns the command with inherited stdio and returns its exit code.
fn exec(call: &Invocation) -> Result<u8> {
    exec_watched(call).map(|ran| exit_code(ran.status))
}

/// Spawns the command with inherited stdio and waits for it, passing on a
/// signal sent to mmz meanwhile (see [`signals`]). Every run passes through
/// here, so this is where `MMZ_REPORT` learns the command ran, and where the
/// command is spawned without it.
fn exec_watched(call: &Invocation) -> Result<signals::Ran> {
    let Some((program, rest)) = call.argv.split_first() else {
        return Err(Error::EmptyCommand);
    };
    call.report.write(call.cwd, Decision::Ran)?;
    // The report answers the caller of this run alone. A nested mmz inside the
    // command would otherwise write its own decision over this one's `ran`.
    let mut command = Command::new(program);
    command
        .args(rest)
        .current_dir(call.cwd)
        .env_remove(crate::report::VAR);
    signals::run(&mut command).map_err(|source| Error::Spawn {
        program: program.clone(),
        source,
    })
}

/// Maps an [`ExitStatus`] to a propagatable code. A death by signal `N` becomes
/// `128 + N`, as a shell reports it (`137` for SIGKILL, `143` for SIGTERM), so
/// an OOM kill never reads as a failing test. Any other status without an
/// in-range code becomes `1`.
fn exit_code(status: ExitStatus) -> u8 {
    if let Some(code) = status.code() {
        return u8::try_from(code).unwrap_or(1);
    }
    signal_code(status).unwrap_or(1)
}

/// The shell-style `128 + N` code for a status that ended by signal `N`.
#[cfg(unix)]
fn signal_code(status: ExitStatus) -> Option<u8> {
    use std::os::unix::process::ExitStatusExt;

    let signal = status.signal()?;
    u8::try_from(signal.checked_add(128)?).ok()
}

/// Windows statuses always carry a code, so there is no signal to map.
#[cfg(not(unix))]
fn signal_code(_status: ExitStatus) -> Option<u8> {
    None
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
