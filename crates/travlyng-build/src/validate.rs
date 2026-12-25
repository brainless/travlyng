//! Validation of the YAML files in `data/` (Epic 002, Scope 3).
//!
//! All problems are collected, never fail-fast. Errors fail the build; warnings do not.
//! Messages read `file: field: message` with the file relative to the repo root.

use crate::date;
use serde_yaml_ng::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::path::Path;
use travlyng_model::{
    Alternative, Hours, Item, Link, Loaded, Mode, Permit, Permits, Place, Review, Route, Source,
    load,
};

pub const PLACE_KINDS: &[&str] = &["hub", "town", "village", "sight"];
pub const MODES: &[&str] = &[
    "shared-jeep",
    "reserved-taxi",
    "own-vehicle",
    "bus",
    "walk",
    "trek",
];
pub const PERMIT_STATUSES: &[&str] = &["required", "not-required", "unconfirmed"];
pub const CONSTRAINT_TYPES: &[&str] = &["permit", "seasonal-closure", "road-condition", "altitude"];
pub const VARIANT_KINDS: &[&str] = &["standard", "offbeat"];
pub const MONTHS: &[&str] = &[
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];
/// A source's `checked_on` older than this many days gives a warning.
pub const STALE_DAYS: i64 = 365;

#[derive(Debug, Clone)]
pub struct Diag {
    pub file: String,
    pub field: String,
    pub message: String,
}

impl fmt::Display for Diag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}: {}", self.file, self.field, self.message)
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub errors: Vec<Diag>,
    pub warnings: Vec<Diag>,
}

#[derive(Debug, Clone)]
pub struct Options {
    /// Days since 1970-01-01. Defaults to the system date; tests pin it.
    /// The date only affects warnings, never build output.
    pub today: i64,
    pub stale_days: i64,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            today: date::today(),
            stale_days: STALE_DAYS,
        }
    }
}

/// Load `data_dir` and validate it.
pub fn validate(data_dir: &Path, opts: &Options) -> Report {
    let loaded = load(data_dir);
    validate_loaded(&loaded, opts)
}

pub fn validate_loaded(loaded: &Loaded, opts: &Options) -> Report {
    let mut v = Validator::new(loaded, opts);
    for e in &loaded.errors {
        v.err(&e.file, "(file)", &e.message);
    }
    v.run();
    Report {
        errors: v.errors,
        warnings: v.warnings,
    }
}

struct Validator<'a> {
    d: &'a Loaded,
    opts: &'a Options,
    errors: Vec<Diag>,
    warnings: Vec<Diag>,
    /// Undirected link pairs, each sorted.
    link_pairs: BTreeSet<(String, String)>,
    adjacency: BTreeMap<String, BTreeSet<String>>,
}

type Notes<'n> = &'n [String];

impl<'a> Validator<'a> {
    fn new(d: &'a Loaded, opts: &'a Options) -> Self {
        let mut link_pairs = BTreeSet::new();
        let mut adjacency: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for l in d.links.values() {
            if let [a, b] = l.data.places.as_slice() {
                let (x, y) = sorted_pair(a, b);
                link_pairs.insert((x.to_string(), y.to_string()));
                adjacency.entry(a.clone()).or_default().insert(b.clone());
                adjacency.entry(b.clone()).or_default().insert(a.clone());
            }
        }
        Validator {
            d,
            opts,
            errors: vec![],
            warnings: vec![],
            link_pairs,
            adjacency,
        }
    }

    fn err(&mut self, file: &str, field: &str, msg: &str) {
        self.errors.push(Diag {
            file: file.into(),
            field: field.into(),
            message: msg.into(),
        });
    }

    fn warn(&mut self, file: &str, field: &str, msg: &str) {
        self.warnings.push(Diag {
            file: file.into(),
            field: field.into(),
            message: msg.into(),
        });
    }

    fn run(&mut self) {
        let d = self.d;
        for it in d.places.values() {
            self.place(it);
        }
        for it in d.links.values() {
            self.link(it);
        }
        for it in d.routes.values() {
            self.route(it);
        }
        for it in d.constraints.values() {
            self.constraint(it);
        }
        self.duplicate_links();
        self.applies_to_agreement();
    }

    // ---- reference helpers -------------------------------------------------

    fn ref_place(&mut self, file: &str, field: &str, slug: &str) -> bool {
        let ok = self.d.places.contains_key(slug);
        if !ok {
            self.err(
                file,
                field,
                &format!("unknown place '{slug}' (no places/{slug}.yaml)"),
            );
        }
        ok
    }

    fn ref_constraint(&mut self, file: &str, field: &str, slug: &str) -> bool {
        let ok = self.d.constraints.contains_key(slug);
        if !ok {
            self.err(
                file,
                field,
                &format!("unknown constraint '{slug}' (no constraints/{slug}.yaml)"),
            );
        }
        ok
    }

    fn ref_list(&mut self, file: &str, field: &str, kind: RefKind, list: &[String]) {
        for (i, s) in list.iter().enumerate() {
            let f = format!("{field}[{i}]");
            match kind {
                RefKind::Place => {
                    self.ref_place(file, &f, s);
                }
                RefKind::Constraint => {
                    self.ref_constraint(file, &f, s);
                }
                RefKind::Link => {
                    if !self.d.links.contains_key(s.as_str()) {
                        self.err(file, &f, &format!("unknown link '{s}' (no links/{s}.yaml)"));
                    }
                }
                RefKind::Route => {
                    if !self.d.routes.contains_key(s.as_str()) {
                        self.err(
                            file,
                            &f,
                            &format!("unknown route '{s}' (no routes/{s}.yaml)"),
                        );
                    }
                }
            }
        }
    }

    // ---- checks shared by every file type ---------------------------------

