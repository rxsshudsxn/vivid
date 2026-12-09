//! Pack prepared cut contours on disposable, fixed-size cutter sheets in integer machine units.
use super::{Plan, Settings, Source, canonical, finish, issue, selected_geometry};
use crate::Result;
use crate::cmd::production_nest::{contours::Strip, prepared};
use serde::Serialize;
use std::collections::HashSet;
use vectorcraft_cad::hpgl::write::cutter::centerlines;
use vectorcraft_cutter::UNITS_PER_MM as U;
use vectorcraft_doc::{Document, NodeId, Unit, cancel};
use vectorcraft_geom::Rect;

type Vertex = (i64, i64);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    pub group: NodeId,
    pub name: String,
    pub copy: u32,
    pub rotation: usize,
    /// Minimum X and feed from the device origin, and the spans after rotation.
    pub bounds_mm: [f64; 4],
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub sheet: usize,
    pub sheet_counts: Vec<usize>,
    pub placements: Vec<Placement>,
    pub closest_gap_mm: Option<f64>,
    pub edge_clearance_mm: f64,
    pub unplaced: Vec<String>,
}

struct Shape {
    group: NodeId,
    name: String,
    size: Vertex,
    base_angle: usize,
    paths: Vec<Vec<Vertex>>,
}

impl Shape {
    /// Prefer right angles to keep grid vertices exact. For an oversized piece, find the
    /// shortest feed at a whole-degree angle that fits the fixed stock without scaling.
    fn fit_to_stock(&mut self, width: i64, length: i64, rotate: bool) -> Result<bool> {
        let (w, h) = self.size;
        if w <= width && h <= length || rotate && h <= width && w <= length {
            return Ok(true);
        }
        if !rotate || w.max(h) as f64 > (width as f64).hypot(length as f64) + 2. {
            return Ok(false);
        }
        let mut best: Option<(i64, usize, f64, f64, Rect, Vertex)> = None;
        for angle in 1..180usize {
            cancel::check()?;
            let (sin, cos) = (angle as f64).to_radians().sin_cos();
            let mut bounds: Option<Rect> = None;
            for &(x, y) in self.paths.iter().flatten() {
                let p = vectorcraft_geom::Point::new(x as f64 * cos - y as f64 * sin, x as f64 * sin + y as f64 * cos);
                bounds = Some(bounds.map_or(Rect::from_points(p, p), |r| r.union_pt(p)));
            }
            if let Some(r) = bounds {
                let size = (r.width().round() as i64, r.height().round() as i64);
                if size.0 <= width && size.1 <= length && best.as_ref().is_none_or(|(height, ..)| size.1 < *height) {
                    best = Some((size.1, angle, sin, cos, r, size));
                }
            }
        }
        let Some((_, angle, sin, cos, bounds, size)) = best else {
            return Ok(false);
        };
        for path in &mut self.paths {
            for p in path.iter_mut() {
                let (x, y) = (p.0 as f64, p.1 as f64);
                *p = ((x * cos - y * sin - bounds.x0).round() as i64, (x * sin + y * cos - bounds.y0).round() as i64);
            }
            path.dedup();
            if path.len() < 4 {
                return Err(issue(format!("{}: rotation collapses a cut contour at device resolution.", self.name)));
            }
        }
        self.size = size;
        self.base_angle = angle;
        Ok(true)
    }
    fn turned(&self, (x, y): Vertex, turn: usize) -> Vertex {
        let (w, h) = self.size;
        match turn {
            1 => (h - y, x),
            2 => (w - x, h - y),
            3 => (y, w - x),
            _ => (x, y),
        }
    }
    fn size_at(&self, turn: usize) -> Vertex {
        if turn.is_multiple_of(2) { self.size } else { (self.size.1, self.size.0) }
    }
}

struct Origin {
    shape: usize,
    copy: u32,
    turn: usize,
    x: i64,
    y: i64,
}
struct Sheet {
    strip: Strip,
    pieces: Vec<Origin>,
}

