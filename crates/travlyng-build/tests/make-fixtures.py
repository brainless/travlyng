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
coords: {{lat: 27.0, lon: 88.0, source: src}}
altitude_m: {{value: 1000, source: src}}
tags: [t]
description: Short text.
constraints: {constraints}
permits:
  indian:
    status: {ind}
    source: src
  foreign:
    status: {frn}
    source: src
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
    source: src
{extra_modes}notes: []
constraints: []
permits:
  indian: {{status: not-required, source: src}}
  foreign: {{status: not-required, source: src}}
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
variant('missing-source-id', {'places/gamma.yaml': rep('coords: {lat: 27.0, lon: 88.0, source: src}','coords: {lat: 27.0, lon: 88.0, source: ghost}')})
variant('required-permit-without-source', {'places/alpha.yaml': rep('status: not-required\n    source: src','status: required')})
variant('unconfirmed-permit-not-in-notes', {'places/alpha.yaml': rep('status: not-required\n    source: src\n  foreign','status: unconfirmed\n  foreign')})
variant('applies-to-mismatch', {'constraints/perm.yaml': rep('places: [beta]','places: [beta, gamma]')})
variant('applies-to-missing-on-constraint', {'constraints/perm.yaml': rep('places: [beta]','places: []')})
variant('broken-stop-chain', {'links/alpha--beta.yaml': None})
variant('broken-alternative-chain', {'links/alpha--delta.yaml': None})
variant('excursion-sight-without-link', {'links/beta--gamma.yaml': None})
variant('bad-enum-value', {'places/alpha.yaml': rep('kind: hub','kind: metropolis')})
variant('bad-mode', {'links/alpha--beta.yaml': rep('mode: shared-jeep','mode: rocket')})
variant('duplicate-mode', {'links/alpha--beta.yaml': rep('notes: []','  - mode: shared-jeep\n    hours: {min: 1, max: 2}\n    source: src\nnotes: []') })
variant('hours-min-over-max', {'links/alpha--beta.yaml': rep('{min: 1, max: 2}','{min: 3, max: 2}')})
variant('bad-checked-on', {'places/alpha.yaml': rep('checked_on: 2026-12-01','checked_on: 2026-13-45')})
variant('bad-month', {'constraints/perm.yaml': rep('reported_on: 2026-12-01','reported_on: 2026-12-01\nmonths_closed: {value: [jan, smarch], source: src}')})
variant('coords-out-of-range', {'places/alpha.yaml': rep('lat: 27.0','lat: 127.0')})
variant('slug-file-mismatch', {'places/alpha.yaml': rep('slug: alpha','slug: alphaa')})
variant('bad-start-nights', {'routes/loop.yaml': rep('place: alpha\n        nights: 0','place: alpha\n        nights: 1')})
variant('route-start-mismatch', {'routes/loop.yaml': rep('start: alpha','start: beta')})
variant('bad-permit-status-in-constraint', {'constraints/perm.yaml': rep('status: required','status: maybe')})
variant('missing-required-field', {'places/alpha.yaml': rep('description: Short text.\n','')})
# warnings-only fixtures
variant('warn-verified-with-notes', {'places/alpha.yaml': rep('status: draft\n  notes: []','status: verified\n  notes: [open question]')})
variant('warn-stale-source', {'places/alpha.yaml': rep('checked_on: 2026-12-01','checked_on: 2020-01-01')})
variant('warn-null-hours-no-note', {'links/alpha--beta.yaml': rep('hours: {min: 1, max: 2}\n    source: src','hours: null\n    source: src')})
f = valid(); del f['links/beta--gamma.yaml']; f['links/alpha--gamma.yaml'] = link('alpha','gamma'); write('warn-sight-via-chain', f)
