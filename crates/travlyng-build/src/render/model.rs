//! Read the SQLite database into plain structs. Pages are built from these only.

use rusqlite::{Connection, OpenFlags, params};
use std::collections::BTreeMap;
use std::path::Path;

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Clone, Default)]
pub struct Source {
    pub id: String,
    pub url: String,
    pub title: String,
    pub checked_on: String,
}

/// Which source backs which fact, for one item.
#[derive(Debug, Clone, Default)]
pub struct Cited {
    pub status: String,
    pub sources: Vec<Source>,
    /// (fact key, source id), in database order.
    pub facts: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct Permit {
    pub who: String,
    pub status: String,
    pub constraint: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Place {
    pub slug: String,
    pub name: String,
    pub kind: String,
    pub within: Option<String>,
    pub district: Option<String>,
    pub state: Option<String>,
    pub coords: Option<(f64, f64)>,
    pub alt_coords: Option<(f64, f64)>,
    pub altitude_value: Option<f64>,
    pub altitude_min: Option<f64>,
    pub altitude_max: Option<f64>,
    pub description: String,
    pub tags: Vec<String>,
    pub constraints: Vec<String>,
    pub permits: Vec<Permit>,
    pub cited: Cited,
}

#[derive(Debug, Clone)]
pub struct Mode {
    pub mode: String,
    pub hours_min: Option<f64>,
    pub hours_max: Option<f64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Link {
    pub slug: String,
    pub name: String,
    pub a: String,
    pub b: String,
    pub modes: Vec<Mode>,
    pub notes: Vec<String>,
    pub constraints: Vec<String>,
    pub permits: Vec<Permit>,
    pub cited: Cited,
}

#[derive(Debug, Clone, Default)]
pub struct Excursion {
    pub name: String,
    pub sights: Vec<String>,
    pub hours_min: Option<f64>,
    pub hours_max: Option<f64>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Alternative {
    pub place: String,
    /// A bare slug in the data: joined directly on both sides.
    pub plain: bool,
    pub via_from_prev: Option<Vec<String>>,
    pub via_to_next: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct Stop {
    pub place: String,
    pub nights: i64,
    pub via: Vec<String>,
    pub alternatives: Vec<Alternative>,
    pub excursions: Vec<Excursion>,
}

#[derive(Debug, Clone, Default)]
pub struct Variant {
    pub kind: String,
    pub summary: String,
    pub stops: Vec<Stop>,
}

#[derive(Debug, Clone, Default)]
pub struct Route {
    pub slug: String,
    pub name: String,
    pub summary: String,
    pub variants: Vec<Variant>,
    pub constraints: Vec<String>,
    pub cited: Cited,
}

#[derive(Debug, Clone, Default)]
pub struct PermitDetail {
    pub who: String,
    pub status: String,
    pub note: Option<String>,
    pub issuer: Option<String>,
    pub where_to_get: Option<String>,
    pub cost_text: Option<String>,
    pub cost_inr: Option<f64>,
    pub validity_text: Option<String>,
    pub validity_days: Option<(f64, f64)>,
    pub group_size: Option<String>,
    pub documents: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct MonthsFact {
    pub fact: String,
    pub known: bool,
    pub note: Option<String>,
    pub months: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Constraint {
    pub slug: String,
    pub name: String,
    pub kind: String,
    pub summary: String,
    pub reported_on: Option<String>,
    pub road_status: Option<String>,
    pub road_detail: Option<String>,
    pub road_as_of: Option<String>,
    pub months: Vec<MonthsFact>,
    pub permits: Vec<PermitDetail>,
    /// (date, what, index for the fact key)
    pub events: Vec<(usize, String, String)>,
    pub details: Vec<(usize, String, String)>,
    pub altitudes: Vec<(usize, String, Option<f64>, Option<f64>)>,
    pub detours: Vec<(usize, String, String)>,
    pub applies_places: Vec<String>,
    pub applies_links: Vec<String>,
    pub applies_routes: Vec<String>,
    pub cited: Cited,
}

#[derive(Debug, Default)]
pub struct Db {
    pub places: BTreeMap<String, Place>,
    pub links: BTreeMap<String, Link>,
    pub routes: BTreeMap<String, Route>,
    pub constraints: BTreeMap<String, Constraint>,
}

fn strings(c: &Connection, sql: &str, p: &[&dyn rusqlite::ToSql]) -> Res<Vec<String>> {
    let mut st = c.prepare(sql)?;
    let rows = st.query_map(p, |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn cited(c: &Connection, kind: &str, slug: &str, status: String) -> Res<Cited> {
    let mut st = c.prepare(
        "SELECT id, url, title, checked_on FROM sources WHERE owner_kind=? AND owner_slug=? ORDER BY rowid",
    )?;
    let sources = st
        .query_map(params![kind, slug], |r| {
            Ok(Source {
                id: r.get(0)?,
                url: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                title: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                checked_on: r.get::<_, Option<String>>(3)?.unwrap_or_default(),
            })
        })?
        .collect::<Result<_, _>>()?;
    let mut st = c.prepare(
        "SELECT fact, source_id FROM fact_sources WHERE owner_kind=? AND owner_slug=? ORDER BY rowid",
    )?;
    let facts = st
        .query_map(params![kind, slug], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok(Cited {
        status,
        sources,
        facts,
    })
}

fn permits(c: &Connection, kind: &str, slug: &str) -> Res<Vec<Permit>> {
    let mut st = c.prepare(
        "SELECT who, status, constraint_slug, note FROM permits WHERE owner_kind=? AND owner_slug=? ORDER BY who DESC",
    )?;
    let v = st
        .query_map(params![kind, slug], |r| {
            Ok(Permit {
                who: r.get(0)?,
                status: r.get(1)?,
                constraint: r.get(2)?,
                note: r.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(v)
}

fn item_constraints(c: &Connection, kind: &str, slug: &str) -> Res<Vec<String>> {
    strings(
        c,
        "SELECT constraint_slug FROM item_constraints WHERE owner_kind=? AND owner_slug=? ORDER BY pos",
        &[&kind, &slug],
    )
}

pub fn open(path: &Path) -> Res<Connection> {
    Ok(Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?)
}

pub fn load(c: &Connection) -> Res<Db> {
    let mut db = Db::default();

    let mut st = c.prepare("SELECT slug,name,kind,within,district,state,lat,lon,alt_lat,alt_lon,altitude_value,altitude_min,altitude_max,description,review_status FROM places ORDER BY slug")?;
    let rows: Vec<Place> = st
        .query_map([], |r| {
            let pt = |a: Option<f64>, b: Option<f64>| a.zip(b);
            Ok(Place {
                slug: r.get(0)?,
                name: r.get(1)?,
                kind: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                within: r.get(3)?,
                district: r.get(4)?,
                state: r.get(5)?,
                coords: pt(r.get(6)?, r.get(7)?),
                alt_coords: pt(r.get(8)?, r.get(9)?),
                altitude_value: r.get(10)?,
                altitude_min: r.get(11)?,
                altitude_max: r.get(12)?,
                description: r.get::<_, Option<String>>(13)?.unwrap_or_default(),
                cited: Cited {
                    status: r.get(14)?,
                    ..Default::default()
                },
                ..Default::default()
            })
        })?
        .collect::<Result<_, _>>()?;
    for mut p in rows {
        p.tags = strings(
            c,
            "SELECT tag FROM place_tags WHERE place=? ORDER BY pos",
            &[&p.slug],
        )?;
        p.constraints = item_constraints(c, "place", &p.slug)?;
        p.permits = permits(c, "place", &p.slug)?;
        p.cited = cited(c, "place", &p.slug, p.cited.status.clone())?;
        db.places.insert(p.slug.clone(), p);
    }

    let mut st =
        c.prepare("SELECT slug,name,place_a,place_b,review_status FROM links ORDER BY slug")?;
    let rows: Vec<(Link, String)> = st
        .query_map([], |r| {
            Ok((
                Link {
                    slug: r.get(0)?,
                    name: r.get(1)?,
                    a: r.get(2)?,
                    b: r.get(3)?,
                    ..Default::default()
                },
                r.get(4)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    for (mut l, status) in rows {
        let mut st = c.prepare(
            "SELECT mode,hours_min,hours_max,note FROM link_modes WHERE link=? ORDER BY pos",
        )?;
        l.modes = st
            .query_map([&l.slug], |r| {
                Ok(Mode {
                    mode: r.get(0)?,
                    hours_min: r.get(1)?,
                    hours_max: r.get(2)?,
                    note: r.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        l.notes = strings(
            c,
            "SELECT note FROM link_notes WHERE link=? ORDER BY pos",
            &[&l.slug],
        )?;
        l.constraints = item_constraints(c, "link", &l.slug)?;
        l.permits = permits(c, "link", &l.slug)?;
        l.cited = cited(c, "link", &l.slug, status)?;
        db.links.insert(l.slug.clone(), l);
    }

    let mut st = c.prepare(
        "SELECT slug,name,start_place,end_place,summary,review_status FROM routes ORDER BY slug",
    )?;
    let rows: Vec<(Route, String)> = st
        .query_map([], |r| {
            Ok((
                Route {
                    slug: r.get(0)?,
                    name: r.get(1)?,
                    summary: r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    ..Default::default()
                },
                r.get(5)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    for (mut rt, status) in rows {
        let mut st =
            c.prepare("SELECT pos,kind,summary FROM variants WHERE route=? ORDER BY pos")?;
        let vs: Vec<(i64, Variant)> = st
            .query_map([&rt.slug], |r| {
                Ok((
                    r.get(0)?,
                    Variant {
                        kind: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                        summary: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                        stops: vec![],
                    },
                ))
            })?
            .collect::<Result<_, _>>()?;
        for (vpos, mut v) in vs {
            let mut st = c.prepare(
                "SELECT pos,place,nights FROM stops WHERE route=? AND variant_pos=? ORDER BY pos",
            )?;
            let ss: Vec<(i64, Stop)> = st
                .query_map(params![rt.slug, vpos], |r| {
                    Ok((
                        r.get(0)?,
                        Stop {
                            place: r.get(1)?,
                            nights: r.get::<_, Option<i64>>(2)?.unwrap_or(0),
                            ..Default::default()
                        },
                    ))
                })?
                .collect::<Result<_, _>>()?;
            for (spos, mut s) in ss {
                s.via = strings(
                    c,
                    "SELECT place FROM via WHERE route=? AND variant_pos=? AND stop_pos=? ORDER BY pos",
                    &[&rt.slug, &vpos, &spos],
                )?;
                let mut st = c.prepare("SELECT pos,place,via_from_prev_given,via_to_next_given,plain FROM alternatives WHERE route=? AND variant_pos=? AND stop_pos=? ORDER BY pos")?;
                let alts: Vec<(i64, String, bool, bool, bool)> = st
                    .query_map(params![rt.slug, vpos, spos], |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
                    })?
                    .collect::<Result<_, _>>()?;
                for (apos, place, from, to, plain) in alts {
                    let side = |dir: &str, given: bool| -> Res<Option<Vec<String>>> {
                        if !given {
                            return Ok(None);
                        }
                        Ok(Some(strings(
                            c,
                            "SELECT place FROM alternative_via WHERE route=? AND variant_pos=? AND stop_pos=? AND alt_pos=? AND direction=? ORDER BY pos",
                            &[&rt.slug, &vpos, &spos, &apos, &dir],
                        )?))
                    };
                    s.alternatives.push(Alternative {
                        place,
                        plain,
                        via_from_prev: side("from_prev", from)?,
                        via_to_next: side("to_next", to)?,
                    });
                }
                let mut st = c.prepare("SELECT pos,name,hours_min,hours_max FROM excursions WHERE route=? AND variant_pos=? AND stop_pos=? ORDER BY pos")?;
                let exs: Vec<(i64, Excursion)> = st
                    .query_map(params![rt.slug, vpos, spos], |r| {
                        Ok((
                            r.get(0)?,
                            Excursion {
                                name: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                                hours_min: r.get(2)?,
                                hours_max: r.get(3)?,
                                ..Default::default()
                            },
                        ))
                    })?
                    .collect::<Result<_, _>>()?;
                for (epos, mut e) in exs {
                    e.sights = strings(
                        c,
                        "SELECT place FROM excursion_sights WHERE route=? AND variant_pos=? AND stop_pos=? AND excursion_pos=? ORDER BY pos",
                        &[&rt.slug, &vpos, &spos, &epos],
                    )?;
                    e.notes = strings(
                        c,
                        "SELECT note FROM excursion_notes WHERE route=? AND variant_pos=? AND stop_pos=? AND excursion_pos=? ORDER BY pos",
                        &[&rt.slug, &vpos, &spos, &epos],
                    )?;
                    s.excursions.push(e);
                }
                v.stops.push(s);
            }
            rt.variants.push(v);
        }
        rt.constraints = item_constraints(c, "route", &rt.slug)?;
        rt.cited = cited(c, "route", &rt.slug, status)?;
        db.routes.insert(rt.slug.clone(), rt);
    }

    let mut st = c.prepare("SELECT slug,name,type,summary,reported_on,road_status,road_detail,road_as_of,review_status FROM constraints ORDER BY slug")?;
    let rows: Vec<(Constraint, String)> = st
        .query_map([], |r| {
            Ok((
                Constraint {
                    slug: r.get(0)?,
                    name: r.get(1)?,
                    kind: r.get(2)?,
                    summary: r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    reported_on: r.get(4)?,
                    road_status: r.get(5)?,
                    road_detail: r.get(6)?,
                    road_as_of: r.get(7)?,
                    ..Default::default()
                },
                r.get(8)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    for (mut k, status) in rows {
        let slug = k.slug.clone();
        let mut st = c.prepare("SELECT fact, months_known, note FROM constraint_month_facts WHERE constraint_slug=? ORDER BY fact")?;
        let ms: Vec<MonthsFact> = st
            .query_map([&slug], |r| {
                Ok(MonthsFact {
                    fact: r.get(0)?,
                    known: r.get(1)?,
                    note: r.get(2)?,
                    months: vec![],
                })
            })?
            .collect::<Result<_, _>>()?;
        for mut m in ms {
            m.months = strings(
                c,
                "SELECT month FROM constraint_months WHERE constraint_slug=? AND fact=? ORDER BY pos",
                &[&slug, &m.fact],
            )?;
            k.months.push(m);
        }
        let mut st = c.prepare("SELECT who,status,note,issuer,where_to_get,cost_text,cost_inr,validity_text,validity_min_days,validity_max_days,group_size FROM constraint_permits WHERE constraint_slug=? ORDER BY who DESC")?;
        let ps: Vec<PermitDetail> = st
            .query_map([&slug], |r| {
                Ok(PermitDetail {
                    who: r.get(0)?,
                    status: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    note: r.get(2)?,
                    issuer: r.get(3)?,
                    where_to_get: r.get(4)?,
                    cost_text: r.get(5)?,
                    cost_inr: r.get(6)?,
                    validity_text: r.get(7)?,
                    validity_days: r.get::<_, Option<f64>>(8)?.zip(r.get(9)?),
                    group_size: r.get(10)?,
                    documents: vec![],
                })
            })?
            .collect::<Result<_, _>>()?;
        for mut p in ps {
            p.documents = strings(
                c,
                "SELECT document FROM constraint_permit_documents WHERE constraint_slug=? AND who=? ORDER BY pos",
                &[&slug, &p.who],
            )?;
            k.permits.push(p);
        }
        let pair = |sql: &str| -> Res<Vec<(usize, String, String)>> {
            let mut st = c.prepare(sql)?;
            let v = st
                .query_map([&slug], |r| {
                    Ok((
                        r.get::<_, i64>(0)? as usize,
                        r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                        r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    ))
                })?
                .collect::<Result<_, _>>()?;
            Ok(v)
        };
        k.events = pair(
            "SELECT pos,date,what FROM constraint_events WHERE constraint_slug=? ORDER BY pos",
        )?;
        k.details = pair(
            "SELECT pos,label,value FROM constraint_details WHERE constraint_slug=? ORDER BY pos",
        )?;
        k.detours =
            pair("SELECT pos,route,applies_for FROM detours WHERE constraint_slug=? ORDER BY pos")?;
        let mut st = c.prepare("SELECT pos,place,min,max FROM constraint_altitudes WHERE constraint_slug=? ORDER BY pos")?;
        k.altitudes = st
            .query_map([&slug], |r| {
                Ok((
                    r.get::<_, i64>(0)? as usize,
                    r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    r.get(2)?,
                    r.get(3)?,
                ))
            })?
            .collect::<Result<_, _>>()?;
        for (kind, dest) in [
            ("place", &mut k.applies_places),
            ("link", &mut k.applies_links),
            ("route", &mut k.applies_routes),
        ] {
            *dest = strings(
                c,
                "SELECT slug FROM applies_to WHERE constraint_slug=? AND kind=? ORDER BY slug",
                &[&slug, &kind],
            )?;
        }
        k.cited = cited(c, "constraint", &slug, status)?;
        db.constraints.insert(slug, k);
    }
    Ok(db)
}