pub(super) fn plan(doc: &Document, ids: &[NodeId], s: &Settings) -> Result<Plan> {
    if !matches!(s.source, Source::Output | Source::SelectedPieces)
        || s.scale_percent != 100.
        || s.rotation != 0
        || s.mirror
        || s.mirror_vertical
        || s.x_mm != 0.
        || s.y_mm != 0.
        || s.colour.is_some()
    {
        return Err(issue("Cutter nesting uses prepared piece contours at 100%, with automatic position and orientation."));
    }
    let recipe = prepared::recipe(doc)?;
    if s.source == Source::SelectedPieces && (ids.is_empty() || ids.iter().any(|id| !recipe.pieces.iter().any(|p| p.group == *id))) {
        return Err(issue("Select prepared Output pieces for cutter nesting."));
    }
    let margin = (s.margin_mm * U).ceil() as i64;
    let width = (s.width_mm * U).floor() as i64 - 2 * margin;
    let length = (s.length_mm * U).floor() as i64 - 2 * margin;
    if width <= 0 || length <= 0 {
        return Err(issue("The cutter stock has no space inside the margins."));
    }
    // Reserve a device unit for rounding each floating-point placement onto the machine grid.
    let empty = Strip::new(width as f64, length as f64, s.spacing_mm * U, 1.);
    let plate = prepared::drawing(doc, prepared::Stage::Cut)?;
    let mut shapes = Vec::new();
    let mut unplaced = Vec::new();
    let mut warnings = Vec::new();
    let mut removed = 0;
    let mut budget = 2_000_000usize;
    let mm = Unit::Millimeters.points();
    let pieces = recipe.pieces.iter().filter(|p| s.source == Source::Output || ids.contains(&p.group)).collect::<Vec<_>>();
    if pieces.len() * s.copies as usize > 1000 {
        return Err(issue("Cutter nesting supports up to 1000 requested pieces per layout."));
    }

    for piece in pieces {
        cancel::check()?;
        let group = piece.group;
        let name = doc.node(group).and_then(|n| n.name.clone()).unwrap_or_else(|| format!("Piece {group}"));
        let single = selected_geometry(&plate, &[group])?.0;
        let geometry = centerlines(&single, s.tolerance_mm * mm).map_err(issue)?;
        warnings.extend(geometry.warnings.into_iter().map(|w| format!("{name}: {w}")));
        let mut bounds: Option<Rect> = None;
        for (_, line) in &geometry.paths {
            budget = budget
                .checked_sub(line.len().saturating_mul(s.copies as usize).saturating_mul(s.passes as usize))
                .ok_or_else(|| issue("Cutter nest exceeds the two-million-vertex limit."))?;
            for &p in line {
                if !p.is_finite() {
                    return Err(issue(format!("{name}: invalid cutting coordinate.")));
                }
                bounds = Some(bounds.map_or(Rect::from_points(p, p), |r| r.union_pt(p)));
            }
        }
        let Some(b) = bounds else {
            unplaced.push(format!("{name} ×{} (no enabled cuts)", s.copies));
            continue;
        };
        let size = ((b.width() / mm * U).round() as i64, (b.height() / mm * U).round() as i64);
        let mut paths = Vec::new();
        let mut seen = HashSet::new();
        for (_, line) in geometry.paths {
            let mut line: Vec<_> = line.iter().map(|p| (((p.x - b.x0) / mm * U).round() as i64, ((b.y1 - p.y) / mm * U).round() as i64)).collect();
            line.dedup();
            if line.len() < 4 || line.first() != line.last() {
                return Err(issue(format!("{name}: nesting requires closed cut outlines at device resolution.")));
            }
            if seen.insert(canonical(line.clone())) {
                paths.push(line);
            } else {
                removed += 1;
            }
        }
        let mut shape = Shape { group, name, size, paths, base_angle: 0 };
        if !shape.fit_to_stock(width, length, s.allow_rotation)? {
            unplaced.push(format!("{} ×{} ({:.2} × {:.2} mm)", shape.name, s.copies, b.width() / mm, b.height() / mm));
            continue;
        }
        shapes.push(shape);
    }
    if shapes.is_empty() {
        return Err(issue(format!("No pieces fit the cutter stock. {}", unplaced.join(", "))));
    }
    shapes.sort_by_key(|p| std::cmp::Reverse(p.size.0 * p.size.1));
    let sheets = pack(&shapes, &empty, margin, s)?;
    let sheet = s
        .stock_sheet
        .checked_sub(1)
        .and_then(|i| sheets.get(i))
        .ok_or_else(|| issue(format!("Choose a cutter sheet from 1 to {}.", sheets.len())))?;
    let mut paths = Vec::new();
    let mut placements = Vec::new();
    let mut owner = Vec::new();
    for pos in &sheet.pieces {
        let shape = &shapes[pos.shape];
        let (w, h) = shape.size_at(pos.turn);
        placements.push(Placement {
            group: shape.group,
            name: shape.name.clone(),
            copy: pos.copy,
            rotation: (shape.base_angle + 90 * pos.turn) % 360,
            bounds_mm: [pos.x, pos.y, w, h].map(|v| v as f64 / U),
        });
        for line in &shape.paths {
            owner.push(placements.len() - 1);
            paths.push(
                line.iter()
                    .map(|&p| {
                        let (x, y) = shape.turned(p, pos.turn);
                        (x + pos.x, y + pos.y)
                    })
                    .collect(),
            );
        }
    }
    let closest_gap_mm = closest_gap(&paths, &owner)?;
    let edge_clearance_mm = placements
        .iter()
        .map(|p| {
            let [x, y, w, h] = p.bounds_mm;
            x.min(y).min(s.width_mm - x - w).min(s.length_mm - y - h)
        })
        .fold(f64::INFINITY, f64::min);
    if closest_gap_mm.is_some_and(|gap| gap + 1e-8 < s.spacing_mm) || edge_clearance_mm + 1e-8 < s.margin_mm {
        return Err(issue("Rounded cutting paths violate the requested stock clearance."));
    }
    let mut plan = finish(paths, s, removed, warnings, Vec::new())?;
    plan.stock = Some(Report {
        closest_gap_mm,
        edge_clearance_mm,
        sheet: s.stock_sheet,
        sheet_counts: sheets.iter().map(|v| v.pieces.len()).collect(),
        placements,
        unplaced,
    });
    Ok(plan)
}

