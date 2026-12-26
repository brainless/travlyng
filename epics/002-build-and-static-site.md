# Epic 002: Build step and static site

Status: Implemented on branch `epic-002-build-site`; awaiting maintainer review. Builds on the Epic 001 draft data before the maintainer's review, so the pages can inform review decisions.

## Outcome

One command validates the YAML in `data/`, generates a SQLite database and renders a static site plus a JSON search index into a build folder. A static file server then shows the region overview, both routes with their variants and alternatives, place pages, constraint pages and search. The build makes no network or LLM calls. The point is to see the traveller experience with real sample data and to settle the field names.

## Decisions already made

- The build is Rust, following wrkgn: pinned nightly with an explicitly configured Cranelift backend for development (`rust-toolchain.toml`, `.cargo/config.toml`, edition 2024, resolver 3). Copy the files from `~/Projects/wrkgn` and check that the pinned nightly still ships `rustc-codegen-cranelift`.
- Pipeline: validate YAML → generate SQLite → render HTML and JSON search index. Runs locally from a static file server.
- Sources and "last checked" dates are shown on pages. `review.notes` and working data are not shipped. Draft or verified status is shown on pages.
- Permit checks that need manual work are a future epic, not this one.

## Scope

1. **Workspace layout** (patterns from wrkgn, not its code). wrkgn uses a root package plus `crates/`; only the conventions carry over.
   - `crates/travlyng-model`: serde types for the YAML files and the loader. No I/O beyond reading `data/`.
   - `crates/travlyng-build`: binary `travlyng-build` with subcommands `validate`, `db`, `site` and `all` (default). Validation, SQLite generation, rendering and search index are modules.
   - `site/templates/` (Askama) and `site/assets/` (one small CSS file, one small JS file for search; no framework, no npm build).
   - Output goes to `build/` (git-ignored): `build/travlyng.sqlite` and `build/site/`. The SQLite file is not copied into `build/site/`.
2. **Crates.** `serde` and `serde_json` for types and the index; a maintained serde YAML crate (`serde_yaml_ng`, since `serde_yaml` is archived; wrkgn has no YAML dependency to copy); `rusqlite` 0.41 with `bundled` (as wrkgn); `askama` 0.14 (as wrkgn: templates are checked at compile time and nothing extra ships). No async runtime and no web framework: this build is synchronous.
3. **Validation rules.** All errors are collected, then printed as `file: field: message`; exit code is non-zero if any exist. Rules:
   - File name equals `slug` (lowercase `a-z0-9` and hyphens). `review.status` is `draft` or `verified`. Required fields are present for each type. Unknown fields are an error once Scope 4 has settled the schema.
   - A link slug is the two place slugs sorted alphabetically and joined by `--`, and `places` matches. Link modes come from the README list (`shared-jeep`, `reserved-taxi`, `own-vehicle`, `bus`, `walk`, `trek`), each with `hours {min, max}` (`min <= max`) or `null` plus a note. No duplicate links; at least one mode per link.
   - Every referenced place, constraint and route slug exists, in the right folder: `within`, link `places`, route `start`/`end`, stops, `via`, alternatives (`via_from_prev`, `via_to_next`), excursion `sights`, `constraints` lists, permit `constraint`, `applies_to`.
   - Every source has `url`, `title` and a valid ISO `checked_on`; source ids are unique within a file. Every `source` or `sources` id on a fact exists in that file's `sources`.
   - Places have `kind` (`hub`, `town`, `village`, `sight`), `area`, `coords` and `altitude_m`, or `null` with an explanation in `review.notes`. Values are in range; months are `jan`..`dec`.
   - Places and links have `permits` for both `indian` and `foreign`, each with status `required`, `not-required` or `unconfirmed`. `required` and `not-required` need a `source` that exists. `unconfirmed` must be mentioned in `review.notes`.
   - `applies_to` on a constraint and the `constraints` lists on places, links and routes agree in both directions. A mismatch on either side is an error.
   - Route graph, for every variant: consecutive stops are joined by a chain of existing link files, through the stop's `via` places in order. Each alternative is joined to the previous and next stops through `via_from_prev` and `via_to_next` (a plain slug means direct links both sides; `via_to_next` replaces the next stop's own `via`). Every excursion sight is linked, directly or through a chain, to its stop. Start and end stops have 0 nights; other stops at least 1.
   - Warnings, not errors: a `verified` item with open `review.notes`; a fact whose `checked_on` is older than a set age; a `null` with no explaining note.
