//! SQLite generation (Epic 002, Scope 5).
//!
//! The database is written fresh on every build, rows are inserted in sorted order and
//! nothing time-dependent is stored, so the same data gives the same bytes.
//! The `review_notes` table is written for the maintainer's own queries. The renderer
//! never reads it.

use rusqlite::{Connection, Transaction, params};
use std::path::Path;
use travlyng_model::{
    Alternative, ConstraintBody, CostValue, Hours, Loaded, MonthsFact, Permits, Review, Source,
    ValidityValue,
};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

pub const SCHEMA: &str = "
CREATE TABLE places (
  slug TEXT PRIMARY KEY, name TEXT NOT NULL, kind TEXT, within TEXT,
  district TEXT, state TEXT,
  lat REAL, lon REAL, alt_lat REAL, alt_lon REAL,
  altitude_value REAL, altitude_min REAL, altitude_max REAL,
  description TEXT, review_status TEXT NOT NULL
);
CREATE TABLE place_tags (place TEXT NOT NULL, pos INTEGER NOT NULL, tag TEXT NOT NULL, PRIMARY KEY (place, pos));
CREATE TABLE item_constraints (owner_kind TEXT NOT NULL, owner_slug TEXT NOT NULL, pos INTEGER NOT NULL, constraint_slug TEXT NOT NULL, PRIMARY KEY (owner_kind, owner_slug, pos));
CREATE TABLE links (slug TEXT PRIMARY KEY, name TEXT NOT NULL, place_a TEXT NOT NULL, place_b TEXT NOT NULL, review_status TEXT NOT NULL);
CREATE TABLE link_modes (link TEXT NOT NULL, pos INTEGER NOT NULL, mode TEXT NOT NULL, hours_min REAL, hours_max REAL, note TEXT, PRIMARY KEY (link, pos));
CREATE TABLE link_notes (link TEXT NOT NULL, pos INTEGER NOT NULL, note TEXT NOT NULL, PRIMARY KEY (link, pos));
CREATE TABLE routes (slug TEXT PRIMARY KEY, name TEXT NOT NULL, start_place TEXT, end_place TEXT, summary TEXT, review_status TEXT NOT NULL);
CREATE TABLE variants (route TEXT NOT NULL, pos INTEGER NOT NULL, kind TEXT, summary TEXT, PRIMARY KEY (route, pos));
CREATE TABLE stops (route TEXT NOT NULL, variant_pos INTEGER NOT NULL, pos INTEGER NOT NULL, place TEXT NOT NULL, nights INTEGER, PRIMARY KEY (route, variant_pos, pos));
CREATE TABLE via (route TEXT NOT NULL, variant_pos INTEGER NOT NULL, stop_pos INTEGER NOT NULL, pos INTEGER NOT NULL, place TEXT NOT NULL, PRIMARY KEY (route, variant_pos, stop_pos, pos));
CREATE TABLE alternatives (route TEXT NOT NULL, variant_pos INTEGER NOT NULL, stop_pos INTEGER NOT NULL, pos INTEGER NOT NULL, place TEXT NOT NULL,
  via_from_prev_given INTEGER NOT NULL, via_to_next_given INTEGER NOT NULL, plain INTEGER NOT NULL, PRIMARY KEY (route, variant_pos, stop_pos, pos));
CREATE TABLE alternative_via (route TEXT NOT NULL, variant_pos INTEGER NOT NULL, stop_pos INTEGER NOT NULL, alt_pos INTEGER NOT NULL, direction TEXT NOT NULL, pos INTEGER NOT NULL, place TEXT NOT NULL,
  PRIMARY KEY (route, variant_pos, stop_pos, alt_pos, direction, pos));
CREATE TABLE excursions (route TEXT NOT NULL, variant_pos INTEGER NOT NULL, stop_pos INTEGER NOT NULL, pos INTEGER NOT NULL, name TEXT, hours_min REAL, hours_max REAL,
  PRIMARY KEY (route, variant_pos, stop_pos, pos));
