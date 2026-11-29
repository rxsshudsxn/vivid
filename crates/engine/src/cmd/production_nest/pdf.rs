//! Compose the production sheet in physical points, directly from the same layout as Output.
//! This temporary document owns the print resources. No placement is baked into the source.
use super::{Result, Session, cut, issue, layout};
use serde_json::{Value, json};
use std::sync::Arc;
use vectorcraft_color::{Paint, cms::GENERIC_CMYK};
use vectorcraft_doc::{Document, Node, NodeKind, Symbol, Unit, cancel};
use vectorcraft_geom::Affine;
use vectorcraft_pdf::{ColorConversion, Overprint, PdfOptions, Standard};

pub fn sheet_pdf(doc: &Document) -> Result<Vec<u8>> {
    let bleed = cut::bleed_mm(doc)?;
    if bleed == 0.0 {
        return Err(issue("Set a positive bleed distance before exporting the print-and-cut sheet."));
    }
    let layout = layout(doc)?;
    let stock = layout.sheet.stock;
    let missing = stock.quantity as usize - layout.copies.len();
    if missing > 0 {
        return Err(issue(&format!(
            "{missing} requested copies do not fit. Adjust the stock, spacing, margins or quantity before exporting the sheet."
        )));
    }
    let contour = cut::resolve(doc)?;
    let art = layout.artwork.node(layout.sheet.group).ok_or_else(|| issue("The linked print artwork is missing."))?;
    for child in art.children().into_iter().flatten().skip(1).filter(|n| n.visible && n.opacity > 0.0) {
        if child.appearance.items.iter().any(|i| i.visible() && matches!(i.paint(), Paint::Solid {swatch: Some(name),..} if name == cut::INK)) {
            return Err(issue("The panel artwork already paints with CutContour. Give that artwork a different ink before exporting."));
        }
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
    let root = Node::group(sheet.alloc_id(), layout.artwork.layers.clone());
    let panel = sheet.reid(&root);
    let symbol = "Printed panel";
    sheet.symbols.push(Symbol { name: symbol.into(), dynamic: false, art: Arc::new(panel) });
    let mut nodes = Vec::with_capacity(layout.copies.len() * 2);
    let mut cuts = Vec::with_capacity(layout.copies.len());
    for copy in &layout.copies {
        cancel::check()?;
        let xf = Affine::translate((copy.bounds.x0 - layout.source_bounds.x0, copy.bounds.y0 - layout.source_bounds.y0));
        nodes.push(Arc::new(Node::new(sheet.alloc_id(), NodeKind::SymbolInstance { symbol: symbol.into(), xf })));
        let mut path = contour.path.clone();
        path.transform(xf);
        cuts.push(Arc::new(Node::path(sheet.alloc_id(), path, stroke.clone())));
    }
    nodes.extend(cuts);
    let layer = sheet.layers[0].id;
    let job = Node::group(sheet.alloc_id(), nodes);
    sheet.insert(Some(layer), 0, job)?;

    let mut opts = PdfOptions { title: Some("Nested print and cut sheet".into()), ..Default::default() };
    opts.settings.standard = Standard::PdfX4;
    opts.settings.compatibility = Standard::PdfX4.version();
    opts.settings.advanced.overprint = Overprint::Preserve;
    let profile = doc.color_profiles.cmyk.as_deref().unwrap_or(GENERIC_CMYK);
    opts.settings.output.destination = profile.into();
    opts.settings.output.conversion = ColorConversion::PreserveNumbers;
    opts.settings.output.output_intent = profile.into();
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
    Ok(json!({"path":path,"bytes":bytes.len(),"ink":cut::INK}))
}
