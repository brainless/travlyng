# Epic 003: Unit catalog, regions and collections

Status: Planned. Builds on Epic 002 (build and static site). Follows the data-model decisions in `docs/PRD.md` ("Core concepts").

## Outcome

The data is a catalog of units (places, stays, activities) with rich per-unit data. Regions and collections are rule files; the build computes their members. The homepage becomes the generated region landing page for "Hills north of Siliguri", with getting-in (entry points), where to stay, things to see and do, routes and limits. Collection pages are generated for SEO and browsing. Generated pages are static; the build still makes no network or LLM calls.

## Decisions already made

- **Catalog first.** Hand-written YAML items are the units. Regions and collections are rules over them, never member lists.
- **`kind` and `roles`.** `kind` is what a place is (one, stable). `roles` is how travellers use it (zero or more). The `hub` kind is removed.
- **Containment and links are separate.** `within` is containment; links are movement between units.
- **Unit identity.** Use the name travellers use (Sittong, not Sittong I/II/III); the admin area goes in `area`. `aliases` hold alternate spellings for deduplication.
- **Activities** are their own type and relate to one or more places.
- **Stays** are their own type (`data/stays/`), individual units, `within` a settlement. Booking and prices stay out of scope.
- **Regions** have hubs, a reach rule and include/exclude overrides. Entry points have two levels: arrival units and hubs.
- **Collections** are a filter plus an intro.
- The single region page is the homepage for now.
- Draft only: new items are `review.status: draft` with sources, per `AGENTS.md`. No existing item is `verified` today (checked: none under `data/`), so migration edits are allowed; if one has become `verified` by the time this runs, propose the change instead of making it.

## Scope

### 1. Schema changes (also update `data/README.md`)

**Places** (`data/places/<slug>.yaml`)

- `kind`: one of `city`, `town`, `village`, `sight`, `station`, `airport`, `bus-terminus`. `hub` is rejected.
- `category`: required when `kind: sight`, forbidden otherwise. Starter list in `validate.rs`: `monastery`, `temple`, `viewpoint`, `lake`, `waterfall`, `park`, `garden`, `museum`, `heritage`, `trail`. Extensible by editing the list.
- `roles`: optional list, each of `stay`, `visit`, `transit`, `entry`, no duplicates. Hand-set values are stored; derived roles are added by the build (see 3) and never written to YAML unless the maintainer wants an override.
- `roles_exclude`: optional list of roles the build must not derive for this place (the explicit override).
- `aliases`: optional list of strings; alternate spellings. An alias must not equal another place's slug or name or alias (error).
- `within`: optional place slug. Allowed combinations: any unit within a `city`, `town` or `village`; `station`, `airport` and `bus-terminus` within a settlement; no cycles; a `sight` or settlement may not contain a settlement of a larger kind (`village` within `town` is allowed, `city` within `village` is not).
- Status of a unit that is not operating (Pakyong airport): a `service-status` constraint (new constraint type; see below), attached to the place.
- All other place fields stay as in `data/README.md` (`area`, `coords`, `altitude_m`, `tags`, `description`, `constraints`, `permits`).

**Stays** (`data/stays/<slug>.yaml`) — new type

- `slug`, `name`, `aliases`, `review`, `sources` as for places.
- `kind`: `homestay`, `hostel`, `hotel`, `guesthouse`. Extensible list.
- `within`: required, a settlement slug (`city`, `town`, `village`).
- `area`, `coords` (as places; may be `null` with a note), `description`, `tags`.
- `facilities`: optional list of short strings.
- `open_months`: optional `{value, sources}` as the `months_*` shape.
- `status`: optional `open`, `closed`, `unknown` with `as_of` date and `sources`.
- `permits` is not used. No prices, no booking links, no phone numbers, no owner names (see open questions).
- No stay files are added in this epic except where the maintainer provides them; the type, validator, tables and pages must work with an empty folder and with the fixture.

**Activities** (`data/activities/<slug>.yaml`) — new type

