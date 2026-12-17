//! `--config <path>` and `MMZ_CONFIG=<path>`, end to end: an explicit manifest
//! replaces upward discovery for wrapped runs and every action, `--config` wins
//! over the environment, and a missing explicit path fails closed at exit 4
//! rather than falling back to `.mmz/config.yaml`.

use std::fs;
use std::path::{Path, PathBuf};

use predicates::prelude::{PredicateBooleanExt, predicate};

use crate::support::{mmz, write_manifest};

const MANIFEST: &str = "scopes:\n  src: [\"*.txt\"]\ncommands:\n  - name: sh\n    inputs: [src]\n";

/// Writes `body` to `relative` under `dir`, creating parent directories, and
/// returns the written path.
fn write_at(dir: &Path, relative: &str, body: &str) -> PathBuf {
    let path = dir.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("mkdir config parent");
    }
    fs::write(&path, body).expect("write config");
    path
}

/// Writes a manifest at `relative` plus the `a.txt` input its `src` scope names
/// beside the manifest, where the config directory anchors relative paths.
fn project_at(dir: &Path, relative: &str) {
    let path = write_at(dir, relative, MANIFEST);
    let parent = path.parent().expect("config has a parent");
    fs::write(parent.join("a.txt"), b"one").expect("write input");
}

fn runs(dir: &Path) -> usize {
    fs::read(dir.join("runs.log")).map_or(0, |bytes| bytes.len())
}

#[test]
fn config_flag_runs_and_memoizes_without_discovery() {
    let dir = tempfile::tempdir().expect("tempdir");
    project_at(dir.path(), "mmz.yaml");

    for _ in 0..2 {
        mmz(dir.path())
            .args(["--config", "mmz.yaml", "sh", "-c", "printf x >> runs.log"])
            .assert()
            .success();
    }
    assert_eq!(runs(dir.path()), 1, "the second wrapped run is a cache hit");
    assert!(
        dir.path().join(".mmz/cache").is_dir(),
        "the default cache still lives under the project root"
    );

    mmz(dir.path())
        .args(["--config=mmz.yaml", "--status"])
        .assert()
        .success()
        .stdout(predicate::str::contains("sh").and(predicate::str::contains("fresh")));
}

#[test]
fn env_var_names_the_manifest_and_cli_flag_wins() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_at(
        dir.path(),
        "env.yaml",
        "scopes:\n  src: [\"*.txt\"]\ncommands:\n  - name: sh\n    inputs: [src]\n",
    );
    write_at(
        dir.path(),
        "cli.yaml",
        "scopes:\n  src: [\"*.txt\"]\ncommands:\n  - name: env\n    inputs: [src]\n",
    );
    fs::write(dir.path().join("a.txt"), b"one").expect("write input");

    for _ in 0..2 {
        mmz(dir.path())
            .env("MMZ_CONFIG", "env.yaml")
            .args(["sh", "-c", "printf x >> runs.log"])
            .assert()
            .success();
    }
    assert_eq!(runs(dir.path()), 1, "MMZ_CONFIG selects the manifest");

    mmz(dir.path())
        .env("MMZ_CONFIG", "env.yaml")
        .args(["--config", "cli.yaml", "env", "true"])
        .assert()
        .success();
}

#[test]
fn an_empty_env_var_leaves_discovery_alone() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_manifest(dir.path(), MANIFEST);
    fs::write(dir.path().join("a.txt"), b"one").expect("write input");

    mmz(dir.path())
        .env("MMZ_CONFIG", "")
        .args(["sh", "-c", "exit 0"])
        .assert()
        .success();
}

#[test]
fn a_missing_explicit_config_fails_closed_without_discovering() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_manifest(dir.path(), MANIFEST);
    fs::write(dir.path().join("a.txt"), b"one").expect("write input");

    mmz(dir.path())
        .args([
            "--config",
            "missing.yaml",
            "sh",
            "-c",
            "printf x >> runs.log",
        ])
        .assert()
        .code(4)
        .stderr(predicate::str::contains("missing.yaml"));
    assert_eq!(runs(dir.path()), 0, "the wrapped command never runs");

    mmz(dir.path())
        .env("MMZ_CONFIG", "missing.yaml")
        .arg("--status")
        .assert()
        .code(4)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("missing.yaml"));
}

#[test]
fn config_flag_needs_a_non_empty_path() {
    let dir = tempfile::tempdir().expect("tempdir");
    for args in [
        vec!["--config"],
        vec!["--config="],
        vec!["--config", "", "--status"],
    ] {
        mmz(dir.path())
            .args(args)
            .assert()
            .code(2)
            .stderr(predicate::str::contains("--config"));
    }
}

#[test]
fn read_only_actions_and_init_use_the_custom_manifest() {
    let dir = tempfile::tempdir().expect("tempdir");
    project_at(dir.path(), "mmz.yaml");

    mmz(dir.path())
        .args(["--config", "mmz.yaml", "--status=json"])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("mmz.yaml")
                .and(predicate::str::contains("\"state\": \"never\"")),
        );
    mmz(dir.path())
        .args(["--config", "mmz.yaml", "--dump-config"])
        .assert()
        .success()
        .stdout(predicate::str::contains("sources:\n  1  mmz.yaml"));
    mmz(dir.path())
        .args(["--config", "mmz.yaml", "--is-fresh", "--", "sh"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("`sh` is never"));

    let init = tempfile::tempdir().expect("tempdir");
    mmz(init.path())
        .args(["--config", "mmz.yaml", "--init"])
        .assert()
        .success()
        .stdout(predicate::str::contains("mmz.yaml"));
    assert!(init.path().join("mmz.yaml").is_file(), "scaffolded at path");
    assert!(
        fs::read_to_string(init.path().join(".mmz/.gitignore"))
            .expect("ignore written")
            .contains("/cache/"),
        "cache ignore still covers the default cache"
    );
    mmz(init.path())
        .args(["--config", "mmz.yaml", "--init"])
        .assert()
        .code(2);
}

