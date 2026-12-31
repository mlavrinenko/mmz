#import "../utils/page.typ": page
#import "../utils/ui.typ": callout, listing, transcript
#import "../utils/cli-ref.typ": (
  action-prose, action-table, actions, exit-code-table, states,
)
#import "../utils/site.typ": u

#let meta = (
  route: "/cli/",
  label: "CLI reference",
  title: "CLI reference",
  summary: "Every action, flag, and exit code.",
  group: "Reference",
  order: 2,
)
#metadata(meta) <page-meta>

#show: page.with(..meta)

// The action list, the exit-code list and the help panel below all come from
// the same `mmz --help` capture (www/generate.sh); the prose beside each comes
// from www/utils/cli-notes.typ and www/utils/exit-code-notes.typ, which
// `just check-doc-coverage` and `just check-doc-facts` require to cover exactly
// the actions and codes the binary advertises.

#action-table

= Exit codes

`mmz` returns the wrapped command's own exit code when it runs one, so these are
the codes that mean something happened before, instead of, or around that. A
command killed by signal N exits 128 plus N, as a shell reports it: 137 for an
OOM kill, 130 for Ctrl-C, 143 for SIGTERM. The record still says failed, so the
next run executes it again.

A SIGTERM or SIGHUP sent to `mmz` itself, by `timeout` or a CI cancel, is passed
on to the command, and `mmz` waits for it to finish; Ctrl-C reaches both through
the process group. A run a signal cut short records a failure, even when the
command's trap exits 0.

#exit-code-table

These codes can overlap with the command's own exit code. Check stderr: when
`mmz` reports a missing output (`5`), the command already succeeded. When a
probe fails (`6`), the command hasn't started. Neither writes a new record.

= Rule states

`--status` and `--status=json` report one of these per rule:

#list(..states.enum.map(s => raw(s)))

#states.description

= Actions in detail

#for action in actions {
  action-prose(action)
}

= JSON output

To see which rules aren't fresh, including their current inputs and hashes:

```bash
mmz --status=json | jq '.rules[] | select(.state != "fresh")'
```

Its shape is itself schema-documented — `mmz --status=json-schema` prints the
JSON Schema, so a consumer can validate what it parses instead of pattern-matching
on field names.

#callout("note")[
  `inputs` lists current files and hashes. The cached record stores a combined
  digest, not a previous file list. To compare individual files, save the JSON
  after a passing run and diff it against a later report.
]

= Environment

`mmz` reads four variables out of the environment. One locates the manifest,
one pins the times it writes down, one runs a command it would have skipped, and
one tells a script which of the two a run did.

/ #raw("MMZ_CONFIG"): path to the manifest to use instead of `.mmz/config.yaml`.
/ #raw("MMZ_NOW"): pin "now" to a Unix epoch in seconds.
/ #raw("MMZ_DISABLE"): `1` runs every wrapped command instead of skipping it.
/ #raw("MMZ_REPORT"): a file a wrapped run writes `skipped` or `ran` to.

== MMZ_CONFIG

Selects the manifest without passing `--config <path>` (which wins when both are
set). A relative path resolves against the working directory, and empty or unset
falls back to discovery. A named file that does not exist is a manifest error
(exit 4), never a fallback to `.mmz/config.yaml`.

```bash
MMZ_CONFIG=mmz.yaml mmz cargo test
```

The config file's directory is the default project root for relative scopes,
probes, outputs and `cache_dir`; a config directly inside `.mmz` still roots at
the directory holding `.mmz`, so `.mmz/config.yaml` behaves exactly as before.
A top-level `root:` in the manifest overrides that default, relative to the
config file's directory unless absolute.

== MMZ_NOW

A cache record's `ran_at` is stamped from it, and `--status`'s `AGE` column is
measured against it. Both resolve it once per invocation, so a build that
captures either gets the same bytes every time — and a fixture can show a
genuinely aged record instead of the `0s ago` a just-recorded run always prints.
Unset, `mmz` reads the system clock.

It is deliberately not `SOURCE_DATE_EPOCH`. Dev shells and CI routinely export
that one at the 1980-01-01 zip-epoch floor, and honouring it here would silently
rewrite every stamp in every project that has it set.

#callout("note")[
  A value that is not an epoch is refused with exit 2 by every action that reads
  the clock: a wrapped run stops before the command runs, and both `--status`
  renderings stop before printing. Falling back to the system clock would hide
  the misconfiguration and hand back exactly the non-determinism the pin exists
  to remove.
]

Freshness is untouched by any of this. `mmz` compares digests, never times, so a
pinned clock changes what the output _says_ and never which rules are fresh.

== MMZ_DISABLE

Suspect a record and want the whole gate to run again without touching an input
or deleting the cache? Export the switch and every wrapped run executes.

```bash
MMZ_DISABLE=1 mmz cargo test   # runs even when the record says fresh
```

Only the skip goes away. The command runs, its outcome is recorded like any
other run's, and the record it leaves is a pass `--is-fresh` accepts, so a forced
gate can still close a task. Matching, `strict`, probes and `outputs` behave as
they do without it.

`--is-fresh` and `--status` ignore the variable. They resolve inputs, including
probes, but don't run the wrapped commands.

#callout("note")[
  Unset, empty and `0` are off. Any other value, `yes` and `true` included, is
  refused with exit 2 before the command runs, the same way a malformed
  `MMZ_NOW` is. Reading `yes` as off would skip a run you asked to force.
]

== MMZ_REPORT

A skip prints nothing unless `on_hit` says so, and a run of a quiet tool prints
nothing either. So a script that wants to count its cached gates can't read it
off the output. Hand mmz a file and it writes the answer there.

```bash
MMZ_REPORT=target/fmt.report mmz just fmt-check
cat target/fmt.report          # skipped, or ran
```

mmz writes the word once it decides, before the command starts. `ran` covers
every run: a stale record, a forced one, a failing one, and a command no rule
memoizes. A file mmz can't write stops the run with exit 8 before the command
starts, so nothing runs and nothing is recorded. Empty or unset writes nothing,
and `--is-fresh` and `--status` ignore it.

The command runs without the variable, so a nested `mmz` inside it can't write
its own answer over the outer run's.

= The full help text

Everything above is generated from this:

#transcript("help.txt")
