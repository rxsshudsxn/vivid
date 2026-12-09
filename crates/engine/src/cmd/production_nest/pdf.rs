//! Compose the production sheet in physical points, directly from the same layout as Output.
//! This temporary document owns the print resources. No placement is baked into the source.
use super::{Result, Session, cut, issue, layout};
use serde_json::{Value, json};
use std::sync::Arc;
use vectorcraft_color::Paint;
use vectorcraft_doc::{Document, Node, NodeKind, Symbol, Unit, cancel};
use vectorcraft_geom::Affine;

pub fn sheet_pdf(doc: &Document) -> Result<Vec<u8>> {
    use crate::cmd::production_nest::prepared;
    if prepared::present(doc) {
        return prepared::pdf(doc, prepared::Stage::Nest);
    }
    let layout = layout(doc)?;
    let stock = layout.sheet.stock;
    if let Some((group, missing)) = layout.missing().first() {
        return Err(issue(&format!("Panel {group}: {missing} requested copies do not fit. Adjust stock, spacing, margins or quantity.")));
    }
    let pt = Unit::Millimeters.points();
    let mut sheet = Document::new_with_mode(stock.width_mm * pt, stock.height_mm * pt, doc.color_mode);
    sheet.color_profiles = doc.color_profiles.clone();
    sheet.swatches = doc.swatches.clone();
    sheet.swatches.retain(|s| s.name != cut::INK);
    let (ink, mut stroke) = cut::cut_ink();
    sheet.swatches.push(ink);
    for item in &mut stroke.items {
        *item.overprint_mut() = true;
    }

    // Preserve the full isolated ancestry, mask and exterior paths. A native
    // symbol shares this art across the export-only translated instances.
    let mut symbols = Vec::new();
    for panel in &layout.panels {
        if panel.bleed_mm == 0. {
            return Err(issue(&format!("Panel {}: set a positive bleed distance before exporting the sheet.", panel.group)));
        }
        let art = panel.artwork.node(panel.group).ok_or_else(|| issue("The linked print artwork is missing."))?;
        for child in art.children().into_iter().flatten().skip(1).filter(|n| n.visible && n.opacity > 0.) {
            if child.appearance.items.iter().any(|i| i.visible() && matches!(i.paint(), Paint::Solid {swatch: Some(name),..} if name == cut::INK)) {
                return Err(issue(&format!(
                    "Panel {} already paints with CutContour. Give that artwork a different ink before exporting.",
                    panel.group
                )));
            }
        }
        let root = Node::group(sheet.alloc_id(), panel.artwork.layers.clone());
        let art = sheet.reid(&root);
        let symbol = format!("Printed panel {}", panel.group);
        sheet.symbols.push(Symbol { name: symbol.clone(), dynamic: false, art: Arc::new(art) });
        symbols.push(symbol);
    }
    let mut nodes = Vec::with_capacity(layout.copies.len() * 2);
    let mut cuts = Vec::with_capacity(layout.copies.len());
    for copy in &layout.copies {
        cancel::check()?;
        let panel = &layout.panels[copy.panel];
        let xf = Affine::translate((copy.bounds.x0 - panel.bounds.x0, copy.bounds.y0 - panel.bounds.y0));
        nodes.push(Arc::new(Node::new(sheet.alloc_id(), NodeKind::SymbolInstance { symbol: symbols[copy.panel].clone(), xf })));
        let mut path = panel.trim.clone();
        path.transform(xf);
        cuts.push(Arc::new(Node::path(sheet.alloc_id(), path, stroke.clone())));
    }
    nodes.extend(cuts);
    let layer = sheet.layers[0].id;
    let job = Node::group(sheet.alloc_id(), nodes);
    sheet.insert(Some(layer), 0, job)?;

    let opts = super::super::production_bleed::print_options(doc, "Nested print and cut sheet");
    let report = vectorcraft_pdf::export_with_report(&sheet, &opts).map_err(|e| issue(&e.to_string()))?;
    if !report.warnings.is_empty() || !report.setting_notes.is_empty() {
        return Err(issue(&format!(
            "Sheet export needs review: {}",
            report.warnings.into_iter().chain(report.setting_notes).collect::<Vec<_>>().join(". ")
        )));
    }
    cancel::check()?;
    Ok(report.bytes)
}

pub(super) fn export(s: &mut Session, args: &Value) -> Result<Value> {
    let path = args["path"].as_str().ok_or_else(|| issue("Give a PDF destination path."))?;
    crate::file_access::check_write(path).map_err(crate::EngineError::Other)?;
    let st = s.doc()?;
    cut::check_destination(path, st)?;
    let bytes = sheet_pdf(&st.doc)?;
    crate::cmd::fileio::write_file(path, &bytes)?;
    let mut report = json!({"path":path,"bytes":bytes.len()});
    super::prepared::export_inks(&st.doc, true, &mut report)?;
    Ok(report)
}