    /// Slug, name, review, sources, generic walks, and warnings. Returns the notes.
    fn common<T>(
        &mut self,
        it: &Item<T>,
        slug: &Option<String>,
        name: &Option<String>,
        review: &Option<Review>,
        sources: &[Source],
        is_link: bool,
    ) -> Vec<String> {
        let file = it.file.as_str();
        match slug {
            None => self.err(file, "slug", "missing required field"),
            Some(s) => {
                if *s != it.stem {
                    self.err(
                        file,
                        "slug",
                        &format!("'{s}' does not match file name '{}'", it.stem),
                    );
                }
                let ok = if is_link {
                    let parts: Vec<&str> = s.split("--").collect();
                    parts.len() == 2 && parts.iter().all(|p| valid_slug(p))
                } else {
                    valid_slug(s)
                };
                if !ok {
                    self.err(
                        file,
                        "slug",
                        &format!("'{s}' is not a valid slug (lowercase a-z0-9 and hyphens)"),
                    );
                }
            }
        }
        if name.as_deref().is_none_or(|n| n.trim().is_empty()) {
            self.err(file, "name", "missing required field");
        }
        let notes: Vec<String> = match review {
            None => {
                self.err(file, "review", "missing required field");
                vec![]
            }
            Some(r) => {
                match r.status.as_deref() {
                    None => self.err(file, "review.status", "missing required field"),
                    Some("draft") => {}
                    Some("verified") => {
                        if !r.notes.is_empty() {
                            self.warn(
                                file,
                                "review.notes",
                                "verified item still has open review notes",
                            );
                        }
                    }
                    Some(o) => self.err(
                        file,
                        "review.status",
                        &format!("'{o}' is not one of draft, verified"),
                    ),
                }
                r.notes.clone()
            }
        };

        // sources list
        if it.raw.get("sources").is_none() {
            self.err(file, "sources", "missing required field (use [] if none)");
        }
        let mut ids: BTreeSet<String> = BTreeSet::new();
        for (i, s) in sources.iter().enumerate() {
            let p = format!("sources[{i}]");
            match s.id.as_deref() {
                None | Some("") => self.err(file, &format!("{p}.id"), "missing required field"),
                Some(id) => {
                    if !ids.insert(id.to_string()) {
                        self.err(
                            file,
                            &format!("{p}.id"),
                            &format!("duplicate source id '{id}'"),
                        );
                    }
                }
            }
            match s.url.as_deref() {
                None => self.err(file, &format!("{p}.url"), "missing required field"),
                Some(u) if !(u.starts_with("http://") || u.starts_with("https://")) => self.err(
                    file,
                    &format!("{p}.url"),
                    "must start with http:// or https://",
                ),
                _ => {}
            }
            if s.title.as_deref().is_none_or(|t| t.trim().is_empty()) {
                self.err(file, &format!("{p}.title"), "missing required field");
            }
            match s.checked_on.as_deref() {
                None => self.err(file, &format!("{p}.checked_on"), "missing required field"),
                Some(c) => match date::parse_iso(c) {
                    None => self.err(
                        file,
                        &format!("{p}.checked_on"),
                        &format!("'{c}' is not an ISO date (YYYY-MM-DD)"),
                    ),
                    Some(days) => {
                        if self.opts.today - days > self.opts.stale_days {
                            self.warn(
                                file,
                                &format!("{p}.checked_on"),
                                &format!("{c} is more than {} days old", self.opts.stale_days),
                            );
                        }
                    }
                },
            }
        }

        // generic walks over the raw tree
        let mut found = vec![];
        walk_source_refs(&it.raw, "", true, &ids, &mut found);
        for (field, msg) in found {
            self.err(file, &field, &msg);
        }
        let mut month_errs = vec![];
        let mut month_warns = vec![];
        walk_months(&it.raw, "", &mut month_errs, &mut month_warns);
        for (f, m) in month_errs {
            self.err(file, &f, &m);
        }
        for (f, m) in month_warns {
            self.warn(file, &f, &m);
        }
        let mut date_errs = vec![];
        let mut date_warns = vec![];
        walk_dates(&it.raw, "", &mut date_errs, &mut date_warns);
        for (f, m) in date_errs {
            self.err(file, &f, &m);
        }
        for (f, m) in date_warns {
            self.warn(file, &f, &m);
        }
        notes
    }

    fn unknown_warning<T>(&mut self, it: &Item<T>, kind: FileKind) {
        let mut out = vec![];
        unknown_fields(kind, &it.raw, &mut out);
        if !out.is_empty() {
            self.warn(
                &it.file,
                "(schema)",
                &format!(
                    "unknown or provisional fields (error after Scope 4): {}",
                    out.join(", ")
                ),
            );
        }
    }

    // ---- places ------------------------------------------------------------

