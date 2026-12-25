# Sample data (YAML)

This folder is the source of truth for the sample phase. One YAML file per item. This is the first version of the layout; Epic 002 may tighten field names.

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
- **Hard facts** (hours, altitudes, coordinates, permits, seasons, closures) are objects with `source: <id>`, or `sources: [<ids>]` when several agree.
- **Disagreeing sources:** record a range (`min`/`max`) or both values, each with its source, and add a line to `review.notes`.
- **Missing information:** use `null` and explain in `review.notes`. Never guess.
- **Units:** hours as decimals (2.5), metres, WGS84 decimal degrees, ISO dates. Months are lowercase three-letter names (`jan` to `dec`).
- Descriptions are 1 to 3 sentences in our own words and need no source.

### Permit status (places and links)

Places and links may have an optional `permits` field, keyed by visitor group (`indian`, `foreign`). Each entry:

| Field | Notes |
|---|---|
| `status` | `required`, `not-required` or `unconfirmed`. |
| `constraint` | Slug of the permit constraint file, when one applies. |
| `source` | Source id. Required for `required` and `not-required`; optional for `unconfirmed`. |
| `note` | Optional short text. |

`unconfirmed` means we could not confirm the rule and a permit may be needed. Explain it in `review.notes`. Omitting `permits` means nobody has checked yet. That is different from `not-required`, which is a checked answer with a source.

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
| `coords` | `{lat, lon, source}`. |
| `altitude_m` | `{value, source}` or `{min, max, source}`. |
| `tags` | List of short strings. |
| `description` | 1 to 3 sentences. |
| `constraints` | Optional list of constraint slugs. |
| `permits` | Optional permit status per visitor group (see Permit status). |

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
  source: example-gazetteer
altitude_m:
  min: 2000                  # illustrative
  max: 2300                  # illustrative
  source: example-gazetteer
tags: [hill-station, tea, toy-train]
description: >
  A ridge-top hill town known for tea estates and mountain views.
  A good base for short walks and day trips to nearby sights.
constraints: []
permits:
  indian:
    status: not-required         # illustrative
    source: example-gazetteer
  foreign:
    status: not-required         # illustrative
    source: example-gazetteer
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
| `modes` | List of `{mode, hours: {min, max}, source}`. `mode` is `shared-jeep`, `reserved-taxi`, `own-vehicle`, `bus`, `walk` or `trek`. `min` equals `max` for a single value. |
| `notes` | Short list of strings. |
| `constraints` | Optional list of constraint slugs. |
| `permits` | Optional permit status per visitor group (see Permit status). |

```yaml
slug: darjeeling--kalimpong
name: Darjeeling to Kalimpong
places: [darjeeling, kalimpong]
modes:
  - mode: shared-jeep
    hours: {min: 2.5, max: 3.5}   # illustrative
    source: example-transport
  - mode: reserved-taxi
    hours: {min: 2.5, max: 3}     # illustrative
    source: example-transport
notes:
  - Same hours assumed in both directions.
constraints: []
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
| `excursions` | Optional list of `{name, sights: [slugs], hours: {min, max}, source, notes}`. |

A place that appears twice (Gangtok out and back) simply appears twice in order.

**Joining stops.** Consecutive stops must be joined either by a direct link file, or by a chain of link files through the stop's `via` places, in order (previous stop, each `via` place, this stop). An alternative follows the same rule: previous stop → `via_from_prev` → alternative → `via_to_next` → next stop. A plain slug means a direct link on both sides. For an alternative, `via_to_next` replaces the next stop's own `via`.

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
            source: example-route-notes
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

Common fields:

| Field | Notes |
|---|---|
| `type` | `permit`, `seasonal-closure`, `road-condition` or `altitude`. |
| `summary` | One or two sentences. |
| `applies_to` | `{places: [], links: [], routes: []}` slug lists. |
| `reported_on` | Date the rule or closure was reported, for recency. |

Type-specific fields. Each fact is an object with a `source`.

| Type | Fields |
|---|---|
| `permit` | `who` (e.g. `indian`, `foreign`), `issuer`, `where_to_get`, `cost`, `documents`, `validity`. |
| `seasonal-closure` | `months_closed` or `months_open`. |
| `road-condition` | `status`, `as_of`. |
| `altitude` | `altitude_m`, `advice`. |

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
    issuer: {value: Example tourism office, source: example-permit}
    where_to_get: {value: Example office or agent, source: example-permit}
    cost: {value: null, source: example-permit}
    documents: {value: [photo-id, passport-photo], source: example-permit}
    validity: {value: null, source: example-permit}
  - who: foreign
    status: unconfirmed          # illustrative; explained in review.notes
    issuer: {value: Example immigration office, source: example-permit}
    where_to_get: {value: null, source: example-permit}
    cost: {value: null, source: example-permit}
    documents: {value: [passport, visa], source: example-permit}
    validity: {value: null, source: example-permit}
review:
  status: draft
  notes:
    - "Cost and validity unknown; left null, not guessed."
    - "Foreign-visitor status is unconfirmed: a permit may be needed (illustrative)."
    - "All values are placeholders for the example."
sources:
  - id: example-permit
    url: https://example.org/north-sikkim-permit
    title: Example permit page
    checked_on: 2026-12-01
```