CREATE TABLE excursion_sights (route TEXT NOT NULL, variant_pos INTEGER NOT NULL, stop_pos INTEGER NOT NULL, excursion_pos INTEGER NOT NULL, pos INTEGER NOT NULL, place TEXT NOT NULL,
  PRIMARY KEY (route, variant_pos, stop_pos, excursion_pos, pos));
CREATE TABLE excursion_notes (route TEXT NOT NULL, variant_pos INTEGER NOT NULL, stop_pos INTEGER NOT NULL, excursion_pos INTEGER NOT NULL, pos INTEGER NOT NULL, note TEXT NOT NULL,
  PRIMARY KEY (route, variant_pos, stop_pos, excursion_pos, pos));
CREATE TABLE constraints (slug TEXT PRIMARY KEY, name TEXT NOT NULL, type TEXT NOT NULL, summary TEXT, reported_on TEXT,
  road_status TEXT, road_detail TEXT, road_as_of TEXT, review_status TEXT NOT NULL);
CREATE TABLE constraint_months (constraint_slug TEXT NOT NULL, fact TEXT NOT NULL, pos INTEGER NOT NULL, month TEXT NOT NULL, PRIMARY KEY (constraint_slug, fact, pos));
CREATE TABLE constraint_month_facts (constraint_slug TEXT NOT NULL, fact TEXT NOT NULL, months_known INTEGER NOT NULL, note TEXT, PRIMARY KEY (constraint_slug, fact));
CREATE TABLE constraint_permits (constraint_slug TEXT NOT NULL, who TEXT NOT NULL, status TEXT, note TEXT,
  issuer TEXT, where_to_get TEXT, cost_text TEXT, cost_inr REAL, validity_text TEXT, validity_min_days REAL, validity_max_days REAL, group_size TEXT,
  PRIMARY KEY (constraint_slug, who));
CREATE TABLE constraint_permit_documents (constraint_slug TEXT NOT NULL, who TEXT NOT NULL, pos INTEGER NOT NULL, document TEXT NOT NULL, PRIMARY KEY (constraint_slug, who, pos));
CREATE TABLE constraint_events (constraint_slug TEXT NOT NULL, pos INTEGER NOT NULL, date TEXT, what TEXT, PRIMARY KEY (constraint_slug, pos));
CREATE TABLE constraint_details (constraint_slug TEXT NOT NULL, pos INTEGER NOT NULL, label TEXT, value TEXT, PRIMARY KEY (constraint_slug, pos));
CREATE TABLE constraint_altitudes (constraint_slug TEXT NOT NULL, pos INTEGER NOT NULL, place TEXT, min REAL, max REAL, PRIMARY KEY (constraint_slug, pos));
CREATE TABLE detours (constraint_slug TEXT NOT NULL, pos INTEGER NOT NULL, route TEXT, applies_for TEXT, PRIMARY KEY (constraint_slug, pos));
CREATE TABLE applies_to (constraint_slug TEXT NOT NULL, kind TEXT NOT NULL, slug TEXT NOT NULL, PRIMARY KEY (constraint_slug, kind, slug));
CREATE TABLE permits (owner_kind TEXT NOT NULL, owner_slug TEXT NOT NULL, who TEXT NOT NULL, status TEXT NOT NULL, constraint_slug TEXT, note TEXT,
  PRIMARY KEY (owner_kind, owner_slug, who));
CREATE TABLE sources (owner_kind TEXT NOT NULL, owner_slug TEXT NOT NULL, id TEXT NOT NULL, url TEXT, title TEXT, checked_on TEXT,
  PRIMARY KEY (owner_kind, owner_slug, id));
CREATE TABLE fact_sources (owner_kind TEXT NOT NULL, owner_slug TEXT NOT NULL, fact TEXT NOT NULL, pos INTEGER NOT NULL, source_id TEXT NOT NULL,
  PRIMARY KEY (owner_kind, owner_slug, fact, pos));
