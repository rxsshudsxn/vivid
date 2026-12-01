//! In-place manufacturing boundary. The saved extension contains identities only.
//! Each preview and plate resolves the original document-space curves again.
use super::{CommandSpec, Result, Session, cmd, has_doc};
use crate::EngineError;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use vectorcraft_color::{Color, Paint, Swatch};
use vectorcraft_doc::{Appearance, Artboard, ColorMode, Document, Node, NodeId, NodeKind, cancel};
use vectorcraft_geom::{PathData, Rect};
use vectorcraft_pathops::addons::pathtools;

const KEY: &str = "vividCut";
pub const INK: &str = "CutContour";
pub const PREVIEW_RGB: [u8; 3] = [0, 150, 170];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BleedMethod {
    #[default]
    Reveal,
    VectorContinuation,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Link {
    version: u32,
    source: NodeId,
    artboard: u32,
    #[serde(default, rename = "clipGroup", skip_serializing_if = "Option::is_none")]
    clip_group: Option<NodeId>,
    #[serde(default, rename = "bleedMm", skip_serializing_if = "Option::is_none")]
    bleed_mm: Option<f64>,
    #[serde(default, rename = "bleedMethod", skip_serializing_if = "Option::is_none")]
    method: Option<BleedMethod>,
}

fn issue(message: &str) -> EngineError {
    EngineError::Other(message.into())
}

fn link(doc: &Document) -> Result<Option<Link>> {
    let Some(raw) = doc.extra.get(KEY) else { return Ok(None) };
    let link: Link = serde_json::from_value(raw.clone())
        .map_err(|_| EngineError::Other("Unrecognised Cut settings. Open this file in a compatible Vivid version.".into()))?;
    let valid = match (link.version, link.clip_group, link.bleed_mm, link.method) {
        (1, None, None, None) | (2, Some(_), None, None) => true,
        (4, Some(_), None, Some(BleedMethod::VectorContinuation)) => true,
        (3, Some(_), Some(mm), None) | (4, Some(_), Some(mm), Some(BleedMethod::VectorContinuation)) => mm.is_finite() && mm > 0.0,
        _ => false,
    };
    if !valid {
        return Err(issue("Unsupported Cut settings version. Open this file in a compatible Vivid version."));
    }
    Ok(Some(link))
}

pub fn linked(doc: &Document) -> bool {
    doc.extra.contains_key(KEY)
}

pub struct Contour<'a> {
    pub source: &'a Node,
    pub path: &'a PathData,
    pub bounds: Rect,
    pub board: &'a Artboard,
    pub clip_group: Option<NodeId>,
}

/// The renderer clips a group's contents with its first child, including imported
/// paths without a clipping flag. Keep both IDs so a replacement never retargets Cut.
pub(super) fn mask_id(doc: &Document, group: NodeId) -> Result<NodeId> {
    let Some(NodeKind::Group { children, clip: true }) = doc.node(group).map(|n| &n.kind) else {
        return Err(issue("Cut requires the original clipping group. Select a clipping group or restore it with Undo."));
    };
    children.first().map(|mask| mask.id).ok_or_else(|| issue("The clipping group has no mask."))
}

