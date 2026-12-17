#import "@local/mindtape:0.2.0": *
#import "/.mindtape/lib.typ": *

#show: task.with(
  title: "Set the project root from the manifest",
  kind: "feat",
  priority: ice(
    impact: 5,
    confidence: 0.9,
    ease: 7,
  ),
  difficulty: 2,
  tags: ("config", "cli"),
  estimate: (src-files: 11),
  x-goals: (
    product: (
      no-false-green: neutral,
      exact-inputs: neutral,
      cheap-gates: neutral,
      agent-drivable: neutral,
      composable-manifest: helps[a shared manifest outside .mmz names the repository it governs],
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
  status: done(2026, 12, 17),
)

== Problem

+ Put a shared manifest at `tools/config/mmz.yaml` in a project whose source lives at the repository root, with `root: ../..`.
+ Run `mmz --config tools/config/mmz.yaml ...`.
+ 🔴 mmz anchors relative scopes, probes, outputs and `cache_dir` at the config file's directory (`tools/config/`), so a shared manifest cannot name the repository root.


== TO-BE

- 🟢 A root manifest may set a top-level `root:`; a relative value resolves against the config file's directory, an absolute value as written, and the result is canonical.
- 🟢 Relative scopes, probes, outputs and `cache_dir` resolve against that root; omitting `root` keeps the location-derived default.
- 🟢 `root` is root-manifest-only, an explicit `null` is rejected, and a missing directory exits 4 naming the manifest and value.


== Changes

- `src/compose_policy.rs`: resolve the optional `root` key and include it among the policy keys.
- `src/compose.rs`, `src/manifest_located.rs`: thread the resolved root through composition and `Located`.
- `src/error.rs`, `src/main.rs`: add `RootUnreadable`, mapping it to exit 4.
- `schema/mmz.schema.json`, `schema/mmz-fragment.schema.json`, `src/schema.rs`: declare `root` and derive the fragment schema.
- `tests/it/cli_config.rs`, `src/manifest_located_tests.rs`, `src/compose_merge_tests.rs`: cover relative and absolute roots, missing directories and fragment rejection.
- `www/content/*.typ`, `www/utils/*.typ`, `CHANGELOG.md`: document the key and its interaction with `--config` and `cache_dir`.


== Alternatives

- Resolve `root` against the working directory: a manifest's meaning would depend on where mmz runs, unlike `imports:` paths that resolve against their file.
- Allow `root` in fragments: two files could select different roots for one merged manifest, and fragments stay policy-free.
- Reuse `cache_dir` or a CLI flag: neither moves scopes, probes and outputs together for a shared config.


== Out of scope

- Changing the default root when `root:` is absent; discovery and the `.mmz` anchor stay as they are.
- A CLI override for the root; the manifest key covers shared manifests.


== Dogfood

The repo keeps its own `.mmz/config.yaml` without `root:`, so its manifest and gate records are unchanged; `just check` exercises relative-root resolution and the missing-root error through the new tests and docs builds.

