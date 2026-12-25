# Sample data (YAML)

This folder is the source of truth for the sample phase. One YAML file per item. The layout below is settled (Epic 002); the build rejects fields that are not described here.

All URLs, coordinates and numbers in the examples below are placeholders. Examples use `example.org` sources and mark invented values with `# illustrative`. They are not researched facts.

## Layout

```
data/places/<slug>.yaml            # hubs, towns, villages, sights
data/links/<a>--<b>.yaml           # two places connect (undirected)
data/routes/<slug>.yaml            # routes with variants, stops, excursions
data/constraints/<slug>.yaml       # permits, closures, road conditions, altitude
```

## Conventions

- **Slugs:** lowercase `a-z0-9` and hyphens, stable. The file name equals the slug. Files refer to each other by slug.
- **Review:** every file has `review: {status: draft|verified, notes: [..]}`. Agents write `draft` only and never edit `verified` items; propose changes instead.
- **Sources:** every file has `sources`, a list of `{id, url, title, checked_on}`. Source ids are short kebab strings, unique within the file. `checked_on` is `YYYY-MM-DD`.
- **Hard facts** (hours, altitudes, coordinates, permits, seasons, closures, events) carry `sources: [<ids>]`: always a list, even for one source. There is no singular `source` field. The top-level `sources` of a file is different: it is the list of source records `{id, url, title, checked_on}` that these ids point to.
- **Disagreeing sources:** record a range (`min`/`max`) or both values, each with its source, and add a line to `review.notes`.
- **Missing information:** use `null` and explain it. For `modes[].hours: null`, the explanation is a `note` on the mode (required). For other nulls, explain in `review.notes`. Never guess.
- **Units:** hours as decimals (2.5), metres, WGS84 decimal degrees, ISO dates. Months are lowercase three-letter names (`jan` to `dec`).
- Descriptions are 1 to 3 sentences in our own words and need no source.

### Permit status (places and links)

Places and links may have an optional `permits` field, keyed by visitor group (`indian`, `foreign`). Each entry:

| Field | Notes |
|---|---|
| `status` | `required`, `not-required` or `unconfirmed`. |
| `constraint` | Slug of the permit constraint file, when one applies. |
| `sources` | List of source ids. Required (non-empty) for `required` and `not-required`; optional for `unconfirmed`. |
| `note` | Optional short text. |

`unconfirmed` means we could not confirm the rule and a permit may be needed. Explain it in `review.notes`. Both groups must be present on every place and link; the entry itself says whether anyone has a confirmed answer. `not-required` is a checked answer with a source; `unconfirmed` is not.

### Shared fields (all file types)

| Field | Notes |
|---|---|
| `slug` | Equals the file name without `.yaml`. |
| `name` | Display name, spelled one way everywhere. |
| `review.status` | `draft` or `verified`. |
| `review.notes` | List of strings: open questions, disagreements, unknowns. |
| `sources` | List of `{id, url, title, checked_on}`. |

## Place: `data/places/<slug>.yaml`

| Field | Notes |
|---|---|
| `kind` | `hub`, `town`, `village` or `sight`. |
| `within` | Optional slug of a containing place. E.g. `njp-station` and `bagdogra-airport` are `hub` within `siliguri`. |
| `area` | `{district, state}`, free text. |
| `coords` | `{lat, lon, sources}`, optionally `alternative: {lat, lon, sources}` for a second point when sources disagree where the place is. |
| `altitude_m` | `{value, sources}` or `{min, max, sources}`. |
| `tags` | List of short strings. |
| `description` | 1 to 3 sentences. |
| `constraints` | Optional list of constraint slugs. |
| `permits` | Permit status for `indian` and `foreign` (see Permit status). |

```yaml
slug: darjeeling
name: Darjeeling
kind: town
within: null
area:
  district: Darjeeling       # illustrative
  state: West Bengal
coords:
  lat: 27.04                 # illustrative
  lon: 88.26                 # illustrative
  sources: [example-gazetteer]
altitude_m:
  min: 2000                  # illustrative
  max: 2300                  # illustrative
  sources: [example-gazetteer]
tags: [hill-station, tea, toy-train]
description: >
  A ridge-top hill town known for tea estates and mountain views.
  A good base for short walks and day trips to nearby sights.
constraints: []
permits:
  indian:
    status: not-required         # illustrative
    sources: [example-gazetteer]
  foreign:
    status: not-required         # illustrative
    sources: [example-gazetteer]
review:
  status: draft
  notes:
    - "Altitude differs by source; range recorded (illustrative)."
sources:
  - id: example-gazetteer
    url: https://example.org/darjeeling
    title: Example gazetteer entry
    checked_on: 2026-12-01
```

## Link: `data/links/<a>--<b>.yaml`