fn boundary(doc: &Document, id: NodeId, clip_group: Option<NodeId>) -> Result<(&Node, &PathData, Rect)> {
    if let Some(group) = clip_group
        && mask_id(doc, group)? != id
    {
        return Err(issue("The linked clipping mask was removed or replaced. Undo the change or unlink the contour."));
    }
    let path = doc.index_path(id).ok_or_else(|| issue("Cut source is missing. Undo its deletion or unlink the contour."))?;
    let mut children = &doc.layers;
    for (i, index) in path.iter().enumerate() {
        let n = children.get(*index).ok_or_else(|| issue("Cut source is missing."))?;
        let extras = n.extras();
        if extras.shaper.is_some()
            || extras.graph.is_some()
            || extras.objects_on_path.is_some()
            || extras.dimension.is_some()
            || extras.flare.is_some()
            || extras.trace.is_some()
            || extras.live_paint_gaps.is_some()
            || extras.intertwine.is_some()
        {
            return Err(issue("Cut requires a native boundary outside generated artwork."));
        }
        if !n.visible
            || n.opacity == 0.0
            || extras.mask.is_some()
            || !n.appearance.effects.is_empty()
            || n.appearance.items.iter().any(|item| !item.effects().is_empty())
        {
            return Err(issue("Cut requires visible geometry without masks or appearance effects."));
        }
        if i + 1 == path.len() {
            let NodeKind::Path { path, guide: false, clipping, .. } = &n.kind else {
                return Err(issue("Select one native closed path for Cut."));
            };
            if *clipping && clip_group.is_none() {
                return Err(issue("Select the clipping group and choose Use clipping boundary."));
            }
            let [sub] = path.subpaths.as_slice() else {
                return Err(issue("Cut supports one continuous outline. Separate holes and compound paths require review."));
            };
            if !sub.closed || sub.anchors.len() < 3 {
                return Err(issue("Cut requires a closed outline with at least three anchors."));
            }
            if sub.anchors.len() > pathtools::MAX_CROSSING_SEGMENTS {
                return Err(issue("This outline exceeds the Cut geometry budget."));
            }
            if sub.anchors.iter().any(|a| !a.p.is_finite() || !a.h_in.is_finite() || !a.h_out.is_finite()) || sub.signed_area().abs() <= f64::EPSILON
            {
                return Err(issue("Cut requires finite geometry enclosing an area."));
            }
            return Ok((n, path, path.bounds().ok_or_else(|| issue("Cut source has no bounds."))?));
        }
        children = match &n.kind {
            NodeKind::Layer { children, clip: false, printable: true, template: false, .. } => children,
            NodeKind::Group { children, clip: false } if !n.is_compound_shape() => children,
            NodeKind::Group { children, clip: true }
                if clip_group.is_some() && !n.is_compound_shape() && (clip_group == Some(n.id) || path[i + 1] != 0) =>
            {
                children
            }
            _ => return Err(issue("Select a closed path outside clipped artwork, or select its clipping group and choose Use clipping boundary.")),
        };
    }
    Err(issue("Cut source is missing."))
}

pub fn resolve(doc: &Document) -> Result<Contour<'_>> {
    let link = link(doc)?.ok_or_else(|| issue("Select a closed path and link its cut contour."))?;
    resolve_source(doc, link.source, link.clip_group, link.artboard)
}

pub(super) fn resolve_source(doc: &Document, id: NodeId, group: Option<NodeId>, artboard: u32) -> Result<Contour<'_>> {
    let (source, path, bounds) = boundary(doc, id, group)?;
    let board = doc.artboards.iter().find(|a| a.id == artboard).ok_or_else(|| issue("The linked cut artboard is missing."))?;
    if !board.rect.contains_rect(bounds) {
        return Err(issue("The cut contour extends beyond its linked artboard."));
    }
    Ok(Contour { source, path, bounds, board, clip_group: group })
}

pub(super) fn source_board<'a>(doc: &'a Document, source: NodeId, clip_group: Option<NodeId>, p: &Value) -> Result<&'a Artboard> {
    let (_, _, bounds) = boundary(doc, source, clip_group)?;
    Ok(if let Some(value) = p.get("artboard") {
        let i = value.as_u64().and_then(|i| usize::try_from(i).ok()).ok_or_else(|| issue("Give a zero-based artboard index."))?;
        doc.artboards.get(i).filter(|a| a.rect.contains_rect(bounds)).ok_or_else(|| issue("The boundary must fit inside the chosen artboard."))?
    } else {
        let mut possible = doc.artboards.iter().filter(|a| a.rect.contains_rect(bounds));
        let board = possible.next().ok_or_else(|| issue("The boundary must fit on one artboard."))?;
        if possible.next().is_some() {
            return Err(issue("The boundary fits multiple artboards. Specify the artboard index."));
        }
        board
    })
}

