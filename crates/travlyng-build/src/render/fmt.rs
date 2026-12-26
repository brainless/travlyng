//! Small formatting helpers shared by the page builders.

pub fn num(x: f64) -> String {
    if x.fract() == 0.0 {
        format!("{}", x as i64)
    } else {
        let s = format!("{x:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn hours(min: Option<f64>, max: Option<f64>) -> Option<String> {
    match (min, max) {
        (Some(a), Some(b)) if (a - b).abs() < f64::EPSILON => Some(format!("{} h", num(a))),
        (Some(a), Some(b)) => Some(format!("{}\u{2013}{} h", num(a), num(b))),
        (Some(a), None) | (None, Some(a)) => Some(format!("{} h", num(a))),
        (None, None) => None,
    }
}

pub fn mode_label(m: &str) -> String {
    match m {
        "shared-jeep" => "Shared jeep",
        "reserved-taxi" => "Reserved taxi",
        "own-vehicle" => "Own vehicle",
        "bus" => "Bus",
        "walk" => "Walk",
        "trek" => "Trek",
        other => return other.to_string(),
    }
    .to_string()
}

pub fn who_label(who: &str) -> &'static str {
    match who {
        "indian" => "Indian visitors",
        "foreign" => "Foreign visitors",
        _ => "Visitors",
    }
}

/// Readable name for a permit document slug.
pub fn document_label(slug: &str) -> String {
    match slug {
        "passport" => "Passport",
        "passport-photo" | "passport-photos" => "Passport-size photo",
        "government-photo-id" => "Government photo ID",
        "valid-photo-id" => "Valid photo ID",
        "indian-visa" => "Indian visa",
        "endorsed-visa" => "Endorsed visa",
        "restricted-area-permit-copy" => "Restricted Area Permit copy",
        "signed-application-form" => "Signed application form",
        other => return kind_label(&other.replace('-', " ")),
    }
    .to_string()
}

pub fn kind_label(kind: &str) -> String {
    let mut c = kind.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub fn month_label(m: &str) -> String {
    match m {
        "jan" => "January",
        "feb" => "February",
        "mar" => "March",
        "apr" => "April",
        "may" => "May",
        "jun" => "June",
        "jul" => "July",
        "aug" => "August",
        "sep" => "September",
        "oct" => "October",
        "nov" => "November",
        "dec" => "December",
        o => return o.to_string(),
    }
    .to_string()
}

/// Percent-encode everything except unreserved characters.
pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn pt((lat, lon): (f64, f64)) -> String {
    url_encode(&format!("{lat},{lon}"))
}

/// Google Maps directions URL without an API key.
pub fn maps_url(origin: (f64, f64), destination: (f64, f64), waypoints: &[(f64, f64)]) -> String {
    let mut u = format!(
        "https://www.google.com/maps/dir/?api=1&origin={}&destination={}",
        pt(origin),
        pt(destination)
    );
    if !waypoints.is_empty() {
        let w: Vec<String> = waypoints.iter().map(|p| pt(*p)).collect();
        u.push_str("&waypoints=");
        u.push_str(&w.join("%7C"));
    }
    u.push_str("&travelmode=driving");
    u
}

/// A short excerpt: the first sentence, cut at about `max` characters.
pub fn excerpt(text: &str, max: usize) -> String {
    let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(i) = t.find(". ")
        && i < max
    {
        return t[..=i].to_string();
    }
    if t.chars().count() <= max {
        return t;
    }
    let cut: String = t.chars().take(max).collect();
    let cut = cut.rsplit_once(' ').map(|x| x.0).unwrap_or(&cut);
    format!("{cut}\u{2026}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_url_encodes_waypoints() {
        let u = maps_url((26.7, 88.4), (27.0, 88.2), &[(26.9, 88.3), (26.95, 88.25)]);
        assert_eq!(
            u,
            "https://www.google.com/maps/dir/?api=1&origin=26.7%2C88.4&destination=27%2C88.2&waypoints=26.9%2C88.3%7C26.95%2C88.25&travelmode=driving"
        );
    }

    #[test]
    fn document_labels() {
        assert_eq!(document_label("government-photo-id"), "Government photo ID");
        assert_eq!(document_label("passport-photo"), "Passport-size photo");
        assert_eq!(document_label("some-new-doc"), "Some new doc");
    }

    #[test]
    fn hours_formats() {
        assert_eq!(hours(Some(2.0), Some(3.0)).unwrap(), "2\u{2013}3 h");
        assert_eq!(hours(Some(2.5), Some(2.5)).unwrap(), "2.5 h");
        assert!(hours(None, None).is_none());
    }
}
