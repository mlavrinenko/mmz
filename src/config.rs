//! Where the manifest comes from: an explicit `--config <path>` or
//! `MMZ_CONFIG`, or upward discovery of `.mmz/config.yaml`.
//!
//! An explicit path wins over the environment variable. Both are resolved once
//! per invocation and threaded into every entry point that loads a manifest, so
//! a relative path resolves against the working directory and the explicit
//! choice is never mixed with discovery halfway through an action. Unset or
//! empty `MMZ_CONFIG` leaves discovery unchanged.
//!
//! The manifest's directory anchors relative scopes, probes, outputs and
//! `cache_dir`. A manifest sitting directly inside `.mmz` keeps the old rule:
//! its project root is the directory holding `.mmz`, not `.mmz` itself.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::manifest::{Located, Manifest};

/// Environment variable naming the manifest to use instead of searching.
pub const VAR: &str = "MMZ_CONFIG";

/// The resolved choice of manifest path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    path: Option<PathBuf>,
}

impl Config {
    /// Resolves the manifest choice for this process: an explicit CLI path
    /// wins over `MMZ_CONFIG`; an empty variable is treated as unset.
    #[must_use]
    pub fn resolve(cli: Option<PathBuf>) -> Self {
        Self::from_raw(cli, std::env::var_os(VAR))
    }

    /// Discovery only, ignoring both the CLI and the environment.
    #[must_use]
    pub const fn discover() -> Self {
        Self { path: None }
    }

    /// An explicit manifest path.
    #[must_use]
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self {
            path: Some(path.into()),
        }
    }

    /// Builds from a CLI value and `MMZ_CONFIG`'s raw value, `None` when unset.
    /// Split out from [`Config::resolve`] so precedence and the empty-value
    /// rule are unit-testable without setting an environment variable.
    fn from_raw(cli: Option<PathBuf>, env: Option<OsString>) -> Self {
        let path = cli.or_else(|| env.filter(|value| !value.is_empty()).map(PathBuf::from));
        Self { path }
    }

    /// The explicit manifest path, if one was named.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Locates the manifest for `cwd`: the explicit path when one was named,
    /// otherwise the nearest `.mmz/config.yaml` searching upward.
    ///
    /// # Errors
    ///
    /// Returns [`crate::error::Error::ManifestUnreadable`] when the explicit
    /// path cannot be read or resolved, [`crate::error::Error::NoManifest`] when
    /// discovery finds none, or any load, merge or validation error from
    /// [`Located::at`].
    pub fn locate(&self, cwd: &Path) -> Result<Located> {
        match &self.path {
            Some(path) => Located::at(&resolve(cwd, path)),
            None => Manifest::locate(cwd),
        }
    }
}

/// Resolves `path` against `cwd` unless it is absolute.
fn resolve(cwd: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use super::{Config, VAR, resolve};

    #[test]
    fn cli_wins_over_the_environment() {
        let config = Config::from_raw(
            Some(PathBuf::from("from-cli.yaml")),
            Some(OsString::from("from-env.yaml")),
        );
        assert_eq!(config.path(), Some(Path::new("from-cli.yaml")));
    }

    #[test]
    fn the_environment_is_used_when_cli_is_absent() {
        let config = Config::from_raw(None, Some(OsString::from("from-env.yaml")));
        assert_eq!(config.path(), Some(Path::new("from-env.yaml")));
    }

    #[test]
    fn unset_and_empty_mean_discovery() {
        assert_eq!(Config::from_raw(None, None), Config::discover());
        assert_eq!(
            Config::from_raw(None, Some(OsString::new())),
            Config::discover()
        );
    }

    #[test]
    fn relative_paths_resolve_against_cwd_and_absolute_paths_stay_as_written() {
        let cwd = Path::new("/tmp/project");
        assert_eq!(
            resolve(cwd, Path::new("mmz.yaml")),
            PathBuf::from("/tmp/project/mmz.yaml")
        );
        assert_eq!(
            resolve(cwd, Path::new("/etc/mmz.yaml")),
            PathBuf::from("/etc/mmz.yaml")
        );
    }

    #[test]
    fn the_environment_variable_has_a_stable_name() {
        assert_eq!(VAR, "MMZ_CONFIG");
    }
}
