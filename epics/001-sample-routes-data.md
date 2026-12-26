# Epic 001: Sample route data in YAML

Status: Research drafted; awaiting maintainer review.

## Outcome

The two sample routes, each with a standard and an off-beat variant, exist as draft YAML in `data/`. The data is researched by Claude, checked for consistency, and reviewed by the maintainer. It is detailed enough for Epic 002 to build a SQLite database and static pages from it.

## Routes

1. **Siliguri → Darjeeling → Kalimpong → Siliguri**
   - Standard: nights in Darjeeling and Kalimpong.
   - Off-beat: nights in one or two villages near Darjeeling and/or Kalimpong.
2. **Siliguri → Gangtok → Lachen → Gangtok → Siliguri**
   - Standard: nights in Gangtok and Lachen; Gurudongmar Lake as an excursion from Lachen.
   - Off-beat: nights in one or two villages near Gangtok. Lachen is unchanged. Siliguri has no off-beat version.

Variants are curated suggestions. Travellers may mix town and village stops, so every village must also be linked to its neighbouring stops on the route (not only to its own town).

## Scope

1. **YAML layout and fields.** Define a first version of the files, following the draft model in the PRD:
   - `data/places/<slug>.yaml`: hubs, towns, villages and sights.
   - `data/links/<from>--<to>.yaml`: says two places are connected, with usual modes, rough hours and short notes. Not routing data: Google Maps handles navigation.
   - `data/routes/<slug>.yaml`: a route with its variants, ordered stops with nights, and excursions per stop.
   - `data/constraints/<slug>.yaml`: permits, seasonal closures, road conditions, altitude warnings.
   - Shared fields: `slug`, `name`, `review` (`status`, `notes`), `sources` (`id`, `url`, `title`, `checked_on`). Hard facts reference a source `id`.
   - Write a short `data/README.md` describing the layout and fields with one example.
2. **Off-beat candidates.** Claude proposes 4–6 candidate villages near Darjeeling, Kalimpong and Gangtok, each with a one-line reason and its distance in hours from the town. The maintainer decided: the sample includes all of the villages below, so the product can show multiple options per stop.
   - Darjeeling side: Takdah, Lamahatta, Tinchuley, Sittong.
   - Kalimpong side: Icchey Gaon, Lava, Rishyap, Sillery Gaon.
   - Gangtok side: Aritar, Rolep.
   - Rumtek (Gangtok) is included as a day-trip sight, not a stay.
   - Excluded: Zuluk (needs a permit and 2+ days) and Pastanga (lacked sources).
3. **Research.** Sonnet/Haiku subagents research one place or link each and return draft YAML with sources and open questions. Cover:
   - Places: Siliguri (including NJP station and Bagdogra airport as entry points), Darjeeling, Kalimpong, Gangtok, Lachen, the chosen villages, and the main sights used in excursions (e.g. Tiger Hill, Gurudongmar Lake, Rumtek). Each place and link records permit status per visitor group (required / not-required / unconfirmed).
   - Links for every leg and excursion in both variants, plus the links needed to mix variants (e.g. a Darjeeling-side village to Kalimpong). Modes and rough hours only.
   - Constraints: North Sikkim permits for Indian and foreign visitors, Gurudongmar Lake access rules, seasonal closures, altitude, and the current state of the North Sikkim road (check recent reports, including after the 2023 Teesta flood).
4. **Consistency pass.** Claude checks that slugs and references resolve, names are spelled one way, units are the same (hours, metres), every hard fact has a source, and disagreements are flagged in `review.notes`.
   - Done: 20 places, 30 links, 7 constraints and 2 routes drafted. Consistency checks pass: references resolve, sources present, permits recorded for both visitor groups, constraint links agree both ways, every stop and alternative is connected.
5. **Maintainer review.** The maintainer corrects and marks items `verified`. Unresolved points go into an open-questions list at the end of this epic.

## Acceptance criteria

- Both routes and both variants are described end to end: every stop has nights, every leg and excursion has a link file, and every link has at least one mode with rough hours.
- Any town stop can be swapped for its off-beat alternative (or the reverse) and the graph still connects the route.
- Every place used by a route has its own file with kind, parent area, coordinates and altitude (or an explicit note that it is unknown).
- Permits and seasonal limits that apply to Route 2 are recorded with official sources where they exist.
- Every hard fact (permits, closures, altitudes, rough hours) cites a source with a `checked_on` date. Descriptions are short and in our own words.
- `data/README.md` documents the layout and fields.
- The maintainer has reviewed the data; remaining doubts are listed below.

## Boundaries and handoff

No build step, database, site or collection tooling in this epic. Field names may still change; Epic 002 (YAML → SQLite → static site, run locally) will tighten them with strict validation. Lessons about the model go back into the PRD's draft data model.