Undirected. The slug is the two place slugs in alphabetical order joined by `--`, and `places` lists them in the same order. Hours are assumed to be the same both ways unless `notes` say otherwise. Excursion legs are ordinary links (e.g. `gurudongmar-lake--lachen`). No distances, routing or timetables; Google Maps handles that.

| Field | Notes |
|---|---|
| `places` | `[a, b]`, alphabetical, matching the slug. |
| `modes` | List of `{mode, hours, sources, note}`. `mode` is `shared-jeep`, `reserved-taxi`, `own-vehicle`, `bus`, `walk` or `trek`, at most once per link. `hours` is `{min, max}` (equal for a single value) or `null`. A non-null `hours` needs `sources`. A `null` `hours` needs a `note` saying why (e.g. "No source gives hours for this mode."); `note` may also hold other short per-mode text. |
| `notes` | Short list of strings. |
| `constraints` | Optional list of constraint slugs. |
| `permits` | Permit status for `indian` and `foreign` (see Permit status). |

```yaml
slug: darjeeling--kalimpong
name: Darjeeling to Kalimpong
places: [darjeeling, kalimpong]
modes:
  - mode: shared-jeep
    hours: {min: 2.5, max: 3.5}   # illustrative
    sources: [example-transport]
  - mode: reserved-taxi
    hours: {min: 2.5, max: 3}     # illustrative
    sources: [example-transport]
  - mode: bus
    hours: null
    sources: [example-transport]
    note: No source gives bus hours.   # required when hours is null
notes:
  - Same hours assumed in both directions.
constraints: []
permits:
  indian: {status: not-required, sources: [example-transport]}   # illustrative
  foreign: {status: not-required, sources: [example-transport]}  # illustrative
review:
  status: draft
  notes:
    - "Hours are placeholders for the example."
sources:
  - id: example-transport
    url: https://example.org/darjeeling-kalimpong
    title: Example transport page
    checked_on: 2026-12-01
```

## Route: `data/routes/<slug>.yaml`

| Field | Notes |
|---|---|
| `start`, `end` | Place slugs. |
| `summary` | One or two sentences. |
| `variants` | List of variants (below). |
| `constraints` | Optional list of constraint slugs. |

Variant fields:

| Field | Notes |
|---|---|
| `kind` | `standard` or `offbeat`. |
| `summary` | Short text. |
| `stops` | Ordered list of stops. |

Stop fields:

| Field | Notes |
|---|---|
| `place` | Place slug. |
| `nights` | Integer. `0` for start and end transit. |
| `via` | Optional list of place slugs passed through, in order, on the way from the previous stop without staying. |
| `alternatives` | Optional list of replacements for this stop (e.g. a village for a town). Each item is a place slug, or an object `{place, via_from_prev: [slugs], via_to_next: [slugs]}`. |
| `excursions` | Optional list of `{name, sights: [slugs], hours: {min, max}, sources, notes}`. `hours` needs `sources`. |

A place that appears twice (Gangtok out and back) simply appears twice in order.

**Joining stops.** Consecutive stops must be joined by a direct link file, or by a chain of link files through the stop's `via` places, in order (previous stop, each `via` place, this stop). An alternative replaces its stop and is joined the same way on both sides:

- *From the previous stop:* the previous stop, then the alternative's `via_from_prev` places, then the alternative. With no `via_from_prev` (or a plain slug), the alternative links directly to the previous stop.
- *To the next stop:* the alternative, then the alternative's `via_to_next` places, then the next stop. With no `via_to_next` on an object alternative, the next stop's own `via` is used. A plain slug alternative links directly to the next stop. `via_to_next: []` also means direct.

**Excursions.** An excursion is a day trip from a stop and back. Each sight must have a link, or a chain of links, to the stop. The same sight can be an excursion from more than one stop (e.g. a sight near a town and a nearby village), each needing its own link or via chain from that stop.

```yaml
slug: siliguri-darjeeling-kalimpong
name: Siliguri, Darjeeling, Kalimpong
start: siliguri
end: siliguri
summary: A loop through the Darjeeling and Kalimpong hills and back to the plains.
variants:
  - kind: standard
    summary: Nights in the two hill towns.
    stops:
      - place: siliguri
        nights: 0
      - place: darjeeling
        nights: 2
        excursions:
          - name: Sunrise at Tiger Hill
            sights: [tiger-hill]
            hours: {min: 0.5, max: 1}   # illustrative
            sources: [example-route-notes]
            notes: [Start before dawn.]
      - place: kalimpong
        nights: 2
      - place: siliguri
        nights: 0
  - kind: offbeat
    summary: A village stay replaces the Kalimpong town stop.
    stops:
      - place: siliguri
        nights: 0
      - place: darjeeling
        nights: 2
      - place: example-village
        nights: 2
        alternatives:
          - kalimpong
          - place: example-far-village
            via_to_next: [kalimpong]   # reaches the next stop through kalimpong
            # with no via_to_next, the next stop's own `via` would apply
      - place: siliguri
        nights: 0
constraints: []
review:
  status: draft
  notes:
    - "example-village and example-far-village are placeholder slugs."
    - "example-far-village needs links example-far-village--kalimpong and kalimpong--siliguri."
sources:
  - id: example-route-notes
    url: https://example.org/route-notes
    title: Example route notes
    checked_on: 2026-12-01
```

