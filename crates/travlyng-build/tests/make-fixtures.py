# Regenerates tests/fixtures/*. Run from crates/travlyng-build: python3 tests/make-fixtures.py
# Each fixture is the `valid` data set with one deliberate edit. The generated folders are committed.
import os, shutil, copy
root = 'tests/fixtures'
SRC = """sources:
  - id: src
    url: https://example.org/src
    title: Example source
    checked_on: 2026-12-01
"""
def place(slug, name, kind, extra='', constraints='[]', ind='not-required', frn='not-required', notes='', permit_extra=''):
    return f"""slug: {slug}
name: {name}
kind: {kind}
within: null
area: {{district: D, state: S}}
coords: {{lat: 27.0, lon: 88.0, sources: [src]}}
altitude_m: {{value: 1000, sources: [src]}}
tags: [t]
description: Short text.
constraints: {constraints}
permits:
  indian:
    status: {ind}
    sources: [src]
  foreign:
    status: {frn}
    sources: [src]
review:
  status: draft
  notes: [{notes}]
{SRC}"""
def link(a, b, hours='{min: 1, max: 2}', extra_modes='', slug=None, places=None):
    slug = slug or f"{a}--{b}"
    places = places or f"[{a}, {b}]"
    return f"""slug: {slug}
name: {a} to {b}
places: {places}
modes:
  - mode: shared-jeep
    hours: {hours}
    sources: [src]
{extra_modes}notes: []
constraints: []
permits:
  indian: {{status: not-required, sources: [src]}}
  foreign: {{status: not-required, sources: [src]}}
review:
  status: draft
  notes: []
{SRC}"""
ROUTE = """slug: loop
name: Loop
start: alpha
end: alpha
summary: A loop.
variants:
  - kind: standard
    summary: Standard.
    stops:
      - place: alpha
        nights: 0
      - place: beta
        nights: 1
        excursions:
          - name: Gamma trip
            sights: [gamma]
        alternatives:
          - delta
      - place: alpha
        nights: 0
constraints: []
review:
  status: draft
  notes: []
""" + SRC
CONSTRAINT = """slug: perm
name: Permit
type: permit
summary: A permit.
applies_to:
  places: [beta]
  links: []
  routes: []
reported_on: 2026-12-01
permits:
  - who: indian
    status: required
  - who: foreign
    status: unconfirmed
review:
  status: draft
  notes: []
""" + SRC
def valid():
    return {
     'places/alpha.yaml': place('alpha','Alpha','hub'),
     'places/beta.yaml': place('beta','Beta','town', constraints='[perm]'),
     'places/gamma.yaml': place('gamma','Gamma','sight'),
     'places/delta.yaml': place('delta','Delta','village'),
     'links/alpha--beta.yaml': link('alpha','beta'),
     'links/alpha--delta.yaml': link('alpha','delta'),
     'links/beta--gamma.yaml': link('beta','gamma'),
     'routes/loop.yaml': ROUTE,
     'constraints/perm.yaml': CONSTRAINT,
    }
def write(name, files):
    d = os.path.join(root, name)
    shutil.rmtree(d, ignore_errors=True)
    for p, c in files.items():
        os.makedirs(os.path.dirname(os.path.join(d, p)), exist_ok=True)
        open(os.path.join(d, p), 'w').write(c)
def variant(name, edits):
    f = valid()
    for path, fn in edits.items():
        if fn is None: del f[path]
        else: f[path] = fn(f[path])
    write(name, f)
def rep(a, b):
    def fn(s):
        assert a in s, (a, s)
        return s.replace(a, b, 1)
    return fn
