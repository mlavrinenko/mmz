//! A discovered manifest and the project root it is anchored to. Split out of
//! `manifest.rs` once that file reached its own line cap — a cohesive seam,
//! since everything here is about pairing one config file with the root its
//! relative paths resolve against, not a slice taken for size alone.
//! [`Located`] stays reachable at its original `crate::manifest::Located` path
//! via the re-export there, so nothing outside has to know the split happened.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::manifest::{CONFIG_DIR, Manifest};
use crate::provenance::Provenance;

/// A discovered manifest: the config file, the project root its relative paths
/// resolve against, the parsed, validated model, and the provenance of every
/// entry in it.
///
/// Config normally lives at `<root>/.mmz/config.yaml`, so the default project
/// root is the parent of `.mmz`. Input globs and `cache_dir` resolve against
/// `root`, never `.mmz`. An explicitly named config outside `.mmz` defaults to
/// its own directory instead, and a top-level `root:` overrides either default
/// (relative to the config file's directory unless absolute). Both paths are
/// canonical — see [`Located::at`] for why that is a property rather than an
/// accident.
#[derive(Debug)]
pub struct Located {
    /// The config file, canonicalized, for display and error messages.
    pub path: PathBuf,
    /// Project root: the top-level `root:` when set, otherwise the directory
    /// that holds `.mmz` (or the config's own directory), canonicalized.
    pub root: PathBuf,
    /// The parsed, validated manifest.
    pub manifest: Manifest,
    /// Which file contributed each scope, probe and command in `manifest`.
    pub provenance: Provenance,
}

impl Located {
    /// Loads and validates the manifest at `config`, pairing it with the
    /// project root its relative paths resolve against: the manifest's
    /// top-level `root:` when set (relative to the config file's directory
    /// unless absolute), otherwise the parent of the `.mmz` directory holding
    /// it when it sits directly in one, or its own directory otherwise;
    /// canonicalized.
    ///
    /// Canonical is load-bearing rather than tidy. Every path [`Provenance`]
    /// records is canonical, and rendering one root-relative is a
    /// `strip_prefix` of the two against each other (see
    /// [`Provenance::display`]) — so a root left as discovered, reached
    /// through a symlink, would render an in-tree fragment as an absolute
    /// path. Deriving the root from the *canonicalized* config path makes the
    /// two agree by construction rather than by the platform's habit of
    /// handing back an already-resolved `current_dir`, which a library caller
    /// passing its own path never goes through. The loader is handed the same
    /// root, so a composition error names a file exactly as a report does.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ManifestUnreadable`] when `config` cannot be
    /// canonicalized,
    /// [`Error::Internal`] when it has no project root (it always does in
    /// practice — `<root>/.mmz/config.yaml`), or any parse, import, merge or
    /// validation error [`crate::compose::load`] raises.
    pub fn at(config: &Path) -> Result<Self> {
        let path = std::fs::canonicalize(config).map_err(|source| Error::ManifestUnreadable {
            path: config.to_path_buf(),
            source,
        })?;
        let default_root = project_root(&path)?;
        let (manifest, provenance, root) = crate::compose::load(&path, &default_root)?;
        Ok(Self {
            path,
            root,
            manifest,
            provenance,
        })
    }
}

/// The default project root a manifest at `config` anchors when it has no
/// top-level `root:`: the directory holding `.mmz` when the config sits
/// directly inside one, otherwise the config's own directory.
///
/// `config` is expected to be canonical when this comes from [`Located::at`];
/// `init` calls it before the file exists, where canonicalization is not yet
/// possible but parent-directory spelling is already settled.
pub(crate) fn project_root(config: &Path) -> Result<PathBuf> {
    let parent = config
        .parent()
        .ok_or_else(|| Error::Internal("config path has no project root".to_owned()))?;
    let root = if parent.file_name().is_some_and(|name| name == CONFIG_DIR) {
        parent
            .parent()
            .ok_or_else(|| Error::Internal("config path has no project root".to_owned()))?
    } else {
        parent
    };
    Ok(root.to_path_buf())
}

#[cfg(test)]
#[path = "manifest_located_tests.rs"]
mod tests;