CREATE TABLE review_notes (owner_kind TEXT NOT NULL, owner_slug TEXT NOT NULL, pos INTEGER NOT NULL, note TEXT NOT NULL, PRIMARY KEY (owner_kind, owner_slug, pos));
";

/// Write the database for already validated data. Replaces any file at `path`.
pub fn write(loaded: &Loaded, path: &Path) -> Res<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    for suffix in ["", "-journal", "-wal", "-shm"] {
        let p = format!("{}{}", path.display(), suffix);
        if Path::new(&p).exists() {
            std::fs::remove_file(&p)?;
        }
    }
    let mut conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode=DELETE;")?;
    conn.execute_batch(SCHEMA)?;
    let tx = conn.transaction()?;
    insert_all(&tx, loaded)?;
    tx.commit()?;
    conn.execute_batch("VACUUM;")?;
    Ok(())
}

fn status(r: &Option<Review>) -> String {
    r.as_ref()
        .and_then(|r| r.status.clone())
        .unwrap_or_else(|| "draft".into())
}

fn common(
    tx: &Transaction,
    kind: &str,
    slug: &str,
    review: &Option<Review>,
    sources: &[Source],
) -> Res<()> {
    if let Some(r) = review {
        for (i, n) in r.notes.iter().enumerate() {
            tx.execute(
                "INSERT INTO review_notes VALUES (?,?,?,?)",
                params![kind, slug, i as i64, n],
            )?;
        }
    }
    for s in sources {
        tx.execute(
            "INSERT INTO sources VALUES (?,?,?,?,?,?)",
            params![kind, slug, s.id, s.url, s.title, s.checked_on],
        )?;
    }
    Ok(())
}

fn fact(tx: &Transaction, kind: &str, slug: &str, fact: &str, ids: &[String]) -> Res<()> {
    for (i, id) in ids.iter().enumerate() {
        tx.execute(
            "INSERT OR IGNORE INTO fact_sources VALUES (?,?,?,?,?)",
            params![kind, slug, fact, i as i64, id],
        )?;
    }
    Ok(())
}

fn constraint_list(tx: &Transaction, kind: &str, slug: &str, list: &[String]) -> Res<()> {
    for (i, c) in list.iter().enumerate() {
        tx.execute(
            "INSERT INTO item_constraints VALUES (?,?,?,?)",
            params![kind, slug, i as i64, c],
        )?;
    }
    Ok(())
}

fn permits(tx: &Transaction, kind: &str, slug: &str, p: &Option<Permits>) -> Res<()> {
    let Some(p) = p else { return Ok(()) };
    for (who, entry) in [("indian", &p.indian), ("foreign", &p.foreign)] {
        if let Some(e) = entry {
            tx.execute(
                "INSERT INTO permits VALUES (?,?,?,?,?,?)",
                params![kind, slug, who, e.status, e.constraint, e.note],
            )?;
            fact(tx, kind, slug, &format!("permit:{who}"), &e.sources)?;
        }
    }
    Ok(())
}