    fn place(&mut self, it: &Item<Place>) {
        let p = &it.data;
        let file = it.file.as_str();
        let notes = self.common(it, &p.slug, &p.name, &p.review, &p.sources, false);
        self.unknown_warning(it, FileKind::Place);

        match p.kind.as_deref() {
            None => self.err(file, "kind", "missing required field"),
            Some(k) if !PLACE_KINDS.contains(&k) => self.err(
                file,
                "kind",
                &format!("'{k}' is not one of {}", PLACE_KINDS.join(", ")),
            ),
            _ => {}
        }
        if let Some(w) = &p.within {
            if *w == it.stem {
                self.err(file, "within", "a place cannot be within itself");
            } else {
                self.ref_place(file, "within", w);
            }
        }
        if p.description.as_deref().is_none_or(|t| t.trim().is_empty()) {
            self.err(file, "description", "missing required field");
        }
        if it.raw.get("tags").is_none() {
            self.err(file, "tags", "missing required field (use [] if none)");
        }
        self.ref_list(file, "constraints", RefKind::Constraint, &p.constraints);

        // area
        match it.raw.get("area") {
            None => self.err(file, "area", "missing required field"),
            Some(Value::Null) => self.null_fact(file, "area", &notes, &["area", "district"]),
            Some(_) => {
                let a = p.area.clone().unwrap_or_default();
                for (n, v) in [("district", &a.district), ("state", &a.state)] {
                    if v.as_deref().is_none_or(|s| s.trim().is_empty()) {
                        self.err(file, &format!("area.{n}"), "missing required field");
                    }
                }
            }
        }

        // coords
        match it.raw.get("coords") {
            None => self.err(file, "coords", "missing required field"),
            Some(Value::Null) => self.null_fact(
                file,
                "coords",
                &notes,
                &["coords", "coordinate", "location"],
            ),
            Some(_) => {
                let c = p.coords.clone().unwrap_or_default();
                self.check_coords(file, "coords", &c);
                if let Some(alt) = &c.alternative {
                    self.check_coords(file, "coords.alternative", alt);
                }
            }
        }

        // altitude
        match it.raw.get("altitude_m") {
            None => self.err(file, "altitude_m", "missing required field"),
            Some(Value::Null) => {
                self.null_fact(file, "altitude_m", &notes, &["altitude", "elevation"])
            }
            Some(_) => {
                let a = p.altitude_m.clone().unwrap_or_default();
                match (a.value, a.min, a.max) {
                    (None, None, None) => {
                        self.null_fact(file, "altitude_m", &notes, &["altitude", "elevation"])
                    }
                    (Some(v), None, None) => self.check_alt_range(file, "altitude_m.value", v),
                    (None, Some(lo), Some(hi)) => {
                        self.check_alt_range(file, "altitude_m.min", lo);
                        self.check_alt_range(file, "altitude_m.max", hi);
                        if lo > hi {
                            self.err(file, "altitude_m", &format!("min {lo} > max {hi}"));
                        }
                    }
                    _ => self.err(file, "altitude_m", "must be {value} or {min, max}"),
                }
            }
        }

        self.permits(file, &it.raw, &p.permits, &notes);
    }

    fn null_fact(&mut self, file: &str, field: &str, notes: Notes, keywords: &[&str]) {
        if !explained(notes, keywords) {
            self.warn(file, field, "null with no explaining line in review.notes");
        }
    }

    fn check_coords(&mut self, file: &str, path: &str, c: &travlyng_model::Coords) {
        match c.lat {
            None => self.err(file, &format!("{path}.lat"), "missing or not a number"),
            Some(v) if !(-90.0..=90.0).contains(&v) => self.err(
                file,
                &format!("{path}.lat"),
                &format!("{v} outside -90..90"),
            ),
            _ => {}
        }
        match c.lon {
            None => self.err(file, &format!("{path}.lon"), "missing or not a number"),
            Some(v) if !(-180.0..=180.0).contains(&v) => self.err(
                file,
                &format!("{path}.lon"),
                &format!("{v} outside -180..180"),
            ),
            _ => {}
        }
    }

    fn check_alt_range(&mut self, file: &str, field: &str, v: f64) {
        if !(0.0..=9000.0).contains(&v) {
            self.err(file, field, &format!("{v} outside 0..9000 m"));
        }
    }

    // ---- permits (places and links) -----------------------------------------

    fn permits(&mut self, file: &str, raw: &Value, permits: &Option<Permits>, notes: Notes) {
        let Some(perms) = permits else {
            self.err(
                file,
                "permits",
                "missing required field (both indian and foreign)",
            );
            return;
        };
        for (group, p) in [("indian", &perms.indian), ("foreign", &perms.foreign)] {
            let field = format!("permits.{group}");
            match p {
                None => self.err(file, &field, "missing required field"),
                Some(p) => self.permit_entry(file, raw, &field, group, p, notes),
            }
        }
    }

    fn permit_entry(
        &mut self,
        file: &str,
        raw: &Value,
        field: &str,
        group: &str,
        p: &Permit,
        notes: Notes,
    ) {
        let status = p.status.as_deref();
        match status {
            None => self.err(file, &format!("{field}.status"), "missing required field"),
            Some(s) if !PERMIT_STATUSES.contains(&s) => self.err(
                file,
                &format!("{field}.status"),
                &format!("'{s}' is not one of {}", PERMIT_STATUSES.join(", ")),
            ),
            _ => {}
        }
        if let Some(c) = &p.constraint
            && self.ref_constraint(file, &format!("{field}.constraint"), c)
        {
            let ty = self.d.constraints[c.as_str()].data.kind.as_deref();
            if ty != Some("permit") {
                self.warn(
                    file,
                    &format!("{field}.constraint"),
                    &format!("'{c}' is of type {}, not permit", ty.unwrap_or("?")),
                );
            }
        }
        let has_source = raw
            .get("permits")
            .and_then(|v| v.get(group))
            .and_then(|v| v.get("source"))
            .is_some_and(|s| !s.is_null());
        match status {
            Some("required") | Some("not-required") if !has_source => self.err(
                file,
                &format!("{field}.source"),
                &format!("status {} needs a source", status.unwrap()),
            ),
            Some("unconfirmed") if !unconfirmed_explained(notes, group) => self.err(
                file,
                &format!("{field}.status"),
                "unconfirmed but review.notes has no line about this permit (heuristic: a note mentioning 'permit' and this group, or permits for both groups)",
            ),
            _ => {}
        }
    }

    // ---- links ---------------------------------------------------------------

    fn link(&mut self, it: &Item<Link>) {
        let l = &it.data;
        let file = it.file.as_str();
        let notes = self.common(it, &l.slug, &l.name, &l.review, &l.sources, true);
        self.unknown_warning(it, FileKind::Link);

        match l.places.as_slice() {
            [a, b] => {
                if a == b {
                    self.err(file, "places", "the two places must differ");
                }
                for (i, s) in [a, b].into_iter().enumerate() {
                    self.ref_place(file, &format!("places[{i}]"), s);
                }
                let (x, y) = sorted_pair(a, b);
                let want = format!("{x}--{y}");
                if it.stem != want {
                    self.err(
                        file,
                        "slug",
                        &format!(
                            "link slug must be the sorted places joined by '--': expected '{want}'"
                        ),
                    );
                } else if a != x {
                    self.err(
                        file,
                        "places",
                        &format!("places must be in alphabetical order: [{x}, {y}]"),
                    );
                }
            }
            other => self.err(
                file,
                "places",
                &format!("must list exactly 2 places, found {}", other.len()),
            ),
        }
        self.ref_list(file, "constraints", RefKind::Constraint, &l.constraints);

        if l.modes.is_empty() {
            self.err(file, "modes", "at least one mode is required");
        }
        let mut seen = BTreeSet::new();
        for (i, m) in l.modes.iter().enumerate() {
            self.mode(it, i, m, &notes, &mut seen);
        }
        self.permits(file, &it.raw, &l.permits, &notes);
    }