fn pack(shapes: &[Shape], empty: &Strip, margin: i64, s: &Settings) -> Result<Vec<Sheet>> {
    let mut sheets: Vec<Sheet> = Vec::new();
    for (index, shape) in shapes.iter().enumerate() {
        let mut variants = Vec::new();
        for turn in 0..if s.allow_rotation { 4 } else { 1 } {
            let (w, h) = shape.size_at(turn);
            let edges = shape.paths.iter().flat_map(|line| line.windows(2)).map(|edge| {
                let pt = |v| {
                    let (x, y) = shape.turned(v, turn);
                    [x as f64, y as f64]
                };
                (pt(edge[0]), pt(edge[1]))
            });
            if let Some(profile) = empty.profile(edges, w as f64, h as f64) {
                variants.push((turn, profile));
            }
        }
        for copy in 1..=s.copies {
            cancel::check()?;
            for i in 0..=sheets.len() {
                cancel::check()?;
                if i == sheets.len() {
                    sheets.push(Sheet { strip: empty.clone(), pieces: Vec::new() });
                }
                let sheet = &mut sheets[i];
                let best = variants
                    .iter()
                    .filter_map(|(turn, shape_profile)| {
                        let mut trial = sheet.strip.clone();
                        let (x, y) = trial.place(shape_profile)?;
                        let height = y + shape.size_at(*turn).1 as f64;
                        Some((height, x, *turn, y, trial))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
                if let Some((_, x, turn, y, strip)) = best {
                    sheet.strip = strip;
                    sheet.pieces.push(Origin { shape: index, copy, turn, x: margin + x.round() as i64, y: margin + y.round() as i64 });
                    break;
                }
                if sheet.pieces.is_empty() {
                    return Err(issue(format!("Could not place {} on an empty cutter sheet.", shape.name)));
                }
            }
        }
    }
    Ok(sheets)
}

// Measure distances after placement and rounding. Sweep by X so distant edges never enter
// the nearest-point calculation. Containment is excluded by the solid strip profiles.
fn closest_gap(paths: &[Vec<Vertex>], owners: &[usize]) -> Result<Option<f64>> {
    use kurbo::{Line, ParamCurveNearest, Point};
    if owners.first() == owners.last() {
        return Ok(None);
    }
    let mut segments = Vec::new();
    for (path, &owner) in paths.iter().zip(owners) {
        for edge in path.windows(2) {
            let point = |(x, y): Vertex| Point::new(x as f64, y as f64);
            let line = Line::new(point(edge[0]), point(edge[1]));
            segments.push((Rect::from_points(line.p0, line.p1), line, owner));
        }
    }
    segments.sort_by(|a, b| a.0.x0.total_cmp(&b.0.x0));
    let mut best = f64::INFINITY;
    let mut checks = 0usize;
    for (i, &(a, first, owner)) in segments.iter().enumerate() {
        cancel::check()?;
        for &(b, second, next) in &segments[i + 1..] {
            if b.x0 - a.x1 > best {
                break;
            }
            checks += 1;
            if checks > 25_000_000 {
                return Err(issue("This sheet is too complex to verify cutter clearances."));
            }
            if owner == next || b.y0 - a.y1 > best || a.y0 - b.y1 > best {
                continue;
            }
            if first.crossing_point(second).is_some_and(|p| a.contains(p) && b.contains(p)) {
                return Ok(Some(0.));
            }
            let distance_squared = first
                .nearest(second.p0, 0.)
                .distance_sq
                .min(first.nearest(second.p1, 0.).distance_sq)
                .min(second.nearest(first.p0, 0.).distance_sq)
                .min(second.nearest(first.p1, 0.).distance_sq);
            best = best.min(distance_squared.sqrt());
        }
    }
    Ok(Some(best / U))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_decal_can_fit_diagonally_on_a_short_sheet() {
        let line = vec![(0, 0), (1200, 0), (1200, 60), (0, 60), (0, 0)];
        let mut shape = Shape { group: NodeId(1), name: String::new(), size: (1200, 60), base_angle: 0, paths: vec![line] };
        assert!(!shape.fit_to_stock(1000, 1000, false).unwrap());
        assert!(!shape.fit_to_stock(600, 600, true).unwrap());
        assert!(shape.fit_to_stock(1000, 1000, true).unwrap());
        assert!(shape.size.0 <= 1000 && shape.size.1 <= 1000);
        assert!(!shape.base_angle.is_multiple_of(90));
        let result = &shape.paths[0];
        let dx = (result[1].0 - result[0].0) as f64;
        let dy = (result[1].1 - result[0].1) as f64;
        assert!((dx.hypot(dy) - 1200.).abs() <= 2.0_f64.sqrt());
        assert_eq!(result.first(), result.last());
    }
}