shutil.rmtree(root, ignore_errors=True)
write('valid', valid())
variant('unknown-slug-reference', {'routes/loop.yaml': rep('sights: [gamma]','sights: [nowhere]')})
variant('wrong-link-slug-order', {'links/alpha--beta.yaml': rep('places: [alpha, beta]','places: [beta, alpha]')})
f = valid(); f['links/beta--alpha.yaml'] = link('beta','alpha'); del f['links/alpha--beta.yaml']; write('wrong-link-slug-name', f)
variant('missing-source-id', {'places/gamma.yaml': rep('coords: {lat: 27.0, lon: 88.0, sources: [src]}','coords: {lat: 27.0, lon: 88.0, sources: [ghost]}')})
variant('required-permit-without-source', {'places/alpha.yaml': rep('status: not-required\n    sources: [src]','status: required')})
variant('unconfirmed-permit-not-in-notes', {'places/alpha.yaml': rep('status: not-required\n    sources: [src]\n  foreign','status: unconfirmed\n  foreign')})
variant('applies-to-mismatch', {'constraints/perm.yaml': rep('places: [beta]','places: [beta, gamma]')})
variant('applies-to-missing-on-constraint', {'constraints/perm.yaml': rep('places: [beta]','places: []')})
variant('broken-stop-chain', {'links/alpha--beta.yaml': None})
variant('broken-alternative-chain', {'links/alpha--delta.yaml': None})
variant('excursion-sight-without-link', {'links/beta--gamma.yaml': None})
variant('bad-enum-value', {'places/alpha.yaml': rep('kind: hub','kind: metropolis')})
variant('bad-mode', {'links/alpha--beta.yaml': rep('mode: shared-jeep','mode: rocket')})
variant('duplicate-mode', {'links/alpha--beta.yaml': rep('notes: []','  - mode: shared-jeep\n    hours: {min: 1, max: 2}\n    sources: [src]\nnotes: []') })
variant('hours-min-over-max', {'links/alpha--beta.yaml': rep('{min: 1, max: 2}','{min: 3, max: 2}')})
variant('bad-checked-on', {'places/alpha.yaml': rep('checked_on: 2026-12-01','checked_on: 2026-13-45')})
variant('bad-month', {'constraints/perm.yaml': rep('reported_on: 2026-12-01','reported_on: 2026-12-01\nmonths_closed: {value: [jan, smarch], sources: [src]}')})
variant('coords-out-of-range', {'places/alpha.yaml': rep('lat: 27.0','lat: 127.0')})
variant('slug-file-mismatch', {'places/alpha.yaml': rep('slug: alpha','slug: alphaa')})
variant('bad-start-nights', {'routes/loop.yaml': rep('place: alpha\n        nights: 0','place: alpha\n        nights: 1')})
variant('route-start-mismatch', {'routes/loop.yaml': rep('start: alpha','start: beta')})
variant('bad-permit-status-in-constraint', {'constraints/perm.yaml': rep('status: required','status: maybe')})
variant('missing-required-field', {'places/alpha.yaml': rep('description: Short text.\n','')})
variant('null-hours-without-note', {'links/alpha--beta.yaml': rep('hours: {min: 1, max: 2}\n    sources: [src]','hours: null\n    sources: [src]')})
variant('null-hours-with-note', {'links/alpha--beta.yaml': rep('hours: {min: 1, max: 2}\n    sources: [src]','hours: null\n    sources: [src]\n    note: No source gives hours for this mode.')})
variant('unknown-field', {'places/alpha.yaml': rep('coords: {lat: 27.0, lon: 88.0, sources: [src]}','coords: {lat: 27.0, lon: 88.0, source: src}')})
variant('unknown-field-in-constraint', {'constraints/perm.yaml': rep('reported_on: 2026-12-01','reported_on: 2026-12-01\nforeigner_access: {value: x, sources: [src]}')})
PERMIT_BLOCK = 'reported_on: 2026-12-01\npermits:\n  - who: indian\n    status: required\n  - who: foreign\n    status: unconfirmed\n'
ROAD = '''reported_on: 2026-12-01
status:
  value: restricted
  detail: Original wording kept here.
  sources: [src]
as_of: 2026-12-01
events:
  - date: 2026-11
    what: Something happened.
    sources: [src]
details:
  - label: Restriction
    value: Night closure.
    sources: [src]
detours:
  - route: A - B
    for: Small vehicles
'''
def road(c): return rep('type: permit', 'type: road-condition')(rep(PERMIT_BLOCK, ROAD)(c))
variant('road-condition-valid', {'constraints/perm.yaml': road})
variant('bad-road-status', {'constraints/perm.yaml': lambda c: rep('value: restricted','value: open-with-restrictions')(road(c))})
variant('bad-event-date', {'constraints/perm.yaml': lambda c: rep('date: 2026-11','date: 2026-13')(road(c))})
variant('fact-without-sources', {'constraints/perm.yaml': rep('  - who: indian\n    status: required\n','  - who: indian\n    status: required\n    cost: {value: null, sources: []}\n')})
variant('months-free-text', {'constraints/perm.yaml': rep('reported_on: 2026-12-01','reported_on: 2026-12-01\nmonths_closed: {value: "Dec to Mar", sources: [src]}')})
ALT = '''reported_on: 2026-12-01
altitudes:
  - place: beta
    min: 2000
    max: 2100
    sources: [src]
'''
def alt(c): return rep('type: permit', 'type: altitude')(rep(PERMIT_BLOCK, ALT)(c))
variant('altitude-valid', {'constraints/perm.yaml': alt})
variant('altitude-unknown-place', {'constraints/perm.yaml': lambda c: rep('place: beta','place: nowhere')(alt(c))})
# Via rule: an alternative without via_to_next uses the next stop's own via; without
# via_from_prev it links directly to the previous stop. Here the last stop reaches the
# route end through gamma, so the alternative (delta) needs links alpha--delta (direct
# from the previous stop) and delta--gamma, gamma--alpha (through the next stop's via).
def via_rule(drop_link=None):
    f = valid()
    f['links/alpha--gamma.yaml'] = link('alpha','gamma')
    f['links/delta--gamma.yaml'] = link('delta','gamma')
    head, tail = ROUTE.rsplit('      - place: alpha\n        nights: 0\n', 1)
    head = head.replace('          - delta\n', '          - place: delta\n')
    f['routes/loop.yaml'] = head + '      - place: alpha\n        via: [gamma]\n        nights: 0\n' + tail
    if drop_link: del f[drop_link]
    return f
write('via-rule-defaults', via_rule())
write('via-rule-missing-link', via_rule('links/delta--gamma.yaml'))
# warnings-only fixtures
variant('warn-verified-with-notes', {'places/alpha.yaml': rep('status: draft\n  notes: []','status: verified\n  notes: [open question]')})
variant('warn-stale-source', {'places/alpha.yaml': rep('checked_on: 2026-12-01','checked_on: 2020-01-01')})
f = valid(); del f['links/beta--gamma.yaml']; f['links/alpha--gamma.yaml'] = link('alpha','gamma'); write('warn-sight-via-chain', f)