- `slug`, `name`, `aliases`, `review`, `sources`.
- `description`: 1 to 3 sentences.
- `places`: non-empty list of place slugs the activity relates to (rafting on the Teesta, a multi-day trek touching several places).
- `category`: free short string from a starter list (`trek`, `rafting`, `birdwatching`, `cultural`, `wildlife`, `other`), extensible in `validate.rs`.
- `duration`: optional `{min_hours, max_hours, sources}` or `{min_days, max_days, sources}`, one form only.
- `season`: optional `{months_open: [..], months_closed: [..], note, sources}` (same month rules as constraints).
- `limits`: optional list of `{label, value, sources}` (e.g. fitness, permit, group size).
- `constraints`: optional list of constraint slugs (same two-way `applies_to` pairing; add `activities` to `applies_to`).
- No activity files are added in this epic unless the maintainer provides them.

**Regions** (`data/regions/<slug>.yaml`) — new type (rule file)

- `slug`, `name`, `review`, `sources` as usual. `intro`: hand-written text, 1 to 3 short paragraphs (our own words).
- `hubs`: non-empty list of place slugs. Hubs must be `city`, `town` or `village`.
- `reach`: `{max_hours, modes, kinds}`. `max_hours` is a number: a settlement is a candidate if its shortest chain of links from some hub is at most this many hours, summing the chosen figure per link (use `hours.max` of the quickest allowed mode; links with no hours for allowed modes are not traversed). `modes` limits which modes count (default: all). `kinds` limits which place kinds are candidates (default: `city`, `town`, `village`).
- `include`: optional list of place slugs always in. `exclude`: optional list always out. A slug in both is an error.
- Operating status of arrival units is not a region field; it lives on the unit as a `service-status` constraint.
- Computed at build (see 3), not stored in YAML: member settlements, units within them, arrival units, stays, sights, activities, routes.

**Collections** (`data/collections/<slug>.yaml`) — new type (rule file)

- `slug`, `name`, `intro`, `review`, `sources`.
- `filter`: object with any of `types` (`place`, `stay`, `activity`; default `place`), `kinds`, `categories`, `tags`, `states`, `districts`, `regions` (region slugs), all combined with AND; values within one list combine with OR. At least one key besides `types` is required.
- `include`, `exclude`: optional slug lists, as for regions.
- Computed at build.

**Constraints**

- Add type `service-status` for units that may not operate: `status: {value, detail, sources}` with `value` `operating`, `not-operating` or `seasonal`; `as_of` (`YYYY-MM-DD`); `events` as for other types. `applies_to.places` and `activities` as needed.
- Add `activities` to `applies_to` (`{places, links, routes, activities}`).

**Links, routes**: unchanged, except a link may join any two place units (including transport units), and references to `hub` in docs are removed.

### 2. Data migration (existing sample)

Create or edit the following. All new items are `review.status: draft`, with sources, and record unknowns as `null` with a `review.notes` line. Do not guess facts.

