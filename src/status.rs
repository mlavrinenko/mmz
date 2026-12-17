//! `mmz --status`: report each rule's current freshness against its cache.
//!
//! For every rule the manifest declares, this resolves the rule's inputs,
//! recomputes their digest, and compares it to the stored record — answering
//! "would this rule skip or run right now, and why?" without running anything.
//! Every rule also carries its `source`: the file that declared it, from the
//! [`crate::provenance::Provenance`] the manifest merge already built — a
//! composed project's rule can come from any file in its `imports:` chain, and
//! a reader debugging a surprising skip needs to know which one.
//!
//! Two renderings share one model: a human table (`mmz --status`, rendered by
//! [`table`]) and a machine report (`mmz --status=json`) that also lists every
//! resolved input with its content hash, so an operator can diff runs or `jq`
//! out the changed file. The JSON shape is described by [`SCHEMA`], printed by
//! `mmz --status=json-schema`. This module owns the report model — resolving
//! every rule's inputs and verdict — and leaves rendering the table to
//! [`table`], the seam that split off it once a `SOURCE` column needed a home.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::clock::Clock;
use crate::config::Config;
use crate::error::{Error, Result};
use crate::manifest::{Command, Manifest};
use crate::provenance::Provenance;
use crate::{cache, hashing, outputs, parametric, probe, resolve, selection, ttl};

/// JSON Schema for the `mmz --status=json` output, emitted by
/// `mmz --status=json-schema`.
pub const SCHEMA: &str = include_str!("../schema/status.schema.json");

/// The full status report: the governing manifest, every probe mmz resolved,
/// and every rule's state.
#[derive(Serialize)]
struct Report {
    manifest: String,
    /// The clock the `AGE` column ages every record against, resolved once for
    /// the whole report so two rows can never be measured from two instants.
    ///
    /// Not serialized: the JSON reports each record's stored `ran_at` and lets
    /// the consumer pick its own reference point, so putting one in the payload
    /// would add a field the schema does not declare. Resolving it for both
    /// renderings is deliberate all the same — a malformed `MMZ_NOW` is refused
    /// by `--status=json` exactly as it is by the table.
    #[serde(skip)]
    now: Clock,
    /// Each resolved probe's current digest, by name, so a consumer can see
    /// exactly what mmz saw. Omitted when no rule in the report named one.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    probes: BTreeMap<String, String>,
    /// The line the table rendering prints in place of itself when `rules` is
    /// empty, explaining WHICH emptiness this is — no rules declared, a
    /// `--tag` filter that kept none, or kept rules that fanned to nothing.
    ///
    /// Not serialized, and carried on the model rather than recomputed by
    /// [`report`], because [`collect`] is the only place that still knows the
    /// filter and what it kept. A JSON consumer needs no line: an empty
    /// `rules` array is already the whole answer.
    #[serde(skip)]
    empty_note: String,
    rules: Vec<RuleStatus>,
}

/// One rule's freshness, plus the inputs and digests behind the verdict.
#[derive(Serialize)]
struct RuleStatus {
    name: String,
    /// The file that declared this rule, rendered through
    /// [`Provenance::display`]: project-root-relative when it is under the
    /// project root, absolute otherwise. Always present, including in a
    /// single-file project with no `imports:` — the root manifest is the
    /// source of its own rules, not a special case (see
    /// [`crate::provenance`]).
    source: String,
    state: State,
    /// Digest of the current inputs; absent when the rule resolves to no files.
    #[serde(skip_serializing_if = "Option::is_none")]
    digest: Option<String>,
    /// The declared output that voided the record, present exactly when the
    /// state is [`State::MissingOutput`].
    #[serde(skip_serializing_if = "Option::is_none")]
    missing_output: Option<String>,
    /// The rule's declared `ttl`, as the manifest spells it.
    #[serde(skip_serializing_if = "Option::is_none")]
    ttl: Option<String>,
    /// Unix seconds at which the recorded pass stops being fresh: `ran_at`
    /// plus the ttl. Present when the rule has a ttl and its record succeeded.
    #[serde(skip_serializing_if = "Option::is_none")]
    expires_at: Option<u64>,
    /// The stored record, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    cached: Option<CachedInfo>,
    /// Every resolved input with its content hash, sorted by path.
    inputs: Vec<hashing::FileHash>,
}

