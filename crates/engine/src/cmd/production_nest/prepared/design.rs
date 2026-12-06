//! Discover artwork from the current snapshot. A Design piece has no registered
//! knife paths and uses its own source ID as its frame. Only explicit settings persist.
use super::{Piece, Recipe, issue, present, recipe};
use crate::Result;
use std::collections::BTreeSet;
use vectorcraft_doc::{Document, Node, NodeId, NodeKind, cancel};
use vectorcraft_geom::{FillRule, PathData, Rect, shapes};

impl Piece {
    pub fn is_design(&self) -> bool {
        self.cuts.is_empty() && self.frame == self.group
    }

    pub fn cuts_enabled(&self) -> bool {
        self.cut.as_ref().map_or(!self.is_design(), |c| c.enabled)
    }
}

pub fn sources(doc: &Document) -> Result<Vec<NodeId>> {
    let mut stack: Vec<_> = doc.layers.iter().rev().collect();
    let mut ids = Vec::new();
    let symbols = doc.symbol_boxes();
    while let Some(n) = stack.pop() {
        cancel::check()?;
        if !n.visible || n.opacity <= 0. || n.is_guide() {
            continue;
        }
        match &n.kind {
            NodeKind::Layer { printable: false, .. } | NodeKind::Layer { template: true, .. } => continue,
            NodeKind::Layer { clip: false, children, .. } => stack.extend(children.iter().rev()),
            _ if n.geometric_bounds_with(&symbols).is_some() => ids.push(n.id),
            _ => (),
        }
    }
    Ok(ids)
}

/// A read-only working collection. A saved roll keeps its exact membership even
/// when new artwork arrives. Unplaced sources stay available for the next nest.
pub fn workspace(doc: &Document) -> Result<Recipe> {
    let mut r = if present(doc) {
        recipe(doc)?
    } else {
        let board = doc.artboards.first().ok_or_else(|| issue("Add an artboard to preview artwork."))?;
        Recipe { version: 3, artboard: board.id, width_mm: 1230., height_mm: 1000., pieces: vec![], roll: None }
    };
    let known: BTreeSet<_> = r.pieces.iter().map(|p| p.group).collect();
    for group in sources(doc)? {
        if !known.contains(&group) {
            r.pieces.push(Piece { group, frame: group, cuts: vec![], cut: None, bleed: None, at: [0., 0.] });
            if r.version != 1 {
                r.version = 3;
            }
        }
    }
    Ok(r)
}

pub fn bounds(doc: &Document, id: NodeId) -> Result<Rect> {
    let node = doc.node(id).ok_or_else(|| issue("Restore the missing Design piece."))?;
    node.geometric_bounds_with(&doc.symbol_boxes())
        .filter(|b| b.width() > 0. && b.height() > 0.)
        .or_else(|| node.visual_bounds())
        .ok_or_else(|| issue("The Design piece has no visible extent."))
}

/// The renderer resolves compounds, text, clipping masks and unions of group members.
/// Open paths can still be selected. Never invent a rectangular cut for them.
pub(super) fn boundary(doc: &Document, id: NodeId) -> Result<PathData> {
    let n = doc.node(id).ok_or_else(|| issue("Restore the missing Design piece."))?;
    let source = if n.clips() { n.children().and_then(|c| c.first()).map_or(n, AsRef::as_ref) } else { n };
    if matches!(source.kind, NodeKind::Image(_) | NodeKind::PlacedDocument(_)) {
        return Err(issue("Give this placed artwork a closed clipping mask to define its edge."));
    }
    let (curve, rule) = vectorcraft_render::drawn_outline(doc, source).ok_or_else(|| issue("Choose artwork with a closed vector boundary."))?;
    let path = PathData::from_bezpath(&curve);
    if path.is_empty() || !path.is_closed() {
        return Err(issue("Close the artwork path or supply a clipping mask."));
    }
    if rule == FillRule::EvenOdd && path.subpaths.len() > 1 {
        return vectorcraft_pathops::try_normalize(&path, rule).map_err(|_| issue("Check the compound boundary."));
    }
    Ok(path)
}

pub(super) fn picking(doc: &Document, id: NodeId) -> Result<PathData> {
    boundary(doc, id).or_else(|_| Ok(shapes::rectangle(bounds(doc, id)?.inflate(0.5, 0.5))))
}

/// Preserve source layer composition, ordering and opacity in the in-place proof.
pub(super) fn replace_layers(out: &mut Document, pieces: Vec<std::sync::Arc<Node>>) {
    use std::sync::Arc;
    let mut by_id: std::collections::BTreeMap<_, _> = pieces.into_iter().map(|p| (p.id, p)).collect();
    fn replace(nodes: &mut Vec<Arc<Node>>, by_id: &mut std::collections::BTreeMap<NodeId, Arc<Node>>) {
        nodes.retain_mut(|node| {
            if let Some(piece) = by_id.remove(&node.id) {
                *node = piece;
                true
            } else if node.is_layer()
                && let Some(children) = Arc::make_mut(node).children_mut()
            {
                replace(children, by_id);
                !children.is_empty()
            } else {
                false
            }
        });
    }
    replace(&mut out.layers, &mut by_id);
    out.drop_lookup_cache();
}