fn attach(s: &mut Session, p: &Value, use_mask: bool) -> Result<Value> {
    let st = s.doc()?;
    if link(&st.doc)?.is_some() {
        return Err(issue("Unlink the existing cut contour before choosing another source."));
    }
    let [selected] = st.selection.objects.as_slice() else { return Err(issue("Select exactly one cut boundary.")) };
    let (source, clip_group) = if use_mask { (mask_id(&st.doc, *selected)?, Some(*selected)) } else { (*selected, None) };
    let board = source_board(&st.doc, source, clip_group, p)?;
    let value = json!(Link { version: if use_mask { 2 } else { 1 }, source, artboard: board.id, clip_group, bleed_mm: None, method: None });
    s.edit("Link cut contour", |doc, _| {
        doc.extra.insert(KEY.into(), value.clone());
        Ok(())
    })?;
    Ok(value)
}

/// Millimetres of reveal on the current link; older links open with bleed off.
pub fn clipping_link(doc: &Document) -> Result<bool> {
    Ok(link(doc)?.is_some_and(|l| l.clip_group.is_some()))
}

pub fn bleed_mm(doc: &Document) -> Result<f64> {
    Ok(link(doc)?.and_then(|l| l.bleed_mm).unwrap_or_default())
}

pub fn bleed_method(doc: &Document) -> Result<BleedMethod> {
    Ok(link(doc)?.and_then(|l| l.method).unwrap_or_default())
}

pub(super) fn set_bleed(s: &mut Session, p: &Value) -> Result<Value> {
    let mm = p
        .get("mm")
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite() && *v >= 0.0)
        .ok_or_else(|| issue("Enter a finite bleed distance of zero or more millimetres."))?;
    let st = s.doc()?;
    let mut settings =
        link(&st.doc)?.filter(|l| l.clip_group.is_some()).ok_or_else(|| issue("Select a clipping group and choose Use clipping boundary first."))?;
    if mm > 0.0 {
        resolve(&st.doc)?;
    }
    let method = match p.get("method") {
        Some(v) => serde_json::from_value(v.clone()).map_err(|_| issue("Choose reveal or vectorContinuation for the bleed method."))?,
        None => settings.method.unwrap_or_default(),
    };
    if settings.bleed_mm.unwrap_or_default() != mm || settings.method.unwrap_or_default() != method {
        settings.version = if method == BleedMethod::VectorContinuation {
            4
        } else if mm > 0.0 {
            3
        } else {
            2
        };
        settings.method = (method != BleedMethod::Reveal).then_some(method);
        settings.bleed_mm = (mm > 0.0).then_some(mm);
        s.edit("Set artwork bleed", |doc, _| {
            doc.extra.insert(KEY.into(), json!(settings));
            Ok(())
        })?;
    }
    Ok(json!({"mm":mm,"method":method}))
}

fn unlink(s: &mut Session, _: &Value) -> Result<Value> {
    link(&s.doc()?.doc)?.ok_or_else(|| issue("No linked cut contour."))?;
    s.edit("Unlink cut contour", |doc, _| {
        doc.extra.remove(KEY);
        Ok(Value::Null)
    })
}

fn inspect(s: &mut Session, _: &Value) -> Result<Value> {
    let doc = &s.doc()?.doc;
    use super::production_nest::prepared;
    if prepared::present(doc) {
        return prepared::piece_settings(doc, prepared::Stage::Cut);
    }
    if !linked(doc) {
        return Ok(json!({"linked":false}));
    }
    let c = resolve(doc)?;
    let mut info = json!({"linked":true,"source":c.source.id,"name":c.source.name,"artboard":c.board.id,"ink":INK,"bounds":c.bounds,"d":c.path.to_bezpath().to_svg()});
    if let Some(group) = c.clip_group {
        info["clipGroup"] = json!(group);
    }
    Ok(info)
}