    fn mode(
        &mut self,
        it: &Item<Link>,
        i: usize,
        m: &Mode,
        notes: Notes,
        seen: &mut BTreeSet<String>,
    ) {
        let file = it.file.as_str();
        let p = format!("modes[{i}]");
        let raw_mode = it.raw.get("modes").and_then(|v| v.get(i));
        match m.mode.as_deref() {
            None => self.err(file, &format!("{p}.mode"), "missing required field"),
            Some(s) => {
                if !MODES.contains(&s) {
                    self.err(
                        file,
                        &format!("{p}.mode"),
                        &format!("'{s}' is not one of {}", MODES.join(", ")),
                    );
                }
                if !seen.insert(s.to_string()) {
                    self.err(
                        file,
                        &format!("{p}.mode"),
                        &format!("duplicate mode '{s}' in this link"),
                    );
                }
            }
        }
        if raw_mode.and_then(|v| v.get("hours")).is_none() {
            self.err(
                file,
                &format!("{p}.hours"),
                "missing required field (use null plus a note if unknown)",
            );
            return;
        }
        match &m.hours {
            None => {
                let mode_name = m.mode.as_deref().unwrap_or("");
                if !hours_null_explained(m, mode_name, notes) {
                    self.warn(
                        file,
                        &format!("{p}.hours"),
                        &format!(
                            "null with no explaining note (mode note or review.notes mentioning '{mode_name}')"
                        ),
                    );
                }
            }
            Some(h) => {
                self.check_hours(file, &format!("{p}.hours"), h);
                let has_src = raw_mode
                    .map(|v| {
                        v.get("source").is_some_and(|s| !s.is_null())
                            || v.get("sources").is_some_and(|s| !s.is_null())
                    })
                    .unwrap_or(false);
                if !has_src {
                    self.err(file, &format!("{p}.source"), "hours need a source");
                }
            }
        }
    }

    fn check_hours(&mut self, file: &str, field: &str, h: &Hours) {
        match (h.min, h.max) {
            (Some(lo), Some(hi)) => {
                if lo <= 0.0 || hi <= 0.0 {
                    self.err(file, field, "min and max must be greater than 0");
                }
                if lo > hi {
                    self.err(file, field, &format!("min {lo} > max {hi}"));
                }
            }
            _ => self.err(file, field, "needs numeric min and max"),
        }
    }

    fn duplicate_links(&mut self) {
        let mut seen: BTreeMap<(String, String), &str> = BTreeMap::new();
        let mut found = vec![];
        for it in self.d.links.values() {
            if let [a, b] = it.data.places.as_slice() {
                let (x, y) = sorted_pair(a, b);
                if let Some(first) = seen.insert((x.to_string(), y.to_string()), &it.file) {
                    found.push(Diag {
                        file: it.file.clone(),
                        field: "places".into(),
                        message: format!("duplicate link between {x} and {y} (also {first})"),
                    });
                }
            }
        }
        self.errors.extend(found);
    }

    // ---- routes ----------------------------------------------------------------

    fn route(&mut self, it: &Item<Route>) {
        let r = &it.data;
        let file = it.file.as_str();
        self.common(it, &r.slug, &r.name, &r.review, &r.sources, false);
        self.unknown_warning(it, FileKind::Route);
        if r.summary.as_deref().is_none_or(|t| t.trim().is_empty()) {
            self.err(file, "summary", "missing required field");
        }
        self.ref_list(file, "constraints", RefKind::Constraint, &r.constraints);
        for (f, v) in [("start", &r.start), ("end", &r.end)] {
            match v {
                None => self.err(file, f, "missing required field"),
                Some(s) => {
                    self.ref_place(file, f, s);
                }
            }
        }
        if r.variants.is_empty() {
            self.err(file, "variants", "at least one variant is required");
        }
        let mut kinds = BTreeSet::new();
        for (vi, v) in r.variants.iter().enumerate() {
            let vp = format!("variants[{vi}]");
            match v.kind.as_deref() {
                None => self.err(file, &format!("{vp}.kind"), "missing required field"),
                Some(k) => {
                    if !VARIANT_KINDS.contains(&k) {
                        self.err(
                            file,
                            &format!("{vp}.kind"),
                            &format!("'{k}' is not one of {}", VARIANT_KINDS.join(", ")),
                        );
                    }
                    if !kinds.insert(k.to_string()) {
                        self.err(
                            file,
                            &format!("{vp}.kind"),
                            &format!("duplicate variant kind '{k}'"),
                        );
                    }
                }
            }
            if v.summary.as_deref().is_none_or(|t| t.trim().is_empty()) {
                self.err(file, &format!("{vp}.summary"), "missing required field");
            }
            self.variant(it, vi);
        }
    }

