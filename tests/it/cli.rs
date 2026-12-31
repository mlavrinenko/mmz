use std::fs;
use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::{PredicateBooleanExt, predicate};

use crate::support::{mmz, write_manifest};

/// Writes a manifest whose `sh` rule depends on every `*.txt` file, plus one
/// such input file.
fn write_project(dir: &Path) {
    write_manifest(
        dir,
        "scopes:\n  src: [\"*.txt\"]\ncommands:\n  - name: sh\n    inputs: [src]\n",
    );
    fs::write(dir.join("a.txt"), b"one").expect("write input");
}

fn log_len(dir: &Path) -> usize {
    fs::read(dir.join("runs.log")).map_or(0, |bytes| bytes.len())
}

#[test]
fn skips_when_inputs_unchanged_and_reruns_on_change() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());

    mmz(dir.path())
        .args(["sh", "-c", "printf x >> runs.log"])
        .assert()
        .success();
    assert_eq!(log_len(dir.path()), 1, "first run executes");

    mmz(dir.path())
        .args(["sh", "-c", "printf x >> runs.log"])
        .assert()
        .success();
    assert_eq!(log_len(dir.path()), 1, "second run is a cache hit");

    fs::write(dir.path().join("a.txt"), b"two").expect("rewrite input");
    mmz(dir.path())
        .args(["sh", "-c", "printf x >> runs.log"])
        .assert()
        .success();
    assert_eq!(log_len(dir.path()), 2, "changed input re-runs");
}

#[test]
fn on_hit_notice_prints_to_stderr_only_on_a_cache_hit() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_manifest(
        dir.path(),
        "scopes:\n  src: [\"*.txt\"]\non_hit: \"skipped {cache:command} now\"\ncommands:\n  - name: sh\n    inputs: [src]\n",
    );
    fs::write(dir.path().join("a.txt"), b"one").expect("write input");

    // First run records and executes; no notice.
    mmz(dir.path())
        .args(["sh", "-c", "exit 0"])
        .assert()
        .success()
        .stderr(predicate::str::contains("skipped").not());

    // Second run is a hit; the notice prints with {cache:command} expanded.
    mmz(dir.path())
        .args(["sh", "-c", "exit 0"])
        .assert()
        .success()
        .stderr(predicate::str::contains("skipped sh now"));
}

#[test]
fn no_notice_to_stderr_without_on_hit() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());
    mmz(dir.path())
        .args(["sh", "-c", "exit 0"])
        .assert()
        .success();
    mmz(dir.path())
        .args(["sh", "-c", "exit 0"])
        .assert()
        .success()
        .stderr(predicate::str::is_empty());
}

#[test]
fn propagates_exit_code_without_caching_failure() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());

    mmz(dir.path())
        .args(["sh", "-c", "exit 3"])
        .assert()
        .code(3);
    mmz(dir.path())
        .args(["sh", "-c", "exit 3"])
        .assert()
        .code(3);
}

#[test]
fn unmatched_command_is_a_strict_refusal() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());
    // The manifest only knows `sh`; an unmatched command is refused (exit 3).
    mmz(dir.path()).args(["env", "false"]).assert().code(3);
}

#[test]
fn unmatched_command_passes_through_when_relaxed() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_manifest(dir.path(), "commands:\n  - name: sh\nstrict: []\n");
    mmz(dir.path()).args(["env", "false"]).assert().code(1);
}

#[test]
fn missing_manifest_is_a_config_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    mmz(dir.path())
        .args(["sh", "-c", "exit 7"])
        .assert()
        .code(4)
        .stderr(predicate::str::contains("no .mmz/config.yaml"));
}

