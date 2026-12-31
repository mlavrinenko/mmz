// Source for README.md. Render with `just docs md`.
#import "lib.typ": fact, www-label, www-link

#metadata((
  output: "README.md",
)) <mmz-md>

#let site = fact("site-pages")

// A centered h1 survives both typlite and GitHub's HTML sanitizer.
#html.elem("h1", attrs: (align: "center"))[
  #html.elem("img", attrs: (
    src: "https://raw.githubusercontent.com/mlavrinenko/mmz/main/www/assets/images/logo.svg",
    alt: "",
    width: "40",
    align: "absmiddle",
  ))
  mmz
]

#link("https://github.com/mlavrinenko/mmz/actions/workflows/ci.yml")[#html.elem(
  "img",
  attrs: (
    src: "https://github.com/mlavrinenko/mmz/actions/workflows/ci.yml/badge.svg",
    alt: "CI",
  ),
)]
#link("https://crates.io/crates/mmz")[#html.elem("img", attrs: (
  src: "https://img.shields.io/crates/v/mmz.svg",
  alt: "crates.io",
))]
#link("LICENSE-MIT")[#html.elem("img", attrs: (
  src: "https://img.shields.io/crates/l/mmz.svg",
  alt: "License: MIT",
))]
#link("CONTRIBUTING.md")[#html.elem("img", attrs: (
  src: "https://img.shields.io/badge/contributions-welcome-brightgreen.svg",
  alt: "Contributions welcome",
))]

Skip a command if its inputs haven't changed since its last successful run.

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

= Before you push

Check every command tagged `gate` without running it again:

```bash
mmz --is-fresh --tag gate   # exit 0: both checks passed

# Edit tests/fixtures/order.json.
mmz --is-fresh --tag gate   # exit 1: cargo test is stale
mmz cargo check             # skipped
mmz cargo test              # runs
mmz --is-fresh --tag gate   # exit 0: both checks passed
```

Put `mmz --is-fresh --tag gate` in a Git `pre-push` hook to block the push if
any tagged check is stale in the current worktree.

= Documentation

#list(..site.groups.map(group => {
  let routes = site
    .pages
    .keys()
    .filter(route => site.pages.at(route).group == group)
  let links = routes.map(route => www-link(route, www-label(route)))
  [*#group:* #links.join([ · ])]
}))

Append `index.md` to any of these links for Markdown, or point your agent at
#link(site.url + "/llms.txt")[llms.txt].
