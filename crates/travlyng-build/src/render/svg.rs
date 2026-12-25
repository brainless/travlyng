//! Inline SVG diagram of places and links, from coordinates.

use super::model::Db;
use std::collections::BTreeMap;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

struct Node {
    slug: String,
    name: String,
    kind: String,
    x: f64,
    y: f64,
}

#[derive(Clone, Copy)]
struct Rect {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
}

fn radius(kind: &str, slug: &str) -> f64 {
    match (kind, slug) {
        (_, "siliguri") => 9.0,
        ("hub", _) | ("town", _) => 7.0,
        ("village", _) => 5.0,
        _ => 4.0,
    }
}

fn rank(n: &Node) -> u8 {
    match (n.kind.as_str(), n.slug.as_str()) {
        (_, "siliguri") => 0,
        ("hub", _) | ("town", _) => 1,
        ("village", _) => 2,
        _ => 3,
    }
}

pub fn diagram(db: &Db, root: &str) -> String {
    // Places inside another place (station, airport) sit on top of it: leave them out.
    let pts: Vec<_> = db
        .places
        .values()
        .filter(|p| p.within.is_none())
        .filter_map(|p| p.coords.map(|c| (p, c)))
        .collect();
    if pts.len() < 2 {
        return String::new();
    }
    let mid_lat = pts.iter().map(|(_, c)| c.0).sum::<f64>() / pts.len() as f64;
    let k = mid_lat.to_radians().cos();
    let proj = |c: (f64, f64)| (c.1 * k, -c.0);
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for (_, c) in &pts {
        let (x, y) = proj(*c);
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    let (dx, dy) = ((max_x - min_x).max(1e-6), (max_y - min_y).max(1e-6));
    let (padx, pady) = (110.0, 30.0);
    let mut w = 760.0;
    let mut s = (w - 2.0 * padx) / dx;
    let max_h = 900.0;
    if dy * s + 2.0 * pady > max_h {
        s = (max_h - 2.0 * pady) / dy;
        w = dx * s + 2.0 * padx;
    }
    let h = dy * s + 2.0 * pady;
    let nodes: BTreeMap<String, Node> = pts
        .iter()
        .map(|(p, c)| {
            let (x, y) = proj(*c);
            (
                p.slug.clone(),
                Node {
                    slug: p.slug.clone(),
                    name: p.name.clone(),
                    kind: p.kind.clone(),
                    x: padx + (x - min_x) * s,
                    y: pady + (y - min_y) * s,
                },
            )
        })
        .collect();

    let mut out = format!(
        "<svg class=\"region-map\" viewBox=\"0 0 {w:.0} {h:.0}\" role=\"img\" aria-label=\"Diagram of how the places connect\" xmlns=\"http://www.w3.org/2000/svg\">\n"
    );
    for l in db.links.values() {
        if let (Some(a), Some(b)) = (nodes.get(&l.a), nodes.get(&l.b)) {
            out.push_str(&format!(
                "<line class=\"edge\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"><title>{}</title></line>\n",
                a.x,
                a.y,
                b.x,
                b.y,
                esc(&l.name)
            ));
        }
    }

    // Label placement: first candidate position that clears earlier labels and nodes.
    let mut order: Vec<&Node> = nodes.values().collect();
    order.sort_by(|a, b| rank(a).cmp(&rank(b)).then(a.slug.cmp(&b.slug)));
    let node_rects: Vec<Rect> = nodes
        .values()
        .map(|n| {
            let r = radius(&n.kind, &n.slug) + 1.0;
            Rect {
                x0: n.x - r,
                y0: n.y - r,
                x1: n.x + r,
                y1: n.y + r,
            }
        })
        .collect();
    let mut placed: Vec<Rect> = Vec::new();
    let mut labels: BTreeMap<String, (f64, f64, &'static str)> = BTreeMap::new();
    for n in &order {
        let r = radius(&n.kind, &n.slug);
        let tw = n.name.chars().count() as f64 * 6.2 + 2.0;
        let th = 12.0;
        let cands: [(f64, f64, &'static str, f64); 4] = [
            (n.x + r + 4.0, n.y + 4.0, "start", n.x + r + 4.0),
            (n.x - r - 4.0, n.y + 4.0, "end", n.x - r - 4.0 - tw),
            (n.x, n.y - r - 5.0, "middle", n.x - tw / 2.0),
            (n.x, n.y + r + 13.0, "middle", n.x - tw / 2.0),
        ];
        let rect_of = |ty: f64, left: f64| Rect {
            x0: left,
            y0: ty - th + 2.0,
            x1: left + tw,
            y1: ty + 3.0,
        };
        let mut chosen = None;
        for (tx, ty, anchor, left) in cands {
            let rect = rect_of(ty, left);
            let clear = placed.iter().all(|p| !overlaps(*p, rect))
                && node_rects.iter().all(|p| !overlaps(*p, rect));
            if clear {
                chosen = Some((tx, ty, anchor, rect));
                break;
            }
        }
        // Dense clusters: fall back to the right-hand position rather than hide a name.
        let (tx, ty, anchor, rect) = chosen.unwrap_or_else(|| {
            let (tx, ty, anchor, left) = cands[0];
            (tx, ty, anchor, rect_of(ty, left))
        });
        placed.push(rect);
        labels.insert(n.slug.clone(), (tx, ty, anchor));
    }

    for n in nodes.values() {
        let r = radius(&n.kind, &n.slug);
        let (tx, ty, anchor) = labels[&n.slug];
        let cls = if n.slug == "siliguri" {
            "node start".to_string()
        } else {
            format!("node {}", esc(&n.kind))
        };
        out.push_str(&format!(
            "<a href=\"{root}places/{slug}/index.html\" class=\"{cls}\"><title>{name}</title><circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r}\"/><text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"{anchor}\">{name}</text></a>\n",
            root = esc(root),
            slug = esc(&n.slug),
            name = esc(&n.name),
            x = n.x,
            y = n.y,
        ));
    }
    out.push_str("</svg>");
    out
}