#[test]
fn init_writes_a_manifest_then_refuses_to_clobber() {
    let dir = tempfile::tempdir().expect("tempdir");
    mmz(dir.path()).arg("--init").assert().success();
    let manifest =
        fs::read_to_string(dir.path().join(".mmz/config.yaml")).expect("manifest written");
    assert!(manifest.contains("$schema"), "carries the schema line");
    assert!(
        manifest.contains(&format!("/v{}/", env!("CARGO_PKG_VERSION"))),
        "schema URL pins the installed mmz version"
    );
    assert!(
        !manifest.contains("/main/"),
        "scaffolded schema URL is not a floating main ref"
    );
    let ignore = fs::read_to_string(dir.path().join(".mmz/.gitignore")).expect("gitignore written");
    assert!(
        ignore.contains("/cache/"),
        "init ignores the cache subtree, so the root .gitignore stays untouched"
    );
    mmz(dir.path()).arg("--init").assert().code(2);
}

#[test]
fn init_leaves_commands_unconfigured_even_in_a_rust_project() {
    let dir = tempfile::tempdir().expect("tempdir");
    fs::write(dir.path().join("Cargo.toml"), "[workspace]\n").expect("write manifest");
    mmz(dir.path()).arg("--init").assert().success();
    mmz(dir.path()).arg("--is-fresh").assert().code(7);
}

#[test]
fn prune_drops_records_for_removed_rules() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());
    // Record a run for the `sh` rule.
    mmz(dir.path())
        .args(["sh", "-c", "exit 0"])
        .assert()
        .success();

    // Rewrite the manifest so `sh` is gone, leaving its record orphaned.
    write_manifest(
        dir.path(),
        "scopes:\n  src: [\"*.txt\"]\ncommands:\n  - name: cat\n    inputs: [src]\n",
    );

    mmz(dir.path())
        .arg("--prune")
        .assert()
        .success()
        .stdout(predicate::str::contains("pruned 1").and(predicate::str::contains("sh")));
    mmz(dir.path())
        .arg("--prune")
        .assert()
        .success()
        .stdout(predicate::str::contains("no orphan"));
}

#[test]
fn schema_prints_the_manifest_schema() {
    Command::cargo_bin("mmz")
        .expect("binary should build")
        .arg("--schema")
        .assert()
        .success()
        .stdout(predicate::str::contains("\"$schema\"").and(predicate::str::contains("no_match")));
}

#[test]
fn status_reports_rule_freshness() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());
    mmz(dir.path())
        .arg("--status")
        .assert()
        .success()
        .stdout(predicate::str::contains("sh").and(predicate::str::contains("never")));
}

#[test]
fn status_json_lists_inputs_and_hashes() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());
    mmz(dir.path())
        .arg("--status=json")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("\"state\": \"never\"")
                .and(predicate::str::contains("\"path\": \"a.txt\""))
                .and(predicate::str::contains("\"inputs\"")),
        );
}

#[test]
fn status_json_schema_prints_the_schema() {
    Command::cargo_bin("mmz")
        .expect("binary should build")
        .arg("--status=json-schema")
        .assert()
        .success()
        .stdout(predicate::str::contains("\"$schema\"").and(predicate::str::contains("no-inputs")));
}

#[test]
fn status_with_unknown_format_is_a_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());
    mmz(dir.path())
        .arg("--status=bogus")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("unknown `--status` format"));
}

#[test]
fn is_fresh_gate_passes_after_a_run_and_never_executes() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());

    // Never run: the gate fails, names the rule, and executes nothing.
    mmz(dir.path())
        .args(["--is-fresh", "--", "sh"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("`sh` is never"));
    assert_eq!(log_len(dir.path()), 0, "a failing gate runs nothing");

    // Record a successful run; the gate then passes, still running nothing.
    mmz(dir.path())
        .args(["sh", "-c", "printf x >> runs.log"])
        .assert()
        .success();
    assert_eq!(log_len(dir.path()), 1, "the wrapped run executed once");
    mmz(dir.path())
        .args(["--is-fresh", "--", "sh"])
        .assert()
        .success();
    assert_eq!(log_len(dir.path()), 1, "a passing gate still runs nothing");

    // A changed input makes the gate fail again.
    fs::write(dir.path().join("a.txt"), b"two").expect("rewrite input");
    mmz(dir.path())
        .args(["--is-fresh", "--", "sh"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("stale"));
}

#[test]
fn is_fresh_with_no_command_gates_every_rule() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());
    mmz(dir.path()).arg("--is-fresh").assert().code(1);
    mmz(dir.path())
        .args(["sh", "-c", "exit 0"])
        .assert()
        .success();
    mmz(dir.path()).arg("--is-fresh").assert().success();
}