    fn variant(&mut self, it: &Item<Route>, vi: usize) {
        let file = it.file.as_str();
        let r = &it.data;
        let v = &r.variants[vi];
        let vp = format!("variants[{vi}]");
        let n = v.stops.len();
        if n < 2 {
            self.err(
                file,
                &format!("{vp}.stops"),
                "a variant needs at least 2 stops",
            );
            return;
        }
        if let (Some(first), Some(start)) = (v.stops[0].place.as_deref(), r.start.as_deref())
            && first != start
        {
            self.err(
                file,
                &format!("{vp}.stops[0].place"),
                &format!("first stop '{first}' must equal route start '{start}'"),
            );
        }
        if let (Some(last), Some(end)) = (v.stops[n - 1].place.as_deref(), r.end.as_deref())
            && last != end
        {
            self.err(
                file,
                &format!("{vp}.stops[{}].place", n - 1),
                &format!("last stop '{last}' must equal route end '{end}'"),
            );
        }
        for (si, s) in v.stops.iter().enumerate() {
            let sp = format!("{vp}.stops[{si}]");
            let Some(place) = s.place.as_deref() else {
                self.err(file, &format!("{sp}.place"), "missing required field");
                continue;
            };
            let place_ok = self.ref_place(file, &format!("{sp}.place"), place);
            let edge = si == 0 || si == n - 1;
            match s.nights {
                None => self.err(file, &format!("{sp}.nights"), "missing required field"),
                Some(nn) if edge && nn != 0 => self.err(
                    file,
                    &format!("{sp}.nights"),
                    &format!("start and end stops must have 0 nights, found {nn}"),
                ),
                Some(nn) if !edge && nn < 1 => self.err(
                    file,
                    &format!("{sp}.nights"),
                    &format!("middle stops need at least 1 night, found {nn}"),
                ),
                _ => {}
            }
            self.ref_list(file, &format!("{sp}.via"), RefKind::Place, &s.via);

            // chain from the previous stop
            if si > 0
                && let Some(prev) = v.stops[si - 1].place.as_deref()
            {
                let mut chain: Vec<&str> = vec![prev];
                chain.extend(s.via.iter().map(String::as_str));
                chain.push(place);
                self.check_chain(file, &sp, &chain);
            }

            // alternatives
            for (ai, a) in s.alternatives.iter().enumerate() {
                let ap = format!("{sp}.alternatives[{ai}]");
                self.ref_place(file, &ap, a.place());
                let (from, to): (&[String], Option<&[String]>) = match a {
                    Alternative::Plain(_) => (&[], Some(&[])),
                    Alternative::Detailed {
                        via_from_prev,
                        via_to_next,
                        ..
                    } => (
                        via_from_prev.as_deref().unwrap_or(&[]),
                        via_to_next.as_deref(),
                    ),
                };
                self.ref_list(file, &format!("{ap}.via_from_prev"), RefKind::Place, from);
                if let Some(to) = to {
                    self.ref_list(file, &format!("{ap}.via_to_next"), RefKind::Place, to);
                }
                if si > 0
                    && let Some(prev) = v.stops[si - 1].place.as_deref()
                {
                    let mut chain: Vec<&str> = vec![prev];
                    chain.extend(from.iter().map(String::as_str));
                    chain.push(a.place());
                    self.check_chain(file, &format!("{ap} (from previous stop)"), &chain);
                }
                if si + 1 < n {
                    let next = &v.stops[si + 1];
                    if let Some(np) = next.place.as_deref() {
                        // `via_to_next` replaces the next stop's own `via`; when an
                        // object omits it, the next stop's `via` applies. A plain slug
                        // means direct links on both sides.
                        let via: &[String] = to.unwrap_or(&next.via);
                        let mut chain: Vec<&str> = vec![a.place()];
                        chain.extend(via.iter().map(String::as_str));
                        chain.push(np);
                        self.check_chain(file, &format!("{ap} (to next stop)"), &chain);
                    }
                }
            }

            // excursions
            for (ei, e) in s.excursions.iter().enumerate() {
                let ep = format!("{sp}.excursions[{ei}]");
                if e.name.as_deref().is_none_or(|t| t.trim().is_empty()) {
                    self.err(file, &format!("{ep}.name"), "missing required field");
                }
                if e.sights.is_empty() {
                    self.err(
                        file,
                        &format!("{ep}.sights"),
                        "at least one sight is required",
                    );
                }
                if let Some(h) = &e.hours {
                    self.check_hours(file, &format!("{ep}.hours"), h);
                }
                for (xi, sight) in e.sights.iter().enumerate() {
                    let xp = format!("{ep}.sights[{xi}]");
                    let sight_ok = self.ref_place(file, &xp, sight);
                    if sight_ok && place_ok {
                        self.check_sight(file, &xp, place, sight);
                    }
                }
            }
        }
    }

    fn has_link(&self, a: &str, b: &str) -> bool {
        let (x, y) = sorted_pair(a, b);
        self.link_pairs.contains(&(x.to_string(), y.to_string()))
    }

    fn check_chain(&mut self, file: &str, field: &str, chain: &[&str]) {
        for w in chain.windows(2) {
            let (a, b) = (w[0], w[1]);
            if !self.d.places.contains_key(a) || !self.d.places.contains_key(b) {
                continue; // unknown place already reported
            }
            if a == b {
                self.err(
                    file,
                    field,
                    &format!("chain {} repeats '{a}' back to back", chain.join(" -> ")),
                );
            } else if !self.has_link(a, b) {
                let (x, y) = sorted_pair(a, b);
                self.err(
                    file,
                    field,
                    &format!(
                        "broken chain {}: no link file links/{x}--{y}.yaml",
                        chain.join(" -> ")
                    ),
                );
            }
        }
    }

    fn check_sight(&mut self, file: &str, field: &str, stop: &str, sight: &str) {
        if stop == sight || self.has_link(stop, sight) {
            return;
        }
        // BFS over all links: accept a chain, but say so.
        let mut prev: BTreeMap<&str, &str> = BTreeMap::new();
        let mut q: VecDeque<&str> = VecDeque::from([stop]);
        let mut seen: BTreeSet<&str> = BTreeSet::from([stop]);
        while let Some(cur) = q.pop_front() {
            if cur == sight {
                break;
            }
            if let Some(ns) = self.adjacency.get(cur) {
                for n in ns {
                    if seen.insert(n.as_str()) {
                        prev.insert(n.as_str(), cur);
                        q.push_back(n.as_str());
                    }
                }
            }
        }
        if !seen.contains(sight) {
            self.err(
                file,
                field,
                &format!(
                    "sight '{sight}' has no link, direct or through a chain, to stop '{stop}'"
                ),
            );
            return;
        }
        let mut path = vec![sight];
        let mut cur = sight;
        while let Some(p) = prev.get(cur) {
            path.push(p);
            cur = p;
        }
        path.reverse();
        self.warn(
            file,
            field,
            &format!(
                "sight '{sight}' is reached from '{stop}' only through a chain: {}",
                path.join(" -> ")
            ),
        );
    }