#[test]
fn prune_and_import_use_the_custom_manifest() {
    let dir = tempfile::tempdir().expect("tempdir");
    project_at(dir.path(), "mmz.yaml");
    mmz(dir.path())
        .args(["--config", "mmz.yaml", "sh", "-c", "exit 0"])
        .assert()
        .success();

    write_at(
        dir.path(),
        "mmz.yaml",
        "scopes:\n  src: [\"*.txt\"]\ncommands: []\n",
    );
    mmz(dir.path())
        .args(["--config", "mmz.yaml", "--prune"])
        .assert()
        .success()
        .stdout(predicate::str::contains("pruned 1").and(predicate::str::contains("sh")));

    let here = tempfile::tempdir().expect("tempdir");
    write_at(here.path(), "mmz.yaml", MANIFEST);
    fs::write(here.path().join("a.txt"), b"one").expect("write input");
    let other = tempfile::tempdir().expect("tempdir");
    write_manifest(other.path(), MANIFEST);
    fs::write(other.path().join("a.txt"), b"one").expect("write input");
    mmz(other.path())
        .args(["sh", "-c", "exit 0"])
        .assert()
        .success();

    mmz(here.path())
        .args(["--config", "mmz.yaml", "--import"])
        .arg(other.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("imported 1 record"));
}

#[test]
fn relative_config_paths_resolve_against_cwd_and_root_at_the_config_directory() {
    let dir = tempfile::tempdir().expect("tempdir");
    project_at(dir.path(), "custom/mmz.yaml");
    fs::write(dir.path().join("a.txt"), b"outside").expect("write outside input");

    mmz(dir.path())
        .args([
            "--config",
            "custom/mmz.yaml",
            "sh",
            "-c",
            "printf x >> runs.log",
        ])
        .assert()
        .success();
    assert_eq!(runs(dir.path()), 1, "the command runs in cwd");
    assert!(
        dir.path().join("custom/.mmz/cache").is_dir(),
        "the config directory is the project root for relative paths"
    );

    // The scoped input lives under custom/, so moving it busts the rule; the
    // root a.txt outside `custom/` is not part of its scope.
    fs::write(dir.path().join("custom/a.txt"), b"two").expect("rewrite scoped input");
    mmz(dir.path())
        .args([
            "--config",
            "custom/mmz.yaml",
            "sh",
            "-c",
            "printf x >> runs.log",
        ])
        .assert()
        .success();
    assert_eq!(runs(dir.path()), 2, "the scoped input change re-runs");
    mmz(dir.path())
        .args(["--config", "custom/mmz.yaml", "--is-fresh", "--", "sh"])
        .assert()
        .success();
}

#[test]
fn manifest_root_resolves_relative_to_the_explicit_config_directory() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_at(
        dir.path(),
        "tools/config/mmz.yaml",
        "root: ../..\nscopes:\n  src: [\"src/**\"]\ncommands:\n  - name: sh\n    inputs: [src]\n",
    );
    fs::create_dir_all(dir.path().join("src")).expect("mkdir src");
    fs::write(dir.path().join("src/a.txt"), b"one").expect("write input");

    for _ in 0..2 {
        mmz(dir.path())
            .args([
                "--config",
                "tools/config/mmz.yaml",
                "sh",
                "-c",
                "printf x >> runs.log",
            ])
            .assert()
            .success();
    }
    assert_eq!(runs(dir.path()), 1, "the second run is a cache hit");
    assert!(
        dir.path().join(".mmz/cache").is_dir(),
        "the cache lives under the resolved project root"
    );
    assert!(
        !dir.path().join("tools/config/.mmz/cache").exists(),
        "not under the config directory"
    );

    fs::write(dir.path().join("src/a.txt"), b"two").expect("rewrite root-relative input");
    mmz(dir.path())
        .args([
            "--config",
            "tools/config/mmz.yaml",
            "sh",
            "-c",
            "printf x >> runs.log",
        ])
        .assert()
        .success();
    assert_eq!(
        runs(dir.path()),
        2,
        "changing a root-relative input re-runs"
    );
}

#[test]
fn config_flag_can_precede_a_dashed_command_through_the_separator() {
    let dir = tempfile::tempdir().expect("tempdir");
    project_at(dir.path(), "mmz.yaml");

    mmz(dir.path())
        .args(["--config", "mmz.yaml", "--", "sh", "-c", "exit 0"])
        .assert()
        .success();
}

#[test]
fn the_last_leading_config_wins_and_a_later_one_passes_to_the_command() {
    let dir = tempfile::tempdir().expect("tempdir");
    project_at(dir.path(), "mmz.yaml");

    mmz(dir.path())
        .args([
            "--config",
            "missing.yaml",
            "--config=mmz.yaml",
            "sh",
            "-c",
            "printf '%s' \"$1\" > seen",
            "_",
            "--config",
        ])
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(dir.path().join("seen")).expect("read seen"),
        "--config",
        "the wrapped command's own --config is not peeled"
    );
}
