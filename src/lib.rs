//! `mmz` is a memoized command runner.
//!
//! Prefix any command with `mmz`. A `.mmz/config.yaml` manifest declares named input
//! scopes and command rules that reference them; `--config <path>` or
//! `MMZ_CONFIG` can name another manifest (see [`config`]). When the invoked
//! command matches a rule and that rule's inputs are byte-for-byte unchanged
//! since the command last succeeded, `mmz` skips execution and exits 0;
//! otherwise it runs the command, streams its output, and records the new state
//! on success. A rule may also declare `outputs` — literal artifact paths whose
//! absence voids the record, however the inputs hash (see [`outputs`]) — and
//! draw an input from a named command's stdout rather than a file (see
//! [`probe`]).
//!
//! The cache identity is the matched rule, so the operator controls
//! granularity through how specifically rules are written. State lives in a
//! gitignored cache directory (`.mmz/cache` by default) and is throwaway.
//!
//! # Use as a library
//!
//! The binary is a thin wrapper over this crate; the same entry points are
//! public. [`run`] memoizes one invocation against the nearest manifest,
//! returning the exit code to propagate:
//!
//! ```no_run
//! use std::path::Path;
//!
//! let argv = vec!["cargo".to_owned(), "test".to_owned()];
//! let exit_code: u8 = mmz::run(&argv, Path::new("."))?;
//! # let _ = exit_code;
//! # Ok::<(), mmz::Error>(())
//! ```
//!
//! [`status::report_json`] renders the freshness report, [`freshness::evaluate`]
//! gates a rule's freshness without running it, [`prune::prune`] sweeps orphaned
//! records, and [`Manifest`] loads and validates a `.mmz/config.yaml` for callers
//! that want the parsed model directly.
//!
//! Modules: the manifest ([`manifest`]), manifest-path resolution ([`config`]),
//! fragment import resolution and merge
//! ([`compose`]), `imports:` path resolution ([`import_paths`]), the source
//! of every scope, probe and command a merge produces ([`provenance`]),
//! pattern resolution ([`resolve`]), content hashing ([`hashing`]),
//! command-driven inputs ([`probe`]), in-process AST matching ([`ast`]),
//! declared artifact outputs
//! ([`outputs`]), rule matching ([`matcher`]), glob-fanned parametric rules
//! ([`parametric`]), the cache ([`cache`]), cache-hit notices ([`notice`]), the
//! process clock ([`clock`]), the run-anyway switch ([`disable`]), the run
//! report ([`report`]), record expiry ([`ttl`]), and the orchestration engine
//! ([`engine`]). The `mmz --…` actions live in [`init`], [`schema`], [`status`], [`freshness`],
//! [`prune`], [`import_records`], and [`dump`].
//!
//! # Reproducible output
//!
//! Anything mmz prints or stamps with a time reads one clock, resolved once per
//! invocation and threaded down. Set `MMZ_NOW` to a Unix epoch in seconds and a
//! record's `ran_at` and `mmz --status`'s ages become facts a build can capture;
//! leave it unset and mmz reads the system clock. A rule's `ttl` is aged against
//! the same clock, so the pin also decides which records have expired. See
//! [`clock`].

/// The in-process AST matcher a probe's `ast:` key selects with, and the
/// failure type [`probe::ProbeFailure::Ast`] carries. Public because a missing
/// grammar is answered by a build flag, and a library caller matching on
/// that case needs the variant rather than a rendered string.
pub mod ast;
pub mod cache;
pub mod clock;
pub mod compose;
pub mod config;
pub mod disable;
pub mod dump;
pub mod engine;
pub mod error;
pub mod freshness;
pub mod hashing;
pub mod import_paths;
pub mod import_records;
pub mod init;
pub mod manifest;
pub mod matcher;
pub mod notice;
pub mod outputs;
pub mod parametric;
pub mod probe;
pub mod provenance;
pub mod prune;
pub mod report;
pub mod resolve;
pub mod schema;
pub mod status;
pub mod ttl;

/// Which grammars this build carries, and how `lang:` and a file extension
/// reach one. Internal: the set is a build-time fact mmz reports through
/// errors and `--dump-config`, never a type a caller holds.
mod ast_lang;

/// How one matched node becomes the bytes an `ast:` probe hashes. Internal for
/// the same reason [`json`] is: bytes in, bytes out.
mod ast_render;

/// The in-process jq engine a probe's `json:` key selects with. Internal: it
/// takes bytes and a program and hands back bytes, so no jaq type reaches a
/// library caller's signature and the engine stays swappable.
mod json;

/// Whether a chosen set of rules is something to gate or report on, and what
/// to say when it came out empty. Internal: it decides the wording of an
/// error and of one report line, neither of which a library caller composes.
mod selection;

/// What mmz does with a signal it receives while the wrapped command runs.
/// Internal: [`run`] applies it to every command it spawns, and no signal type
/// reaches a library caller's signature.
mod signals;

pub use engine::{run, run_with_config};
pub use error::{Error, Result};
pub use manifest::Manifest;
