#import "@local/mindtape:0.2.0": *
#import "/.mindtape/lib.typ": *

#show: task.with(
  title: "Relocate the manifest with --config and MMZ_CONFIG",
  kind: "feat",
  priority: ice(
    impact: 5,
    confidence: 0.9,
    ease: 7,
  ),
  difficulty: 2,
  tags: ("cli", "config"),
  estimate: (src-files: 16),
  x-goals: (
    product: (
      no-false-green: helps[a missing explicit manifest exits 4 instead of quietly judging against a discovered one],
      exact-inputs: neutral,
      cheap-gates: neutral,
      agent-drivable: helps[an agent selects a manifest with a leading flag or environment variable without moving cwd],
      composable-manifest: helps[a caller can select a composed manifest outside the default `.mmz/config.yaml` path],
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
  assignee: "agent",
  status: done(
    2026,
    12,
    17,
  )[implemented with --config, MMZ\_CONFIG, root resolution, actions and library entry points; just check green],
)

== Problem

+ Put a manifest at `mmz.yaml` instead of `.mmz/config.yaml`.
+ Run `mmz --config mmz.yaml ...` or `MMZ_CONFIG=mmz.yaml mmz ...`.
+ 🔴 mmz only discovers the nearest `.mmz/config.yaml` upward, so a manifest outside that path cannot be selected per invocation or through the environment.

== TO-BE

- 🟢 Leading `--config <path>` or `--config=<path>` selects the manifest for a wrapped command or any action; the last leading value wins, `--config` wins over `MMZ_CONFIG`, and a relative path resolves against cwd.
- 🟢 `MMZ_CONFIG` selects the manifest when `--config` is absent; empty or unset leaves discovery alone. A missing explicit file exits 4 naming the path and never falls back.
- 🟢 The config's directory is the project root, except a config directly inside `.mmz` still roots at `.mmz`'s parent. A later `--config` in a wrapped command passes through untouched.
- 🟢 `--init` scaffolds the named path and writes the cache `.gitignore` under the derived root.
- 🟢 The library exposes `Config` and `*_with_config` entry points; existing entry points honour `MMZ_CONFIG`.

== Changes

- `src/config.rs`: resolve the CLI choice over `MMZ_CONFIG`, resolve relative paths, and locate the manifest.
- `src/main.rs`: peel leading `--config` pairs, document the flag and environment variable, and thread the choice through every action and wrapped run.
- `src/manifest_located.rs`: anchor an explicit config at its own directory unless it sits directly in `.mmz`.
- `src/engine.rs`, `status.rs`, `freshness.rs`, `prune.rs`, `import_records.rs`, `dump.rs`, `init.rs`: `*_with_config` entry points and wrapping defaults.
- `src/lib.rs`, `schema/mmz.schema.json`, docs, `CHANGELOG.md`: expose and document the surface.
- `tests/it/cli_config.rs`, `src/config.rs`, `src/manifest_located_tests.rs`: precedence, root, missing-path and action coverage.

== Alternatives

- Resolve a relative path against the config's parent or `.mmz`: cwd is what the caller typed against, and absolute paths stay unchanged.
- Fall back to discovery when the explicit path is missing: a typo would silently judge against a different manifest, which is a false green.
- Only an environment variable: `--config` is easier to pass once and works in scripts that cannot export, while `MMZ_CONFIG` covers nested tooling.

== Out of scope

- A manifest key that names another manifest; `imports:` already composes rules into one root manifest.
- Changing where the cache lives; `cache_dir` already overrides that.

== Dogfood

The repo keeps its own manifest at `.mmz/config.yaml`, so existing gate records stay valid; `just check` covers the new CLI tests, root resolution and docs.
