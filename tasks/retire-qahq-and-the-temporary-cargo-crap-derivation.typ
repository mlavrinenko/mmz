#import "@local/mindtape:0.2.0": *
#import "/.mindtape/lib.typ": *

#show: task.with(
  title: "Retire qahq and the temporary cargo-crap derivation",
  kind: "dev",
  priority: ice(
    impact: 5,
    confidence: 0.9,
    ease: 6,
  ),
  difficulty: 2,
  tags: ("tooling", "build", "gating"),
  estimate: (src-files: 13),
  x-goals: (
    product: (
      no-false-green: neutral,
      exact-inputs: helps[the dev lockfile separates tool pins from the root flake and cargo-crap-nix is its own node],
      cheap-gates: helps[per-tool nodes keep unrelated dev input bumps from busting gates],
      agent-drivable: neutral,
      composable-manifest: neutral,
      ready-binaries: neutral,
      docs-teach-judgement: neutral,
    ),
    process: (
      mmz-gates-mmz: neutral,
      docs-read-facts: neutral,
      rules-not-memory: neutral,
      cheap-delegation: neutral,
    ),
  ),
  status: done(2026, 12, 17),
)

== Problem

1. Read `nix/dev/flake.nix` after the qahq removal: each dev tool now comes from its own flake input, but `nix/dev/shell.nix` still builds a copied `nix/dev/cargo-crap.nix`.
2. Check what the copy was waiting for: `github:mlavrinenko/cargo-crap-nix` now publishes the same derivation.
3. 🔴 The temporary copy is the only local package recipe, and `.mmz/conf.d/10-rust.yaml`, `outdatty.yaml` and `outdatty.lock` still track it.

== TO-BE

- 🟢 The dev shell takes `cargo-crap` from the `cargo-crap-nix` flake input, keeping its own nixpkgs pin so the published cache hits.
- 🟢 `mlavrinenko/.github` v1 publishes the Nix cache, and every workflow reads the shared Cachix substituter.
- 🟢 Probes, docs and `outdatty` describe the split dev lockfile and direct tool inputs; no temporary recipe remains.

== Changes

- `.github/workflows/ci.yml`, `.github/workflows/nix-cache.yml`, `.github/workflows/pages.yml`, `.github/workflows/release.yml`: add the shared Cachix substituter and cache publication workflow.
- `flake.nix`, `flake.lock`, `nix/dev/flake.nix`, `nix/dev/flake.lock`, `nix/dev/shell.nix`, `nix/dev/cargo-crap.nix`: partition dev inputs, consume `cargo-crap-nix`, delete the local copy.
- `.mmz/conf.d/10-rust.yaml`, `.mmz/conf.d/20-docs.yaml`, `.mmz/conf.d/30-repo.yaml`, `docs/src/contributing/gates.typ`, `docs/src/contributing.typ`, `CONTRIBUTING.md`, `www/utils/gate-notes.typ`: point probes and prose at the split dev lockfile.
- `tests/it/gate_inputs_pin_the_toolchain.rs`: resolve scopes and probes across both lockfiles.
- `outdatty.yaml`, `outdatty.lock`: track the split dev-shell group without the deleted recipe.

== Rollback

- Revert the commit and restore the previous `flake.nix`, `flake.lock` and `nix/dev/` files from git; no manifest or cache format changes.

== Out of scope

- Packaging `cargo-crap` in nixpkgs, or changing the `mlavrinenko/.github` workflow beyond the live `v1` tag.

== Dogfood

Every `just check` gate runs through the split dev shell, and `just crap` now builds its binary from the published `cargo-crap-nix` flake.
