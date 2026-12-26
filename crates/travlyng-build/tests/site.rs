//! Output tests: determinism, nothing private shipped, route pages complete.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use travlyng_build::{build_db, build_site, db_path, site_dir};
use travlyng_model::load;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn out_dir(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn build(name: &str) -> PathBuf {
    let out = out_dir(name);
    build_db(&data_dir(), &out).expect("db");
    build_site(&out).expect("site");
    out
}

/// Every file under `dir` as relative path -> bytes.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p.strip_prefix(base).unwrap().to_string_lossy().into_owned();
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut m = BTreeMap::new();
    walk(dir, dir, &mut m);
    m
}

#[test]
fn build_is_deterministic() {
    let a = build("determinism-a");
    let b = build("determinism-b");
    let (fa, fb) = (files(&site_dir(&a)), files(&site_dir(&b)));
    assert!(
        fa.len() > 20,
        "expected a full site, got {} files",
        fa.len()
    );
    assert_eq!(
        fa.keys().collect::<Vec<_>>(),
        fb.keys().collect::<Vec<_>>(),
        "file lists differ"
    );
    for (name, bytes) in &fa {
        assert!(
            bytes == &fb[name],
            "site file differs between builds: {name}"
        );
    }
    let (da, db) = (
        std::fs::read(db_path(&a)).unwrap(),
        std::fs::read(db_path(&b)).unwrap(),
    );
    assert!(da == db, "SQLite files are not byte-identical");
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&#38;")
        .replace('<', "&#60;")
        .replace('>', "&#62;")
        .replace('"', "&#34;")
        .replace('\'', "&#39;")
}

#[test]
fn site_ships_no_private_files_or_review_notes() {
    let out = build("leak-check");
    let site = files(&site_dir(&out));
    for name in site.keys() {
        assert!(
            !name.ends_with(".sqlite") && !name.ends_with(".yaml") && !name.ends_with(".yml"),
            "private file in site: {name}"
        );
    }
    let loaded = load(&data_dir());
    let mut notes = Vec::new();
    let mut add = |r: &Option<travlyng_model::Review>| {
        if let Some(r) = r {
            notes.extend(r.notes.iter().filter(|n| n.chars().count() > 20).cloned());
        }
    };
    loaded.places.values().for_each(|i| add(&i.data.review));
    loaded.links.values().for_each(|i| add(&i.data.review));
    loaded.routes.values().for_each(|i| add(&i.data.review));
    loaded
        .constraints
        .values()
        .for_each(|i| add(&i.data.review));
    assert!(
        notes.len() > 20,
        "expected many review notes, found {}",
        notes.len()
    );
    for (name, bytes) in &site {
        let text = String::from_utf8_lossy(bytes);
        assert!(
            !text.contains("review.notes"),
            "internal wording 'review.notes' in {name}"
        );
        for n in &notes {
            let json = serde_json::to_string(n).unwrap();
            let json = &json[1..json.len() - 1];
            assert!(
                !text.contains(n.as_str())
                    && !text.contains(&html_escape(n))
                    && !text.contains(json),
                "review note leaked into {name}: {n}"
            );
        }
    }
}

fn read_sources(dir: &Path, out: &mut String) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            read_sources(&p, out);
        } else {
            out.push_str(&std::fs::read_to_string(&p).unwrap());
        }
    }
}

#[test]
fn renderer_never_reads_review_notes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut src = String::new();
    read_sources(&root.join("src/render"), &mut src);
    read_sources(&root.join("../../site/templates"), &mut src);
    assert!(src.len() > 1000, "render sources not found");
    assert!(
        !src.contains("review_notes"),
        "render module or templates mention review_notes"
    );
}

#[test]
fn route_pages_show_variants_alternatives_and_map_links() {
    let out = build("route-pages");
    let site = site_dir(&out);
    let loaded = load(&data_dir());
    for (slug, route) in &loaded.routes {
        let html = std::fs::read_to_string(site.join(format!("routes/{slug}/index.html"))).unwrap();
        let text = html.replace("&#38;", "&");
        for v in &route.data.variants {
            let kind = v.kind.as_deref().unwrap();
            let want = format!("{} variant", kind[..1].to_uppercase() + &kind[1..]);
            assert!(html.contains(&want), "{slug}: missing '{want}'");
        }
        let mut legs = 0;
        let mut alts = 0;
        for v in &route.data.variants {
            legs += v.stops.len() - 1;
            for s in &v.stops {
                for a in &s.alternatives {
                    alts += 1;
                    let name = loaded.places[a.place()].data.name.clone().unwrap();
                    assert!(html.contains(&name), "{slug}: alternative {name} not shown");
                }
            }
        }
        let leg_links = text.matches("Open this leg in Google Maps").count();
        assert_eq!(leg_links, legs, "{slug}: one Maps link per leg");
        assert!(
            text.contains("https://www.google.com/maps/dir/?api=1&origin="),
            "{slug}: no directions url"
        );
        let has_via = route
            .data
            .variants
            .iter()
            .any(|v| v.stops.iter().any(|s| !s.via.is_empty()));
        assert_eq!(
            text.contains("&waypoints="),
            has_via,
            "{slug}: via places as waypoints"
        );
        if alts > 0 {
            assert!(
                html.contains("Stay nearby instead"),
                "{slug}: alternatives block"
            );
        }
        assert!(
            html.contains("Permits and limits"),
            "{slug}: permits summary"
        );
    }
}

#[test]
fn pages_use_relative_links_and_no_external_assets() {
    let out = build("relative-links");
    for (name, bytes) in files(&site_dir(&out)) {
        if !name.ends_with(".html") {
            continue;
        }
        let html = String::from_utf8(bytes).unwrap();
        for attr in ["href=\"", "src=\""] {
            for part in html.split(attr).skip(1) {
                let url = part.split('"').next().unwrap();
                let ok = url.starts_with("https://www.google.com/maps/")
                    || !url.contains("://") && !url.starts_with('/');
                // Source links point at the sources themselves and are the only other external links.
                let source_link = url.starts_with("http") && html.contains("class=\"sources\"");
                assert!(ok || source_link, "{name}: non-relative link {url}");
            }
        }
        assert!(
            !html.contains("<link rel=\"stylesheet\" href=\"http"),
            "{name}: remote css"
        );
        assert!(
            !html.contains("<script src=\"http"),
            "{name}: remote script"
        );
    }
}

#[test]
fn db_refuses_to_write_when_validation_fails() {
    let bad = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bad-enum-value");
    let out = out_dir("refuse");
    let err = build_db(&bad, &out).expect_err("invalid data must not build");
    assert!(err.contains("validation failed"), "{err}");
    assert!(!db_path(&out).exists(), "database written despite errors");
}

#[test]
fn minimal_valid_fixture_builds() {
    let ok = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid");
    let out = out_dir("valid-fixture");
    build_db(&ok, &out).expect("db");
    build_site(&out).expect("site");
    assert!(site_dir(&out).join("index.html").exists());
}