- `siliguri`: `kind: city`, `roles: [transit]`.
- `njp-station`: `kind: station`, `roles: [entry]`, `within: siliguri`.
- `bagdogra-airport`: `kind: airport`, `roles: [entry]`, `within: siliguri`. The IATA code stays in tags (`iata-ixb`).
- New `siliguri-bus-terminus`: name "Tenzing Norgay Bus Terminus", `kind: bus-terminus`, `roles: [entry]`, `within: siliguri`. No link to Siliguri is needed: containment covers it. The existing `siliguri` review notes already say Wikipedia names the Tenzing Norgay Bus Terminus as the main bus terminus (and an SNT terminus on Hill Cart Road for Sikkim buses), with locations possibly changed; research and cite a fetched source before filling coordinates, and keep the note about SNT for review.
- New `pakyong-airport`: `kind: airport`, `roles: [entry]`, `within: null` (it lies in Pakyong, Sikkim; keep `area`), linked to `gangtok` by a draft link (modes, hours from sources or `null` with a note). Attach a `service-status` constraint (e.g. `pakyong-airport-status`) with `value: not-operating`, `as_of` and sources. Do not state a reopening date unless a source does.
- Settlements: `roles: [visit]` where there is something to see, `[transit]` for other waystops; `stay` is derived and should not be hand-set. Villages and towns keep their existing `kind`.
- Sights get `category`: `gurudongmar-lake` → `lake`, `rumtek-monastery` → `monastery`, `tiger-hill` → `viewpoint`; `roles: [visit]`. Set `within` on a sight when it lies in a settlement (e.g. only if the existing data already supports it; otherwise leave `null`).
- `aliases` where the review notes already list spellings: `icchey-gaon` (Icche Gaon, Echey Gaon, Ichhe Gaon, Ichche Gaon, Icchegaon, Icchye Gaon, Ichhey Gaon), `sillery-gaon` (Sillerygaon, SilleryGaon, Sillari Gaon, Sillerigaon). Move these out of `review.notes` where they are only a spelling list. Add aliases elsewhere only when a source in the file supports them.
- Overview becomes region `siliguri-hills` ("Hills north of Siliguri"): `hubs: [siliguri]`, `reach` chosen so that all current settlements are included (pick `max_hours` from the data; record the choice in `review.notes`), `include: []`, `exclude: []`. Write a 1 to 3 paragraph intro in our own words from the existing PRD overview. Add `pakyong-airport` as a second source of arrivals through its link to `gangtok`; Gangtok is reached from `siliguri`, so no second hub is needed.
- One collection as a working example: `monasteries` with `filter: {categories: [monastery]}` ("Monasteries of the hills"; only Rumtek exists today).
- Update the README example slugs that use `hub`.

### 3. Build changes