## Constraint: `data/constraints/<slug>.yaml`

Constraints are attached to places, links or routes (by listing the slug in their `constraints`) and also say what they apply to.

Common fields (all types):

| Field | Notes |
|---|---|
| `type` | `permit`, `seasonal-closure`, `road-condition` or `altitude`. |
| `summary` | One or two sentences. |
| `applies_to` | `{places: [], links: [], routes: []}` slug lists. Must agree with the `constraints` lists on those files, in both directions. |
| `reported_on` | Date the rule or closure was reported, for recency (`YYYY-MM-DD`). |
| `months_closed`, `months_open`, `months_high_risk` | Optional, any type. `{value, note, sources}`: `value` is a list of `jan` to `dec`, or `null` when no firm months are known; `note` is optional free text (put any prose about months there). A `seasonal-closure` needs `months_closed` or `months_open`. |
| `events` | Optional list of dated happenings: `{date, what, sources}`. `date` is `YYYY-MM-DD` or `YYYY-MM`. Closures, reopenings, orders and permit changes all go here. |
| `details` | Optional list of labelled facts that have no typed field: `{label, value, sources}`, with a short human label such as `Checkposts`, `Health` or `Funding`. |

Type-specific fields:

| Type | Fields |
|---|---|
| `permit` | `permits`: list of entries, one per visitor group (`who: indian` or `foreign`): `{who, status, sources, note, issuer, where_to_get, cost, documents, validity, group_size}`. `status` is `required`, `not-required` or `unconfirmed`; `sources` and `note` belong to the status itself (use `note` for how access differs for this group). Each detail is `{value, sources}`. `value` is text or `null` for `issuer`, `where_to_get` and `group_size`; for `cost` text, `null` or `{amount_inr}`; for `documents` a list of strings or `null`; for `validity` text, `null` or `{min_days, max_days}`. |
| `seasonal-closure` | `months_closed` and/or `months_open` (common fields above). |
| `road-condition` | `status: {value, detail, sources}` where `value` is `open`, `restricted` or `closed` and `detail` is optional free text; `as_of` (`YYYY-MM-DD`); optional `detours`: list of `{route, for, sources}` (`sources` may be omitted for a detour that is itself unconfirmed). |
| `altitude` | `altitudes`: list of `{place, min, max, sources}`; `place` is a place slug. |

```yaml
slug: north-sikkim-permit
name: North Sikkim permit
type: permit
summary: Visitors to North Sikkim need a permit before travelling past a checkpoint.
applies_to:
  places: [lachen, gurudongmar-lake]
  links: [gurudongmar-lake--lachen]
  routes: [siliguri-gangtok-lachen]
reported_on: 2026-12-01      # illustrative
permits:
  - who: indian
    status: required             # required | not-required | unconfirmed
    sources: [example-permit]
    issuer: {value: Example tourism office, sources: [example-permit]}
    where_to_get: {value: Example office or agent, sources: [example-permit]}
    cost: {value: null, sources: [example-permit]}
    documents: {value: [photo-id, passport-photo], sources: [example-permit]}
    validity: {value: {min_days: 3, max_days: 5}, sources: [example-permit]}   # illustrative
  - who: foreign
    status: unconfirmed          # illustrative; explained in review.notes
    note: Sources disagree on whether foreigners can go past the checkpoint.   # illustrative
    issuer: {value: Example immigration office, sources: [example-permit]}
    where_to_get: {value: null, sources: [example-permit]}
    cost: {value: {amount_inr: 300}, sources: [example-permit]}   # illustrative
    documents: {value: [passport, visa], sources: [example-permit]}
    validity: {value: null, sources: [example-permit]}
    group_size: {value: At least 2 people with a guide, sources: [example-permit]}   # illustrative
events:
  - date: 2026-03          # illustrative
    what: Example: issuing resumed after a suspension.
    sources: [example-permit]
details:
  - label: Checkposts
    value: Example: carry the permit for inspection at each checkpost.   # illustrative
    sources: [example-permit]
review:
  status: draft
  notes:
    - "Cost and validity unknown for some groups; left null, not guessed."
    - "Foreign-visitor permit status is unconfirmed: a permit may be needed (illustrative)."
    - "All values are placeholders for the example."
sources:
  - id: example-permit
    url: https://example.org/north-sikkim-permit
    title: Example permit page
    checked_on: 2026-12-01
```

