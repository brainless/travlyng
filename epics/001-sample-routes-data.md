# Epic 001: Sample route data in YAML

Status: Planned.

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
2. **Off-beat candidates.** Claude proposes 4–6 candidate villages near Darjeeling, Kalimpong and Gangtok, each with a one-line reason and its distance in hours from the town. The maintainer picks the ones to use before full research. Candidates to consider include Lamahatta, Takdah, Tinchuley and Sittong (Darjeeling side); Lava, Rishyap, Sillery Gaon and Icchey Gaon (Kalimpong side); Aritar and others in East Sikkim (Gangtok side). This list is a starting point, not a decision.
3. **Research.** Sonnet/Haiku subagents research one place or link each and return draft YAML with sources and open questions. Cover:
   - Places: Siliguri (including NJP station and Bagdogra airport as entry points), Darjeeling, Kalimpong, Gangtok, Lachen, the chosen villages, and the main sights used in excursions (e.g. Tiger Hill, Gurudongmar Lake).
   - Links for every leg and excursion in both variants, plus the links needed to mix variants (e.g. a Darjeeling-side village to Kalimpong). Modes and rough hours only.
   - Constraints: North Sikkim permits for Indian and foreign visitors, Gurudongmar Lake access rules, seasonal closures, altitude, and the current state of the North Sikkim road (check recent reports, including after the 2023 Teesta flood).
4. **Consistency pass.** Claude checks that slugs and references resolve, names are spelled one way, units are the same (hours, metres), every hard fact has a source, and disagreements are flagged in `review.notes`.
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

- (Filled in during review.)
