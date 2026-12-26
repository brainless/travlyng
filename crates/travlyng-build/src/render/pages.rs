//! Turn database rows into page views.

use super::fmt::*;
use super::model::*;
use super::views::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub struct Ctx<'a> {
    pub db: &'a Db,
    pub draft: bool,
    pub last_checked: String,
}

fn place_url(root: &str, slug: &str) -> String {
    format!("{root}places/{slug}/index.html")
}

fn rank_status(s: &str) -> u8 {
    match s {
        "required" => 3,
        "unconfirmed" => 2,
        "not-required" => 1,
        _ => 0,
    }
}

fn phrase(status: &str) -> (&'static str, &'static str) {
    match status {
        "required" => ("permit-required", "Permit required"),
        "not-required" => ("permit-not-required", "No permit needed"),
        _ => (
            "permit-unconfirmed",
            "Not confirmed \u{2014} check before you go",
        ),
    }
}

impl<'a> Ctx<'a> {
    pub fn new(db: &'a Db) -> Self {
        let mut draft = false;
        let mut last = String::new();
        let cites = db
            .places
            .values()
            .map(|x| &x.cited)
            .chain(db.links.values().map(|x| &x.cited))
            .chain(db.routes.values().map(|x| &x.cited))
            .chain(db.constraints.values().map(|x| &x.cited));
        for c in cites {
            if c.status != "verified" {
                draft = true;
            }
            for s in &c.sources {
                if s.checked_on > last {
                    last = s.checked_on.clone();
                }
            }
        }
        Ctx {
            db,
            draft,
            last_checked: last,
        }
    }

    pub fn layout(&self, root: &str, title: &str) -> Layout {
        Layout {
            root: root.to_string(),
            title: title.to_string(),
            draft: self.draft,
            last_checked: self.last_checked.clone(),
        }
    }

