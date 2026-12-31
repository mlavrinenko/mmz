<!-- Generated from docs/src/readme.typ by `just docs md`. Do not edit; edit the source. -->

<h1 align="center"><img src="https://raw.githubusercontent.com/mlavrinenko/mmz/main/www/assets/images/logo.svg" alt="" width="40" align="absmiddle" /> mmz</h1>

[<img src="https://github.com/mlavrinenko/mmz/actions/workflows/ci.yml/badge.svg" alt="CI" />](https://github.com/mlavrinenko/mmz/actions/workflows/ci.yml) [<img src="https://img.shields.io/crates/v/mmz.svg" alt="crates.io" />](https://crates.io/crates/mmz) [<img src="https://img.shields.io/crates/l/mmz.svg" alt="License: MIT" />](LICENSE-MIT) [<img src="https://img.shields.io/badge/contributions-welcome-brightgreen.svg" alt="Contributions welcome" />](CONTRIBUTING.md)

Skip a command if its inputs haven’t changed since its last successful run.

```bash
cargo install mmz # or nix shell github:mlavrinenko/mmz
mmz --init        # creates .mmz/config.yaml with no rules
```

For a Rust crate with test fixtures, replace the empty `scopes` and `commands`:

```yaml
scopes:
  rust: ["**/*.rs", "Cargo.toml", "Cargo.lock"]
  fixtures: ["tests/fixtures/**"]

commands:
  - name: cargo check
    match: exact
    inputs: [rust]
    tags: [gate]
  - name: cargo test
    match: exact
    inputs: [rust, fixtures]
    tags: [gate]
```

```bash
mmz cargo check   # runs
mmz cargo test    # runs

# Fix a typo in README.md.
mmz cargo check   # skipped
mmz cargo test    # skipped
```

## Before you push

Check every command tagged `gate` without running it again:

```bash
mmz --is-fresh --tag gate   # exit 0: both checks passed

# Edit tests/fixtures/order.json.
mmz --is-fresh --tag gate   # exit 1: cargo test is stale
mmz cargo check             # skipped
mmz cargo test              # runs
mmz --is-fresh --tag gate   # exit 0: both checks passed
```

Put `mmz --is-fresh --tag gate` in a Git `pre-push` hook to block the push if any tagged check is stale in the current worktree.

## Documentation

- **Start here:** [Overview](https://mlavrinenko.github.io/mmz/) · [Quickstart](https://mlavrinenko.github.io/mmz/quickstart/) · [Concepts](https://mlavrinenko.github.io/mmz/concepts/)
- **Writing a manifest:** [Inputs](https://mlavrinenko.github.io/mmz/inputs/) · [Code inputs](https://mlavrinenko.github.io/mmz/code/) · [Matching](https://mlavrinenko.github.io/mmz/matching/) · [Declared outputs](https://mlavrinenko.github.io/mmz/outputs/) · [Gating with tags](https://mlavrinenko.github.io/mmz/gating/) · [Composition](https://mlavrinenko.github.io/mmz/composition/)
- **Reference:** [Manifest reference](https://mlavrinenko.github.io/mmz/manifest/) · [CLI reference](https://mlavrinenko.github.io/mmz/cli/) · [Rust library](https://mlavrinenko.github.io/mmz/library/)
- **More:** [For AI agents](https://mlavrinenko.github.io/mmz/agents/) · [Comparison](https://mlavrinenko.github.io/mmz/comparison/)

Append `index.md` to any of these links for Markdown, or point your agent at [llms.txt](https://mlavrinenko.github.io/mmz/llms.txt).
