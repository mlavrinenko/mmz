//! `mmz --init`: scaffold a starter `.mmz/config.yaml` in the working directory,
//! alongside a `.mmz/.gitignore` so the cache self-ignores without the consumer
//! touching their root `.gitignore`.

use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::error::{Error, Result};
use crate::manifest::{CONFIG_DIR, project_root};

/// Config file name written inside [`CONFIG_DIR`] by [`init`].
const CONFIG_NAME: &str = "config.yaml";

/// Contents of the `.mmz/.gitignore` [`init`] writes: ignore the cache subtree,
/// keep the tracked config and this file itself. mmz writes this only here — the
/// cache-write path never creates a `.gitignore`.
const CACHE_GITIGNORE: &str =
    "# Throwaway mmz cache; the config beside it stays tracked.\n/cache/\n";

/// A starter manifest with no project-specific rules. Only the project knows
/// which inputs can affect a command's result.
///
/// The `$schema` URL is pinned to the version that scaffolded the file (the
/// `v{version}` git tag), not `main`, so each project validates against the
/// schema its mmz was built for even when projects pin different versions.
pub const TEMPLATE: &str = concat!(
    "# yaml-language-server: $schema=https://raw.githubusercontent.com/mlavrinenko/mmz/v",
    env!("CARGO_PKG_VERSION"),
    "/schema/mmz.schema.json

# Name groups of files under scopes, then list them in each command's inputs.
scopes: {}
commands: []

on_hit: \"mmz: skipped {cache:command} (inputs unchanged)\"
"
);

/// Writes [`TEMPLATE`] to `.mmz/config.yaml` under `cwd`, creating `.mmz` and a
/// `.mmz/.gitignore` that ignores the cache subtree. Returns the config path.
/// The manifest is the one `MMZ_CONFIG` names when set, otherwise
/// `.mmz/config.yaml`.
///
/// # Errors
///
/// Returns [`Error::ManifestExists`] if a config is already present (so an
/// existing one is never clobbered), or [`Error::InitWrite`] naming the path a
/// write failed on.
pub fn init(cwd: &Path) -> Result<PathBuf> {
    init_with_config(cwd, &Config::resolve(None))
}

/// Like [`init`], with the manifest selection resolved by the caller. An
/// explicit config path scaffolds that file instead of `.mmz/config.yaml`,
/// creating its parent directory when needed; the cache `.gitignore` still sits
/// under `.mmz` at the project root the manifest defines.
///
/// # Errors
///
/// Same as [`init`]: [`Error::ManifestExists`] when the target already exists,
/// [`Error::InitWrite`] when a directory or file cannot be written, or
/// [`Error::Internal`] for a path with no parent directory.
pub fn init_with_config(cwd: &Path, config: &Config) -> Result<PathBuf> {
    let path = match config.path() {
        Some(path) if path.is_absolute() => path.to_path_buf(),
        Some(path) => cwd.join(path),
        None => cwd.join(CONFIG_DIR).join(CONFIG_NAME),
    };
    if path.exists() {
        return Err(Error::ManifestExists { path });
    }
    let parent = path
        .parent()
        .ok_or_else(|| Error::Internal("config path has no parent directory".to_owned()))?;
    std::fs::create_dir_all(parent).map_err(|source| init_write(parent, source))?;
    // Never clobber a customized ignore file that a prior run or the user wrote.
    let ignore_dir = project_root(&path)?.join(CONFIG_DIR);
    std::fs::create_dir_all(&ignore_dir).map_err(|source| init_write(&ignore_dir, source))?;
    let ignore = ignore_dir.join(".gitignore");
    if !ignore.exists() {
        std::fs::write(&ignore, CACHE_GITIGNORE).map_err(|source| init_write(&ignore, source))?;
    }
    std::fs::write(&path, TEMPLATE).map_err(|source| init_write(&path, source))?;
    Ok(path)
}

/// Names the path a scaffold write refused, so the failure says whether it was
/// the directory, the cache ignore file, or the manifest itself.
fn init_write(path: &Path, source: std::io::Error) -> Error {
    Error::InitWrite {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::{CACHE_GITIGNORE, CONFIG_NAME, TEMPLATE, init};
    use crate::manifest::{CONFIG_DIR, Manifest};

    #[test]
    fn template_is_valid_without_project_inputs_or_commands() {
        let manifest: Manifest = serde_yaml_ng::from_str(TEMPLATE).expect("template parses");
        manifest.validate().expect("template validates");
        assert!(manifest.scopes.is_empty());
        assert!(manifest.probes.is_empty());
        assert!(manifest.commands.is_empty());
    }

    #[test]
    fn template_pins_schema_to_this_version() {
        let pinned = format!("mmz/v{}/schema/mmz.schema.json", env!("CARGO_PKG_VERSION"));
        assert!(
            TEMPLATE.contains(&pinned),
            "schema URL pins the build version"
        );
        assert!(
            !TEMPLATE.contains("/main/"),
            "no floating main ref in the scaffolded schema URL"
        );
    }

    #[test]
    fn template_scaffolds_a_configured_on_hit() {
        let manifest: Manifest = serde_yaml_ng::from_str(TEMPLATE).expect("template parses");
        assert_eq!(
            manifest.on_hit.as_deref(),
            Some("mmz: skipped {cache:command} (inputs unchanged)"),
            "init ships an on_hit notice using a cache macro"
        );
    }

    #[test]
    fn writes_then_refuses_to_clobber() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = init(dir.path()).expect("first init writes");
        assert_eq!(path, dir.path().join(CONFIG_DIR).join(CONFIG_NAME));
        assert!(path.is_file(), "config written");
        assert!(init(dir.path()).is_err(), "second init refuses to clobber");
    }

    #[test]
    fn writes_a_gitignore_that_covers_the_cache() {
        let dir = tempfile::tempdir().expect("tempdir");
        init(dir.path()).expect("init writes");
        let ignore = dir.path().join(CONFIG_DIR).join(".gitignore");
        let body = std::fs::read_to_string(&ignore).expect("gitignore written");
        assert_eq!(body, CACHE_GITIGNORE, "ignores the cache subtree");
        assert!(body.contains("/cache/"), "the default cache_dir is covered");
    }
}
