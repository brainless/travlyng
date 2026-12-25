//! One fixture folder per validation rule, each valid except for a single failing case.
//! Fixtures live in `tests/fixtures/<name>/{places,links,routes,constraints}`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use travlyng_build::date::parse_iso;
use travlyng_build::validate::{Options, Report, validate};

fn fixture_dir(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn run(name: &str) -> Report {
    // Pin "today" so the staleness warning does not depend on the system clock.
    let opts = Options {
        today: parse_iso("2026-12-25").unwrap(),
        stale_days: 365,
    };
    validate(&fixture_dir(name), &opts)
}

/// (fixture, substring that must appear in an error as `file: field: ...`)
const ERROR_CASES: &[(&str, &str)] = &[
    (
        "unknown-slug-reference",
        "routes/loop.yaml: variants[0].stops[1].excursions[0].sights[0]: unknown place 'nowhere'",
    ),
    (
        "wrong-link-slug-order",
        "links/alpha--beta.yaml: places: places must be in alphabetical order",
    ),
    (
        "wrong-link-slug-name",
        "links/beta--alpha.yaml: slug: link slug must be the sorted places",
    ),
    (
        "missing-source-id",
        "places/gamma.yaml: coords.sources[0]: source id 'ghost'",
    ),
    (
        "required-permit-without-source",
        "places/alpha.yaml: permits.indian.source: status required needs a source",
    ),
    (
        "unconfirmed-permit-not-in-notes",
        "places/alpha.yaml: permits.indian.status: unconfirmed but review.notes",
    ),
    (
        "applies-to-mismatch",
        "constraints/perm.yaml: applies_to.places[1]: names 'gamma'",
    ),
    (
        "applies-to-missing-on-constraint",
        "places/beta.yaml: constraints[0]: lists 'perm'",
    ),
    (
        "broken-stop-chain",
        "routes/loop.yaml: variants[0].stops[1]: broken chain alpha -> beta",
    ),
    (
        "broken-alternative-chain",
        "routes/loop.yaml: variants[0].stops[1].alternatives[0] (from previous stop): broken chain alpha -> delta",
    ),
    (
        "excursion-sight-without-link",
        "routes/loop.yaml: variants[0].stops[1].excursions[0].sights[0]: sight 'gamma' has no link",
    ),
    (
        "bad-enum-value",
        "places/alpha.yaml: kind: 'metropolis' is not one of",
    ),
    (
        "bad-mode",
        "links/alpha--beta.yaml: modes[0].mode: 'rocket'",
    ),
    (
        "duplicate-mode",
        "links/alpha--beta.yaml: modes[1].mode: duplicate mode",
    ),
    (
        "hours-min-over-max",
        "links/alpha--beta.yaml: modes[0].hours: min 3 > max 2",
    ),
    (
        "bad-checked-on",
        "places/alpha.yaml: sources[0].checked_on: '2026-13-45'",
    ),
    ("bad-month", "constraints/perm.yaml: months_closed.value[1]"),
    (
        "months-free-text",
        "constraints/perm.yaml: months_closed.value: must be a list of jan..dec or null",
    ),
    (
        "unknown-field",
        "places/alpha.yaml: coords.source: unknown field",
    ),
    (
        "unknown-field-in-constraint",
        "constraints/perm.yaml: foreigner_access: unknown field",
    ),
    (
        "null-hours-without-note",
        "links/alpha--beta.yaml: modes[0].note: hours is null, so the mode needs a note",
    ),
    (
        "bad-road-status",
        "constraints/perm.yaml: status.value: 'open-with-restrictions' is not one of open, restricted, closed",
    ),
    (
        "bad-event-date",
        "constraints/perm.yaml: events[0].date: '2026-13' is not YYYY-MM-DD or YYYY-MM",
    ),
    (
        "fact-without-sources",
        "constraints/perm.yaml: permits[0].cost.sources: needs at least one source id",
    ),
    (
        "altitude-unknown-place",
        "constraints/perm.yaml: altitudes[0].place: unknown place 'nowhere'",
    ),
    (
        "via-rule-missing-link",
        "routes/loop.yaml: variants[0].stops[1].alternatives[0] (to next stop): broken chain delta -> gamma -> alpha",
    ),
    (
        "coords-out-of-range",
        "places/alpha.yaml: coords.lat: 127 outside -90..90",
    ),
    (
        "slug-file-mismatch",
        "places/alpha.yaml: slug: 'alphaa' does not match file name",
    ),
    (
        "bad-start-nights",
        "routes/loop.yaml: variants[0].stops[0].nights: start and end stops must have 0 nights",
    ),
    (
        "route-start-mismatch",
        "routes/loop.yaml: variants[0].stops[0].place: first stop",
    ),
    (
        "bad-permit-status-in-constraint",
        "constraints/perm.yaml: permits[0].status: 'maybe'",
    ),
    (
        "missing-required-field",
        "places/alpha.yaml: description: missing required field",
    ),
];

/// (fixture, substring that must appear in a warning). These have no errors.
const WARNING_CASES: &[(&str, &str)] = &[
    (
        "warn-verified-with-notes",
        "places/alpha.yaml: review.notes: verified item",
    ),
    (
        "warn-stale-source",
        "places/alpha.yaml: sources[0].checked_on: 2020-01-01 is more than 365 days old",
    ),
    (
        "warn-sight-via-chain",
        "sight 'gamma' is reached from 'beta' only through a chain",
    ),
];

/// Fixtures that must produce no errors and no warnings.
const CLEAN_CASES: &[&str] = &[
    "valid",
    "null-hours-with-note",
    "road-condition-valid",
    "altitude-valid",
    // An alternative without via_to_next uses the next stop's own via.
    "via-rule-defaults",
];

#[test]
fn clean_fixtures_pass_cleanly() {
    for name in CLEAN_CASES {
        let r = run(name);
        assert!(
            r.errors.is_empty(),
            "fixture {name}: {:?}",
            r.errors.iter().map(|e| e.to_string()).collect::<Vec<_>>()
        );
        assert!(
            r.warnings.is_empty(),
            "fixture {name}: {:?}",
            r.warnings.iter().map(|e| e.to_string()).collect::<Vec<_>>()
        );
    }
}

#[test]
fn each_error_fixture_fails_with_expected_message() {
    let mut problems = vec![];
    for (name, expected) in ERROR_CASES {
        let r = run(name);
        let lines: Vec<String> = r.errors.iter().map(|e| e.to_string()).collect();
        if !lines.iter().any(|l| l.contains(expected)) {
            problems.push(format!(
                "fixture {name}: expected an error containing {expected:?}, got {lines:#?}"
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn each_warning_fixture_warns_but_passes() {
    for (name, expected) in WARNING_CASES {
        let r = run(name);
        assert!(
            r.errors.is_empty(),
            "fixture {name}: unexpected errors {:?}",
            r.errors
        );
        let lines: Vec<String> = r.warnings.iter().map(|e| e.to_string()).collect();
        assert!(
            lines.iter().any(|l| l.contains(expected)),
            "fixture {name}: expected a warning containing {expected:?}, got {lines:#?}"
        );
    }
}

#[test]
fn every_fixture_folder_is_covered_by_a_case() {
    let covered: BTreeSet<&str> = ERROR_CASES
        .iter()
        .chain(WARNING_CASES)
        .map(|(n, _)| *n)
        .chain(CLEAN_CASES.iter().copied())
        .collect();
    let on_disk: BTreeSet<String> = std::fs::read_dir(fixture_dir(""))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let on_disk: BTreeSet<&str> = on_disk.iter().map(String::as_str).collect();
    assert_eq!(covered, on_disk);
}