/// The trusted view of a rule's stored cache record.
#[derive(Serialize)]
struct CachedInfo {
    digest: String,
    ok: bool,
    /// Unix seconds when the run was recorded.
    ran_at: u64,
    /// The outputs the rule declared when the run was recorded; omitted when
    /// it declared none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    outputs: Vec<String>,
    /// The digest each named probe produced when the run was recorded, so a
    /// consumer can diff it against the report's current `probes`; omitted
    /// when the rule named none.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    probes: BTreeMap<String, String>,
}

#[path = "status_verdict.rs"]
mod verdict;
use verdict::verdict;
pub(crate) use verdict::{Assessment, State};

/// Builds the human-readable status table for the manifest governing `cwd`.
/// When `tags` is non-empty, only rules carrying every listed tag are
/// reported (an AND filter; untagged rules are skipped). The manifest is the
/// one `MMZ_CONFIG` names when set, otherwise the nearest
/// `.mmz/config.yaml` above `cwd`.
///
/// # Errors
///
/// Returns [`Error::NoManifest`] when none is found, a manifest error when one
/// cannot be loaded, a resolution error when a rule's globs are invalid, or
/// [`Error::InvalidNow`] when `MMZ_NOW` is not a Unix epoch.
pub fn report(cwd: &Path, tags: &[String]) -> Result<String> {
    report_with_config(cwd, tags, &Config::resolve(None))
}

/// Like [`report`], with the manifest selection resolved by the caller.
///
/// # Errors
///
/// Same as [`report`], with [`Error::ManifestUnreadable`] when an explicit
/// config path cannot be read.
pub fn report_with_config(cwd: &Path, tags: &[String], config: &Config) -> Result<String> {
    let report = collect(cwd, tags, config)?;
    if report.rules.is_empty() {
        return Ok(format!("{}\n", report.empty_note));
    }
    Ok(table::render_text(&report))
}

/// Builds the `mmz --status=json` report: the same model as [`report`],
/// serialized to pretty JSON with each rule's resolved inputs and hashes.
/// `tags` filters as in [`report`].
///
/// # Errors
///
/// Same as [`report`], plus [`Error::Internal`] if serialization fails.
pub fn report_json(cwd: &Path, tags: &[String]) -> Result<String> {
    report_json_with_config(cwd, tags, &Config::resolve(None))
}

/// Like [`report_json`], with the manifest selection resolved by the caller.
///
/// # Errors
///
/// Same as [`report_json`], with [`Error::ManifestUnreadable`] when an explicit
/// config path cannot be read.
pub fn report_json_with_config(cwd: &Path, tags: &[String], config: &Config) -> Result<String> {
    let report = collect(cwd, tags, config)?;
    let text = serde_json::to_string_pretty(&report)
        .map_err(|err| Error::Internal(format!("serializing status json: {err}")))?;
    Ok(format!("{text}\n"))
}