    fn pname(&self, slug: &str) -> String {
        self.db
            .places
            .get(slug)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| slug.to_string())
    }

    fn named(&self, root: &str, slug: &str) -> NamedLink {
        NamedLink {
            name: self.pname(slug),
            url: place_url(root, slug),
        }
    }

    fn link_between(&self, a: &str, b: &str) -> Option<&Link> {
        let (x, y) = if a <= b { (a, b) } else { (b, a) };
        self.db.links.get(&format!("{x}--{y}"))
    }

    // ---- facts and sources --------------------------------------------------

    fn fact_label(&self, kind: &str, slug: &str, fact: &str) -> String {
        let parts: Vec<&str> = fact.split(':').collect();
        match parts.as_slice() {
            ["coords"] => "Coordinates".into(),
            ["coords-alternative"] => "Alternative coordinates".into(),
            ["altitude"] if kind == "place" => "Altitude".into(),
            ["permit", who] => format!("Permit status, {}", who_label(who).to_lowercase()),
            ["permit", who, field] => {
                let f = match *field {
                    "status" => "status",
                    "issuer" => "issuer",
                    "where_to_get" => "where to get it",
                    "cost" => "cost",
                    "documents" => "documents",
                    "validity" => "validity",
                    "group_size" => "group size",
                    o => o,
                };
                format!("Permit {f}, {}", who_label(who).to_lowercase())
            }
            ["hours", mode] => format!("Hours by {}", mode_label(mode).to_lowercase()),
            ["excursion", v, s, e] => {
                let name = self
                    .db
                    .routes
                    .get(slug)
                    .and_then(|r| r.variants.get(v.parse::<usize>().ok()?))
                    .and_then(|v| v.stops.get(s.parse::<usize>().ok()?))
                    .and_then(|s| s.excursions.get(e.parse::<usize>().ok()?))
                    .map(|e| e.name.clone())
                    .unwrap_or_default();
                format!("Hours of day trip \u{201c}{name}\u{201d}")
            }
            ["months_closed"] => "Months closed".into(),
            ["months_open"] => "Months open".into(),
            ["months_high_risk"] => "Higher-risk months".into(),
            ["road_status"] => "Road status".into(),
            ["event", i] => {
                let date = self
                    .db
                    .constraints
                    .get(slug)
                    .and_then(|c| c.events.iter().find(|e| e.0.to_string() == *i))
                    .map(|e| e.1.clone())
                    .unwrap_or_default();
                format!("Timeline entry {date}")
            }
            ["detail", i] => {
                let label = self
                    .db
                    .constraints
                    .get(slug)
                    .and_then(|c| c.details.iter().find(|e| e.0.to_string() == *i))
                    .map(|e| e.1.clone())
                    .unwrap_or_default();
                format!("Detail: {label}")
            }
            ["detour", _] => "Detour".into(),
            ["altitude", i] => {
                let place = self
                    .db
                    .constraints
                    .get(slug)
                    .and_then(|c| c.altitudes.iter().find(|e| e.0.to_string() == *i))
                    .map(|e| self.pname(&e.1))
                    .unwrap_or_default();
                format!("Altitude of {place}")
            }
            _ => fact.to_string(),
        }
    }

    fn cite(&self, kind: &str, slug: &str, c: &Cited) -> Cite {
        let sources = c
            .sources
            .iter()
            .map(|s| {
                let mut used: Vec<String> = Vec::new();
                for (f, id) in &c.facts {
                    if *id == s.id {
                        let l = self.fact_label(kind, slug, f);
                        if !used.contains(&l) {
                            used.push(l);
                        }
                    }
                }
                SourceView {
                    title: s.title.clone(),
                    url: s.url.clone(),
                    checked_on: s.checked_on.clone(),
                    used_for: used,
                }
            })
            .collect();
        let (class, label) = if c.status == "verified" {
            ("verified", "Verified")
        } else {
            ("draft", "Draft: not yet reviewed")
        };
        Cite {
            status_class: class.into(),
            status_label: label.into(),
            sources,
        }
    }

    fn source_titles(&self, c: &Constraint, fact: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (f, id) in &c.cited.facts {
            if f == fact
                && let Some(s) = c.cited.sources.iter().find(|s| s.id == *id)
                && !out.contains(&s.title)
            {
                out.push(s.title.clone());
            }
        }
        out
    }

    // ---- permits ------------------------------------------------------------

    fn long_badge(p: &Permit) -> Badge {
        let (class, text) = phrase(&p.status);
        Badge {
            class: class.into(),
            text: text.into(),
        }
    }

    /// Small badges: one per group, or one for everyone when the groups agree.
    fn small_badges(statuses: &[(String, String)]) -> Vec<Badge> {
        if statuses.is_empty() {
            return vec![];
        }
        let mk = |who: &str, st: &str| {
            let (class, text) = phrase(st);
            Badge {
                class: class.into(),
                text: format!("{who}: {text}"),
            }
        };
        if statuses.len() > 1 && statuses.iter().all(|s| s.1 == statuses[0].1) {
            return vec![mk("All visitors", &statuses[0].1)];
        }
        statuses.iter().map(|(w, s)| mk(who_label(w), s)).collect()
    }

    fn permit_statuses(permits: &[Permit]) -> Vec<(String, String)> {
        permits
            .iter()
            .map(|p| (p.who.clone(), p.status.clone()))
            .collect()
    }

    /// Worst status per group across all links in a chain.
    fn chain_badges(&self, chain: &[String]) -> Vec<Badge> {
        self.chain_badges_pairs(&[chain])
    }

    fn chain_badges_pairs(&self, chains: &[&[String]]) -> Vec<Badge> {
        let mut worst: BTreeMap<String, String> = BTreeMap::new();
        for w in chains.iter().flat_map(|c| c.windows(2)) {
            if let Some(l) = self.link_between(&w[0], &w[1]) {
                for p in &l.permits {
                    let e = worst
                        .entry(p.who.clone())
                        .or_insert_with(|| p.status.clone());
                    if rank_status(&p.status) > rank_status(e) {
                        *e = p.status.clone();
                    }
                }
            }
        }
        Self::small_badges(&worst.into_iter().collect::<Vec<_>>())
    }

    // ---- legs and segments --------------------------------------------------

    fn modes(l: &Link) -> Vec<ModeView> {
        l.modes
            .iter()
            .map(|m| {
                let label = mode_label(&m.mode);
                match hours(m.hours_min, m.hours_max) {
                    Some(h) => ModeView {
                        text: format!("{label} {h}"),
                        known: true,
                        note: m.note.clone().unwrap_or_default(),
                    },
                    None => ModeView {
                        text: format!("{label}: hours not known"),
                        known: false,
                        note: m.note.clone().unwrap_or_default(),
                    },
                }
            })
            .collect()
    }

    fn seg(&self, root: &str, a: &str, b: &str) -> SegView {
        let l = self.link_between(a, b);
        SegView {
            origin: self.named(root, a),
            dest: self.named(root, b),
            modes: l.map(Self::modes).unwrap_or_default(),
            notes: l.map(|l| l.notes.clone()).unwrap_or_default(),
            missing: l.is_none(),
        }
    }

    fn segments(&self, root: &str, chain: &[String]) -> Vec<SegView> {
        chain
            .windows(2)
            .map(|w| self.seg(root, &w[0], &w[1]))
            .collect()
    }

    fn chain_maps(&self, chain: &[String]) -> Option<String> {
        if chain.len() < 2 {
            return None;
        }
        let pt = |s: &String| self.db.places.get(s).and_then(|p| p.coords);
        let origin = pt(&chain[0])?;
        let dest = pt(chain.last()?)?;
        let via: Vec<(f64, f64)> = chain[1..chain.len() - 1].iter().filter_map(pt).collect();
        Some(maps_url(origin, dest, &via))
    }

    fn chain_title(&self, chain: &[String]) -> String {
        chain
            .iter()
            .map(|s| self.pname(s))
            .collect::<Vec<_>>()
            .join(" \u{2192} ")
    }

    /// Shortest chain of links from `from` to `to` (fewest hops, sorted tie-break).
    fn path(&self, from: &str, to: &str) -> Vec<String> {
        if from == to {
            return vec![from.to_string()];
        }
        let mut adj: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for l in self.db.links.values() {
            adj.entry(&l.a).or_default().insert(&l.b);
            adj.entry(&l.b).or_default().insert(&l.a);
        }
        let mut prev: BTreeMap<&str, &str> = BTreeMap::new();
        let mut q = VecDeque::new();
        q.push_back(from);
        let mut seen = BTreeSet::new();
        seen.insert(from);
        while let Some(n) = q.pop_front() {
            if n == to {
                break;
            }
            for &m in adj.get(n).into_iter().flatten() {
                if seen.insert(m) {
                    prev.insert(m, n);
                    q.push_back(m);
                }
            }
        }
        let mut out = vec![to.to_string()];
        let mut cur = to;
        while let Some(&p) = prev.get(cur) {
            out.push(p.to_string());
            cur = p;
        }
        if cur != from {
            return vec![from.to_string(), to.to_string()];
        }
        out.reverse();
        out
    }

    // ---- constraints --------------------------------------------------------

    fn constraint_ref(
        &self,
        root: &str,
        slug: &str,
        applies: &BTreeSet<String>,
    ) -> Option<ConstraintRef> {
        let c = self.db.constraints.get(slug)?;
        Some(ConstraintRef {
            name: c.name.clone(),
            url: format!("{root}constraints/{slug}/index.html"),
            kind: kind_label(&c.kind),
            summary: c.summary.clone(),
            applies: applies.iter().cloned().collect(),
        })
    }

    // ---- overview -----------------------------------------------------------

    pub fn overview(&self) -> OverviewPage {
        let root = "";
        let routes = self
            .db
            .routes
            .values()
            .map(|r| RouteCard {
                name: r.name.clone(),
                url: format!("routes/{}/index.html", r.slug),
                summary: r.summary.split_whitespace().collect::<Vec<_>>().join(" "),
                variants: r
                    .variants
                    .iter()
                    .map(|v| VariantBrief {
                        kind: kind_label(&v.kind),
                        summary: v.summary.clone(),
                        nights: v.stops.iter().map(|s| s.nights).sum(),
                        stops: v
                            .stops
                            .iter()
                            .map(|s| self.pname(&s.place))
                            .collect::<Vec<_>>()
                            .join(" \u{2192} "),
                    })
                    .collect(),
            })
            .collect();
        let item = |p: &Place| PlaceItem {
            name: p.name.clone(),
            url: place_url(root, &p.slug),
            kind: kind_label(&p.kind),
            blurb: excerpt(&p.description, 110),
        };
        let by = |f: &dyn Fn(&Place) -> bool| -> Vec<PlaceItem> {
            self.db.places.values().filter(|p| f(p)).map(item).collect()
        };
        OverviewPage {
            layout: self.layout(root, "Overview"),
            routes,
            bases: by(&|p| p.kind == "hub" || p.kind == "town"),
            villages: by(&|p| p.kind == "village"),
            sights: by(&|p| p.kind == "sight"),
            diagram: super::svg::diagram(self.db, root),
        }
    }

    // ---- route --------------------------------------------------------------

    pub fn route_page(&self, r: &Route) -> RoutePage {
        let root = "../../";
        let mut variants = Vec::new();
        // Main-path places and legs for the permit summary and constraints.
        let mut path_places: Vec<String> = Vec::new();
        let mut path_links: Vec<String> = Vec::new();
        let mut cons: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for c in &r.constraints {
            cons.entry(c.clone())
                .or_default()
                .insert("Whole route".into());
        }
        for c in self.db.constraints.values() {
            if c.applies_routes.contains(&r.slug) {
                cons.entry(c.slug.clone())
                    .or_default()
                    .insert("Whole route".into());
            }
        }
        let add_place = |s: &str,
                         path_places: &mut Vec<String>,
                         cons: &mut BTreeMap<String, BTreeSet<String>>,
                         suffix: &str| {
            if let Some(p) = self.db.places.get(s) {
                if suffix.is_empty() && !path_places.contains(&s.to_string()) {
                    path_places.push(s.to_string());
                }
                for c in &p.constraints {
                    cons.entry(c.clone())
                        .or_default()
                        .insert(format!("{}{}", p.name, suffix));
                }
            }
        };
        let add_chain = |chain: &[String],
                         path_links: &mut Vec<String>,
                         cons: &mut BTreeMap<String, BTreeSet<String>>| {
            for w in chain.windows(2) {
                if let Some(l) = self.link_between(&w[0], &w[1]) {
                    if !path_links.contains(&l.slug) {
                        path_links.push(l.slug.clone());
                    }
                    for c in &l.constraints {
                        cons.entry(c.clone()).or_default().insert(format!(
                            "{} \u{2192} {}",
                            self.pname(&l.a),
                            self.pname(&l.b)
                        ));
                    }
                }
            }
        };

        for v in &r.variants {
            let mut day = 1i64;
            let mut stops = Vec::new();
            let last = v.stops.len().saturating_sub(1);
            for (i, s) in v.stops.iter().enumerate() {
                let prev = i.checked_sub(1).map(|j| &v.stops[j]);
                let next = v.stops.get(i + 1);
                add_place(&s.place, &mut path_places, &mut cons, "");
                for p in &s.via {
                    add_place(p, &mut path_places, &mut cons, "");
                }
                let leg = prev.map(|pv| {
                    let mut chain = vec![pv.place.clone()];
                    chain.extend(s.via.iter().cloned());
                    chain.push(s.place.clone());
                    add_chain(&chain, &mut path_links, &mut cons);
                    LegView {
                        title: self.chain_title(&chain),
                        segments: self.segments(root, &chain),
                        badges: self.chain_badges(&chain),
                        maps_url: self.chain_maps(&chain),
                    }
                });
                let (day_label, nights_label) = if s.nights == 0 {
                    (
                        if i == 0 {
                            "Start".to_string()
                        } else if i == last {
                            "End".to_string()
                        } else {
                            "Pass through".to_string()
                        },
                        String::new(),
                    )
                } else {
                    let end = day + s.nights - 1;
                    let label = if end == day {
                        format!("Day {day}")
                    } else {
                        format!("Days {day}\u{2013}{end}")
                    };
                    day += s.nights;
                    (
                        label,
                        format!("{} night{}", s.nights, if s.nights == 1 { "" } else { "s" }),
                    )
                };
                let place_permits = self
                    .db
                    .places
                    .get(&s.place)
                    .map(|p| Self::small_badges(&Self::permit_statuses(&p.permits)))
                    .unwrap_or_default();

                let alternatives = s
                    .alternatives
                    .iter()
                    .map(|a| {
                        add_place(
                            &a.place,
                            &mut path_places,
                            &mut cons,
                            " (stay-nearby option)",
                        );
                        let ap = self.db.places.get(&a.place);
                        let mut from_chain = Vec::new();
                        let mut from_text = String::new();
                        if let Some(pv) = prev {
                            from_chain.push(pv.place.clone());
                            if !a.plain {
                                from_chain.extend(a.via_from_prev.clone().unwrap_or_default());
                            }
                            from_chain.push(a.place.clone());
                            let mid = &from_chain[1..from_chain.len() - 1];
                            from_text = if mid.is_empty() {
                                format!("from {} direct", self.pname(&pv.place))
                            } else {
                                format!(
                                    "from {} via {}",
                                    self.pname(&pv.place),
                                    mid.iter()
                                        .map(|m| self.pname(m))
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                )
                            };
                        }
                        let mut to_chain = Vec::new();
                        let mut to_text = String::new();
                        if let Some(nx) = next {
                            to_chain.push(a.place.clone());
                            if !a.plain {
                                let via = a.via_to_next.clone().unwrap_or_else(|| nx.via.clone());
                                to_chain.extend(via);
                            }
                            to_chain.push(nx.place.clone());
                            let mid = &to_chain[1..to_chain.len() - 1];
                            to_text = if mid.is_empty() {
                                format!("onward direct to {}", self.pname(&nx.place))
                            } else {
                                format!(
                                    "onward via {} to {}",
                                    mid.iter()
                                        .map(|m| self.pname(m))
                                        .collect::<Vec<_>>()
                                        .join(", "),
                                    self.pname(&nx.place)
                                )
                            };
                        }
                        let mut badges = ap
                            .map(|p| Self::small_badges(&Self::permit_statuses(&p.permits)))
                            .unwrap_or_default();
                        // The hops to and from the village can carry their own permit status.
                        let hop_links: Vec<Badge> = self
                            .chain_badges_pairs(&[&from_chain[..], &to_chain[..]])
                            .into_iter()
                            .map(|b| Badge {
                                class: b.class,
                                text: format!("Hops: {}", b.text),
                            })
                            .collect();
                        badges.extend(hop_links);
                        AltCard {
                            name: self.pname(&a.place),
                            url: place_url(root, &a.place),
                            kind: ap.map(|p| kind_label(&p.kind)).unwrap_or_default(),
                            altitude: ap.map(altitude_text).unwrap_or_default(),
                            excerpt: ap.map(|p| excerpt(&p.description, 150)).unwrap_or_default(),
                            badges,
                            from_text,
                            from_maps: self.chain_maps(&from_chain),
                            from_segments: self.segments(root, &from_chain),
                            to_text,
                            to_maps: self.chain_maps(&to_chain),
                            to_segments: self.segments(root, &to_chain),
                        }
                    })
                    .collect();

                let excursions = s
                    .excursions
                    .iter()
                    .map(|e| ExcursionView {
                        name: e.name.clone(),
                        hours: hours(e.hours_min, e.hours_max).unwrap_or_default(),
                        notes: e.notes.clone(),
                        sights: e
                            .sights
                            .iter()
                            .map(|sg| {
                                let chain = self.path(&s.place, sg);
                                SightAccess {
                                    sight: self.named(root, sg),
                                    segments: self.segments(root, &chain),
                                    maps_url: self.chain_maps(&chain),
                                }
                            })
                            .collect(),
                    })
                    .collect();

                stops.push(StopView {
                    transit: s.nights == 0,
                    day_label,
                    place: self.named(root, &s.place),
                    nights_label,
                    badges: place_permits,
                    leg,
                    alternatives,
                    excursions,
                });
            }
            variants.push(VariantView {
                kind: kind_label(&v.kind),
                summary: v.summary.clone(),
                total_nights: v.stops.iter().map(|s| s.nights).sum(),
                stops,
            });
        }

        // Permit summary per visitor group.
        let mut groups = Vec::new();
        for who in ["indian", "foreign"] {
            let mut g = GroupSummary {
                label: who_label(who).to_string(),
                required: vec![],
                unconfirmed: vec![],
                not_required: vec![],
            };
            let mut push = |st: &str, n: NamedLink| match st {
                "required" => g.required.push(n),
                "unconfirmed" => g.unconfirmed.push(n),
                "not-required" => g.not_required.push(n),
                _ => {}
            };
            for slug in &path_places {
                if let Some(p) = self.db.places.get(slug)
                    && let Some(pm) = p.permits.iter().find(|x| x.who == who)
                {
                    push(&pm.status, self.named(root, slug));
                }
            }
            for slug in &path_links {
                if let Some(l) = self.db.links.get(slug)
                    && let Some(pm) = l.permits.iter().find(|x| x.who == who)
                {
                    push(
                        &pm.status,
                        NamedLink {
                            name: format!(
                                "{} \u{2192} {} (leg)",
                                self.pname(&l.a),
                                self.pname(&l.b)
                            ),
                            url: String::new(),
                        },
                    );
                }
            }
            groups.push(g);
        }

        let constraints = cons
            .iter()
            .filter_map(|(slug, a)| self.constraint_ref(root, slug, a))
            .collect();

        RoutePage {
            layout: self.layout(root, &r.name),
            name: r.name.clone(),
            summary: r.summary.split_whitespace().collect::<Vec<_>>().join(" "),
            cite: self.cite("route", &r.slug, &r.cited),
            permit_summary: groups,
            constraints,
            variants,
        }
    }

    // ---- place --------------------------------------------------------------

    pub fn place_page(&self, p: &Place) -> PlacePage {
        let root = "../../";
        let mut connections: Vec<ConnView> = self
            .db
            .links
            .values()
            .filter(|l| l.a == p.slug || l.b == p.slug)
            .map(|l| {
                let other = if l.a == p.slug { &l.b } else { &l.a };
                ConnView {
                    other: self.named(root, other),
                    modes: Self::modes(l),
                    notes: l.notes.clone(),
                    badges: Self::small_badges(&Self::permit_statuses(&l.permits)),
                }
            })
            .collect();
        connections.sort_by(|a, b| a.other.name.cmp(&b.other.name));

        let mut excursions: Vec<PlaceExcursion> = Vec::new();
        let mut appears: Vec<AppearView> = Vec::new();
        for r in self.db.routes.values() {
            let mut roles: Vec<String> = Vec::new();
            let add = |s: String, roles: &mut Vec<String>| {
                if !roles.contains(&s) {
                    roles.push(s);
                }
            };
            for v in &r.variants {
                let vk = v.kind.clone();
                for s in &v.stops {
                    if s.place == p.slug {
                        add(format!("stop in the {vk} variant"), &mut roles);
                        for e in &s.excursions {
                            if !excursions
                                .iter()
                                .any(|x| x.route.url.contains(&r.slug) && x.name == e.name)
                            {
                                excursions.push(PlaceExcursion {
                                    route: NamedLink {
                                        name: r.name.clone(),
                                        url: format!("{root}routes/{}/index.html", r.slug),
                                    },
                                    name: e.name.clone(),
                                    sights: e.sights.iter().map(|x| self.named(root, x)).collect(),
                                    hours: hours(e.hours_min, e.hours_max).unwrap_or_default(),
                                });
                            }
                        }
                    }
                    if s.via.contains(&p.slug) {
                        add(
                            format!(
                                "passed through on the way to {} ({vk} variant)",
                                self.pname(&s.place)
                            ),
                            &mut roles,
                        );
                    }
                    for a in &s.alternatives {
                        if a.place == p.slug {
                            add(
                                format!(
                                    "stay-nearby option instead of {} ({vk} variant)",
                                    self.pname(&s.place)
                                ),
                                &mut roles,
                            );
                        }
                        for list in [&a.via_from_prev, &a.via_to_next].into_iter().flatten() {
                            if list.contains(&p.slug) {
                                add(
                                    format!(
                                        "passed through on the way to or from {} ({vk} variant)",
                                        self.pname(&a.place)
                                    ),
                                    &mut roles,
                                );
                            }
                        }
                    }
                    for e in &s.excursions {
                        if e.sights.contains(&p.slug) {
                            add(
                                format!(
                                    "sight on the day trip \u{201c}{}\u{201d} from {} ({vk} variant)",
                                    e.name,
                                    self.pname(&s.place)
                                ),
                                &mut roles,
                            );
                        }
                    }
                }
            }
            if !roles.is_empty() {
                appears.push(AppearView {
                    route: NamedLink {
                        name: r.name.clone(),
                        url: format!("{root}routes/{}/index.html", r.slug),
                    },
                    roles,
                });
            }
        }

        let constraints = p
            .constraints
            .iter()
            .filter_map(|c| self.constraint_ref(root, c, &BTreeSet::new()))
            .collect();

        let permits = p
            .permits
            .iter()
            .map(|pm| PermitView {
                who: who_label(&pm.who).to_string(),
                badge: Self::long_badge(pm),
                note: pm.note.clone().unwrap_or_default(),
                constraint: pm.constraint.as_ref().and_then(|c| {
                    self.db.constraints.get(c).map(|k| NamedLink {
                        name: k.name.clone(),
                        url: format!("{root}constraints/{c}/index.html"),
                    })
                }),
            })
            .collect();

        let coord = |c: (f64, f64)| format!("{:.4}, {:.4}", c.0, c.1);
        PlacePage {
            layout: self.layout(root, &p.name),
            name: p.name.clone(),
            kind: kind_label(&p.kind),
            area: [p.district.clone(), p.state.clone()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", "),
            altitude: altitude_text(p),
            coords: p.coords.map(coord).unwrap_or_default(),
            alt_coords: p.alt_coords.map(coord).unwrap_or_default(),
            maps_point: p.coords.map(|c| {
                format!(
                    "https://www.google.com/maps/search/?api=1&query={}",
                    url_encode(&format!("{},{}", c.0, c.1))
                )
            }),
            within: p.within.as_ref().map(|w| self.named(root, w)),
            tags: p.tags.clone(),
            description: p
                .description
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
            cite: self.cite("place", &p.slug, &p.cited),
            connections,
            excursions,
            appears,
            constraints,
            permits,
        }
    }

    // ---- constraint ---------------------------------------------------------

    pub fn constraint_page(&self, c: &Constraint) -> ConstraintPage {
        let root = "../../";
        let road = c.road_status.as_ref().map(|s| {
            let (class, text) = match s.as_str() {
                "open" => ("road-open", "Road open"),
                "restricted" => ("road-restricted", "Road restricted"),
                _ => ("road-closed", "Road closed"),
            };
            (
                Badge {
                    class: class.into(),
                    text: text.into(),
                },
                c.road_detail
                    .clone()
                    .unwrap_or_default()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
                c.road_as_of.clone().unwrap_or_default(),
            )
        });
        let mut months = Vec::new();
        for (key, label) in [
            ("closed", "Months closed"),
            ("open", "Months open"),
            ("high_risk", "Higher-risk months"),
        ] {
            if let Some(m) = c.months.iter().find(|m| m.fact == key) {
                let mut v = if m.known {
                    m.months
                        .iter()
                        .map(|x| month_label(x))
                        .collect::<Vec<_>>()
                        .join(", ")
                } else {
                    "no firm months known".to_string()
                };
                if let Some(n) = &m.note {
                    v.push_str(&format!(". {}", n.trim()));
                }
                let srcs = self.source_titles(c, &format!("months_{key}"));
                if !srcs.is_empty() {
                    v.push_str(&format!(" (source: {})", srcs.join("; ")));
                }
                months.push((label.to_string(), v));
            }
        }
        let permits = c
            .permits
            .iter()
            .map(|p| {
                let text = phrase(&p.status).1;
                let nk = |o: &Option<String>| o.clone().unwrap_or_else(|| "not known".into());
                let cost = match (&p.cost_text, p.cost_inr) {
                    (Some(t), _) => t.clone(),
                    (None, Some(a)) => format!("\u{20b9}{}", num(a)),
                    _ => "not known".into(),
                };
                let validity = match (&p.validity_text, p.validity_days) {
                    (Some(t), _) => t.clone(),
                    (None, Some((a, b))) if (a - b).abs() < f64::EPSILON => {
                        format!("{} days", num(a))
                    }
                    (None, Some((a, b))) => format!("{}\u{2013}{} days", num(a), num(b)),
                    _ => "not known".into(),
                };
                let docs = if p.documents.is_empty() {
                    "not known".to_string()
                } else {
                    p.documents
                        .iter()
                        .map(|d| document_label(d))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                PermitDetailView {
                    who: who_label(&p.who).to_string(),
                    badge: Badge {
                        class: phrase(&p.status).0.into(),
                        text: text.into(),
                    },
                    note: p.note.clone().unwrap_or_default(),
                    rows: vec![
                        ("Issued by".into(), nk(&p.issuer)),
                        ("Where to get it".into(), nk(&p.where_to_get)),
                        ("Cost".into(), cost),
                        ("Documents".into(), docs),
                        ("Valid for".into(), validity),
                        ("Group size".into(), nk(&p.group_size)),
                    ],
                }
            })
            .collect();
        let events = c
            .events
            .iter()
            .map(|(i, date, what)| EventView {
                date: date.clone(),
                what: what.split_whitespace().collect::<Vec<_>>().join(" "),
                sources: self.source_titles(c, &format!("event:{i}")),
            })
            .collect();
        let details = c
            .details
            .iter()
            .map(|(i, label, value)| DetailView {
                label: label.clone(),
                value: value.split_whitespace().collect::<Vec<_>>().join(" "),
                sources: self.source_titles(c, &format!("detail:{i}")),
            })
            .collect();
        let altitudes = c
            .altitudes
            .iter()
            .map(|(_, place, min, max)| {
                let t = match (min, max) {
                    (Some(a), Some(b)) if (a - b).abs() < f64::EPSILON => format!("{} m", num(*a)),
                    (Some(a), Some(b)) => format!("{}\u{2013}{} m", num(*a), num(*b)),
                    _ => "not known".into(),
                };
                (self.named(root, place), t)
            })
            .collect();
        let detours = c
            .detours
            .iter()
            .map(|(_, route, f)| (route.clone(), f.clone()))
            .collect();
        let mut applies = Vec::new();
        if !c.applies_places.is_empty() {
            applies.push((
                "Places".to_string(),
                c.applies_places
                    .iter()
                    .map(|s| self.named(root, s))
                    .collect(),
            ));
        }
        if !c.applies_links.is_empty() {
            applies.push((
                "Links".to_string(),
                c.applies_links
                    .iter()
                    .map(|s| NamedLink {
                        name: self
                            .db
                            .links
                            .get(s)
                            .map(|l| format!("{} \u{2194} {}", self.pname(&l.a), self.pname(&l.b)))
                            .unwrap_or_else(|| s.clone()),
                        url: String::new(),
                    })
                    .collect(),
            ));
        }
        if !c.applies_routes.is_empty() {
            applies.push((
                "Routes".to_string(),
                c.applies_routes
                    .iter()
                    .map(|s| NamedLink {
                        name: self
                            .db
                            .routes
                            .get(s)
                            .map(|r| r.name.clone())
                            .unwrap_or_else(|| s.clone()),
                        url: format!("{root}routes/{s}/index.html"),
                    })
                    .collect(),
            ));
        }
        ConstraintPage {
            layout: self.layout(root, &c.name),
            name: c.name.clone(),
            kind: kind_label(&c.kind),
            summary: c.summary.split_whitespace().collect::<Vec<_>>().join(" "),
            reported_on: c.reported_on.clone().unwrap_or_default(),
            road,
            months,
            permits,
            events,
            details,
            altitudes,
            detours,
            applies,
            cite: self.cite("constraint", &c.slug, &c.cited),
        }
    }
}

pub fn altitude_text(p: &Place) -> String {
    match (p.altitude_value, p.altitude_min, p.altitude_max) {
        (Some(v), _, _) => format!("{} m", num(v)),
        (None, Some(a), Some(b)) if (a - b).abs() < f64::EPSILON => format!("{} m", num(a)),
        (None, Some(a), Some(b)) => format!("{}\u{2013}{} m", num(a), num(b)),
        _ => String::new(),
    }
}
