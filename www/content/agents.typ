#import "../utils/page.typ": page
#import "../utils/ui.typ": callout, transcript
#import "../utils/site.typ": u

#let meta = (
  route: "/agents/",
  label: "For AI agents",
  title: "For AI agents",
  summary: "Machine-readable state and exit codes for agents.",
  group: "More",
  order: 1,
)
#metadata(meta) <page-meta>

#show: page.with(..meta)

= Why this page exists

An agent working in a repository pays for every re-run twice — once in wall
clock, once in the context the output consumes. `mmz` is well suited to that:
its whole job is answering "has this already passed?" without producing the
output again.

But the same properties that make it useful make one failure mode likely, and it
is worth stating before anything else.

#callout("warn")[
  Do not widen `strict` or narrow a scope to make a red gate go green. A rule
  that reports fresh because its inputs stopped resolving is worse than a rule
  that fails: it is a check that will never run again, and nothing will say so.
]

= Machine-readable state

Every question has a JSON answer, so nothing needs to be parsed out of a table
meant for humans:

```bash
mmz --status=json                 # every rule, its inputs, their hashes
mmz --status=json-schema          # the schema for the above
mmz --schema                      # the manifest schema
```

The state vocabulary is small and total: `fresh`, `stale`, `never`, `failed`,
`no-inputs`, `missing-output`, `expired` — see #link(u("/cli/"))[the CLI
  reference]. To list rules that aren't fresh:

```bash
mmz --status=json | jq '.rules[] | select(.state != "fresh") | {name, state, missing_output}'
```

= Exit codes

Branch on the action as well as the exit code. For `mmz --is-fresh`, `0` means
fresh, `1` means at least one selected rule isn't fresh, and `7` means the gate
selected nothing. Other nonzero codes indicate errors.

A wrapped command can return the same numbers. For example, `mmz cargo test`
can exit `1` because the command failed. Check stderr before interpreting a
nonzero exit as an error from `mmz` itself:

- `3`: no matching rule or no inputs under the current `strict` policy.
- `4`: missing or invalid manifest.
- `5`: the command succeeded but a declared output was missing. No new record
  was written.
- `6`: a probe failed before the wrapped command could start. `--status` and
  `--is-fresh` can also fail here because they evaluate probes.

= Recording a pass

`mmz` observes only the commands it wraps. Running `just check` by hand and then
asserting freshness will fail, correctly, and the gate says so:

#transcript("is-fresh-stale.txt")

So the loop is: run the check #emph[under] mmz to record the pass, then assert.
The assertion costs a hash comparison rather than a re-run, which is what makes
it usable in a hook or at the end of a task.

```bash
mmz just check            # runs, or skips if already fresh; records on success
mmz --is-fresh --tag gate # checks freshness without rerunning the gated commands
```

= Adding a rule

When you add a memoized command, the scopes are the whole decision. The rule:
list every file the command could read.

- Sources, and the manifests and lockfiles that pin its dependencies.
- The toolchain pins, if a toolchain change should re-run it —
  `rust-toolchain.toml`, `flake.lock`. `mmz` trusts file content, never the
  ambient environment. A whole `flake.lock` in a scope is the simple default,
  and it over-busts once the lockfile is big: a hundred nodes hashed together
  means any transitive bump re-runs every rule that pins it. Name the one node
  a rule's tools come out of instead — a `file:` +
  #link(u("/inputs/"))[`json:` probe] on
  `.nodes["<input>"]["locked"]["narHash"]` — remembering that such a probe is
  exact for a tool that is its own flake input and only a proxy for one out of
  `nixpkgs`.
- The recipe or script body that defines the command, if it lives in a file. If
  it lives in _part_ of a file, use a #link(u("/inputs/"))[probe] rather than
  hashing the whole file.
- Not a tree another command writes while the rule is checked, such as a cache
  a sibling gate rewrites. A glob over it hashes a moving target, so leave it
  out with #link(u("/inputs/"))[`exclude`] rather than narrowing the glob.

Then check your work with `mmz --status=json`: if the rule's resolved input list
is shorter than you expected, a glob is not matching — very often because the
path is git-ignored or excluded.

#callout("note")[
  When in doubt, over-declare. An unnecessary re-run costs time. A missing input
  costs correctness, silently, and the silence is the expensive part.
]

= Do not commit the cache

`.mmz/cache` is derived, throwaway, machine-local state. `mmz --init` writes a
`.mmz/.gitignore` covering it. If a cache directory ever appears in a diff, the
fix is to ignore it, never to commit it.