    // ---- constraints -------------------------------------------------------------

    fn constraint(&mut self, it: &Item<travlyng_model::Constraint>) {
        let c = &it.data;
        let file = it.file.as_str();
        self.common(it, &c.slug, &c.name, &c.review, &c.sources, false);
        let ty = c.kind.as_deref();
        match ty {
            None => self.err(file, "type", "missing required field"),
            Some(t) if !CONSTRAINT_TYPES.contains(&t) => self.err(
                file,
                "type",
                &format!("'{t}' is not one of {}", CONSTRAINT_TYPES.join(", ")),
            ),
            _ => {}
        }
        self.unknown_warning(it, FileKind::Constraint(ty.unwrap_or("").to_string()));
        if c.summary.as_deref().is_none_or(|t| t.trim().is_empty()) {
            self.err(file, "summary", "missing required field");
        }
        // an invalid date is reported by the generic date walk
        if c.reported_on.is_none() {
            self.err(file, "reported_on", "missing required field");
        }
        match &c.applies_to {
            None => self.err(file, "applies_to", "missing required field"),
            Some(a) => {
                self.ref_list(file, "applies_to.places", RefKind::Place, &a.places);
                self.ref_list(file, "applies_to.links", RefKind::Link, &a.links);
                self.ref_list(file, "applies_to.routes", RefKind::Route, &a.routes);
            }
        }
        let has = |k: &str| it.raw.get(k).is_some();
        match ty {
            Some("permit") => {
                if c.permits.is_empty() {
                    self.err(
                        file,
                        "permits",
                        "permit constraints need a non-empty permits list",
                    );
                }
                for (i, p) in c.permits.iter().enumerate() {
                    let pp = format!("permits[{i}]");
                    match p.who.as_deref() {
                        None => self.err(file, &format!("{pp}.who"), "missing required field"),
                        Some("indian") | Some("foreign") => {}
                        Some(o) => self.err(
                            file,
                            &format!("{pp}.who"),
                            &format!("'{o}' is not one of indian, foreign"),
                        ),
                    }
                    match p.status.as_deref() {
                        None => self.err(file, &format!("{pp}.status"), "missing required field"),
                        Some(s) if !PERMIT_STATUSES.contains(&s) => self.err(
                            file,
                            &format!("{pp}.status"),
                            &format!("'{s}' is not one of {}", PERMIT_STATUSES.join(", ")),
                        ),
                        _ => {}
                    }
                }
            }
            Some("seasonal-closure") if !has("months_closed") && !has("months_open") => self.err(
                file,
                "months_closed",
                "seasonal-closure needs months_closed or months_open",
            ),
            Some("road-condition") => {
                for f in ["status", "as_of"] {
                    if !has(f) {
                        self.err(file, f, "road-condition needs this field");
                    }
                }
            }
            Some("altitude") => {
                for f in ["altitude_m", "advice"] {
                    if !has(f) {
                        self.err(file, f, "altitude constraint needs this field");
                    }
                }
            }
            _ => {}
        }
    }

    /// `applies_to` on a constraint and the `constraints` lists on places, links and
    /// routes must agree in both directions.
    fn applies_to_agreement(&mut self) {
        let d = self.d;
        let mut found: Vec<Diag> = vec![];
        let mut lists: Vec<(&str, &str, &str, &[String])> = vec![];
        for (s, it) in &d.places {
            lists.push(("places", s, &it.file, &it.data.constraints));
        }
        for (s, it) in &d.links {
            lists.push(("links", s, &it.file, &it.data.constraints));
        }
        for (s, it) in &d.routes {
            lists.push(("routes", s, &it.file, &it.data.constraints));
        }
        // item side -> constraint
        for (kind, slug, file, cs) in &lists {
            for (i, c) in cs.iter().enumerate() {
                let Some(ci) = d.constraints.get(c.as_str()) else {
                    continue;
                };
                let applies: &[String] = match (&ci.data.applies_to, *kind) {
                    (Some(a), "places") => &a.places,
                    (Some(a), "links") => &a.links,
                    (Some(a), _) => &a.routes,
                    (None, _) => &[],
                };
                if !applies.iter().any(|x| x == slug) {
                    found.push(Diag {
                        file: file.to_string(),
                        field: format!("constraints[{i}]"),
                        message: format!(
                            "lists '{c}' but {}: applies_to.{kind} does not include '{slug}'",
                            ci.file
                        ),
                    });
                }
            }
        }
        // constraint side -> item
        for ci in d.constraints.values() {
            let Some(a) = &ci.data.applies_to else {
                continue;
            };
            let sides: [(&str, &[String]); 3] = [
                ("places", &a.places),
                ("links", &a.links),
                ("routes", &a.routes),
            ];
            for (kind, slugs) in sides {
                for (i, s) in slugs.iter().enumerate() {
                    let owner: Option<(&String, &[String])> = match kind {
                        "places" => d
                            .places
                            .get(s.as_str())
                            .map(|x| (&x.file, x.data.constraints.as_slice())),
                        "links" => d
                            .links
                            .get(s.as_str())
                            .map(|x| (&x.file, x.data.constraints.as_slice())),
                        _ => d
                            .routes
                            .get(s.as_str())
                            .map(|x| (&x.file, x.data.constraints.as_slice())),
                    };
                    let Some((ofile, cs)) = owner else { continue };
                    if !cs.contains(&ci.stem) {
                        found.push(Diag {
                            file: ci.file.clone(),
                            field: format!("applies_to.{kind}[{i}]"),
                            message: format!(
                                "names '{s}' but {ofile}: constraints does not list '{}'",
                                ci.stem
                            ),
                        });
                    }
                }
            }
        }
        self.errors.extend(found);
    }
}

