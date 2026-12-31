#import "@local/mindtape:0.2.0": *
#import "/.mindtape/lib.typ": *

#show: task.with(
  title: "Resolve brace alternatives and correct freshness guidance",
  kind: "fix",
  priority: ice(
    impact: 5,
    confidence: 0.8,
    ease: 5,
  ),
  difficulty: 3,
  tags: ("cli", "docs", "config"),
  estimate: (src-files: 6),
  x-goals: (
    product: (
      no-false-green: helps[Brace alternatives cannot silently drop changed files from an input digest.],
      exact-inputs: neutral,
      cheap-gates: neutral,
      agent-drivable: helps[Exit and status guidance distinguishes probe failures, missing outputs and child exits.],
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
  status: proposed(2026, 12, 31),
)

== Problem

+ Declare a command with input patterns `common.txt` and `{a,b}.rs` and create all three files.
+ Run it under `mmz`, edit `a.rs`, then run it again.
+ 🔴 The command skips. `mmz --status=json` reports `fresh` and lists only `common.txt`.
+ 🔴 The docs also promise an exact rule prevents a fallback hit and call the JSON state `missing_output`.

== Environment

- Linux at `f19a44f`, with the CLI built by `just check`.

== TO-BE

- 🟢 Both alternatives participate in the digest even without a wildcard.
- 🟢 An exact rule can fall through to later rules and the docs explain the consequence.
- 🟢 Users can distinguish a missing artifact, a probe failure and a wrapped process exit.

== Changes

- `src/resolve.rs`: test and recognize brace alternatives without changing single-brace literals.
- `src/outputs.rs`: test the literal output policy.
- `src/main.rs`: distinguish resolving probes from running wrapped commands in help.
- `www/content/inputs.typ`, `www/content/matching.typ`: explain patterns, shell choice and fallback rules.
- `www/content/agents.typ`, `www/content/outputs.typ`, `www/content/cli.typ`: correct JSON fields and exit advice.
- `www/utils/cli-notes.typ`, `www/utils/exit-code-notes.typ`: align reference notes with actual behavior.
- `www/content/manifest.typ`, `www/content/quickstart.typ`: show the schema version and explain what status resolves.

== Out of scope

- Changing the default shell or command matching policy would reinterpret existing manifests.
- No ongoing review recipe or external dependency.

== Dogfood

`just check` exercises scope expansion and the CLI docs. Run the three-file example with the local binary to verify the cache miss.