The details (`issuer`, `cost`, ...) of a permit entry apply when the status is `required` or `unconfirmed`. Examples of the other types (shown without the common fields):

```yaml
# seasonal-closure
months_closed: {value: [jul, aug], sources: [example-permit]}   # illustrative
months_high_risk: {value: null, note: Rain is heaviest in July., sources: [example-permit]}
# road-condition
status:
  value: restricted              # open | restricted | closed
  detail: Night closure until further notice.   # optional
  sources: [example-permit]
as_of: 2026-12-01
detours:
  - route: Example A - Example B
    for: Small vehicles only
    sources: [example-permit]
# altitude
altitudes:
  - place: lachen                # illustrative
    min: 2600                    # illustrative
    max: 2900                    # illustrative
    sources: [example-permit]
details:
  - label: Acclimatise
    value: Allow time to acclimatise; avoid rushing up in one day.
    sources: [example-permit]
```

## Validation

`cargo run -p travlyng-build -- validate` reads every file and reports all problems at once as `file: field: message`. Errors fail the build; warnings do not.

**Errors**

- *Files:* a file must be valid YAML and match the field types above. The file name equals `slug` (lowercase `a-z0-9` and hyphens; a link is two such slugs joined by `--`). `name`, `review` and `sources` are present. A link slug is its two place slugs in alphabetical order, `places` lists them in that order, and no two links join the same pair.
- *Unknown fields:* any field not described in this file is an error (`file: path.field: unknown field`). This includes the old singular `source` and the retired provisional fields.
- *Review:* `review.status` is `draft` or `verified`.
- *Sources:* each record has a unique `id`, an `http(s)` `url`, a `title` and a `checked_on` that is a real `YYYY-MM-DD` date. Every id in any `sources: [..]` list resolves to a record in the same file. Hard facts have a non-empty `sources` list: place `coords` (and `coords.alternative`) and `altitude_m`, mode `hours`, excursion `hours`, constraint facts (permit details, `months_*`, `events`, `details`, road `status`, `altitudes`), and `required` or `not-required` permit statuses on places and links. Detours may omit `sources`.
- *References:* every slug reference resolves to a file: `within`, link `places`, route `start`, `end`, stops, `via`, `alternatives` (including `via_from_prev` and `via_to_next`), excursion `sights`, `constraints` lists, `permits.*.constraint`, `applies_to`, and `altitudes[].place`.
- *Constraint pairing:* `applies_to` on a constraint and the `constraints` lists on places, links and routes agree in both directions.
- *Required fields:* each type's required fields are present: place `kind`, `description`, `tags`, `area`, `coords`, `altitude_m`, `permits` for both groups; link `modes` (at least one) and `permits` for both groups; route `summary`, `start`, `end` and variants; constraint `summary`, `applies_to`, `reported_on` and the type-specific fields. `null` is allowed where a fact is unknown; `area`, `coords` and `altitude_m` may be `null` (see warnings).
- *Enums and ranges:* `kind`, `mode`, variant `kind` (one of each per route), constraint `type`, permit `status` and `who`, and road `status.value` are from their lists. Months are `jan` to `dec`. Latitude, longitude and altitude (0 to 9000 m) are in range. Hours and altitude ranges have `min` at most `max`; hours are greater than 0. Event dates are `YYYY-MM-DD` or `YYYY-MM`; `as_of` and `reported_on` are `YYYY-MM-DD`.
- *Null hours:* a mode with `hours: null` has a non-empty `note`.
- *Permits:* `required` and `not-required` have `sources`. `unconfirmed` has a matching line in the file's `review.notes`. The check is a heuristic: a note counts when it mentions "permit" and either names this group (`indian`, or `foreign`/`foreigner`), names neither group, or speaks about both ("both groups", "either group", "all visitors").
- *Routes:* a variant has at least two stops. The first stop is the route `start` and the last is the `end`, both with `nights: 0`; middle stops have at least one night. Consecutive stops are joined by a direct link file or a chain of link files through `via` places. Each alternative is joined to the previous stop through its `via_from_prev` (direct if absent) and to the next stop through its `via_to_next` (the next stop's own `via` if absent; direct for a plain slug). Every excursion sight has a link, or a chain of links, to its stop.

**Warnings**

- A `verified` item that still has open `review.notes`.
- A source `checked_on` more than 365 days old.
- `area`, `coords` or `altitude_m` is `null` and no `review.notes` line mentions it.
- `permits.*.constraint` names a constraint that is not of type `permit`.
- An excursion sight is reachable from its stop only through a chain of links, not a direct link (the chain is printed).

The build makes no network calls. Review notes and working data are not shipped as website assets.