## Open questions

All data is `draft`. Dates below are as of late December 2026. Counts and slugs were checked against the `review.notes` and fields in `data/`.

### Permits
- Decision: permits and similar rules need manual checks. We plan that in a future epic, not here.
- No official government source was read for any permit rule. Every permit statement rests on travel sites, tour operators or news. The Sikkim Tourism pages (`/pap`, `/do-and-do-not`) rendered empty to the fetcher.
- Indian status, places: `unconfirmed` for aritar, bagdogra-airport, darjeeling, gangtok, icchey-gaon, kalimpong, lava, njp-station, rishyap, rolep, rumtek-monastery, siliguri, sillery-gaon, sittong, takdah, tiger-hill. `required`: lachen, gurudongmar-lake. `not-required` (travel-site source only): lamahatta, tinchuley.
- Foreign status, places: `required` for aritar, gangtok, lachen, rolep, rumtek-monastery (Sikkim entry, from the Jan 2026 news report plus older guides). `unconfirmed` for bagdogra-airport, darjeeling, gurudongmar-lake, icchey-gaon, kalimpong, lamahatta, lava, njp-station, rishyap, siliguri, sillery-gaon, sittong, takdah, tiger-hill, tinchuley.
- Links (30): Indian `required` on `gangtok--lachen`, `gurudongmar-lake--lachen`; `not-required` on `darjeeling--lamahatta`, `gangtok--siliguri` (tour-operator source); the other 26 `unconfirmed`. Foreign `required` on `aritar--gangtok`, `aritar--rolep`, `aritar--siliguri`, `gangtok--rolep`, `gangtok--rumtek-monastery`, `gangtok--siliguri`; the other 24 `unconfirmed`.
- Lachen vs Gurudongmar (foreigners): `lachen` says required (RAP plus PAP, Sikkim government general-info page, undated, 3-5 day pass). `gurudongmar-lake`, `gurudongmar-lake-access`, `north-sikkim-permit`, `gangtok--lachen` and `gurudongmar-lake--lachen` say unconfirmed (blogs say foreigners are barred beyond Thangu or from the lake). Unresolved; settle with the Sikkim Tourism Permit Cell.
- North Sikkim permit details disagree or rest on blogs: cost (no government fee vs INR 50-100 for Indians), Aadhaar accepted or not, 2- or 3-night minimum, compulsory guide, children under 5. See `north-sikkim-permit`, `gurudongmar-lake-access`.
- `sikkim-foreigner-permit`: the online-only e-FRRO route comes from news only (India Today NE, PTI, Jan 2026). Timing advice conflicts (apply after arriving in India vs 15/30 days ahead). Cost, validity and documents are null. The Bogota embassy page date is suspect.
- Aritar and Rolep: Indians' permit unconfirmed. One older blog (Tripoto) mentions an ID check at Rishi Khola on the way to Rolep. A Dec 2026 blog says Aritar needs none and Silk Route PAPs are issued at Rongli with the gate at Lingtam, but does not mention Rolep. See `aritar`, `rolep`, `aritar--rolep`, `gangtok--rolep`.
- Darjeeling: a mention of the 1963 Foreigners (Restricted Areas) Order is unchecked. Tinchuley has a similar FRO-registration claim. See `darjeeling`, `tinchuley`.
- Neora Valley National Park permission (fees and issuing office disagree; park reportedly closed mid-June to late September) is not modelled. See `lava`, `rishyap`, `lava--rishyap`, `kalimpong--rishyap`.
- Tiger Hill vehicle coupons (taxi coupons, self-drive reportedly barred) come from undated pages. See `darjeeling--tiger-hill`.

### Current status
- NH10 nightly closure (9 pm to 6 am) was announced until 13 Dec 2026 (ETV Bharat, 21 Nov 2026). No report found on whether it ended or was extended. See `nh10-road`. Alternatives via Lava/Gorubathan rest on 2024-25 advisories. Which links NH10 affects (`aritar--siliguri`, `kalimpong--siliguri`) is assumed.
- North Sikkim road and Gurudongmar winter access in late December 2026 is unknown. Latest evidence is a 14 Dec 2026 snowfall report from a blog. See `north-sikkim-road`, `gurudongmar-lake-access`.
- Dates conflict or rest on one source: Lachen permits resumed 8 Mar (Sikkim Express) or 9 Mar 2026 (India Today NE). Road reported cut 5 Apr 2026 and Taram Chu reopened 29 Aug (blog, devdiscourse) or 31 Aug (not cited). No official Mangan notice. A 19 Aug 2026 announcement proposes an integrated online permit system with no date.
- `monsoon-landslides` is a poor type fit and uses non-standard fields (`months_high_risk`, `recent_events`). No 2026 monsoon events or IMD figures. Gurudongmar closure months come from blogs only.
- Bagdogra to Gangtok helicopter: whether it runs now is unconfirmed (`gangtok--siliguri`).

