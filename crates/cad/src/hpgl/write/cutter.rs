//! Cutter-specific policy over the existing bounded geometry walk. The material is validated downstream
//! after placement. Only actual document masks clip the paths at this stage.
use super::{Document, IMAGES, MAX_SORT_WORK, Point, Rect, STROKE_LOOK, TEXT_OUTLINES, TOLERANCE_RANGE, Walk, plotted, reorder};

pub struct Centerlines {
    pub paths: Vec<([u8; 3], Vec<Point>)>,
    pub warnings: Vec<String>,
}

pub fn centerlines(doc: &Document, tolerance_pt: f64) -> Result<Centerlines, String> {
    // Source-space flattening can be ten times finer at the maximum cutter enlargement.
    if !(TOLERANCE_RANGE.start() / 10.0..=f64::MAX).contains(&tolerance_pt) {
        return Err("Curve tolerance is outside the supported range.".into());
    }
    let shown = plotted(&doc.layers, false).map(|layers| {
        let mut d = doc.clone();
        d.layers = layers;
        d
    });
    let doc = shown.as_ref().unwrap_or(doc);
    if doc.layers.iter().any(|layer| vectorcraft_effects::needs_bake(layer)) {
        return Err("This selection contains live appearance effects. Choose an explicit cut boundary.".into());
    }
    let mut walk = Walk::new(doc, Rect::ZERO, tolerance_pt.min(*TOLERANCE_RANGE.end()));
    walk.cutter = true;
    for layer in &doc.layers {
        walk.node(layer, false);
    }
    for w in &walk.warnings {
        if ![TEXT_OUTLINES, STROKE_LOOK, IMAGES].contains(&w.as_str()) {
            return Err(format!("Cannot prepare a reliable cutter job: {w}"));
        }
    }
    Ok(Centerlines { paths: walk.runs.into_iter().map(|r| (r.rgb, r.points)).collect(), warnings: walk.warnings })
}

pub fn order(paths: &mut Vec<Vec<(i64, i64)>>, nearest: bool) -> Result<(), String> {
    let mut notes = Vec::new();
    let mut budget = MAX_SORT_WORK;
    reorder(paths, (0, 0), &mut budget, nearest, true, &mut notes);
    if notes.is_empty() { Ok(()) } else { Err(notes.join(". ")) }
}