fn insert_all(tx: &Transaction, l: &Loaded) -> Res<()> {
    for (slug, it) in &l.places {
        let p = &it.data;
        let c = p.coords.as_ref();
        let alt = c.and_then(|c| c.alternative.as_ref());
        let a = p.altitude_m.as_ref();
        tx.execute(
            "INSERT INTO places VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            params![
                slug,
                p.name,
                p.kind,
                p.within,
                p.area.as_ref().and_then(|a| a.district.clone()),
                p.area.as_ref().and_then(|a| a.state.clone()),
                c.and_then(|c| c.lat),
                c.and_then(|c| c.lon),
                alt.and_then(|c| c.lat),
                alt.and_then(|c| c.lon),
                a.and_then(|a| a.value),
                a.and_then(|a| a.min),
                a.and_then(|a| a.max),
                p.description,
                status(&p.review)
            ],
        )?;
        for (i, t) in p.tags.iter().enumerate() {
            tx.execute(
                "INSERT INTO place_tags VALUES (?,?,?)",
                params![slug, i as i64, t],
            )?;
        }
        if let Some(c) = c {
            fact(tx, "place", slug, "coords", &c.sources)?;
            if let Some(alt) = alt {
                fact(tx, "place", slug, "coords-alternative", &alt.sources)?;
            }
        }
        if let Some(a) = a {
            fact(tx, "place", slug, "altitude", &a.sources)?;
        }
        constraint_list(tx, "place", slug, &p.constraints)?;
        permits(tx, "place", slug, &p.permits)?;
        common(tx, "place", slug, &p.review, &p.sources)?;
    }

    for (slug, it) in &l.links {
        let k = &it.data;
        let (a, b) = (
            k.places.first().cloned().unwrap_or_default(),
            k.places.get(1).cloned().unwrap_or_default(),
        );
        tx.execute(
            "INSERT INTO links VALUES (?,?,?,?,?)",
            params![slug, k.name, a, b, status(&k.review)],
        )?;
        for (i, m) in k.modes.iter().enumerate() {
            let h = m.hours.as_ref();
            tx.execute(
                "INSERT INTO link_modes VALUES (?,?,?,?,?,?)",
                params![
                    slug,
                    i as i64,
                    m.mode,
                    h.and_then(|h| h.min),
                    h.and_then(|h| h.max),
                    m.note
                ],
            )?;
            let mode = m.mode.clone().unwrap_or_default();
            fact(tx, "link", slug, &format!("hours:{mode}"), &m.sources)?;
        }
        for (i, n) in k.notes.iter().enumerate() {
            tx.execute(
                "INSERT INTO link_notes VALUES (?,?,?)",
                params![slug, i as i64, n],
            )?;
        }
        constraint_list(tx, "link", slug, &k.constraints)?;
        permits(tx, "link", slug, &k.permits)?;
        common(tx, "link", slug, &k.review, &k.sources)?;
    }

    for (slug, it) in &l.routes {
        let r = &it.data;
        tx.execute(
            "INSERT INTO routes VALUES (?,?,?,?,?,?)",
            params![slug, r.name, r.start, r.end, r.summary, status(&r.review)],
        )?;
        for (vi, v) in r.variants.iter().enumerate() {
            let vi = vi as i64;
            tx.execute(
                "INSERT INTO variants VALUES (?,?,?,?)",
                params![slug, vi, v.kind, v.summary],
            )?;
            for (si, s) in v.stops.iter().enumerate() {
                let si = si as i64;
                tx.execute(
                    "INSERT INTO stops VALUES (?,?,?,?,?)",
                    params![slug, vi, si, s.place, s.nights],
                )?;
                for (i, p) in s.via.iter().enumerate() {
                    tx.execute(
                        "INSERT INTO via VALUES (?,?,?,?,?)",
                        params![slug, vi, si, i as i64, p],
                    )?;
                }
                for (ai, a) in s.alternatives.iter().enumerate() {
                    let ai = ai as i64;
                    let (from, to) = match a {
                        Alternative::Plain(_) => (None, None),
                        Alternative::Detailed {
                            via_from_prev,
                            via_to_next,
                            ..
                        } => (via_from_prev.clone(), via_to_next.clone()),
                    };
                    tx.execute(
                        "INSERT INTO alternatives VALUES (?,?,?,?,?,?,?,?)",
                        params![
                            slug,
                            vi,
                            si,
                            ai,
                            a.place(),
                            from.is_some() as i64,
                            to.is_some() as i64,
                            matches!(a, Alternative::Plain(_)) as i64
                        ],
                    )?;
                    for (dir, list) in [("from_prev", from), ("to_next", to)] {
                        for (i, p) in list.unwrap_or_default().iter().enumerate() {
                            tx.execute(
                                "INSERT INTO alternative_via VALUES (?,?,?,?,?,?,?)",
                                params![slug, vi, si, ai, dir, i as i64, p],
                            )?;
                        }
                    }
                }
                for (ei, e) in s.excursions.iter().enumerate() {
                    let ei = ei as i64;
                    let h: Option<&Hours> = e.hours.as_ref();
                    tx.execute(
                        "INSERT INTO excursions VALUES (?,?,?,?,?,?,?)",
                        params![
                            slug,
                            vi,
                            si,
                            ei,
                            e.name,
                            h.and_then(|h| h.min),
                            h.and_then(|h| h.max)
                        ],
                    )?;
                    for (i, p) in e.sights.iter().enumerate() {
                        tx.execute(
                            "INSERT INTO excursion_sights VALUES (?,?,?,?,?,?)",
                            params![slug, vi, si, ei, i as i64, p],
                        )?;
                    }
                    for (i, n) in e.notes.iter().enumerate() {
                        tx.execute(
                            "INSERT INTO excursion_notes VALUES (?,?,?,?,?,?)",
                            params![slug, vi, si, ei, i as i64, n],
                        )?;
                    }
                    fact(
                        tx,
                        "route",
                        slug,
                        &format!("excursion:{vi}:{si}:{ei}"),
                        &e.sources,
                    )?;
                }
            }
        }
        constraint_list(tx, "route", slug, &r.constraints)?;
        common(tx, "route", slug, &r.review, &r.sources)?;
    }

    for (slug, it) in &l.constraints {
        let c = &it.data;
        let (rs, rd, ra) = match &c.body {
            ConstraintBody::RoadCondition(b) => (
                b.status.as_ref().and_then(|s| s.value.clone()),
                b.status.as_ref().and_then(|s| s.detail.clone()),
                b.as_of.clone(),
            ),
            _ => (None, None, None),
        };
        tx.execute(
            "INSERT INTO constraints VALUES (?,?,?,?,?,?,?,?,?)",
            params![
                slug,
                c.name,
                c.kind,
                c.summary,
                c.reported_on,
                rs,
                rd,
                ra,
                status(&c.review)
            ],
        )?;
        for (name, m) in [
            ("closed", &c.months_closed),
            ("open", &c.months_open),
            ("high_risk", &c.months_high_risk),
        ] {
            let Some(m): Option<&MonthsFact> = m.as_ref() else {
                continue;
            };
            tx.execute(
                "INSERT INTO constraint_month_facts VALUES (?,?,?,?)",
                params![slug, name, m.value.is_some() as i64, m.note],
            )?;
            for (i, mo) in m.value.clone().unwrap_or_default().iter().enumerate() {
                tx.execute(
                    "INSERT INTO constraint_months VALUES (?,?,?,?)",
                    params![slug, name, i as i64, mo],
                )?;
            }
            fact(
                tx,
                "constraint",
                slug,
                &format!("months_{name}"),
                &m.sources,
            )?;
        }
        for (i, e) in c.events.iter().enumerate() {
            tx.execute(
                "INSERT INTO constraint_events VALUES (?,?,?,?)",
                params![slug, i as i64, e.date, e.what],
            )?;
            fact(tx, "constraint", slug, &format!("event:{i}"), &e.sources)?;
        }
        for (i, d) in c.details.iter().enumerate() {
            tx.execute(
                "INSERT INTO constraint_details VALUES (?,?,?,?)",
                params![slug, i as i64, d.label, d.value],
            )?;
            fact(tx, "constraint", slug, &format!("detail:{i}"), &d.sources)?;
        }
        match &c.body {
            ConstraintBody::Permit(b) => {
                for p in &b.permits {
                    let who = p.who.clone().unwrap_or_default();
                    let text = |f: &Option<travlyng_model::TextFact>| {
                        f.as_ref().and_then(|f| f.value.clone())
                    };
                    let (ct, ci) = match p.cost.as_ref().and_then(|c| c.value.as_ref()) {
                        Some(CostValue::Text(t)) => (Some(t.clone()), None),
                        Some(CostValue::Amount { amount_inr }) => (None, Some(*amount_inr)),
                        None => (None, None),
                    };
                    let (vt, vmin, vmax) = match p.validity.as_ref().and_then(|v| v.value.as_ref())
                    {
                        Some(ValidityValue::Text(t)) => (Some(t.clone()), None, None),
                        Some(ValidityValue::Days { min_days, max_days }) => {
                            (None, Some(*min_days), Some(*max_days))
                        }
                        None => (None, None, None),
                    };
                    tx.execute(
                        "INSERT INTO constraint_permits VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",
                        params![
                            slug,
                            who,
                            p.status,
                            p.note,
                            text(&p.issuer),
                            text(&p.where_to_get),
                            ct,
                            ci,
                            vt,
                            vmin,
                            vmax,
                            text(&p.group_size)
                        ],
                    )?;
                    let docs = p
                        .documents
                        .as_ref()
                        .and_then(|d| d.value.clone())
                        .unwrap_or_default();
                    for (i, d) in docs.iter().enumerate() {
                        tx.execute(
                            "INSERT INTO constraint_permit_documents VALUES (?,?,?,?)",
                            params![slug, who, i as i64, d],
                        )?;
                    }
                    let f = |name: &str| format!("permit:{who}:{name}");
                    fact(tx, "constraint", slug, &f("status"), &p.sources)?;
                    let srcs = |o: Option<&Vec<String>>| o.cloned().unwrap_or_default();
                    fact(
                        tx,
                        "constraint",
                        slug,
                        &f("issuer"),
                        &srcs(p.issuer.as_ref().map(|x| &x.sources)),
                    )?;
                    fact(
                        tx,
                        "constraint",
                        slug,
                        &f("where_to_get"),
                        &srcs(p.where_to_get.as_ref().map(|x| &x.sources)),
                    )?;
                    fact(
                        tx,
                        "constraint",
                        slug,
                        &f("cost"),
                        &srcs(p.cost.as_ref().map(|x| &x.sources)),
                    )?;
                    fact(
                        tx,
                        "constraint",
                        slug,
                        &f("documents"),
                        &srcs(p.documents.as_ref().map(|x| &x.sources)),
                    )?;
                    fact(
                        tx,
                        "constraint",
                        slug,
                        &f("validity"),
                        &srcs(p.validity.as_ref().map(|x| &x.sources)),
                    )?;
                    fact(
                        tx,
                        "constraint",
                        slug,
                        &f("group_size"),
                        &srcs(p.group_size.as_ref().map(|x| &x.sources)),
                    )?;
                }
            }
            ConstraintBody::RoadCondition(b) => {
                if let Some(s) = &b.status {
                    fact(tx, "constraint", slug, "road_status", &s.sources)?;
                }
                for (i, d) in b.detours.iter().enumerate() {
                    tx.execute(
                        "INSERT INTO detours VALUES (?,?,?,?)",
                        params![slug, i as i64, d.route, d.applies_for],
                    )?;
                    fact(tx, "constraint", slug, &format!("detour:{i}"), &d.sources)?;
                }
            }
            ConstraintBody::Altitude(b) => {
                for (i, a) in b.altitudes.iter().enumerate() {
                    tx.execute(
                        "INSERT INTO constraint_altitudes VALUES (?,?,?,?,?)",
                        params![slug, i as i64, a.place, a.min, a.max],
                    )?;
                    fact(tx, "constraint", slug, &format!("altitude:{i}"), &a.sources)?;
                }
            }
            ConstraintBody::SeasonalClosure | ConstraintBody::Unknown => {}
        }
        if let Some(a) = &c.applies_to {
            for (kind, list) in [
                ("link", &a.links),
                ("place", &a.places),
                ("route", &a.routes),
            ] {
                let mut sorted = list.clone();
                sorted.sort();
                for s in sorted {
                    tx.execute(
                        "INSERT OR IGNORE INTO applies_to VALUES (?,?,?)",
                        params![slug, kind, s],
                    )?;
                }
            }
        }
        common(tx, "constraint", slug, &c.review, &c.sources)?;
    }
    Ok(())
}
