//! One directional step changes focus only. Tab still uses registration order.
use super::{Offset, Pos2, Targets};

pub(crate) fn neighbor(targets: &Targets, at: Pos2, dir: Offset, menu: bool) -> Option<usize> {
    // Diagonal and free movement keep the existing scoring rule.
    let menu = menu && (dir.x == 0. || dir.y == 0.);
    let start = targets.iter().find(|t| t.0.contains(at)).map(|t| t.0);
    let from = if menu {
        start.map_or(at, |r| r.center())
    } else {
        at
    };
    let mut nearest: Option<(f32, f32, usize)> = None;
    let across = dir.x.abs() > dir.y.abs();
    let mut best = None;
    let mut weight = f32::INFINITY;
    for (i, (r, _, _)) in targets.iter().enumerate() {
        if r.contains(from) {
            continue;
        }
        let delta = r.center() - from;
        let ahead = delta.dot(dir);
        let perp = delta.dot(dir.rot90()).abs();
        let aligned = if across {
            r.y_range().contains(from.y)
        } else {
            r.x_range().contains(from.x)
        };
        // Only the first target intersecting the row or column can
        // outrank the existing diagonal choice. Never skip past it to
        // find a better aligned target on the other side of the screen.
        if menu && aligned && ahead > 2. && nearest.is_none_or(|v| (ahead, perp) < (v.0, v.1)) {
            nearest = Some((ahead, perp, i));
        }
        // Keep free pointing, diagonals and edge wrapping on the established path.
        let lateral = perp * if aligned { 0.21 } else { 2.3 };
        let score = if ahead > 2. {
            ahead + lateral + lateral * lateral / (ahead + 40.) * 0.24
        } else {
            4000. + ahead + lateral * 1.45
        };
        if score < weight {
            weight = score;
            best = Some(i);
        }
    }
    if let (Some(origin), Some((ahead, perp, i))) = (start, nearest) {
        let r = targets[i].0;
        let extent = if across {
            origin.width() + r.width()
        } else {
            origin.height() + r.height()
        };
        // Within the local gutter, large buttons can occupy several lines.
        // Across a full panel keep the existing fit unless centers line up.
        if perp <= 1. || ahead - extent * 0.5 <= 20. {
            return Some(i);
        }
    }
    best
}