/// Resolves the manifest and computes every rule's status once, for either
/// rendering to consume. When `tags` is non-empty, a rule is skipped unless
/// it carries every listed tag.
fn collect(cwd: &Path, tags: &[String], config: &Config) -> Result<Report> {
    let now = Clock::resolve()?;
    let located = config.locate(cwd)?;
    let manifest = &located.manifest;
    let base = located.root.as_path();

    let cache_dir = base.join(&manifest.cache_dir);
    let records = Records {
        dir: &cache_dir,
        now,
    };
    let mut matches = Vec::with_capacity(manifest.commands.len());
    let mut shared_by_rule: BTreeMap<String, Shared> = BTreeMap::new();
    let mut probes = probe::Resolver::new(manifest, base);
    for rule in &manifest.commands {
        if !tags.is_empty() && !tags.iter().all(|tag| rule.tags.contains(tag)) {
            continue;
        }
        shared_by_rule.insert(
            rule.name.clone(),
            shared_inputs(manifest, rule, base, &mut probes)?,
        );
        matches.extend(parametric::expand_rule(manifest, base, rule)?);
    }
    parametric::detect_collision(&matches)?;
    let mut rules = Vec::with_capacity(matches.len());
    for hit in &matches {
        let shared = shared_by_rule
            .get(hit.rule.name.as_str())
            .expect("shared inputs resolved for every kept rule");
        let source = located
            .provenance
            .commands
            .get(hit.rule.name.as_str())
            .map(|path| Provenance::display(path, base))
            .expect("provenance recorded for every declared command");
        rules.push(rule_status(hit, shared, base, records, source)?);
    }
    let manifest_path = located.path.display().to_string();
    let empty_note = if rules.is_empty() {
        let kept: Vec<&str> = shared_by_rule.keys().map(String::as_str).collect();
        selection::empty_note(manifest, &manifest_path, tags, &kept)
    } else {
        String::new()
    };
    Ok(Report {
        empty_note,
        manifest: manifest_path,
        now,
        probes: probes.resolved().clone(),
        rules,
    })
}

/// Where an expansion's record lives and the instant it is aged against: the
/// pair every verdict reads a record through, bundled so a `ttl` is never
/// measured from a clock other than the one the caller resolved.
#[derive(Clone, Copy)]
pub(crate) struct Records<'a> {
    pub(crate) dir: &'a Path,
    pub(crate) now: Clock,
}

/// A rule's resolved shared inputs: the files its `inputs:` scopes expand to,
/// plus the digest of every probe those same `inputs:` name.
///
/// Resolved once per rule — the file set is unioned with each expansion's bound
/// file by [`expansion_files`], and a rule's probe digests are identical across
/// all of its expansions.
pub(crate) struct Shared {
    files: Vec<String>,
    probes: BTreeMap<String, String>,
}

/// Resolves a rule's shared `inputs` — its glob set and its probes — run once
/// per rule regardless of how many expansions (parametric fan-outs) it has.
/// [`expansion_files`] unions the cached file set with each expansion's bound
/// file, so the walk itself never repeats per expansion. One walk, or two when
/// the rule mixes scopes that honour the gitignore filter with scopes that
/// opted out. `probes` carries its memo across rules, so a probe eighteen rules
/// share still runs once.
///
/// # Errors
///
/// Returns a resolution error when the rule's globs are invalid, or a probe
/// error when one of its probes fails, cannot be run, or prints nothing.
pub(crate) fn shared_inputs(
    manifest: &Manifest,
    rule: &Command,
    base: &Path,
    probes: &mut probe::Resolver,
) -> Result<Shared> {
    Ok(Shared {
        files: resolve::expand_groups(&manifest.glob_groups(rule)?, base)?,
        probes: probes.for_rule(rule)?,
    })
}

/// Combines a rule's pre-resolved shared files with one expansion's bound
/// file (if any), sorted and deduped. Pure: it does no filesystem walk of its
/// own — callers resolve `shared` once per rule via [`shared_inputs`] and
/// reuse it across every expansion. The file set both [`rule_status`] and
/// [`expansion_state`] digest.
fn expansion_files(shared: &Shared, hit: &parametric::Match) -> Vec<String> {
    let mut files = shared.files.clone();
    if let Some(file) = &hit.exp.file {
        files.push(file.clone());
        files.sort();
        files.dedup();
    }
    files
}