#[derive(Clone, Copy)]
enum RefKind {
    Place,
    Constraint,
    Link,
    Route,
}

// ---- free helpers --------------------------------------------------------------

fn sorted_pair<'x>(a: &'x str, b: &'x str) -> (&'x str, &'x str) {
    if a <= b { (a, b) } else { (b, a) }
}

fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

/// Does any review note mention one of the keywords (case-insensitive)?
fn explained(notes: Notes, keywords: &[&str]) -> bool {
    notes.iter().any(|n| {
        let n = n.to_lowercase();
        keywords.iter().any(|k| n.contains(k))
    })
}

/// Heuristic for "an `unconfirmed` permit is mentioned in `review.notes`".
///
/// A note counts when it mentions "permit" (case-insensitive) and either
/// - names this visitor group ("indian"; "foreign", which also covers "foreigner"), or
/// - names no group at all (a general note about permits), or
/// - speaks about both groups ("both groups", "either group", "both visitor groups",
///   "all visitors").
fn unconfirmed_explained(notes: Notes, group: &str) -> bool {
    let word = if group == "indian" {
        "indian"
    } else {
        "foreign"
    };
    notes.iter().any(|n| {
        let n = n.to_lowercase();
        if !n.contains("permit") {
            return false;
        }
        let names_group = n.contains("indian") || n.contains("foreign");
        n.contains(word)
            || !names_group
            || [
                "both groups",
                "both visitor groups",
                "either group",
                "all visitors",
            ]
            .iter()
            .any(|p| n.contains(p))
    })
}