- **Model crate** (`crates/travlyng-model`): types for `Stay`, `Activity`, `Region`, `Collection`; `Place` gains `category`, `roles`, `roles_exclude`, `aliases`; `PlaceKind` has the new kinds; constraint type gains `service-status`; `applies_to` gains `activities`. Loader reads `data/stays`, `data/activities`, `data/regions`, `data/collections`; missing folders are allowed.
- **Validator** (`crates/travlyng-build/src/validate.rs`). Extend `PLACE_KINDS`; add closed lists `SIGHT_CATEGORIES`, `ROLES`, `STAY_KINDS`, `ACTIVITY_CATEGORIES`, `SERVICE_STATUSES`. Unknown fields are errors for every new type (continue the existing `file: path.field: unknown field` rule). New errors:
  - `kind: hub` or any value not in the list; `category` missing on a sight or present on a non-sight; unknown role; duplicate role.
  - `within` references a non-settlement for a stay; cycles in `within`; stay `within` missing.
  - Alias collisions across places, stays and activities (alias equals another item's slug, name or alias).
  - Activity `places` empty or unresolved; stay `within` unresolved.
  - Region: no hubs, hub not a settlement, `include` and `exclude` overlap, any unresolved slug, `max_hours` not greater than 0.
  - Collection: no filter keys beyond `types`; unknown filter value (kind, category, region slug).
  - A `service-status` constraint without `as_of` or `sources`.
  - `applies_to` pairing now covers activities.
  - Warnings: a `station`, `airport` or `bus-terminus` without `within` and without any link (unreachable entry); a region whose computed members are empty; a collection that matches no units.
- **Derived roles** (computed in the build, not written to YAML): `stay` for a place that has at least one stay `within` it; `entry` for a `station`, `airport` or `bus-terminus` that is within a hub of some region, or links to a place outside that region's members; both unless the role is in `roles_exclude`. The rendered and stored role set is hand-set plus derived. For this epic, hand-set `entry` values in the migration stay; the derivation must give the same result for them (add a test).
- **Region membership**: from each hub, shortest chain over link files by hours (per the `reach` rule), then apply `include` and `exclude`. Members are the settlements in reach plus every unit `within` a member (stays, sights, transport) plus the hubs. Arrival units are transport units within a hub or linked directly to a member. Routes belong to a region when their start and all stops are members. Sights and activities belong when their `within` or related places are members. Order everything by slug for deterministic output.
- **Collection membership**: apply `filter` to places, stays and activities; then `include`, `exclude`.
- **SQLite** (generated fresh, sorted by slug): `places` gains `category`, `roles` is a new table `place_roles(place, role, derived)`; `place_aliases(place, pos, alias)`; `stays(slug, name, kind, within_place, lat, lon, status, status_as_of, description, review_status)`, `stay_tags`, `stay_aliases`, `stay_facilities`, `stay_open_months`; `activities(slug, name, category, duration..., description, review_status)`, `activity_places(activity, pos, place)`, `activity_aliases`, `activity_limits`, season tables; `regions(slug, name, intro, max_hours, review_status)`, `region_hubs`, `region_members(region, kind, slug, reason)` where `reason` is `hub`, `reach`, `within`, `include`; `collections(slug, name, intro, review_status)`, `collection_members(collection, kind, slug)`. Sources, review notes and permit tables extend the existing `owner_kind` values (`stay`, `activity`, `region`, `collection`). Review notes remain unread by the renderer.
- **Coverage report**: `travlyng-build coverage` (also run by `all`) writes `build/coverage.txt` (not under `build/site/`) listing, per unit, what is missing: altitude (places), coordinates, links (places with none), sources, description, aliases when a note lists spellings, stay count for a village with `roles` `stay`. Counts at the top. Does not fail the build.

### 4. Site changes

- **Homepage `/`** is the region landing page for the first region (`siliguri-hills`). Make `site/templates/overview.html` data-driven: region name as `<h1>`, `intro` as the lead; remove the hardcoded "Explore the hills north of Siliguri" heading and lead. Sections:
  1. **Getting in:** arrival units grouped by hub; each with kind, mode and hours to the hub (from `within` it is "in the city"; from a link, link hours), status (a `service-status` shown as "Not operating, as of <date>" with sources), and a link to the unit page.
  2. **Where to stay:** settlements with roles `stay` or `visit` grouped by cluster (cluster = the hub-linked settlement, e.g. Darjeeling hills, Kalimpong hills, East Sikkim; define clusters by the nearest town-kind settlement through links, document the rule), each with its stays (empty today: show only settlements).
  3. **Things to see and do:** sights grouped by category, then activities.
  4. **Routes:** the curated routes in the region.
  5. **Limits:** permits, seasons, altitude from constraints attached to region members, with sources.
  6. **Map:** the SVG from `crates/travlyng-build/src/render/svg.rs`, drawn from the region's hubs and members.
- **svg.rs**: remove the `"siliguri"` special cases in `radius`, `rank` and the `node start` class check. Hubs of the region get the "start" style and the larger radius; radius and rank depend on `kind` (city/town together, village, others) and on hub status passed in. Keep output deterministic. Label overlap in the Darjeeling/Kalimpong cluster (Epic 002 known issue) is not required here.
- **Collection pages** `/collections/<slug>/`: name, intro, list of units (each with kind or category, area, one-line description) and sources/review badge, in a stable order. A `/collections/` index. Titles and meta descriptions are generated from name and intro (SEO).
- **Region pages** also at `/regions/<slug>/` (same content as the homepage); the homepage is a copy of the first region (or links to it). Not an alternative nav; keep it simple.
- **Place pages**: show `kind`/`category`, roles, aliases ("also written as"), stays within, sights within, activities that relate to the place, and the entry-point status. Replace the `hub` styling. Remove any wording that treats Siliguri as the only start.
- **Stay pages** `/stays/<slug>/` and **activity pages** `/activities/<slug>/`: description, `within` or places linked, limits, sources, review badge.
- **Search index**: add entries of `type` `stay`, `activity`, `region`, `collection`; include `aliases` in `text`. Place entries gain `kind` in `tags`. The JS and CSS keep working without a build step.
- Region pages and place pages show the review badge; review notes are still never shipped.

### 5. Documentation

- `data/README.md`: new layout (`stays/`, `activities/`, `regions/`, `collections/`), place `kind`, `category`, `roles`, `roles_exclude`, `aliases`; each new type with a table and one example (placeholders, `example.org`, `# illustrative`); the `service-status` constraint; extended validation lists.
- `docs/PRD.md`: already updated; after the epic, revise any section that no longer matches (for example the "Open questions" resolved here).
- `AGENTS.md`: "Current phase" mentions "two routes from Siliguri"; update to one region with the catalog model, once the epic lands.
- Update `scripts/check-site.sh` if it checks the old overview text.

### 6. Tests

- Update fixtures in `crates/travlyng-build/tests/fixtures` (the `valid` fixture and others that use `kind: hub`) to the new kinds.
- New failing-case fixtures, one error each: `hub-kind-rejected`, `sight-without-category`, `category-on-non-sight`, `unknown-role`, `alias-collision`, `stay-within-missing`, `stay-within-not-settlement`, `within-cycle`, `activity-without-places`, `region-no-hubs`, `region-include-exclude-overlap`, `collection-empty-filter`, `service-status-without-as-of`, plus unknown-field cases for stay, activity, region and collection.
- A valid fixture with one stay, one activity (two places), one region and one collection.
- Unit tests: region membership (reach, include, exclude, `within` expansion), derived `stay` and `entry` roles, collection filter, coverage report content.
- Existing tests: the double-build byte comparison and the "no review notes in `build/site/`" test keep passing and cover the new pages.
- Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`, and `scripts/check-site.sh` (homepage, one route, a place, a collection, search).

## Acceptance criteria

- [ ] `validate` passes on migrated `data/` with 0 errors; `kind: hub` is rejected by a fixture.
- [ ] Every item in `data/` that did not exist before is `review.status: draft` and has sources; no `verified` item changed.
- [ ] Unknown fields are rejected for all new types, with a fixture each.
- [ ] `data/stays`, `data/activities`, `data/regions`, `data/collections` types load; missing folders are fine.
- [ ] `siliguri` is a `city` with role `transit`; `njp-station` and `bagdogra-airport` are transport kinds within it with role `entry`; `siliguri-bus-terminus` and `pakyong-airport` exist as drafts, Pakyong with a dated, sourced `service-status` of not operating.
- [ ] Sights have categories; aliases are in `aliases` for Icchey Gaon and Sillery Gaon.
- [ ] Region `siliguri-hills` computes its members at build; changing `reach.max_hours`, `include` or `exclude` changes the page with no other edits (test).
- [ ] The homepage is the region landing page with all six sections, with no hardcoded "Siliguri" heading or lead in `overview.html`.
- [ ] `svg.rs` has no hardcoded `"siliguri"`; the map is drawn from region hubs.
- [ ] Arrival units are shown grouped by hub; Pakyong airport is shown as not operating with date and source.
- [ ] Collection pages and index are generated; `monasteries` lists Rumtek.
- [ ] Place pages show aliases, roles, and stays or activities when present; stay and activity pages render from the fixture.
- [ ] The search index contains stays, activities, regions, collections and aliases.
- [ ] The build is deterministic (byte-identical twice); no network calls; no review notes or working data under `build/site/`; `build/coverage.txt` is generated and not shipped.
- [ ] `data/README.md` documents every field; `cargo fmt`, `clippy` and `cargo test` pass; the browser check script passes.

## Out of scope

- The client-side trip builder and the region graph JSON for it (planned next; see PRD).
- Discovery or collection tooling, crawlers, search API clients, candidate review queue (the workflow is described in the PRD only).
- Booking, prices, availability and contact details of stays.
- Researching or adding many stays and activities: only the type, tooling and pages. The maintainer will direct stay and activity research.
- Data for other regions.
- The VPS web server, deploy scripts, user accounts.

## Open questions

- Stay freshness: a `status` with `as_of` and a staleness warning, or retiring a stay after N months of no check?
- What contact details may be published for stays? Until decided, none, and no private owner names.
- Region `reach` thresholds: is hours from a hub by hours-max of the quickest mode right, or should it count only shared transport? Which `max_hours` for `siliguri-hills`?
- Cluster rule for "where to stay" on the region page (nearest town by links, or a hand-written `cluster` field on places).
- Activity granularity and how a multi-day trek relates to places (`places` list only, or an ordered list).
- Final sight category list and activity categories.
- Whether `stay` and `entry` roles stay derived after the first region is generated, or become hand-set.
- Whether `/regions/<slug>/` and the homepage should both exist, or the homepage should redirect to the single region.
