#import "@local/mindtape:0.2.0": *
#import "/.mindtape/lib.typ": *

#show: task.with(
  title: "Avoid incompatible Nix store database merges",
  kind: "dev",
  priority: ice(
    impact: 5,
    confidence: 0.8,
    ease: 5,
  ),
  difficulty: 3,
  tags: (),
  estimate: (src-files: 3),
  x-goals: (
    product: (
      no-false-green: neutral,
      exact-inputs: neutral,
      cheap-gates: neutral,
      agent-drivable: neutral,
      composable-manifest: neutral,
      ready-binaries: neutral,
      docs-teach-judgement: neutral,
    ),
    process: (
      mmz-gates-mmz: helps[CI reaches the memoized gates instead of failing during cache restore],
      docs-read-facts: neutral,
      rules-not-memory: neutral,
      cheap-delegation: neutral,
    ),
  ),
  assignee: "agent",
  status: proposed(2027, 1, 1),
)

== Problem

+ Open Pages run 53022375170.
+ 🔴 Cache restore reports “table ValidPaths has 9 columns but 10 values were supplied”.

== TO-BE

- 🟢 Jobs fetch store paths without merging SQLite databases.

== Changes

- `.github/workflows/ci.yml`: remove store restores and keep Cachix.
- `.github/workflows/pages.yml`: remove store restores and keep Cachix.
- `.github/workflows/release.yml`: remove store restores and keep Cachix.

== Rollback

- Restore the cache steps once the action supports the new schema.

== Out of scope

- Leave Cargo caches and Cachix publication unchanged.

== Dogfood

CI runs just check using the installed Nix store.