### Hours
- Most hours come from a single travel-site source, often measured from NJP or Bagdogra rather than the town. No official timetable was read.
- Links with `hours: null` for a mode (please fill or confirm locally):
  - `aritar--gangtok`: shared-jeep, own-vehicle.
  - `darjeeling--takdah`: shared-jeep, bus, own-vehicle (sources disagree on shared jeep).
  - `gangtok--lachen`: shared-jeep.
  - `gangtok--rolep`: shared-jeep.
  - `gangtok--rumtek-monastery`: bus.
  - `gangtok--siliguri`: shared-jeep.
  - `icchey-gaon--kalimpong`: shared-jeep, reserved-taxi, own-vehicle (no source at all).
  - `kalimpong--lava`: shared-jeep, bus.
  - `kalimpong--rishyap`: shared-jeep, reserved-taxi (no source at all).
  - `kalimpong--siliguri`: shared-jeep, bus.
  - `kalimpong--sillery-gaon`: shared-jeep.
  - `lava--siliguri`: shared-jeep, bus.
  - `siliguri--takdah`: shared-jeep.
  - `takdah--tinchuley`: reserved-taxi (the only mode).
- Hours resting on one source: `aritar--rolep` (one blog, 40 min looks short), `aritar--siliguri` (from Bagdogra), `bagdogra-airport--siliguri` (own-vehicle from a booking site), `darjeeling--tiger-hill` (taxi and walk), `gangtok--lachen`, `gangtok--rolep`, `gangtok--rumtek-monastery` (taxi reuses it), `kalimpong--lava`, `kalimpong--sittong`, `lava--rishyap` (shared-jeep and taxi share one value), `njp-station--siliguri`, `siliguri--sittong`. Own-vehicle hours reuse the taxi time in `kalimpong--sittong`, `kalimpong--takdah`, `siliguri--sittong`.
- Weak mode claims: Darjeeling to Kalimpong bus (`darjeeling--kalimpong`, one blog, another source says none direct); `lava--rishyap` trek range 1.5-3 h; `gurudongmar-lake--lachen` 3-5 h with both modes sharing one range.
- Whether Lachen is reachable only through operators (`gangtok--lachen`) is not settled.

### Route checks
- `aritar--siliguri`: route not confirmed. The one sourced route goes via Pedong, Kalimpong and Rongli, so `nh10-road` is not attached.
- `kalimpong--lamahatta`: via Teesta Bazar is unconfirmed; `nh10-road` is attached on that assumption.
- `lava--siliguri`: only the Kalimpong route uses NH10; the Gorubathan route avoids it.
- Teesta Bazar flood damage (Oct 2023) is mentioned on several Kalimpong links; current state not verified.

### Places
- Coordinates to check on a map: `lamahatta` (one directory site), `tinchuley` (sources disagree, one looks far off), `rishyap` (Wikipedia infobox and text disagree), `rumtek-monastery` (sources about 1.5 km apart), `rolep` (about 5 km uncertainty, two bridge points). Coordinates for aritar, bagdogra-airport, gurudongmar-lake, icchey-gaon, kalimpong, lava, njp-station, siliguri, takdah, tiger-hill come from Wikipedia only.
- Altitude conflicts between sources: `sittong` (610-1,830 m, spans the village area), `takdah` (1,219-1,554 m), `rishyap` (2,470-2,591 m; a map site suggests about 1,790 m). Other ranges: aritar, darjeeling, gurudongmar-lake (5,150-5,430 m), kalimpong, lachen, lava, rumtek-monastery. Pick values or keep the ranges. Single-source: bagdogra-airport, gangtok, njp-station, siliguri, rolep (blog).
- Aritar's district (Pakyong vs older East Sikkim) and Lachen's role as a permit hub need an official source.

### Model questions
- Route nights are suggestions. Should a route's nights be fixed or per-variant hints? Excursion hours are omitted from routes because the schema needs a source.
- A `neora-valley-park-permit` constraint is not yet modelled.
- NJP and Bagdogra transfers use an `auto` mode. Keep it or fold into taxi?
- `north-sikkim-altitude` uses named sub-blocks and an advice map, beyond the README example. Epic 002 should settle the shape.
- Some fields are provisional. They are listed in `data/README.md`.
- Possible extra links: `aritar--kalimpong` or `aritar--rhenock`; a `via` chain through Teesta Bazar or Lava; `darjeeling--takdah` plus `takdah--tinchuley` as the way to Tinchuley.
- How a route page shows alternatives and unconfirmed permits is open. Building Epic 002 should answer it.