/// Why is `hours: null` acceptable? The mode's own `note`, or a review note that
/// mentions the mode name, or says hours are null for every/all/each mode.
fn hours_null_explained(m: &Mode, mode_name: &str, notes: Notes) -> bool {
    if m.note.as_deref().is_some_and(|n| !n.trim().is_empty()) {
        return true;
    }
    notes.iter().any(|n| {
        let n = n.to_lowercase();
        (!mode_name.is_empty() && n.contains(mode_name))
            || (n.contains("hours")
                && [
                    "every mode",
                    "all modes",
                    "each mode",
                    "all three modes",
                    "both modes",
                ]
                .iter()
                .any(|p| n.contains(p)))
    })
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

/// Every `source: id` and `sources: [ids]` anywhere in the tree, except the top-level
/// `sources` list, must name an id from the file's own `sources`.
fn walk_source_refs(
    v: &Value,
    path: &str,
    top: bool,
    ids: &BTreeSet<String>,
    out: &mut Vec<(String, String)>,
) {
    match v {
        Value::Mapping(m) => {
            for (k, val) in m {
                let Some(key) = k.as_str() else { continue };
                let p = join(path, key);
                if top && key == "sources" {
                    continue;
                }
                match (key, val) {
                    ("source", Value::String(s)) => check_id(&p, s, ids, out),
                    ("source", Value::Null) => {}
                    ("source", _) => out.push((p, "source must be a single id string".into())),
                    ("sources", Value::Sequence(seq)) => {
                        for (i, e) in seq.iter().enumerate() {
                            let ep = format!("{p}[{i}]");
                            match e.as_str() {
                                Some(s) => check_id(&ep, s, ids, out),
                                None => out.push((ep, "source id must be a string".into())),
                            }
                        }
                    }
                    ("sources", _) => out.push((p, "sources must be a list of ids".into())),
                    _ => walk_source_refs(val, &p, false, ids, out),
                }
            }
        }
        Value::Sequence(seq) => {
            for (i, e) in seq.iter().enumerate() {
                walk_source_refs(e, &format!("{path}[{i}]"), false, ids, out);
            }
        }
        _ => {}
    }
}

fn check_id(path: &str, id: &str, ids: &BTreeSet<String>, out: &mut Vec<(String, String)>) {
    if !ids.contains(id) {
        out.push((
            path.to_string(),
            format!("source id '{id}' is not in this file's sources"),
        ));
    }
}

/// Months: lists under a key containing `months` (directly or under `value`) must hold
/// jan..dec. Free text is accepted with a warning; `null` is accepted.
fn walk_months(
    v: &Value,
    path: &str,
    errs: &mut Vec<(String, String)>,
    warns: &mut Vec<(String, String)>,
) {
    match v {
        Value::Mapping(m) => {
            for (k, val) in m {
                let Some(key) = k.as_str() else { continue };
                let p = join(path, key);
                if key.contains("months") {
                    let (target, tp) = match val {
                        Value::Mapping(inner) => match inner.get("value") {
                            Some(x) => (x, format!("{p}.value")),
                            None => continue,
                        },
                        other => (other, p.clone()),
                    };
                    match target {
                        Value::Sequence(seq) => {
                            for (i, e) in seq.iter().enumerate() {
                                match e.as_str() {
                                    Some(s) if MONTHS.contains(&s) => {}
                                    other => errs.push((
                                        format!("{tp}[{i}]"),
                                        format!(
                                            "{:?} is not a month name jan..dec",
                                            other.unwrap_or("non-string")
                                        ),
                                    )),
                                }
                            }
                        }
                        Value::String(_) => warns.push((
                            tp,
                            "months given as free text, not a list of jan..dec".into(),
                        )),
                        _ => {}
                    }
                } else {
                    walk_months(val, &p, errs, warns);
                }
            }
        }
        Value::Sequence(seq) => {
            for (i, e) in seq.iter().enumerate() {
                walk_months(e, &format!("{path}[{i}]"), errs, warns);
            }
        }
        _ => {}
    }
}

/// `as_of` and `reported_on` must be ISO dates (errors). A `date` field (provisional,
/// e.g. in `recent_events`) that is not a full ISO date is only a warning.
fn walk_dates(
    v: &Value,
    path: &str,
    errs: &mut Vec<(String, String)>,
    warns: &mut Vec<(String, String)>,
) {
    match v {
        Value::Mapping(m) => {
            for (k, val) in m {
                let Some(key) = k.as_str() else { continue };
                let p = join(path, key);
                if matches!(key, "as_of" | "reported_on" | "date") {
                    let ok = match val {
                        Value::Null => true,
                        Value::String(s) => date::parse_iso(s).is_some(),
                        _ => false,
                    };
                    if !ok {
                        if key == "date" {
                            warns.push((p, "not a full ISO date (YYYY-MM-DD)".into()));
                        } else {
                            errs.push((p, "not an ISO date (YYYY-MM-DD)".into()));
                        }
                    }
                } else if key != "sources" || !path.is_empty() {
                    walk_dates(val, &p, errs, warns);
                }
            }
        }
        Value::Sequence(seq) => {
            for (i, e) in seq.iter().enumerate() {
                walk_dates(e, &format!("{path}[{i}]"), errs, warns);
            }
        }
        _ => {}
    }
}

// ---- unknown / provisional fields ---------------------------------------------------

#[derive(Clone)]
enum FileKind {
    Place,
    Link,
    Route,
    Constraint(String),
}

fn check_keys(v: Option<&Value>, allowed: &[&str], path: &str, out: &mut Vec<String>) {
    if let Some(Value::Mapping(m)) = v {
        for k in m.keys() {
            if let Some(k) = k.as_str()
                && !allowed.contains(&k)
            {
                out.push(join(path, k));
            }
        }
    }
}

fn each(v: Option<&Value>) -> impl Iterator<Item = (usize, &Value)> {
    v.and_then(Value::as_sequence)
        .into_iter()
        .flatten()
        .enumerate()
}

/// Fields outside the README layout. Reported as warnings until Scope 4 settles them.
fn unknown_fields(kind: FileKind, raw: &Value, out: &mut Vec<String>) {
    let top = |extra: &[&'static str]| -> Vec<&'static str> {
        let mut v: Vec<&'static str> = vec!["slug", "name", "review", "sources"];
        v.extend_from_slice(extra);
        v
    };
    check_keys(raw.get("review"), &["status", "notes"], "review", out);
    let permits = |out: &mut Vec<String>| {
        check_keys(raw.get("permits"), &["indian", "foreign"], "permits", out);
        for g in ["indian", "foreign"] {
            check_keys(
                raw.get("permits").and_then(|p| p.get(g)),
                &["status", "constraint", "source", "note"],
                &format!("permits.{g}"),
                out,
            );
        }
    };
    match kind {
        FileKind::Place => {
            check_keys(
                Some(raw),
                &top(&[
                    "kind",
                    "within",
                    "area",
                    "coords",
                    "altitude_m",
                    "tags",
                    "description",
                    "constraints",
                    "permits",
                ]),
                "",
                out,
            );
            check_keys(raw.get("area"), &["district", "state"], "area", out);
            check_keys(raw.get("coords"), &["lat", "lon", "source"], "coords", out);
            check_keys(
                raw.get("altitude_m"),
                &["value", "min", "max", "source"],
                "altitude_m",
                out,
            );
            permits(out);
        }
        FileKind::Link => {
            check_keys(
                Some(raw),
                &top(&["places", "modes", "notes", "constraints", "permits"]),
                "",
                out,
            );
            for (i, m) in each(raw.get("modes")) {
                check_keys(
                    Some(m),
                    &["mode", "hours", "source"],
                    &format!("modes[{i}]"),
                    out,
                );
            }
            permits(out);
        }
        FileKind::Route => {
            check_keys(
                Some(raw),
                &top(&["start", "end", "summary", "variants", "constraints"]),
                "",
                out,
            );
            for (vi, v) in each(raw.get("variants")) {
                let vp = format!("variants[{vi}]");
                check_keys(Some(v), &["kind", "summary", "stops"], &vp, out);
                for (si, s) in each(v.get("stops")) {
                    let sp = format!("{vp}.stops[{si}]");
                    check_keys(
                        Some(s),
                        &["place", "nights", "via", "alternatives", "excursions"],
                        &sp,
                        out,
                    );
                    for (ai, a) in each(s.get("alternatives")) {
                        check_keys(
                            Some(a),
                            &["place", "via_from_prev", "via_to_next"],
                            &format!("{sp}.alternatives[{ai}]"),
                            out,
                        );
                    }
                    for (ei, e) in each(s.get("excursions")) {
                        check_keys(
                            Some(e),
                            &["name", "sights", "hours", "source", "notes"],
                            &format!("{sp}.excursions[{ei}]"),
                            out,
                        );
                    }
                }
            }
        }
        FileKind::Constraint(ty) => {
            let extra: &[&'static str] = match ty.as_str() {
                "permit" => &["permits"],
                "seasonal-closure" => &["months_closed", "months_open"],
                "road-condition" => &["status", "as_of"],
                "altitude" => &["altitude_m", "advice"],
                _ => &[],
            };
            let mut allowed = top(&["type", "summary", "applies_to", "reported_on"]);
            allowed.extend_from_slice(extra);
            check_keys(Some(raw), &allowed, "", out);
            check_keys(
                raw.get("applies_to"),
                &["places", "links", "routes"],
                "applies_to",
                out,
            );
            for f in ["months_closed", "months_open", "status", "altitude_m"] {
                if extra.contains(&f) {
                    check_keys(raw.get(f), &["value", "source"], f, out);
                }
            }
            for (i, p) in each(raw.get("permits")) {
                let pp = format!("permits[{i}]");
                check_keys(
                    Some(p),
                    &[
                        "who",
                        "status",
                        "issuer",
                        "where_to_get",
                        "cost",
                        "documents",
                        "validity",
                    ],
                    &pp,
                    out,
                );
                for f in ["issuer", "where_to_get", "cost", "documents", "validity"] {
                    check_keys(p.get(f), &["value", "source"], &format!("{pp}.{f}"), out);
                }
            }
        }
    }
}