#[test]
fn is_fresh_for_an_unmatched_command_is_a_strict_refusal() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path());
    mmz(dir.path())
        .args(["--is-fresh", "--", "cargo", "test"])
        .assert()
        .code(3)
        .stderr(predicate::str::contains("no rule matches"));
}

#[test]
fn is_fresh_without_a_manifest_is_a_config_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    mmz(dir.path())
        .arg("--is-fresh")
        .assert()
        .code(4)
        .stderr(predicate::str::contains("no .mmz/config.yaml"));
}

/// The remediation hint names the cure once after the per-rule lines: mmz tracks
/// only a pass it wraps, so a standalone run never records and the gate stays
/// stale/never. Stated once, not repeated per rule.
#[test]
fn is_fresh_non_fresh_output_hints_to_run_under_mmz_once() {
    let dir = tempfile::tempdir().expect("tempdir");
    let base = dir.path();
    write_tagged_project(base);

    // Both `gate`-tagged rules are `never` (unrecorded). The gate fails and the
    // stderr ends with exactly one remediation hint naming `mmz` as the prefix.
    let output = mmz_cmd(base, &["--is-fresh", "--tag", "gate"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "an unrecorded gate is not fresh"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    let hint = "re-run each listed command under mmz";
    let count = stderr.lines().filter(|line| line.contains(hint)).count();
    assert_eq!(count, 1, "remediation hint printed exactly once:\n{stderr}");
    assert!(
        stderr.contains("`sh` is never"),
        "per-rule lines precede the hint:\n{stderr}"
    );
    // The example is the first listed rule's own command, so mmz accepts it
    // whatever the manifest holds; and the line carries no em dash.
    let line = stderr
        .lines()
        .find(|l| l.contains(hint))
        .expect("hint line");
    assert!(
        line.contains("(e.g. `mmz sh`)"),
        "names a real rule:\n{line}"
    );
    assert!(!line.contains('\u{2014}'), "no em dash:\n{line}");
}

/// A `no-inputs` rule cannot be cleared by wrapping a run — the engine records
/// nothing against an empty input set, so the hint would misdirect. It is
/// suppressed when every non-fresh verdict is `no-inputs`.
#[test]
fn is_fresh_no_inputs_only_rules_do_not_get_the_run_under_mmz_hint() {
    let dir = tempfile::tempdir().expect("tempdir");
    let base = dir.path();
    write_manifest(
        base,
        "scopes:\n  none: [\"*.none\"]\ncommands:\n  - name: sh\n    inputs: [none]\n",
    );

    let output = mmz_cmd(base, &["--is-fresh"]);
    assert_eq!(output.status.code(), Some(1), "no-inputs is not fresh");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("no-inputs"),
        "the rule's own line names no-inputs:\n{stderr}"
    );
    assert!(
        !stderr.contains("re-run each listed command under mmz"),
        "the run-under-mmz hint is suppressed when no verdict is remediable:\n{stderr}",
    );
}

/// Re-runs the built `mmz` binary in `cwd` with the given args, returning the
/// captured output (without asserting the exit code — the callers inspect it).
fn mmz_cmd(cwd: &Path, args: &[&str]) -> std::process::Output {
    let bin = assert_cmd::cargo::cargo_bin("mmz");
    std::process::Command::new(bin)
        .current_dir(cwd)
        .env_remove("MMZ_DISABLE")
        .env_remove("MMZ_CONFIG")
        .args(args)
        .output()
        .expect("ran mmz")
}

/// One tagged rule (`sh`, tagged `gate`) and one untagged rule (`true`), each
/// on its own scope, so a change to one never busts the other.
fn write_gate_project(dir: &Path) {
    write_manifest(
        dir,
        "scopes:\n  a: [\"a.txt\"]\n  b: [\"b.txt\"]\ncommands:\n  - name: sh\n    inputs: [a]\n    tags: [gate]\n  - name: \"true\"\n    inputs: [b]\n",
    );
    fs::write(dir.join("a.txt"), b"one").expect("write a.txt");
    fs::write(dir.join("b.txt"), b"one").expect("write b.txt");
}

/// [`write_gate_project`] plus a second tagged rule (`env`, tagged `gate` and
/// `slow`) sharing scope `a` with `sh`, for exercising a multi-tag AND filter.
fn write_tagged_project(dir: &Path) {
    write_manifest(
        dir,
        "scopes:\n  a: [\"a.txt\"]\n  b: [\"b.txt\"]\ncommands:\n  - name: sh\n    inputs: [a]\n    tags: [gate]\n  - name: env\n    inputs: [a]\n    tags: [gate, slow]\n  - name: \"true\"\n    inputs: [b]\n",
    );
    fs::write(dir.join("a.txt"), b"one").expect("write a.txt");
    fs::write(dir.join("b.txt"), b"one").expect("write b.txt");
}

#[test]
fn is_fresh_tag_filter_ignores_a_stale_untagged_rule_but_catches_a_stale_tagged_one() {
    let dir = tempfile::tempdir().expect("tempdir");
    let base = dir.path();
    write_gate_project(base);

    // Record every rule fresh.
    mmz(base).args(["sh", "-c", "exit 0"]).assert().success();
    mmz(base).arg("true").assert().success();

    // Only the untagged rule (`true`) goes stale; `--tag gate` never looks at
    // it, so the gate still passes.
    fs::write(base.join("b.txt"), b"two").expect("rewrite b.txt");
    mmz(base)
        .args(["--is-fresh", "--tag", "gate"])
        .assert()
        .success();
    // A bare, untagged gate still catches it.
    mmz(base).arg("--is-fresh").assert().code(1);

    // Re-record `true`, then bust the tagged rule's own scope instead: only
    // the tagged rule is now stale, and the tag gate must catch it.
    mmz(base).arg("true").assert().success();
    fs::write(base.join("a.txt"), b"two").expect("rewrite a.txt");
    mmz(base)
        .args(["--is-fresh", "--tag", "gate"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("`sh` is stale"));
}

#[test]
fn is_fresh_two_tags_and_together_not_or() {
    let dir = tempfile::tempdir().expect("tempdir");
    let base = dir.path();
    write_tagged_project(base);

    // `sh` carries only `gate`; `env` carries `gate` and `slow`. Filtering on
    // both tags must resolve to `env` alone, not `sh`.
    mmz(base).args(["env", "true"]).assert().success();
    mmz(base)
        .args(["--is-fresh", "--tag", "gate", "--tag", "slow"])
        .assert()
        .success();

    // Both rules share scope `a`; busting it leaves the two-tag gate
    // reporting only `env`, the rule that actually carries both tags.
    fs::write(base.join("a.txt"), b"two").expect("rewrite a.txt");
    mmz(base)
        .args(["--is-fresh", "--tag", "gate", "--tag", "slow"])
        .assert()
        .code(1)
        .stderr(
            predicate::str::contains("`env` is stale").and(predicate::str::contains("`sh`").not()),
        );
}

#[test]
fn is_fresh_tag_with_a_command_is_a_usage_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let base = dir.path();
    write_tagged_project(base);
    mmz(base)
        .args(["--is-fresh", "--tag", "gate", "--", "sh"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--tag"));
}

#[test]
fn status_tag_filter_excludes_untagged_rules() {
    let dir = tempfile::tempdir().expect("tempdir");
    let base = dir.path();
    write_tagged_project(base);
    mmz(base)
        .args(["--status", "--tag", "gate"])
        .assert()
        .success()
        .stdout(predicate::str::contains("sh").and(predicate::str::contains("true").not()));
}

#[test]
fn unknown_option_is_a_usage_error() {
    Command::cargo_bin("mmz")
        .expect("binary should build")
        .arg("--bogus")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("unknown option"));
}