/// One expansion's verdict plus the detail only the report renders: the
/// current digest (absent for `no-inputs`), the per-input hashes, and the
/// stored record.
struct Measured {
    assessed: Assessment,
    digest: Option<String>,
    inputs: Vec<hashing::FileHash>,
    cached: Option<CachedInfo>,
}

/// Measures one expansion: combine its pre-resolved shared inputs with any
/// bound file, hash them, and compare the digest — and, for a rule with a
/// `ttl`, the record's age — against the record keyed on the expansion's
/// identity. The per-expansion core both [`rule_status`] and the
/// `mmz --is-fresh` gate's [`expansion_state`] evaluate, keying static and
/// parametric rules alike on [`parametric::Match`]: `parametric::expand_rule`
/// yields a single match whose identity is the bare rule name for a static
/// rule.
fn measure(
    hit: &parametric::Match,
    shared: &Shared,
    base: &Path,
    records: Records,
) -> Result<Measured> {
    let rule = hit.rule;
    let files = expansion_files(shared, hit);
    let cached = read_cached(records.dir, &hit.exp.identity);
    if files.is_empty() && shared.probes.is_empty() && !ttl::time_only(rule) {
        let assessed = Assessment {
            state: State::NoInputs,
            missing_output: None,
            changed_probe: None,
            expired: None,
        };
        return Ok(Measured {
            assessed,
            digest: None,
            inputs: Vec::new(),
            cached,
        });
    }
    let inputs = hashing::hash_each(base, &files)?;
    let digest = hashing::digest_all(&inputs, &shared.probes);
    let expired = cached
        .as_ref()
        .and_then(|record| ttl::outlived(rule.ttl.as_ref(), record.ok, record.ran_at, records.now));
    let missing = outputs::first_missing(base, &rule.outputs);
    let assessed = verdict(cached.as_ref(), &digest, missing, expired, &shared.probes);
    Ok(Measured {
        assessed,
        digest: Some(digest),
        inputs,
        cached,
    })
}

/// Computes one expansion's status row from [`measure`]. `source` is the
/// rule's declaring file, already resolved by the caller — every expansion of
/// a rule shares one source, so resolving it once per rule (rather than per
/// expansion, like [`Shared`]) needs no memoization.
fn rule_status(
    hit: &parametric::Match,
    shared: &Shared,
    base: &Path,
    records: Records,
    source: String,
) -> Result<RuleStatus> {
    let measured = measure(hit, shared, base, records)?;
    let ttl = hit.rule.ttl.as_ref();
    let passed = measured.cached.as_ref().filter(|record| record.ok);
    Ok(RuleStatus {
        name: hit.exp.identity.clone(),
        source,
        state: measured.assessed.state,
        digest: measured.digest,
        missing_output: measured.assessed.missing_output,
        ttl: ttl.map(|ttl| ttl.as_str().to_owned()),
        expires_at: ttl
            .zip(passed)
            .map(|(ttl, record)| ttl.expires_at(record.ran_at)),
        cached: measured.cached,
        inputs: measured.inputs,
    })
}

/// One expansion's freshness without the per-input detail [`rule_status`]
/// renders — what the `mmz --is-fresh` gate evaluates.
///
/// # Errors
///
/// Returns a hashing error when an input cannot be read.
pub(crate) fn expansion_state(
    hit: &parametric::Match,
    shared: &Shared,
    base: &Path,
    records: Records,
) -> Result<Assessment> {
    Ok(measure(hit, shared, base, records)?.assessed)
}

/// Reads `name`'s record from `cache_dir` as the trusted view shared by the
/// status report and the freshness gate.
fn read_cached(cache_dir: &Path, name: &str) -> Option<CachedInfo> {
    cache::read(cache_dir, name).map(|cached| CachedInfo {
        digest: cached.digest,
        ok: cached.ok,
        ran_at: cached.ran_at,
        outputs: cached.outputs,
        probes: cached.probes,
    })
}

#[path = "status_table.rs"]
mod table;

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "status_source_tests.rs"]
mod source_tests;
