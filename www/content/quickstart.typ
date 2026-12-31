#import "../utils/page.typ": page
#import "../utils/ui.typ": callout, listing, transcript
#import "../utils/site.typ": PKG_VERSION, REPO, u

#let meta = (
  route: "/quickstart/",
  label: "Quickstart",
  title: "Quickstart",
  summary: "Install mmz and watch a command skip.",
  group: "Start here",
  order: 1,
)
#metadata(meta) <page-meta>

#show: page.with(..meta)

= Install

```bash
cargo install mmz
```

Or download a pre-built binary from the
#link("https://github.com/mlavrinenko/mmz/releases/latest")[latest release]:
one archive per target, `.tar.gz` everywhere but Windows, each holding the
binary under its plain name so an extract leaves a runnable `mmz` behind.
`SHA256SUMS` beside them covers the set. With Nix,
`nix run github:mlavrinenko/mmz` runs it without installing anything.

Check what you got:

#transcript("version.txt")

The count in the brackets is the languages this build can parse with an
#link(u("/code/"))[`ast:` probe]. A grammar is not small, so which ones a binary
carries is settled when it is built, and each release publishes two:

#table(
  columns: 2,
  table.header([Build], [Parses]),
  [`mmz-<target>` — also what `cargo install mmz` and a bare `nix run` give
    you],
  [Rust, the one grammar the suite exercises],

  [`mmz-full-<target>` — also `nix build github:mlavrinenko/mmz#full`],
  [every
    language mmz has a grammar for, at about eight times the size],
)

Anything in between is a `cargo install mmz --features lang-python,lang-go`
away, and a probe naming a language your build lacks fails saying so, naming
the flag. Nothing is ever parsed as the wrong grammar to cover for it.

= Scaffold a manifest

Run `mmz --init` in the root of the project you want to memoize:

#transcript("init.txt")

The new `.mmz/config.yaml` has no rules. Fill in `scopes` and `commands` for
your project. The other file, `.mmz/.gitignore`, keeps the cache out of Git.

#listing("init-config.yaml", lang: "yaml")

The `$schema` line pins the schema to #raw("v" + PKG_VERSION), the version that
wrote the file. Editors with `yaml-language-server` can complete and validate
it as you type.

= Declare a rule

A rule pairs a command with its inputs. To try one, open
#link(REPO + "/tree/main/examples/demo")[`examples/demo`] in a checkout of the
repository. You'll need `sh` and `jq`. Skip `--init` here: the demo already
has this `.mmz/config.yaml`:

#listing("demo-config.yaml", lang: "yaml")

Both commands depend on the JSON files, the shell scripts and the version of
`jq`. Only `./bin/report.sh` needs to leave a file behind.

#callout("warn")[
  The one thing to get right: a rule's scopes must cover every file any matching
  invocation could depend on. Too broad costs a re-run; too narrow skips work
  that needed doing. When in doubt, widen the scope.
]

= Run it twice

Run `mmz ./bin/validate.sh` from `examples/demo`. The first run checks the data:

#transcript("run-cold.txt")

Run the same command again:

#transcript("run-warm.txt")

The files and `jq` version haven't changed, so the validation script is
skipped. A change to either would trigger another run.

= Check the status

Run `mmz ./bin/report.sh` to generate the report, then `mmz --status`:

#transcript("status.txt")

`--status` is read-only: it resolves and compares, and runs nothing. When a rule
is stale and you want to know _which_ input moved, `--status=json` carries every
resolved input, its hash, and what the record saw.

= Next

- #link(u("/concepts/"))[Concepts] — the model, and the correctness contract you
  are taking on.
- #link(u("/inputs/"))[Inputs] — scopes, the gitignore filter, and probes for
  the inputs that are not files.
- #link(u("/gating/"))[Gating with tags] — using `--is-fresh` to require that a
  check already passed.
- #link(u("/manifest/"))[Manifest reference] — every key, generated from the
  schema.
