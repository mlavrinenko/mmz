#import "@local/mindtape:0.2.0": *
#import "/.mindtape/lib.typ": *

#show: task.with(
  title: "Separate project examples from the default setup",
  kind: "fix",
  priority: ice(
    impact: 5,
    confidence: 0.8,
    ease: 5,
  ),
  difficulty: 2,
  tags: ("cli", "docs", "config"),
  estimate: (src-files: 15),
  x-goals: (
    product: (
      no-false-green: helps[No command can inherit a guessed set of inputs from the starter config.],
      exact-inputs: neutral,
      cheap-gates: neutral,
      agent-drivable: helps[Agents can follow the docs as Markdown without scraping navigation.],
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
  assignee: "agent",
  status: done(2026, 12, 31),
)

== Problem

+ Run `mmz --init` in a new directory, then `mmz --is-fresh`.
+ 🔴 The gate reports `cargo test` as never run, even outside a Rust project.
+ 🔴 The README walks through a separate demo and the linked pages have no Markdown copies.


== Environment

- mmz 0.17.0 on Linux.


== TO-BE

- 🟢 A new config declares no commands or inputs. Existing files stay untouched.
- 🟢 The README shows why a fixture edit only reruns one of two Rust checks.
- 🟢 Every page has a linked Markdown copy and appears in `llms.txt`.


== Changes

- `tests/it/cli.rs`: reproduce the unwanted rule through the freshness gate.
- `src/init.rs`: keep the schema pin, skip notice and cache ignore file without preset rules.
- `docs/src/readme.typ`: separate the Rust example from the starter config.
- `www/content/quickstart.typ`: show the actual starter and follow the demo commands.
- `www/utils/page.typ`, `www/utils/ui.typ`, `www/utils/site.typ`: render page content and links without HTML layout.
- `www/generate-md.sh`, `.just/docs.just`: publish and check Markdown beside HTML.
- `.mmz/conf.d/20-docs.yaml`, `outdatty.yaml`: track the build and generator.


== Out of scope

- Project detection and migration of existing manifests. Only the project knows its inputs.


== Dogfood

`just check` builds the site and Markdown copies and runs the CLI regression test.

