//! View structs handed to the Askama templates. All strings are plain text; Askama escapes.

use askama::Template;

#[derive(Clone)]
pub struct Layout {
    /// Relative path back to the site root, e.g. `../../`.
    pub root: String,
    pub title: String,
    pub draft: bool,
    pub last_checked: String,
}

#[derive(Clone)]
pub struct Badge {
    pub class: String,
    pub text: String,
}

#[derive(Clone)]
pub struct SourceView {
    pub title: String,
    pub url: String,
    pub checked_on: String,
    pub used_for: Vec<String>,
}

#[derive(Clone)]
pub struct Cite {
    pub status_class: String,
    pub status_label: String,
    pub sources: Vec<SourceView>,
}

#[derive(Clone)]
pub struct NamedLink {
    pub name: String,
    pub url: String,
}

#[derive(Clone)]
pub struct ModeView {
    pub text: String,
    pub known: bool,
    pub note: String,
}

#[derive(Clone)]
pub struct SegView {
    pub origin: NamedLink,
    pub dest: NamedLink,
    pub modes: Vec<ModeView>,
    pub notes: Vec<String>,
    pub missing: bool,
}

#[derive(Clone)]
pub struct PermitView {
    pub who: String,
    pub badge: Badge,
    pub note: String,
    pub constraint: Option<NamedLink>,
}

#[derive(Clone)]
pub struct ConstraintRef {
    pub name: String,
    pub url: String,
    pub kind: String,
    pub summary: String,
    pub applies: Vec<String>,
}

// ---- overview -------------------------------------------------------------

#[derive(Clone)]
pub struct VariantBrief {
    pub kind: String,
    pub summary: String,
    pub nights: i64,
    pub stops: String,
}

#[derive(Clone)]
pub struct RouteCard {
    pub name: String,
    pub url: String,
    pub summary: String,
    pub variants: Vec<VariantBrief>,
}

#[derive(Clone)]
pub struct PlaceItem {
    pub name: String,
    pub url: String,
    pub kind: String,
    pub blurb: String,
}

#[derive(Template)]
#[template(path = "overview.html")]
pub struct OverviewPage {
    pub layout: Layout,
    pub routes: Vec<RouteCard>,
    pub bases: Vec<PlaceItem>,
    pub villages: Vec<PlaceItem>,
    pub sights: Vec<PlaceItem>,
    pub diagram: String,
}

// ---- route ----------------------------------------------------------------

#[derive(Clone)]
pub struct GroupSummary {
    pub label: String,
    pub required: Vec<NamedLink>,
    pub unconfirmed: Vec<NamedLink>,
    pub not_required: Vec<NamedLink>,
}

#[derive(Clone)]
pub struct LegView {
    pub title: String,
    pub segments: Vec<SegView>,
    pub badges: Vec<Badge>,
    pub maps_url: Option<String>,
}

#[derive(Clone)]
pub struct AltCard {
    pub name: String,
    pub url: String,
    pub kind: String,
    pub altitude: String,
    pub excerpt: String,
    pub badges: Vec<Badge>,
    pub from_text: String,
    pub from_maps: Option<String>,
    pub from_segments: Vec<SegView>,
    pub to_text: String,
    pub to_maps: Option<String>,
    pub to_segments: Vec<SegView>,
}

#[derive(Clone)]
pub struct SightAccess {
    pub sight: NamedLink,
    pub segments: Vec<SegView>,
    pub maps_url: Option<String>,
}

#[derive(Clone)]
pub struct ExcursionView {
    pub name: String,
    pub sights: Vec<SightAccess>,
    pub hours: String,
    pub notes: Vec<String>,
}

#[derive(Clone)]
pub struct StopView {
    pub transit: bool,
    pub day_label: String,
    pub place: NamedLink,
    pub nights_label: String,
    pub badges: Vec<Badge>,
    pub leg: Option<LegView>,
    pub alternatives: Vec<AltCard>,
    pub excursions: Vec<ExcursionView>,
}

#[derive(Clone)]
pub struct VariantView {
    pub kind: String,
    pub summary: String,
    pub total_nights: i64,
    pub stops: Vec<StopView>,
}

#[derive(Template)]
#[template(path = "route.html")]
pub struct RoutePage {
    pub layout: Layout,
    pub name: String,
    pub summary: String,
    pub cite: Cite,
    pub permit_summary: Vec<GroupSummary>,
    pub constraints: Vec<ConstraintRef>,
    pub variants: Vec<VariantView>,
}

// ---- place ----------------------------------------------------------------

#[derive(Clone)]
pub struct ConnView {
    pub other: NamedLink,
    pub modes: Vec<ModeView>,
    pub notes: Vec<String>,
    pub badges: Vec<Badge>,
}

#[derive(Clone)]
pub struct AppearView {
    pub route: NamedLink,
    pub roles: Vec<String>,
}

#[derive(Clone)]
pub struct PlaceExcursion {
    pub route: NamedLink,
    pub name: String,
    pub sights: Vec<NamedLink>,
    pub hours: String,
}

#[derive(Template)]
#[template(path = "place.html")]
pub struct PlacePage {
    pub layout: Layout,
    pub name: String,
    pub kind: String,
    pub area: String,
    pub altitude: String,
    pub coords: String,
    pub alt_coords: String,
    pub maps_point: Option<String>,
    pub within: Option<NamedLink>,
    pub tags: Vec<String>,
    pub description: String,
    pub cite: Cite,
    pub connections: Vec<ConnView>,
    pub excursions: Vec<PlaceExcursion>,
    pub appears: Vec<AppearView>,
    pub constraints: Vec<ConstraintRef>,
    pub permits: Vec<PermitView>,
}

// ---- constraint -----------------------------------------------------------

#[derive(Clone)]
pub struct PermitDetailView {
    pub who: String,
    pub badge: Badge,
    pub note: String,
    pub rows: Vec<(String, String)>,
}

#[derive(Clone)]
pub struct EventView {
    pub date: String,
    pub what: String,
    pub sources: Vec<String>,
}

#[derive(Clone)]
pub struct DetailView {
    pub label: String,
    pub value: String,
    pub sources: Vec<String>,
}

#[derive(Template)]
#[template(path = "constraint.html")]
pub struct ConstraintPage {
    pub layout: Layout,
    pub name: String,
    pub kind: String,
    pub summary: String,
    pub reported_on: String,
    pub road: Option<(Badge, String, String)>,
    pub months: Vec<(String, String)>,
    pub permits: Vec<PermitDetailView>,
    pub events: Vec<EventView>,
    pub details: Vec<DetailView>,
    pub altitudes: Vec<(NamedLink, String)>,
    pub detours: Vec<(String, String)>,
    pub applies: Vec<(String, Vec<NamedLink>)>,
    pub cite: Cite,
}

// ---- search ---------------------------------------------------------------

#[derive(Template)]
#[template(path = "search.html")]
pub struct SearchPage {
    pub layout: Layout,
}
