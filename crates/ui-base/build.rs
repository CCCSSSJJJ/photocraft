//! Embeds the craft-i18n interface catalogs. Nothing is read at run time.
//!
//! - `CRAFT_I18N_DIR`, a craft-i18n checkout (storytold/craft-i18n, at the SHA in
//!   `craft-i18n.rev`): `craft_i18n.rs` holds `CRAFT_I18N`, one (locale, shared catalog, PhotoCraft
//!   catalog) entry per locale that has a `photocraft.tsv`, embedded raw. When unset, the build
//!   falls back to the vendored checkout at `vendor/craft-i18n` in this repository (locales and
//!   licence files only). If that is missing too (a warning), the interface is English only; with
//!   `CRAFT_I18N_REQUIRED=1` (CI and releases) that is an error instead. Recipe: craft-i18n's
//!   `docs/integration.md`.

use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};

fn main() {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("craft_i18n.rs");
    if let Err(e) = std::fs::write(&out, craft_i18n()) {
        println!("cargo::error=writing {}: {e}", out.display());
    }
}

/// The catalog this app reads in each locale: `locales/<locale>/photocraft.tsv`.
const APP_CATALOG: &str = "photocraft.tsv";

/// Resolve `rel` against `CARGO_MANIFEST_DIR` without `canonicalize` (Windows `\\?\` breaks
/// `include_str!`).
fn absolute_from_manifest(rel: &str) -> PathBuf {
    let mut p = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    for c in Path::new(rel).components() {
        match c {
            Component::ParentDir => {
                p.pop();
            }
            Component::Normal(s) => p.push(s),
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => {}
        }
    }
    p
}

/// Directory to embed: `CRAFT_I18N_DIR` if set, else the vendored `vendor/craft-i18n`.
fn craft_i18n_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("CRAFT_I18N_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let vendor = absolute_from_manifest("../../vendor/craft-i18n");
    if vendor.join("locales").is_dir() {
        Some(vendor)
    } else {
        None
    }
}

/// `CRAFT_I18N` from `CRAFT_I18N_DIR` or the vendored checkout: the `Embedded` list the craft-i18n
/// crate reads.
fn craft_i18n() -> String {
    println!("cargo::rerun-if-env-changed=CRAFT_I18N_DIR");
    println!("cargo::rerun-if-env-changed=CRAFT_I18N_REQUIRED");
    let required = std::env::var("CRAFT_I18N_REQUIRED").is_ok_and(|v| v.trim() == "1");
    let entries = match craft_i18n_dir() {
        // Not canonicalized: on Windows that gives `\\?\C:\…`, which `include_str!` can't read.
        Some(dir) => match locales(&dir.join("locales")) {
            Ok(entries) => entries,
            Err(e) => {
                let level = if required { "error" } else { "warning" };
                println!("cargo::{level}=CRAFT_I18N_DIR: {e}; the interface is English only");
                Vec::new()
            }
        },
        None => {
            if required {
                println!(
                    "cargo::error=CRAFT_I18N_REQUIRED=1 but CRAFT_I18N_DIR is unset and vendor/craft-i18n is missing: a release must embed the translations"
                );
            }
            Vec::new()
        }
    };
    let mut o = String::from("/// (locale, shared catalog, PhotoCraft's catalog), one entry per locale; \"\" for a missing file.\n");
    o.push_str("pub static CRAFT_I18N: &craft_i18n::Embedded = &[\n");
    for (code, shared, app) in entries {
        // `{:?}` escapes the path (Windows backslashes) as a Rust string literal.
        let shared = shared.map_or_else(|| "\"\"".to_string(), |p| format!("include_str!({p:?})"));
        let _ = writeln!(o, "    ({code:?}, {shared}, include_str!({app:?})),");
        }
    o.push_str("];\n");
    o
}

/// One embedded locale: its code, its `common.tsv` if it has one, and its PhotoCraft catalog.
type Locale = (String, Option<PathBuf>, PathBuf);

/// Every locale under `dir` with PhotoCraft's catalog, by code. An error when `dir` isn't a
/// craft-i18n `locales/` directory.
fn locales(dir: &Path) -> Result<Vec<Locale>, String> {
    // Build scripts run in the crate's directory and `include_str!` resolves against the
    // generated file, so a relative path would mean two different places.
    if !dir.is_absolute() {
        return Err(format!("{} is not an absolute path", dir.display()));
    }
    // Before read_dir, so a checkout that appears later reruns the script.
    println!("cargo::rerun-if-changed={}", dir.display());
    let list = std::fs::read_dir(dir).map_err(|e| format!("{} is not a craft-i18n checkout ({e})", dir.display()))?;
    let mut out = Vec::new();
    for entry in list.flatten() {
        let path = entry.path();
        let Some(code) = path.file_name().and_then(|n| n.to_str()).map(str::to_string) else { continue };
        let app = path.join(APP_CATALOG);
        if !app.is_file() {
            continue;
        }
        println!("cargo::rerun-if-changed={}", app.display());
        let shared = Some(path.join("common.tsv")).filter(|p| p.is_file());
        if let Some(p) = &shared {
            println!("cargo::rerun-if-changed={}", p.display());
        }
        out.push((code, shared, app));
    }
    if out.is_empty() {
        return Err(format!("{} has no locale with a {APP_CATALOG}", dir.display()));
    }
    out.sort();
    Ok(out)
}
