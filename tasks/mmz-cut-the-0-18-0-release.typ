#import "@local/mindtape:0.2.0": *
#import "/.mindtape/lib.typ": *

#show: task.with(
  title: "Cut the mmz 0.18.0 release",
  kind: "dev",
  priority: ice(
    impact: 5,
    confidence: 0.8,
    ease: 5,
  ),
  difficulty: 3,
  tags: ("build", "verified"),
  estimate: (src-files: 1),
  x-goals: (
    product: (
      no-false-green: neutral,
      exact-inputs: neutral,
      cheap-gates: neutral,
      agent-drivable: neutral,
      composable-manifest: neutral,
      ready-binaries: helps[the release gives users prebuilt binaries instead of requiring a local build],
      docs-teach-judgement: neutral,
    ),
    process: (
      mmz-gates-mmz: neutral,
      docs-read-facts: neutral,
      rules-not-memory: helps[the tagged release is checked by the repository gate and CI workflow],
      cheap-delegation: neutral,
    ),
  ),
  assignee: "agent",
  status: done(
    2026,
    12,
    31,
  )[v0.18.0 is tagged, published to crates.io, and released with all 10 target/flavour binaries; Release workflow attempt 5 succeeded.],
)

== Problem

1. The committed changes since v0.17.0 are still under Unreleased and Cargo.toml still says 0.17.0.
2. Push the release-prep commit to main.
3. 🔴 The published crate and GitHub release do not yet exist.

== TO-BE

- 🟢 v0.18.0 is tagged on the pushed main tip, crates.io has the matching crate, and the GitHub Release has all binaries and checksums.
- 🟢 Every release workflow job succeeds.

== Changes

- `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`: record the 0.18.0 release.
- `.github/workflows/release.yml`: run unchanged; its green run proves this task.

== Rollback

- Before tagging, revert the release-prep commit. After crates.io publishes, the version cannot be unpublished; if a defect is found, publish a corrected later version and document the issue.

== Out of scope

- Changing release infrastructure; the existing workflow is the release mechanism.
- Claiming extracted binaries work on every target; workflow success proves build and packaging, not human testing of every platform.

== Dogfood

The pushed release tag runs the same check gate, builds both binary flavours for all configured targets, and publishes the crate and GitHub assets.

== Verification

https://github.com/mlavrinenko/mmz/actions/runs/53009673699
