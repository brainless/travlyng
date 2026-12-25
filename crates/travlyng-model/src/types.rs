use serde::{Deserialize, Deserializer};
use serde_yaml_ng::Value;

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
    Option::<Vec<String>>::deserialize(d)
}

/// A list of strings, or `None` for `null` or any other shape. The validator inspects
/// the raw value and gives a field-level message, which serde cannot.
fn lenient_list<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<String>>, D::Error> {
    Ok(Value::deserialize(d)
        .ok()
        .and_then(|v| serde_yaml_ng::from_value(v).ok()))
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
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
    pub alternative: Option<Box<Coords>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Altitude {
    pub value: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Permit {
    pub status: Option<String>,
    pub constraint: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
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
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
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
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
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

/// A fact with a text value (or `null`) and the sources behind it.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TextFact {
    pub value: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

/// Cost of a permit: free text or an amount in rupees.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum CostValue {
    Text(String),
    Amount { amount_inr: f64 },
}

/// Validity of a permit: free text or a day range.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ValidityValue {
    Text(String),
    Days { min_days: f64, max_days: f64 },
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CostFact {
    pub value: Option<CostValue>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct DocumentsFact {
    pub value: Option<Vec<String>>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ValidityFact {
    pub value: Option<ValidityValue>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

/// One visitor group's entry in a permit constraint.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ConstraintPermit {
    pub who: Option<String>,
    pub status: Option<String>,
    /// Sources for the status itself.
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
    pub note: Option<String>,
    pub issuer: Option<TextFact>,
    pub where_to_get: Option<TextFact>,
    pub cost: Option<CostFact>,
    pub documents: Option<DocumentsFact>,
    pub validity: Option<ValidityFact>,
    pub group_size: Option<TextFact>,
}

/// `months_closed`, `months_open`, `months_high_risk`: `value` is a list of `jan`..`dec`
/// or `null`. The validator checks the names, because `Vec<String>` keeps the message
/// at `file: field: ...` level.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct MonthsFact {
    #[serde(deserialize_with = "lenient_list")]
    pub value: Option<Vec<String>>,
    pub note: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

/// A dated happening. `date` is `YYYY-MM-DD` or `YYYY-MM`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Event {
    pub date: Option<String>,
    pub what: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

/// A labelled free-text fact that has no typed field of its own.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Detail {
    pub label: Option<String>,
    pub value: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

/// Fields shared by every constraint type.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ConstraintCommon {
    pub slug: Option<String>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub summary: Option<String>,
    pub applies_to: Option<AppliesTo>,
    pub reported_on: Option<String>,
    pub months_closed: Option<MonthsFact>,
    pub months_open: Option<MonthsFact>,
    pub months_high_risk: Option<MonthsFact>,
    pub events: Vec<Event>,
    pub details: Vec<Detail>,
    pub review: Option<Review>,
    pub sources: Vec<Source>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct PermitBody {
    pub permits: Vec<ConstraintPermit>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RoadStatus {
    /// `open`, `restricted` or `closed`; the validator checks the value.
    pub value: Option<String>,
    pub detail: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Detour {
    pub route: Option<String>,
    #[serde(rename = "for")]
    pub applies_for: Option<String>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RoadBody {
    pub status: Option<RoadStatus>,
    pub as_of: Option<String>,
    pub detours: Vec<Detour>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AltitudeEntry {
    pub place: Option<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    #[serde(deserialize_with = "string_list")]
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AltitudeBody {
    pub altitudes: Vec<AltitudeEntry>,
}

/// Type-specific fields. `seasonal-closure` has none beyond the common `months_*`.
#[derive(Debug, Clone)]
pub enum ConstraintBody {
    Permit(PermitBody),
    SeasonalClosure,
    RoadCondition(RoadBody),
    Altitude(AltitudeBody),
    /// Missing or unknown `type`; the validator reports it.
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Constraint {
    pub common: ConstraintCommon,
    pub body: ConstraintBody,
}

impl std::ops::Deref for Constraint {
    type Target = ConstraintCommon;
    fn deref(&self) -> &ConstraintCommon {
        &self.common
    }
}

impl<'de> Deserialize<'de> for Constraint {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let raw = Value::deserialize(d)?;
        let common: ConstraintCommon =
            serde_yaml_ng::from_value(raw.clone()).map_err(Error::custom)?;
        let body = match common.kind.as_deref() {
            Some("permit") => {
                ConstraintBody::Permit(serde_yaml_ng::from_value(raw).map_err(Error::custom)?)
            }
            Some("seasonal-closure") => ConstraintBody::SeasonalClosure,
            Some("road-condition") => ConstraintBody::RoadCondition(
                serde_yaml_ng::from_value(raw).map_err(Error::custom)?,
            ),
            Some("altitude") => {
                ConstraintBody::Altitude(serde_yaml_ng::from_value(raw).map_err(Error::custom)?)
            }
            _ => ConstraintBody::Unknown,
        };
        Ok(Constraint { common, body })
    }
}
