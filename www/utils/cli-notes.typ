// Hand-written prose for every action `mmz --help` advertises. The CLI
// reference renders the help text verbatim from the binary AND these notes
// beside it; `just check-doc-coverage` asserts the two sets match exactly, in
// both directions, so a new flag cannot ship undocumented and a removed one
// cannot leave a paragraph describing it behind.
//
// Keyed by the action token exactly as the `Usage:` block spells it — that is
// the string the gate parses out of `--help`, and the string a reader sees.
//
// `summary` is one line, for the reference table. `detail` is optional and
// carries whatever a reader has to know that the help text has no room for:
// the exit contract, the failure mode, the reason a flag exists at all.

#let cli-notes = (
  "<command>": (
    summary: [The whole point: run a command, or skip it when nothing it
      depends on has moved.],
    detail: [
      #raw("mmz") receives a clean argv vector, not a shell-expanded string, so
      matching is on whole tokens and there is no nesting blind spot. Other
      wrappers go outside it (`chronic mmz cargo test`). There is no runner
      integration and no `--no-memo` flag: a bare command without `mmz` is
      simply unmemoized, and `MMZ_DISABLE=1` makes a wrapped one run anyway.

      On a hit, nothing runs and the exit code is 0. On a miss the command runs
      with its stdout and stderr streamed through untouched, and its outcome is
      recorded. Only an exit 0 records a pass, so a failing command never
      becomes a claim that the work is done.
    ],
  ),
  "--": (
    summary: [Force the rest of the line to be the wrapped command, for a
      command whose own name begins with a dash.],
    detail: [
      Without it, a leading `-…` token is read as an mmz option and rejected.
      The separator is consumed, so the rule matched is the command after it.
    ],
  ),
  "--config": (
    summary: [Use the manifest at `<path>` instead of searching upward for
      `.mmz/config.yaml`.],
    detail: [
      A leading option, before a wrapped command or action: `--config=<path>`
      works too, and repeating it keeps the last value. It wins over
      `MMZ_CONFIG`, and a relative path resolves against the working directory.
      A missing explicit file is a manifest error (exit 4), never a fallback to
      discovery. The config file's directory is the default project root -- a
      config directly inside `.mmz` still roots at the directory holding `.mmz`
      -- so relative scopes, probes, outputs and `cache_dir` resolve against it;
      a top-level `root:` in the manifest overrides it, relative to that
      directory unless absolute.
    ],
  ),
  "--init": (
    summary: [Scaffold `.mmz/config.yaml` and `.mmz/.gitignore` in the current
      directory.],
    detail: [
      Refuses to overwrite an existing manifest (exit 2). Everything mmz needs
      lives under the one `.mmz/` directory: the tracked config, plus a
      `.gitignore` that ignores the cache — so a project gains one entry and its
      root `.gitignore` stays untouched. With `--config` or `MMZ_CONFIG`, the
      starter manifest is written at that path instead, creating its parent
      directory when needed; the cache `.gitignore` still sits under `.mmz` at
      the project root the manifest defines.
    ],
  ),
  "--status": (
    summary: [Show every rule's freshness and the age of its record, as a
      table.],
    detail: [
      Read-only: it resolves inputs and compares digests, and runs no wrapped
      command. `--tag`/`-t` narrows it to rules carrying every listed tag.

      A filter that keeps no rule still exits 0 — a report asserts nothing, so
      an empty one is an answer — but it says which emptiness it is, naming the
      tags it filtered on and the ones the manifest declares. `--is-fresh` over
      the same selection is refused instead (exit 7): that one is an assertion,
      and an assertion over nothing passes without having checked anything.
    ],
  ),
  "--status=json": (
    summary: [The same report as JSON, with every resolved input, its hash, and
      what the cached record saw.],
    detail: [
      This is the form to reach for when a rule is stale and the question is
      _which input moved_: the resolved set and the recorded set are both in
      there, so a diff is a `jq` away.
    ],
  ),
  "--status=json-schema": (
    summary: [Print the JSON Schema for `--status=json`, so a consumer can
      validate what it parses.],
  ),
  "--is-fresh": (
    summary: [Assert freshness without running anything: exit 0 when fresh,
      exit 1 when not.],
    detail: [
      The inverse of wrapping. `mmz <command>` runs a stale command;
      `mmz --is-fresh -- <command>` refuses it. With no command it gates every
      rule at once; with `--tag` it gates the tagged subset. A non-fresh gate
      names each offender and why, then prints one hint to re-run the listed
      commands under mmz — a standalone run is not observed, so it leaves the
      rule exactly as stale as it found it.

      A gate that selected no rule at all is refused with exit 7 rather than
      passing: a typo'd tag, a renamed one, or a rule that lost its `tags:`
      entry would otherwise be indistinguishable from a green build.
    ],
  ),
  "--prune": (
    summary: [Delete cache records whose rule no longer exists in the
      manifest.],
    detail: [
      Renaming or removing a rule orphans its record; nothing else collects
      them, because mmz never deletes state it cannot prove is unclaimed.
    ],
  ),
  "--import": (
    summary: [Copy cache records in from another checkout of the same repo,
      such as the worktree being landed.],
    detail: [
      Each checkout keeps its own gitignored cache, so work that passed the
      gate in a sibling git worktree still reads stale in the primary one after
      a fast-forward. Run from the primary checkout and pointed at the worktree,
      `--import` copies the records over. A worktrunk
      `pre-remove` hook does it as the worktree goes away. The hook runs inside
      that worktree, so it steps into the primary first:

      ```toml
      [pre-remove]
      mmz = "cd {{ primary_worktree_path }} && mmz --import {{ worktree_path }}"
      ```

      Only records for rules this checkout's manifest declares are taken, and a
      record the primary already holds with a later `ran_at` is kept. mmz still
      judges every copied record against this tree: the input digest is built
      from repo-relative paths and content hashes, so a record for other inputs
      imports and reads stale, never fresh. It prints one line,
      `mmz: imported N records from <dir>`, and no rule names. Importing nothing
      is a success.

      A `<dir>` with no `.mmz/` in it, or one that resolves to this checkout
      however it is spelled, is a usage error and exits 2.
    ],
  ),
  "--schema": (
    summary: [Print the JSON Schema for `.mmz/config.yaml`.],
    detail: [
      The same bytes the manifest reference on this site is generated from, and
      the same schema the `$schema` line `--init` writes points at.
    ],
  ),
  "--schema=fragment": (
    summary: [Print the JSON Schema for a file named in a manifest's
      `imports:` list.],
    detail: [
      Narrower than `--schema`: a fragment may not set a root-only policy
      key, so validating it against the config
      schema instead would accept documents mmz rejects. Point a fragment's
      own `# yaml-language-server: $schema=…` line here.
    ],
  ),
  "--dump-config": (
    summary: [Print the manifest mmz actually assembled — its effective
      policy plus every scope, probe and command — with the source file
      behind each one.],
    detail: [
      Leads with the source list in load order, so the import graph is
      visible before the entries it fed are, then the effective policy values
      it prints (defaulted ones marked, since they
      can only come from the root manifest), then each scope, probe and
      command annotated with its own file. Read-only, and prints the merged
      model only *after* validation — it is not a debugging aid for a
      manifest that fails to merge; that error already names both files.
    ],
  ),
  "--dump-config=json": (
    summary: [The same dump as JSON: a `policy` object plus a `source` on
      every scope, probe and command.],
    detail: [
      Aimed at a gate hook: a generator that emits a fragment can assert the
      fragment it wrote is the one actually in effect, not merely present on
      disk.
    ],
  ),
  "--version": (
    summary: [Print the version, and how many languages this build can parse.],
    detail: [
      The count is there because a version number does not identify a binary on
      its own: which grammars mmz carries is a compile-time choice, so the
      release publishes two builds under one version — `mmz`, parsing Rust
      alone, and `mmz-full`, parsing all of them. `(1 ast lang)` and
      `(28 ast langs)` are what tells them apart.

      A count rather than the list, because twenty-eight names would bury the
      version. _Which_ languages is answered where the answer is actionable: a
      `lang:` this build lacks fails naming every language it does carry, and
      the feature flag that would add the one you asked for.

      Twenty-eight against twenty-seven grammar crates — `typescript` and `tsx`
      are two names a manifest may write and one crate on disk.
    ],
  ),
  "--help": (summary: [Print the usage text, including the exit-code table.]),
)
