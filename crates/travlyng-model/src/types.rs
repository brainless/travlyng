use serde::{Deserialize, Deserializer};

/// Accept `null`, a missing field, a list, or a single string as a list of strings.
fn string_list<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        None,
        One(String),
        Many(Vec<String>),
    }
    Ok(match OneOrMany::deserialize(d)? {
        OneOrMany::None => Vec::new(),
        OneOrMany::One(s) => vec![s],
        OneOrMany::Many(v) => v,
    })
}

/// Like `string_list`, but keeps `None` for an absent field.
fn opt_string_list<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<String>>, D::Error> {
    Ok(Option::<Vec<String>>::deserialize(d)?)
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Review {
    pub status: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub notes: Vec<String>,
}

/// `checked_on` is kept as a string: serde_yaml_ng presents unquoted dates as strings.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Source {
    pub id: Option<String>,
    pub url: Option<String>,
    pub title: Option<String>,
    pub checked_on: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Area {
    pub district: Option<String>,
    pub state: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Coords {
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub source: Option<String>,
    pub alternative: Option<Box<Coords>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Altitude {
    pub value: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Permit {
    pub status: Option<String>,
    pub constraint: Option<String>,
    pub source: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Permits {
    pub indian: Option<Permit>,
    pub foreign: Option<Permit>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Place {
    pub slug: Option<String>,
    pub name: Option<String>,
    pub kind: Option<String>,
    pub within: Option<String>,
    pub area: Option<Area>,
    pub coords: Option<Coords>,
    pub altitude_m: Option<Altitude>,
    #[serde(deserialize_with = "string_list")]
    pub tags: Vec<String>,
    pub description: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub constraints: Vec<String>,
    pub permits: Option<Permits>,
    pub review: Option<Review>,
    pub sources: Vec<Source>,
}

/// Hours are int or float in YAML; both read as f64.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Hours {
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Mode {
    pub mode: Option<String>,
    pub hours: Option<Hours>,
    pub source: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Link {
    pub slug: Option<String>,
    pub name: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub places: Vec<String>,
    pub modes: Vec<Mode>,
    #[serde(deserialize_with = "string_list")]
    pub notes: Vec<String>,
    #[serde(deserialize_with = "string_list")]
    pub constraints: Vec<String>,
    pub permits: Option<Permits>,
    pub review: Option<Review>,
    pub sources: Vec<Source>,
}

/// A stop alternative: a plain slug or an object with optional via lists.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Alternative {
    Plain(String),
    Detailed {
        place: String,
        #[serde(default, deserialize_with = "opt_string_list")]
        via_from_prev: Option<Vec<String>>,
        #[serde(default, deserialize_with = "opt_string_list")]
        via_to_next: Option<Vec<String>>,
    },
}

impl Alternative {
    pub fn place(&self) -> &str {
        match self {
            Alternative::Plain(p) => p,
            Alternative::Detailed { place, .. } => place,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Excursion {
    pub name: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub sights: Vec<String>,
    pub hours: Option<Hours>,
    pub source: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Stop {
    pub place: Option<String>,
    pub nights: Option<i64>,
    #[serde(deserialize_with = "string_list")]
    pub via: Vec<String>,
    pub alternatives: Vec<Alternative>,
    pub excursions: Vec<Excursion>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Variant {
    pub kind: Option<String>,
    pub summary: Option<String>,
    pub stops: Vec<Stop>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Route {
    pub slug: Option<String>,
    pub name: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub summary: Option<String>,
    pub variants: Vec<Variant>,
    #[serde(deserialize_with = "string_list")]
    pub constraints: Vec<String>,
    pub review: Option<Review>,
    pub sources: Vec<Source>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AppliesTo {
    #[serde(deserialize_with = "string_list")]
    pub places: Vec<String>,
    #[serde(deserialize_with = "string_list")]
    pub links: Vec<String>,
    #[serde(deserialize_with = "string_list")]
    pub routes: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ConstraintPermit {
    pub who: Option<String>,
    pub status: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Constraint {
    pub slug: Option<String>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub summary: Option<String>,
    pub applies_to: Option<AppliesTo>,
    pub reported_on: Option<String>,
    pub permits: Vec<ConstraintPermit>,
    pub review: Option<Review>,
    pub sources: Vec<Source>,
}
