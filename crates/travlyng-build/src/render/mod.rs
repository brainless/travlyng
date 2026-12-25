//! Static site rendering. Reads only the SQLite database, never the YAML.
//! Pages are written under the output folder with relative links, so the site works
//! from any path.

mod fmt;
mod model;
mod pages;
mod svg;
mod views;

use askama::Template;
use serde::Serialize;
use std::path::Path;

pub use model::Res;

const CSS: &str = include_str!("../../../../site/assets/site.css");
const JS: &str = include_str!("../../../../site/assets/search.js");

#[derive(Serialize)]
struct SearchItem {
    #[serde(rename = "type")]
    kind: &'static str,
    slug: String,
    name: String,
    url: String,
    tags: Vec<String>,
    text: String,
}

fn write(out: &Path, rel: &str, content: &str) -> Res<()> {
    let path = out.join(rel);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, content)?;
    Ok(())
}

fn count_files(dir: &Path) -> usize {
    let mut n = 0;
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                n += count_files(&p);
            } else {
                n += 1;
            }
        }
    }
    n
}

fn lower(parts: &[&str]) -> String {
    parts
        .iter()
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Render the whole site into `out` (replaced). Returns the number of files written.
pub fn render(db_path: &Path, out: &Path) -> Res<usize> {
    let conn = model::open(db_path)?;
    let db = model::load(&conn)?;
    let ctx = pages::Ctx::new(&db);
    if out.exists() {
        std::fs::remove_dir_all(out)?;
    }
    std::fs::create_dir_all(out)?;

    write(out, "index.html", &ctx.overview().render()?)?;
    for r in db.routes.values() {
        write(
            out,
            &format!("routes/{}/index.html", r.slug),
            &ctx.route_page(r).render()?,
        )?;
    }
    for p in db.places.values() {
        write(
            out,
            &format!("places/{}/index.html", p.slug),
            &ctx.place_page(p).render()?,
        )?;
    }
    for c in db.constraints.values() {
        write(
            out,
            &format!("constraints/{}/index.html", c.slug),
            &ctx.constraint_page(c).render()?,
        )?;
    }
    write(
        out,
        "search/index.html",
        &views::SearchPage {
            layout: ctx.layout("../", "Search"),
        }
        .render()?,
    )?;

    let mut items: Vec<SearchItem> = Vec::new();
    for p in db.places.values() {
        items.push(SearchItem {
            kind: if p.kind == "sight" { "sight" } else { "place" },
            slug: p.slug.clone(),
            name: p.name.clone(),
            url: format!("places/{}/index.html", p.slug),
            tags: p.tags.clone(),
            text: lower(&[&p.name, &p.tags.join(" "), &p.description]),
        });
    }
    for r in db.routes.values() {
        let variants: Vec<&str> = r.variants.iter().map(|v| v.summary.as_str()).collect();
        items.push(SearchItem {
            kind: "route",
            slug: r.slug.clone(),
            name: r.name.clone(),
            url: format!("routes/{}/index.html", r.slug),
            tags: vec![],
            text: lower(&[&r.name, &r.summary, &variants.join(" ")]),
        });
    }
    for c in db.constraints.values() {
        items.push(SearchItem {
            kind: "constraint",
            slug: c.slug.clone(),
            name: c.name.clone(),
            url: format!("constraints/{}/index.html", c.slug),
            tags: vec![c.kind.clone()],
            text: lower(&[&c.name, &c.kind, &c.summary]),
        });
    }
    write(
        out,
        "search-index.json",
        &(serde_json::to_string(&items)? + "\n"),
    )?;

    write(out, "assets/site.css", CSS)?;
    write(out, "assets/search.js", JS)?;
    Ok(count_files(out))
}