/// Encode one snapshot. The PDF holds one spot stroke on the source artboard.
pub fn plate(doc: &Document) -> Result<Vec<u8>> {
    use crate::cmd::production_nest::prepared;
    if prepared::present(doc) {
        return prepared::pdf(doc, prepared::Stage::Cut);
    }
    cancel::check()?;
    let c = resolve(doc)?;
    let crossings = pathtools::crossings(&[c.path], true).ok_or_else(|| issue("Cut intersection check exceeded its budget."))?;
    if crossings.iter().any(|list| !list.is_empty()) {
        return Err(issue("A cut plate requires an outline without self-crossings."));
    }
    let mut plate = Document::new_with_mode(c.board.rect.width(), c.board.rect.height(), ColorMode::Cmyk);
    plate.artboards[0].rect = c.board.rect;
    let (swatch, appearance) = cut_ink();
    plate.swatches.push(swatch);
    let node = Node::path(plate.alloc_id(), c.path.clone(), appearance);
    plate.insert(Some(plate.layers[0].id), 0, node)?;
    let bytes = vectorcraft_pdf::export(&plate, &Default::default()).map_err(|e| EngineError::Other(e.to_string()))?;
    cancel::check()?;
    Ok(bytes)
}

pub(crate) fn cut_ink() -> (Swatch, Appearance) {
    let color = Color::cmyk(1.0, 0.0, 0.0, 0.0);
    let swatch = Swatch { name: INK.into(), paint: Paint::solid(color), global: true, spot: true };
    let stroke = Paint::Solid { color, swatch: Some(INK.into()), tint: 1.0 };
    (swatch, Appearance::basic(Paint::None, stroke, 0.25))
}

pub fn check_destination(path: &str, state: &crate::DocState) -> Result<()> {
    use std::path::Path;
    let target = Path::new(path);
    if !target.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")) {
        return Err(issue("Choose a PDF destination."));
    }
    let resolved = target.canonicalize().ok();
    let sources = [&state.path, &state.links_from, &state.imported_from];
    if sources
        .into_iter()
        .filter_map(|source| source.as_deref())
        .any(|source| target == Path::new(source) || resolved.as_ref().is_some_and(|p| Path::new(source).canonicalize().ok().as_ref() == Some(p)))
    {
        return Err(issue("Choose a PDF filename separate from the source artwork."));
    }
    Ok(())
}

fn export(s: &mut Session, p: &Value) -> Result<Value> {
    let st = s.doc()?;
    let path = p.get("path").and_then(Value::as_str).ok_or_else(|| issue("Give a PDF destination path."))?;
    crate::file_access::check_write(path).map_err(EngineError::Other)?;
    check_destination(path, st)?;
    let bytes = plate(&st.doc)?;
    super::fileio::write_file(path, &bytes)?;
    let mut report = json!({"path":path,"bytes":bytes.len()});
    super::production_nest::prepared::export_inks(&st.doc, false, &mut report)?;
    Ok(report)
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!("cut.link", "Link cut contour", [], None, "{artboard?: zero-based index} link the selected closed path in place", has_doc, |s, p| {
            attach(s, p, false)
        }),
        cmd!(
            "cut.linkClippingBoundary",
            "Use clipping boundary",
            [],
            None,
            "{artboard?: zero-based index} link the selected clipping group’s native mask in place",
            has_doc,
            |s, p| attach(s, p, true)
        ),
        cmd!("cut.unlink", "Unlink cut contour", [], None, "{} remove the production link and keep the artwork", has_doc, unlink),
        cmd!(query "cut.inspect","Inspect cut contour",[],None,"{} read current source, artboard, bounds and centreline in points",has_doc,inspect),
        cmd!(query "cut.export","Export cut plate",[],None,"{path: PDF filename} write one full-scale named spot plate",has_doc,export),
    ]
}