4. **Settle the provisional fields.** Go through the "Provisional fields" table in `data/README.md` and decide keep, rename or drop for each: `modes[].hours: null`, `modes[].note`, `modes[].sources`, the `sources` list form on facts, `coords.alternative`, the permit-constraint extras (`group_size`, per-entry `source`), `months_closed`, `months_high_risk`, `recent_events`, and the free-text fields on `gurudongmar-lake-access`, `nh10-road` and `north-sikkim-road`. Prefer one shape per fact (always `sources: [ids]`) and typed fields over free text where a page needs to show them. Update `data/README.md` and the data files in the same change, rewrite its "Validation" section to match what the build enforces, and record lessons in the PRD's draft data model. The maintainer approves the field list before data files change.
5. **SQLite schema (outline).** Generated fresh on each build, rows sorted by slug.
   - `places(slug, name, kind, within, district, state, lat, lon, altitude_min_m, altitude_max_m, description, review_status)`, `place_tags(place, tag)`.
   - `links(slug, place_a, place_b, review_status)`, `link_modes(link, mode, hours_min, hours_max, note)`.
   - `routes(slug, name, start, end, summary, review_status)`, `variants(route, kind, summary)`, `stops(route, variant, position, place, nights)`, `via(stop, position, place)`, `alternatives(stop, position, place)`, `alternative_via(alternative, direction, position, place)`, `excursions(stop, position, name, hours_min, hours_max, notes)`, `excursion_sights(excursion, position, place)`.
   - `constraints(slug, name, type, summary, reported_on, review_status, ...)` with typed columns for the fields kept in Scope 4; `applies_to(constraint, kind, slug)`.
   - `permits(owner_kind, owner_slug, who, status, constraint, source, note)`.
   - `sources(owner_kind, owner_slug, id, url, title, checked_on)`; fact rows carry a source id.
   - `review_notes(owner_kind, owner_slug, note)` is kept apart and the renderer never reads it.
   - Pages render from the SQLite database, not from the YAML, so the database is proven to hold what the site needs.
6. **Rendering.** Static HTML in `build/site/`, relative links so it works at any path. Pages:
   - `/` region overview: routes, bases, and a simple diagram of connections from Siliguri (inline SVG generated from the links; no JS map).
   - `/routes/<slug>/`: variants side by side; day-by-day outline with stops and nights; each leg with modes and rough hours from its link and a Google Maps directions link (built from names or coordinates, no API); excursions; per-stop alternatives with their `via`; permits and seasonal notes that apply.
   - `/places/<slug>/`: description, tags, altitude, how to get there and onward (from links), excursions, routes it appears in, constraints, permits per visitor group with `required`, `not-required` and `unconfirmed` visibly distinct.
   - `/constraints/<slug>/` and `/search/`. Every page shows its sources with `checked_on` dates and the draft or verified badge. No review notes.
7. **Search index.** One `search-index.json`: an array of `{type, slug, name, url, tags, text}` for places (including sights), routes and constraints, with short lowercase `text` (name, tags, description). A small JS file loads it and matches by prefix and substring in the browser. No index library in this phase.
8. **Local run.** `run-site.sh` builds, then serves `build/site/` with `python3 -m http.server` and prints the URL. `cargo run -p travlyng-build -- validate` runs validation alone.
9. **Tests.** One fixture folder per validation rule with a single failing case. One test builds the real `data/` twice and compares output byte for byte.

## Acceptance criteria

- Met: `validate` passes on `data/` (0 errors), and fixtures cover a clear `file: field: message` error for each of the nine listed cases.
- Met: a test builds twice and compares SQLite and all site files byte for byte. The build makes no network calls.
- Met: both routes render with both variants, alternatives with their `via`, excursions and a Google Maps link per leg (site tests).
- Partly met: checked in headless Chromium with `scripts/check-site.sh`: overview, both routes, place pages for a town, village, sight and hub, a constraint page, and search (name, tag, no result). Not verified: typing interactively in search, opening disclosures, hover and focus states, Safari, Firefox, real phones, Google Maps links actually opening, parts of the mobile layout.
- Met: unconfirmed, required and not-required permits have distinct styles; pages show sources, last-checked dates and draft/verified status.
- Met: `build/site/` holds no review notes, SQLite file or YAML (tested).
- Met: `data/README.md` has no "Provisional fields" section.
- Met: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets` and `cargo test --workspace` pass.

## Boundaries and handoff

No VPS web server, deploy scripts, collection tooling (search API, crawler, cleaning agents), live data or user accounts. No mix-and-match itinerary builder: the page shows alternatives and the traveller reads them. Do not change `verified` data except for the agreed field changes. A later epic may add the Rust server or the manual permit-check workflow.

## Open questions

Provisional choices made for now, pending maintainer review:

- Alternatives: shown inline as "Stay nearby instead" cards under each stop.
- Unconfirmed permits: amber dashed "Not confirmed — check before you go" badges per stop, leg and card, plus a "Permits and limits" summary at the top of the route.
- Days: a stop list with nights ("Days 1–2: Darjeeling, 2 nights"), counting nights only; excursions have no fixed day.
- Overview: a plain SVG graph drawn from coordinates.
- Stale threshold: 365 days for all facts; no shorter limit for permits or road status yet.
- Local server: `python3 -m http.server` is enough so far.

## Known issues for the next round

- Permit badges in village cards and the "Hops:" label are cramped.
- Overview labels overlap in the Darjeeling/Kalimpong cluster and at Rumtek.
- Some alternatives route back through the stop they replace (data issue, e.g. Tinchuley, Rolep).
- Permit conflicts are visible on Gangtok–Lachen.
- Some review notes still mention the provisional fields.