In a permit constraint, `status` per group uses the same three values as place and link `permits`; the details (`issuer`, `cost`, ...) apply when the status is `required` or `unconfirmed`. For the other types, replace `permits` with one block, for instance:

```yaml
# seasonal-closure
months_closed: {value: [jul, aug], source: example-permit}   # illustrative
# road-condition
status: {value: open-with-delays, source: example-permit}   # illustrative
as_of: 2026-12-01
# altitude
altitude_m: {value: 5000, source: example-permit}            # illustrative
advice: Allow time to acclimatise; avoid rushing up in one day.
```

## Provisional fields (to settle in Epic 002)

Research agents added these fields, which are not in the layout above. They are kept as written; Epic 002 will either promote them into the schema or drop them.

| Field | Used in | Holds |
|---|---|---|
| `modes[].hours: null` | many link files | Hours unknown for that mode. The mode is kept and the reason is in the mode `note` or `review.notes`. |
| `modes[].note` | `icchey-gaon--kalimpong`, `lava--siliguri` | Short per-mode text (e.g. where the vehicle stops). |
| `modes[].sources: [ids]` | `darjeeling--kalimpong`, `darjeeling--lamahatta`, `darjeeling--siliguri`, `lava--rishyap` | Several source ids for one mode, instead of a single `source`. |
| `coords.sources`, `altitude_m.sources` | `darjeeling`, `gangtok`, `lachen`, `rishyap`, `aritar`, `gurudongmar-lake`, `icchey-gaon` and others | List form of `source` when several sources agree. The same list form appears on other facts (`foreigner_access`, `extra_checks`, ...). |
| `coords.alternative` | `rumtek-monastery` | A second coordinate pair when sources disagree about where the point is. |
| `permits[].group_size` (permit constraint) | `north-sikkim-permit` | Minimum group size or guide rule for a permit. |
| `permits[].source` (permit constraint) | `sikkim-foreigner-permit` | Source id on the whole permit entry, rather than on each detail. |
| `months_closed`, `months_high_risk`, `recent_events` | `monsoon-landslides` | Seasonal closure months, higher-risk months, and dated landslide reports. |
| `months_closed` on a `permit` type | `gurudongmar-lake-access` | Snow-closure months for the lake road, not firmly established. |
| `foreigner_access` | `gurudongmar-lake-access` | Free-text summary of how foreign visitors can or cannot reach the place. |
| `extra_checks` | `gurudongmar-lake-access` | Checkpost rules and traffic orders (army checkpost cut-off, Toong check post time). |
| `start_and_turnaround` | `gurudongmar-lake-access` | Typical start time, time at the lake and return time. |
| `recent_status` | `gurudongmar-lake-access` | What changed lately (e.g. permits resuming) with `as_of` and `source`. |
| `health_advisory` | `gurudongmar-lake-access` | Altitude-sickness and health advice for the visit. |
| `status`, `as_of`, `current`, `recurring_closures`, `alternatives` | `nh10-road` | Road condition: overall status, date, today's restrictions, regular closures and alternative routes. |
| `status`, `as_of`, `history`, `permit_resumption` | `north-sikkim-road` | Road condition plus a short dated history and when permits resumed. |

## Validation (Epic 002)

The build will check that:

- every slug reference (`within`, `places`, `stops`, `via`, `alternatives` including `via_from_prev` and `via_to_next`, `sights`, `constraints`, `permits.*.constraint`, `applies_to`) resolves to a file;
- file names equal slugs, and link slugs are the two place slugs in alphabetical order;
- consecutive stops are joined by a direct link file, or by a chain of link files through the stop's `via` places in order; each alternative is joined to the previous and next stops the same way (using `via_from_prev` and `via_to_next`); every excursion sight has a link or via chain to its stop;
- `permits` statuses are `required`, `not-required` or `unconfirmed`; `required` and `not-required` have a `source` that exists in the file's `sources`; `unconfirmed` has a matching line in `review.notes`;
- required fields are present;
- every hard fact has a `source` (or `sources`) id that exists in that file's `sources`;
- `review.status` is present and is `draft` or `verified`.

The build makes no network calls. Review notes and working data are not shipped as website assets.
