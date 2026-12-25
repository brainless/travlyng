//! Compare the scalar values of two data folders, file by file, ignoring key names.
//!
//! Used to check a shape migration: every number, date, month, status and text that was
//! in the old files must still be in the new ones, and everything new is listed for review.
//!
//!   git archive <old-commit> data | tar -x -C /some/empty/dir
//!   cargo run -q -p travlyng-build --example compare_data -- /some/empty/dir/data data
//!
//! Prints `-` lines for values only in the old file and `+` lines for values only in the
//! new one. Exit code 0 always; read the output.

use serde_yaml_ng::Value;
use std::collections::BTreeMap;
use std::path::Path;

fn leaves(v: &Value, out: &mut BTreeMap<String, i64>) {
    match v {
        Value::Mapping(m) => m.values().for_each(|x| leaves(x, out)),
        Value::Sequence(s) => s.iter().for_each(|x| leaves(x, out)),
        Value::Null => {}
        Value::String(s) => *out.entry(s.trim().to_string()).or_default() += 1,
        other => {
            let t = serde_yaml_ng::to_string(other).unwrap_or_default();
            *out.entry(t.trim().to_string()).or_default() += 1;
        }
    }
}

fn load(path: &Path) -> BTreeMap<String, i64> {
    let mut out = BTreeMap::new();
    if let Ok(t) = std::fs::read_to_string(path)
        && let Ok(v) = serde_yaml_ng::from_str::<Value>(&t)
    {
        leaves(&v, &mut out);
    }
    out
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(old), Some(new)) = (args.next(), args.next()) else {
        eprintln!("usage: compare_data <old-data-dir> <new-data-dir>");
        std::process::exit(2);
    };
    let (old, new) = (Path::new(&old), Path::new(&new));
    let mut changed = 0;
    for sub in ["places", "links", "routes", "constraints"] {
        let mut names: Vec<_> = std::fs::read_dir(new.join(sub))
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.file_name()))
            .collect();
        names.sort();
        for n in names {
            let (a, b) = (load(&old.join(sub).join(&n)), load(&new.join(sub).join(&n)));
            let mut lines = vec![];
            for (k, ca) in &a {
                let cb = b.get(k).copied().unwrap_or(0);
                if *ca > cb {
                    lines.push(format!(
                        "  - {}{}",
                        if ca - cb > 1 {
                            format!("{}x ", ca - cb)
                        } else {
                            String::new()
                        },
                        k.chars().take(110).collect::<String>()
                    ));
                }
            }
            for (k, cb) in &b {
                let ca = a.get(k).copied().unwrap_or(0);
                if *cb > ca {
                    lines.push(format!(
                        "  + {}{}",
                        if cb - ca > 1 {
                            format!("{}x ", cb - ca)
                        } else {
                            String::new()
                        },
                        k.chars().take(110).collect::<String>()
                    ));
                }
            }
            if !lines.is_empty() {
                changed += 1;
                println!("{sub}/{}", n.to_string_lossy());
                for l in lines {
                    println!("{l}");
                }
            }
        }
    }
    println!("{changed} file(s) differ in values");
}
