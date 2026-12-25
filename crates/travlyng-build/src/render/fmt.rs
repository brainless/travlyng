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
