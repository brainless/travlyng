//! Build step for travlyng: validate YAML, generate SQLite, render the site.

use std::path::{Path, PathBuf};

pub mod date;
pub mod db;
pub mod render;
pub mod validate;

/// Where a build writes. `db` is `<out>/travlyng.sqlite`, the site is `<out>/site/`.
pub fn db_path(out: &Path) -> PathBuf {
    out.join("travlyng.sqlite")
}

pub fn site_dir(out: &Path) -> PathBuf {
    out.join("site")
}

/// Print validation diagnostics. Returns true when there are no errors.
pub fn run_validate(data: &Path) -> bool {
    let report = validate::validate(data, &validate::Options::default());
    for e in &report.errors {
        println!("{e}");
    }
    for w in &report.warnings {
        println!("warning: {w}");
    }
    println!(
        "{} error(s), {} warning(s)",
        report.errors.len(),
        report.warnings.len()
    );
    report.errors.is_empty()
}

/// Validate, then write the database. Refuses to write when validation has errors.
pub fn build_db(data: &Path, out: &Path) -> Result<(), String> {
    if !run_validate(data) {
        return Err("validation failed; database not written".into());
    }
    let loaded = travlyng_model::load(data);
    db::write(&loaded, &db_path(out)).map_err(|e| format!("database: {e}"))?;
    println!("wrote {}", db_path(out).display());
    Ok(())
}

/// Render the site from the database at `<out>/travlyng.sqlite`.
pub fn build_site(out: &Path) -> Result<(), String> {
    let n = render::render(&db_path(out), &site_dir(out)).map_err(|e| format!("site: {e}"))?;
    println!("wrote {n} files to {}", site_dir(out).display());
    Ok(())
}
