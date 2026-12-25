use crate::types::{Constraint, Link, Place, Route};
use serde::de::DeserializeOwned;
use serde_yaml_ng::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// One YAML file: typed data plus the raw value.
#[derive(Debug)]
pub struct Item<T> {
    /// File path as shown in messages, e.g. `data/places/darjeeling.yaml`.
    pub file: String,
    /// File name without `.yaml`.
    pub stem: String,
    pub raw: Value,
    pub data: T,
}

/// A file that could not be read, parsed or mapped onto the types.
#[derive(Debug)]
pub struct LoadError {
    pub file: String,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct Loaded {
    pub places: BTreeMap<String, Item<Place>>,
    pub links: BTreeMap<String, Item<Link>>,
    pub routes: BTreeMap<String, Item<Route>>,
    pub constraints: BTreeMap<String, Item<Constraint>>,
    pub errors: Vec<LoadError>,
}

/// Load every `*.yaml` under `data_dir/{places,links,routes,constraints}`.
/// Maps are keyed by file stem; the order is sorted, so output is deterministic.
/// Paths in messages are relative to the parent of `data_dir`.
pub fn load(data_dir: &Path) -> Loaded {
    let base = data_dir.parent().unwrap_or(Path::new("")).to_path_buf();
    let mut out = Loaded::default();
    let mut errors = Vec::new();
    out.places = load_dir(data_dir, &base, "places", &mut errors);
    out.links = load_dir(data_dir, &base, "links", &mut errors);
    out.routes = load_dir(data_dir, &base, "routes", &mut errors);
    out.constraints = load_dir(data_dir, &base, "constraints", &mut errors);
    out.errors = errors;
    out
}

fn load_dir<T: DeserializeOwned>(
    data_dir: &Path,
    base: &Path,
    sub: &str,
    errors: &mut Vec<LoadError>,
) -> BTreeMap<String, Item<T>> {
    let dir = data_dir.join(sub);
    let mut map = BTreeMap::new();
    let mut paths: Vec<PathBuf> = match std::fs::read_dir(&dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
            .collect(),
        Err(e) => {
            errors.push(LoadError {
                file: display(&dir, base),
                message: format!("cannot read folder: {e}"),
            });
            return map;
        }
    };
    paths.sort();
    for path in paths {
        let file = display(&path, base);
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                errors.push(LoadError {
                    file,
                    message: format!("cannot read: {e}"),
                });
                continue;
            }
        };
        let raw: Value = match serde_yaml_ng::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                errors.push(LoadError {
                    file,
                    message: format!("invalid YAML: {e}"),
                });
                continue;
            }
        };
        match serde_yaml_ng::from_value::<T>(raw.clone()) {
            Ok(data) => {
                map.insert(
                    stem.clone(),
                    Item {
                        file,
                        stem,
                        raw,
                        data,
                    },
                );
            }
            Err(e) => errors.push(LoadError {
                file,
                message: format!("wrong field type: {e}"),
            }),
        }
    }
    map
}

fn display(path: &Path, base: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}
