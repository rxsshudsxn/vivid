//! A production contour follows its chosen source across edits and recovery.
use crate::{Session, cmd::production_cut};
use serde_json::{Value, json};
use std::sync::Arc;
use vectorcraft_doc::cancel;

const SLOTTED: &str = "M18 18L66 18L66 42C66 50 78 50 78 42L78 18L162 18L162 90L18 90Z";

fn drawing(path: &str) -> (Session, Value) {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width":180,"height":108})).unwrap();
    let id = s.execute("path.create", &json!({"d":path})).unwrap()["id"].clone();
    s.execute("select.set", &json!({"ids":[id]})).unwrap();
    (s, id)
}

#[test]
fn edited_source_retains_identity_through_duplication_native_reopen_and_recovery() {
    use crate::cmd::recovery::{MemoryStore, RecoveryStore};
    let (mut s, id) = drawing(SLOTTED);
    let store = Arc::new(MemoryStore::default());
    s.recovery.set_store(store.clone());
    s.execute("cut.link", &json!({})).unwrap();
    let before = s.execute("cut.inspect", &json!({})).unwrap();
    s.execute("object.setProps", &json!({"ids":[id],"name":"Slotted panel"})).unwrap();
    s.execute("path.moveAnchor", &json!({"id":id,"anchor":5,"x":135,"y":35})).unwrap();
    let edited = s.execute("cut.inspect", &json!({})).unwrap();
    assert_ne!(edited["d"], before["d"]);
    assert_eq!(edited["name"], "Slotted panel");
    s.execute("edit.duplicate", &json!({"ids":[id],"dx":2})).unwrap();
    assert_eq!(edited, s.execute("cut.inspect", &json!({})).unwrap());
    let recovery = s.execute("file.recovery.save", &json!({})).unwrap();
    let file = format!("{}.vectorcraft", recovery["saved"][0]["file"].as_str().unwrap());
    for bytes in [vectorcraft_format::save_file(&s.doc().unwrap().doc), store.read(&file).unwrap()] {
        let mut reopened = Session::new();
        reopened.add_document(vectorcraft_format::load(&bytes).unwrap(), None);
        assert_eq!(reopened.execute("cut.inspect", &json!({})).unwrap(), edited);
    }
    s.execute("edit.clear", &json!({"ids":[id]})).unwrap();
    assert!(s.execute("cut.inspect", &json!({})).is_err());
    assert!(production_cut::plate(&s.doc().unwrap().doc).is_err());
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(s.execute("cut.inspect", &json!({})).unwrap(), edited);
    s.execute("edit.redo", &json!({})).unwrap();
    s.execute("cut.unlink", &json!({})).unwrap();
    assert_eq!(s.execute("cut.inspect", &json!({})).unwrap()["linked"], false);
}

#[test]
fn unsupported_boundaries_and_future_settings_survive_refusal() {
    for path in ["M10 10L50 10L50 80", "M10 10L90 10L90 90ZM30 20L40 20L40 30Z"] {
        let (mut s, _) = drawing(path);
        let original = s.doc().unwrap().doc.clone();
        assert!(s.execute("cut.link", &json!({})).is_err());
        assert!(Arc::ptr_eq(&s.doc().unwrap().doc, &original));
    }
    let (mut s, _) = drawing(SLOTTED);
    let future = json!({"version":2,"sources":[2,3]});
    Arc::make_mut(&mut s.doc_mut().unwrap().doc).extra.insert("vividCut".into(), future.clone());
    for cmd in ["cut.link", "cut.inspect", "cut.unlink"] {
        assert!(s.execute(cmd, &json!({})).is_err());
    }
    let reopened = vectorcraft_format::load(&vectorcraft_format::save_file(&s.doc().unwrap().doc)).unwrap();
    assert_eq!(reopened.extra["vividCut"], future);
}

#[test]
fn cut_export_preserves_destination_on_cancellation_and_crossing() {
    let folder = vectorcraft_testkit::TempDir::new("vivid-cut-cancel");
    let path = folder.join("cut.pdf");
    std::fs::write(&path, b"previous plate").unwrap();
    let (mut s, _) = drawing(SLOTTED);
    s.execute("cut.link", &json!({})).unwrap();
    s.doc_mut().unwrap().links_from = Some(path.to_string_lossy().into_owned());
    assert!(s.execute("cut.export", &json!({"path":path})).is_err());
    s.doc_mut().unwrap().links_from = None;
    let token = cancel::CancelToken::new();
    token.cancel();
    assert!(cancel::scope(&token, None, || s.execute("cut.export", &json!({"path":path}))).is_err());
    let (mut crossed, _) = drawing("M10 10L85 80L10 70L90 10Z");
    crossed.execute("cut.link", &json!({})).unwrap();
    assert!(crossed.execute("cut.export", &json!({"path":path})).is_err());
    assert_eq!(std::fs::read(path).unwrap(), b"previous plate");
}

#[test]
fn plate_follows_artboard_and_uses_its_own_physical_origin() {
    let (mut s, _) = drawing(SLOTTED);
    s.execute("cut.link", &json!({})).unwrap();
    let original = production_cut::resolve(&s.doc().unwrap().doc).unwrap().bounds;
    s.execute("artboard.move", &json!({"index":0,"dx":250,"dy":150,"moveArt":true})).unwrap();
    let doc = &s.doc().unwrap().doc;
    let placed = production_cut::resolve(doc).unwrap();
    assert!(placed.bounds.x0 > original.x1);
    let imported = vectorcraft_pdf::import(&production_cut::plate(doc).unwrap()).unwrap();
    let bounds = imported.layers[0].geometric_bounds().unwrap();
    assert_eq!(bounds, original);
    assert_eq!(imported.artboards[0].rect.size(), placed.board.rect.size());
}

/// The coloured content intentionally crosses both sides of the mask.
fn clipped_drawing(mask_d: &str) -> (Session, Value, Value, Value) {
    let (mut s, art) = drawing("M2 5L176 5L176 103L2 103Z");
    let mask = s.execute("path.create", &json!({"d":mask_d})).unwrap()["id"].clone();
    s.execute("select.set", &json!({"ids":[art,mask]})).unwrap();
    let group = s.execute("object.clippingMask.make", &json!({})).unwrap()["id"].clone();
    (s, group, mask, art)
}

#[test]
fn clipping_link_follows_only_the_mask_and_preserves_the_full_clipped_art() {
    use vectorcraft_doc::NodeId;
    let (mut s, group, mask, art) = clipped_drawing(SLOTTED);
    let art_id = NodeId(art.as_u64().unwrap());
    let original = s.doc().unwrap().doc.clone();
    assert!(s.execute("cut.link", &json!({})).is_err());
    s.execute("cut.linkClippingBoundary", &json!({})).unwrap();
    assert_eq!(original.layers, s.doc().unwrap().doc.layers);
    let before = s.execute("cut.inspect", &json!({})).unwrap();
    assert_eq!(before["source"], mask);
    assert_eq!(before["clipGroup"], group);
    s.execute("select.anchors", &json!({"id":mask,"anchors":[[0,5],[0,6]]})).unwrap();
    s.execute("path.moveAnchors", &json!({"dx":-30,"dy":0})).unwrap();
    let after = s.execute("cut.inspect", &json!({})).unwrap();
    assert_ne!(before["d"], after["d"]);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(before, s.execute("cut.inspect", &json!({})).unwrap());
    s.execute("edit.redo", &json!({})).unwrap();
    let saved = vectorcraft_format::save_file(&s.doc().unwrap().doc);
    let mut reopened = Session::new();
    reopened.add_document(vectorcraft_format::load(&saved).unwrap(), None);
    assert_eq!(after, reopened.execute("cut.inspect", &json!({})).unwrap());
    let plate = production_cut::plate(&reopened.doc().unwrap().doc).unwrap();
    let imported = vectorcraft_pdf::import(&plate).unwrap();
    let source = production_cut::resolve(&reopened.doc().unwrap().doc).unwrap();
    assert_eq!(imported.layers[0].geometric_bounds(), Some(source.bounds));
    assert!(!source.bounds.contains_rect(original.node(art_id).unwrap().geometric_bounds().unwrap()));
    assert_eq!(original.node(art_id), reopened.doc().unwrap().doc.node(art_id));
    reopened.execute("select.set", &json!({"ids":[group]})).unwrap();
    reopened.execute("object.clippingMask.release", &json!({})).unwrap();
    assert!(production_cut::plate(&reopened.doc().unwrap().doc).is_err());
    assert_eq!(original.node(art_id), reopened.doc().unwrap().doc.node(art_id));
    reopened.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(after, reopened.execute("cut.inspect", &json!({})).unwrap());
}

#[test]
fn replaced_and_unsupported_clipping_masks_never_become_cut_outlines() {
    use vectorcraft_doc::NodeId;
    let (mut s, group, _, _) = clipped_drawing(SLOTTED);
    s.execute("cut.linkClippingBoundary", &json!({})).unwrap();
    // An importer or layer reorder can change which child the renderer uses.
    let doc = Arc::make_mut(&mut s.doc_mut().unwrap().doc);
    let children = doc.children_mut(Some(NodeId(group.as_u64().unwrap()))).unwrap();
    children.swap(0, 1);
    assert!(production_cut::plate(doc).is_err());
    s.execute("cut.unlink", &json!({})).unwrap();
    let (mut s, _, _, _) = clipped_drawing("M10 10L90 10L90 90ZM30 20L40 20L40 30Z");
    let original = s.doc().unwrap().doc.clone();
    assert!(s.execute("cut.linkClippingBoundary", &json!({})).is_err());
    assert!(Arc::ptr_eq(&original, &s.doc().unwrap().doc));
}

#[test]
fn nested_group_links_to_its_own_mask_inside_clipped_content() {
    let (mut s, inner, mask, _) = clipped_drawing(SLOTTED);
    let outer_mask = s.execute("path.create", &json!({"d":"M30 30L100 30L100 65L30 65Z"})).unwrap()["id"].clone();
    s.execute("select.set", &json!({"ids":[inner,outer_mask]})).unwrap();
    s.execute("object.clippingMask.make", &json!({})).unwrap();
    s.execute("select.set", &json!({"ids":[inner]})).unwrap();
    s.execute("cut.linkClippingBoundary", &json!({})).unwrap();
    let linked = s.execute("cut.inspect", &json!({})).unwrap();
    assert_eq!(linked["source"], mask);
    assert_eq!(linked["clipGroup"], inner);
    assert!(linked["bounds"]["x1"].as_f64().unwrap() > 100.0);
}

#[test]
fn bleed_reveals_exterior_art_and_round_trips_without_changing_cut_or_source() {
    use crate::cmd::production_bleed;
    use vectorcraft_doc::NodeId;
    let (mut s, _group, mask, art) = clipped_drawing(SLOTTED);
    s.execute("paint.setStroke", &json!({"ids":[art],"none":true})).unwrap();
    s.execute("cut.linkClippingBoundary", &json!({})).unwrap();
    let cut = s.execute("cut.inspect", &json!({})).unwrap();
    let source = s.doc().unwrap().doc.clone();
    let mask_id = NodeId(mask.as_u64().unwrap());
    let art_id = NodeId(art.as_u64().unwrap());
    s.execute("bleed.set", &json!({"mm":1})).unwrap();
    let small = production_bleed::prepare(&s.doc().unwrap().doc).unwrap();
    s.execute("bleed.set", &json!({"mm":3})).unwrap();
    let large = production_bleed::prepare(&s.doc().unwrap().doc).unwrap();
    assert!(large.bounds.contains_rect(small.bounds) && large.bounds.width() > small.bounds.width());
    assert_ne!(source.node(mask_id), large.document.node(mask_id));
    assert_eq!(source.node(art_id), large.document.node(art_id));
    assert!(large.uncovered.is_none());
    let native = vectorcraft_format::load(&vectorcraft_format::save_file(&s.doc().unwrap().doc)).unwrap();
    assert_eq!(native.layers, source.layers);
    let mut reopened = Session::new();
    reopened.add_document(native, None);
    assert_eq!(cut, reopened.execute("cut.inspect", &json!({})).unwrap());
    assert_eq!(production_bleed::prepare(&reopened.doc().unwrap().doc).unwrap().bounds, large.bounds);
    reopened.execute("path.moveAnchor", &json!({"id":mask,"anchor":5,"x":150,"y":18})).unwrap();
    assert_ne!(production_bleed::prepare(&reopened.doc().unwrap().doc).unwrap().document.node(mask_id), large.document.node(mask_id));
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(production_bleed::prepare(&s.doc().unwrap().doc).unwrap().bounds, small.bounds);
    s.execute("bleed.set", &json!({"mm":0})).unwrap();
    assert_eq!(s.doc().unwrap().doc.extra["vividCut"], source.extra["vividCut"]);
}

#[test]
fn incomplete_or_unsupported_bleed_preserves_existing_pdf_and_native_artwork() {
    use crate::cmd::production_bleed;
    let (mut s, group, _, art) = clipped_drawing(SLOTTED);
    s.execute("paint.setStroke", &json!({"ids":[art],"none":true})).unwrap();
    s.execute("cut.linkClippingBoundary", &json!({})).unwrap();
    s.execute("bleed.set", &json!({"mm":1})).unwrap();
    s.execute("object.move", &json!({"ids":[art],"dx":35,"dy":0})).unwrap();
    let native = s.doc().unwrap().doc.clone();
    let proof = production_bleed::prepare(&native).unwrap();
    assert!(proof.uncovered.is_some_and(|b| b.x1 < proof.bounds.x1));
    let tmp = vectorcraft_testkit::TempDir::new("bleed-coverage");
    let dest = tmp.join("print.pdf");
    std::fs::write(&dest, b"previous proof").unwrap();
    assert!(s.execute("bleed.export", &json!({"path":dest})).is_err());
    assert_eq!(std::fs::read(&dest).unwrap(), b"previous proof");
    assert!(Arc::ptr_eq(&native, &s.doc().unwrap().doc));
    s.execute("bleed.set", &json!({"mm":100})).unwrap();
    assert!(production_bleed::prepare(&s.doc().unwrap().doc).is_err());
    s.execute("select.set", &json!({"ids":[group]})).unwrap();
    s.execute("object.clippingMask.release", &json!({})).unwrap();
    assert!(s.execute("bleed.inspect", &json!({})).is_err());
    s.execute("edit.undo", &json!({})).unwrap();
    s.execute("edit.undo", &json!({})).unwrap();
    s.execute("paint.setStroke", &json!({"ids":[art],"color":"#FF0000","width":2})).unwrap();
    assert!(production_bleed::pdf(&s.doc().unwrap().doc).is_err());
}

#[test]
fn nested_copies_reflow_without_replacing_the_source_and_restore_on_undo_and_reopen() {
    use crate::cmd::production_nest as nest;
    use vectorcraft_doc::Unit;
    let (mut s, group, mask, art) = clipped_drawing(SLOTTED);
    s.execute("paint.setStroke", &json!({"ids":[art],"none":true})).unwrap();
    s.execute("cut.linkClippingBoundary", &json!({})).unwrap();
    s.execute("bleed.set", &json!({"mm":3})).unwrap();
    let layers = s.doc().unwrap().doc.layers.clone();
    s.execute("nest.set", &json!({"widthMm":170,"heightMm":105,"spacingMm":3,"marginMm":5,"quantity":8})).unwrap();
    let original = s.doc().unwrap().doc.clone();
    assert_eq!(layers, original.layers);
    let before = nest::layout(&original).unwrap();
    let pt = Unit::Millimeters.points();
    let mut checked_gap = false;
    for (i, placed) in before.copies.iter().enumerate() {
        let b = placed.bounds;
        assert!(b.x0 >= 5. * pt - 1e-8 && b.y0 >= 5. * pt - 1e-8 && 170. * pt - b.x1 >= 5. * pt - 1e-8 && 105. * pt - b.y1 >= 5. * pt - 1e-8);
        for previous in &before.copies[..i] {
            let p = previous.bounds;
            let gap = (b.x0 - p.x1).max(p.x0 - b.x1).max(b.y0 - p.y1).max(p.y0 - b.y1);
            assert!(gap >= 3. * pt - 1e-8);
            checked_gap = true;
        }
    }
    assert!(checked_gap && before.copies.len() < 8);
    s.execute("select.anchors", &json!({"id":mask,"anchors":[[0,5],[0,6]]})).unwrap();
    s.execute("path.moveAnchors", &json!({"dx":-32,"dy":0})).unwrap();
    let after = s.execute("nest.inspect", &json!({})).unwrap();
    assert!(after["placed"].as_u64().unwrap() > before.copies.len() as u64);
    assert_eq!(after["settings"]["source"], mask);
    assert_eq!(after["settings"]["group"], group);
    assert_eq!(after["placements"][0]["copy"], before.copies[0].copy);
    // A worker holding the old immutable snapshot still resolves exactly its old geometry.
    assert_eq!(before.report(), nest::layout(&original).unwrap().report());
    let mut reopened = Session::new();
    reopened.add_document(vectorcraft_format::load(&vectorcraft_format::save_file(&s.doc().unwrap().doc)).unwrap(), None);
    assert_eq!(after, reopened.execute("nest.inspect", &json!({})).unwrap());
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(before.report(), s.execute("nest.inspect", &json!({})).unwrap());
    let token = cancel::CancelToken::new();
    let stop = token.clone();
    let sink = std::rc::Rc::new(move |_, _, _: &str| stop.cancel());
    assert!(cancel::scope(&token, Some(sink), || nest::layout(&original)).is_err());
    assert_eq!(before.report(), s.execute("nest.inspect", &json!({})).unwrap());
    s.execute("nest.set", &json!({"marginMm":100})).unwrap();
    let empty = s.execute("nest.inspect", &json!({})).unwrap();
    assert_eq!(empty["placed"], 0);
    assert_eq!(empty["unplaced"], 8);
    assert!(s.execute("nest.set", &json!({"spacingMm":-1})).is_err());
    assert_eq!(empty, s.execute("nest.inspect", &json!({})).unwrap());
    s.execute("cut.unlink", &json!({})).unwrap();
    assert!(s.execute("nest.inspect", &json!({})).is_err());
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(empty, s.execute("nest.inspect", &json!({})).unwrap());
}

#[test]
fn full_sheet_pdf_places_one_cut_per_copy_and_preserves_destination_on_incomplete_layout() {
    use crate::cmd::production_nest;
    use vectorcraft_color::Paint;
    use vectorcraft_doc::Unit;
    let input = include_bytes!("../../../../docs/vivid/media/m6-nested-sheet.vivid");
    let mut session = Session::new();
    session.add_document(vectorcraft_format::load(input).unwrap(), None);
    let source = session.doc().unwrap().doc.clone();
    let layout = production_nest::layout(&source).unwrap();
    let trim = production_cut::resolve(&source).unwrap().bounds;
    let dir = vectorcraft_testkit::TempDir::new("vivid-sheet-pdf");
    let path = dir.join("sheet.pdf");
    let args = json!({"path":path});
    session.execute("nest.export", &args).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let pdf = vectorcraft_pdf::import(&bytes).unwrap();
    assert_eq!(pdf.artboards.len(), 1);
    let point = Unit::Millimeters.points();
    assert!((pdf.artboards[0].rect.width() - layout.sheet.stock.width_mm * point).abs() < 0.01);
    assert!((pdf.artboards[0].rect.height() - layout.sheet.stock.height_mm * point).abs() < 0.01);
    let mut cuts = Vec::new();
    pdf.walk(|n| {
        if matches!(n.appearance.stroke_paint(),Paint::Solid{swatch:Some(name),..} if name==production_cut::INK) {
            cuts.push(n.geometric_bounds().unwrap());
        }
    });
    assert_eq!(cuts.len(), layout.copies.len());
    for p in &layout.copies {
        let x = p.bounds.x0 + trim.x0 - layout.source_bounds.x0;
        let y = p.bounds.y0 + trim.y0 - layout.source_bounds.y0;
        assert!(cuts.iter().any(|b| (b.x0 - x).abs() < 0.02
            && (b.y0 - y).abs() < 0.02
            && (b.width() - trim.width()).abs() < 0.02
            && (b.height() - trim.height()).abs() < 0.02));
    }
    assert!(Arc::ptr_eq(&source, &session.doc().unwrap().doc));
    session.execute("nest.set", &json!({"marginMm":100})).unwrap();
    assert!(session.execute("nest.export", &args).unwrap_err().to_string().contains("do not fit"));
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn vector_continuation_keeps_the_trim_and_recomputes_from_the_current_field() {
    use crate::cmd::production_bleed;
    use vectorcraft_doc::NodeId;

    let (mut s, field) = drawing(SLOTTED);
    s.execute("paint.setStroke", &json!({"ids":[field],"none":true})).unwrap();
    s.execute("paint.setFill", &json!({"ids":[field],"color":"#132d61"})).unwrap();
    let stripe = s.execute("path.create", &json!({"d":"M4 32L175 42L175 48L4 38Z"})).unwrap()["id"].clone();
    s.execute("paint.setStroke", &json!({"ids":[stripe],"none":true})).unwrap();
    let mask = s.execute("path.create", &json!({"d":SLOTTED})).unwrap()["id"].clone();
    s.execute("select.set", &json!({"ids":[field,stripe,mask]})).unwrap();
    s.execute("object.clippingMask.make", &json!({})).unwrap();
    s.execute("cut.linkClippingBoundary", &json!({})).unwrap();
    let original = s.doc().unwrap().doc.clone();
    let plate = s.execute("cut.inspect", &json!({})).unwrap();

    s.execute("bleed.set", &json!({"mm":3})).unwrap();
    assert!(production_bleed::prepare(&s.doc().unwrap().doc).unwrap().uncovered.is_some());
    s.execute("bleed.set", &json!({"mm":3,"method":"vectorContinuation"})).unwrap();
    let persisted = vectorcraft_format::load(&vectorcraft_format::save_file(&s.doc().unwrap().doc)).unwrap();
    let proof = production_bleed::prepare(&persisted).unwrap();
    assert!(proof.uncovered.is_none());
    assert_eq!(persisted.layers, original.layers);
    assert_eq!(proof.document.node(NodeId(stripe.as_u64().unwrap())), original.node(NodeId(stripe.as_u64().unwrap())));
    assert_eq!(s.execute("cut.inspect", &json!({})).unwrap(), plate);
    s.execute("bleed.set", &json!({"mm":1})).unwrap();
    assert_eq!(s.execute("bleed.inspect", &json!({})).unwrap()["method"], "vectorContinuation");
    s.execute("object.move", &json!({"ids":[field],"dx":3,"dy":0})).unwrap();
    assert!(production_bleed::prepare(&s.doc().unwrap().doc).is_err());
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(production_bleed::prepare(&s.doc().unwrap().doc).unwrap().uncovered.is_none());
    s.execute("bleed.set", &json!({"mm":0,"method":"reveal"})).unwrap();
    assert_eq!(s.doc().unwrap().doc.extra["vividCut"], original.extra["vividCut"]);
}

#[test]
fn mixed_sheet_resolves_two_independent_masks_and_restores_the_single_sheet() {
    use crate::cmd::production_nest as nest;
    let (mut s, first, _, field) = clipped_drawing(SLOTTED);
    s.execute("paint.setStroke", &json!({"ids":[field],"none":true})).unwrap();
    s.execute("cut.linkClippingBoundary", &json!({})).unwrap();
    s.execute("bleed.set", &json!({"mm":3})).unwrap();
    s.execute("nest.set", &json!({"quantity":2})).unwrap();
    let legacy = s.doc().unwrap().doc.extra["vividNest"].clone();
    let art = s.execute("path.create", &json!({"d":"M4 4L175 4L175 104L4 104Z"})).unwrap()["id"].clone();
    s.execute("paint.setStroke", &json!({"ids":[art],"none":true})).unwrap();
    let mask = s.execute("path.create", &json!({"d":"M25 20L110 25L70 79Z"})).unwrap()["id"].clone();
    s.execute("select.set", &json!({"ids":[art,mask]})).unwrap();
    let second = s.execute("object.clippingMask.make", &json!({})).unwrap()["id"].clone();
    s.execute("nest.set", &json!({"secondPanel":{"group":second,"bleedMm":2}})).unwrap();
    let original = s.doc().unwrap().doc.clone();
    let sheet = nest::layout(&original).unwrap();
    assert_eq!(sheet.copies.iter().map(|p| json!(p.group)).collect::<Vec<_>>(), [first.clone(), first, second.clone()]);
    let mut new = Session::new();
    new.add_document(vectorcraft_format::load(&vectorcraft_format::save_file(&original)).unwrap(), None);
    assert_eq!(sheet.report(), new.execute("nest.inspect", &json!({})).unwrap());
    new.execute("path.moveAnchor", &json!({"id":mask,"anchor":1,"x":118,"y":24})).unwrap();
    let edited = nest::layout(&new.doc().unwrap().doc).unwrap();
    assert_eq!(sheet.copies[0].bounds, edited.copies[0].bounds);
    assert_eq!(sheet.copies[1].bounds, edited.copies[1].bounds);
    assert_ne!(sheet.copies[2].bounds, edited.copies[2].bounds);
    new.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(sheet.report(), new.execute("nest.inspect", &json!({})).unwrap());
    let dir = vectorcraft_testkit::TempDir::new("vivid-mixed-sheet");
    let output = dir.join("sheet.pdf");
    new.execute("nest.export", &json!({"path":output})).unwrap();
    let bytes = std::fs::read(&output).unwrap();
    new.execute("object.move", &json!({"ids":[art],"dx":160,"dy":0})).unwrap();
    let err = new.execute("nest.export", &json!({"path":output})).unwrap_err().to_string();
    assert!(err.contains(&format!("Panel #{second}")) && err.contains("cover"), "{err}");
    assert_eq!(std::fs::read(output).unwrap(), bytes);
    new.execute("nest.set", &json!({"secondPanel":null})).unwrap();
    assert_eq!(new.doc().unwrap().doc.extra["vividNest"], legacy);
}

#[test]
fn linked_nested_sheet_fits_complementary_panel_contours_and_reopens() {
    let (mut s, _, _, field) = clipped_drawing("M20 20H100L20 100Z");
    s.execute("paint.setStroke", &json!({"ids":[field],"none":true})).unwrap();
    s.execute("cut.linkClippingBoundary", &json!({})).unwrap();
    s.execute("nest.set", &json!({"quantity":1,"widthMm":33,"heightMm":33,"marginMm":1,"spacingMm":1})).unwrap();
    let art = s.execute("path.create", &json!({"d":"M5 5H150V110H5Z"})).unwrap()["id"].clone();
    s.execute("paint.setStroke", &json!({"ids":[art],"none":true})).unwrap();
    let mask = s.execute("path.create", &json!({"d":"M100 20V100H20Z"})).unwrap()["id"].clone();
    let group = s.execute("object.clippingMask.make", &json!({"ids":[art,mask]})).unwrap()["id"].clone();
    s.execute("nest.set", &json!({"secondPanel":{"group":group}})).unwrap();
    let report = s.execute("nest.inspect", &json!({})).unwrap();
    assert_eq!(report["unplaced"], 0);
    let a = &report["placements"][0]["bounds"];
    let b = &report["placements"][1]["bounds"];
    assert!(b["x0"].as_f64().unwrap() < a["x1"].as_f64().unwrap());
    assert!(b["y0"].as_f64().unwrap() < a["y1"].as_f64().unwrap());
    let saved = vectorcraft_format::save_file(&s.doc().unwrap().doc);
    let mut reopened = Session::new();
    reopened.add_document(vectorcraft_format::load(&saved).unwrap(), None);
    assert_eq!(reopened.execute("nest.inspect", &json!({})).unwrap(), report);
}

#[test]
fn prepared_output_places_live_groups_only_in_nest_and_preserves_design_on_undo() {
    use crate::cmd::production_nest::prepared::{self, Stage};
    let (mut s, group, frame, _) = clipped_drawing("M18 18H100V90H18Z");
    let cut = s.execute("path.create", &json!({"d":"M22 22H96V86H22Z"})).unwrap()["id"].as_u64().unwrap();
    use vectorcraft_doc::NodeId;
    s.edit("Prepare spot cut", |doc, _| {
        let (swatch, stroke) = crate::cmd::production_cut::cut_ink();
        doc.swatches.push(swatch);
        let n = doc.remove(NodeId(cut))?;
        let mut n = (*n).clone();
        *n.appearance = stroke;
        doc.insert(Some(NodeId(group.as_u64().unwrap())), usize::MAX, n)?;
        Ok(())
    })
    .unwrap();
    let id = NodeId(cut);
    let original = s.doc().unwrap().doc.clone();
    let board = original.artboards[0].id;
    s.execute(
        "nest.setPlacements",
        &json!({"version":1,"artboard":board,"widthMm":200,"heightMm":100,"pieces":[{"group":group,"frame":frame,"cuts":[cut],"at":[150,75]}]}),
    )
    .unwrap();
    let doc = s.doc().unwrap().doc.clone();
    assert_eq!(original.layers, doc.layers);
    let cut_view = prepared::drawing(&doc, Stage::Cut).unwrap();
    let bleed = prepared::drawing(&doc, Stage::Bleed).unwrap();
    let nest = prepared::drawing(&doc, Stage::Nest).unwrap();
    assert_eq!(cut_view.node(id), doc.node(id));
    assert!(bleed.node(id).is_none());
    assert_ne!(nest.node(id), doc.node(id));
    assert_ne!(nest.artboards[0].rect, doc.artboards[0].rect);
    let reopened = vectorcraft_format::load(&vectorcraft_format::save_file(&doc)).unwrap();
    assert_eq!(prepared::drawing(&reopened, Stage::Nest).unwrap().layers, nest.layers);
    s.execute("path.moveAnchor", &json!({"id":cut,"anchor":0,"x":25,"y":25})).unwrap();
    assert_ne!(prepared::drawing(&s.doc().unwrap().doc, Stage::Nest).unwrap().node(id), nest.node(id));
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(prepared::drawing(&s.doc().unwrap().doc, Stage::Nest).unwrap().layers, nest.layers);
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(!prepared::present(&s.doc().unwrap().doc));
}

fn print_piece() -> (Session, Value, vectorcraft_doc::NodeId) {
    use vectorcraft_doc::{Node, NodeId};
    use vectorcraft_geom::{Rect, shapes};
    let (mut s, group, _, _) = clipped_drawing("M2 2H170V100H2Z");
    let gid = NodeId(group.as_u64().unwrap());
    let hole = s
        .edit("Prepare cut paths", |doc, _| {
            let (ink, stroke) = production_cut::cut_ink();
            doc.swatches.push(ink);
            let mut ids = Vec::new();
            for rect in [Rect::new(20., 20., 120., 65.), Rect::new(45., 35., 59., 50.)] {
                let id = doc.alloc_id();
                ids.push(id);
                doc.insert(Some(gid), usize::MAX, Node::path(id, shapes::rectangle(rect), stroke.clone()))?;
            }
            Ok(ids[1])
        })
        .unwrap();
    s.execute("cut.preparePieces", &json!({"groups":[group]})).unwrap();
    (s, group, hole)
}

#[test]
fn output_combines_print_and_cut_in_place_until_a_sheet_is_created() {
    use crate::cmd::production_nest::prepared::{self, Stage};
    let (mut s, group, hole) = print_piece();
    s.execute("bleed.setPieces", &json!({"groups":[group],"method":"solid","mm":2,"color":"#00ffff"})).unwrap();
    let source = s.doc().unwrap().doc.clone();
    let recipe = prepared::recipe(&source).unwrap();
    let proof = prepared::output_drawing(&source, &recipe).unwrap();
    assert_eq!(proof.artboards, source.artboards);
    assert!(proof.node(hole).is_some());
    assert_ne!(proof.layers, prepared::drawing(&source, Stage::Cut).unwrap().layers);
    assert!(prepared::drawing(&source, Stage::Nest).is_err());
    assert_eq!(
        prepared::tools::silhouettes(&source, &recipe, Stage::Nest).unwrap(),
        prepared::tools::silhouettes(&source, &recipe, Stage::Bleed).unwrap()
    );
    s.execute("nest.repack", &json!({"groups":[group],"widthMm":150,"marginMm":3,"gapMm":4,"copies":2,"quarterTurns":false})).unwrap();
    let nested = &s.doc().unwrap().doc;
    let recipe = prepared::recipe(nested).unwrap();
    let sheet = prepared::output_drawing(nested, &recipe).unwrap();
    assert_eq!(sheet.layers, prepared::drawing(nested, Stage::Nest).unwrap().layers);
    assert_eq!(prepared::tools::silhouettes(nested, &recipe, Stage::Nest).unwrap().len(), 2);
    assert_ne!(sheet.artboards[0].rect, proof.artboards[0].rect);
    s.execute("nest.remove", &json!({})).unwrap();
    let restored = &s.doc().unwrap().doc;
    assert_eq!(prepared::output_drawing(restored, &prepared::recipe(restored).unwrap()).unwrap().layers, proof.layers);
}

#[test]
fn proof_layers_preserve_nested_positions_and_the_export_drawing() {
    use crate::cmd::production_nest::prepared::{self, ProofLayers, Stage};
    let (mut s, group, _) = print_piece();
    s.execute("bleed.setPieces", &json!({"groups":[group],"method":"solid","mm":2,"color":"#00ffff"})).unwrap();
    s.execute("nest.repack", &json!({"groups":[group],"widthMm":150,"marginMm":3,"gapMm":4,"copies":2,"quarterTurns":false})).unwrap();
    let doc = &s.doc().unwrap().doc;
    let recipe = prepared::recipe(doc).unwrap();
    let full = prepared::drawing(doc, Stage::Nest).unwrap();
    let cut = prepared::output_preview(doc, &recipe, ProofLayers { artwork: false, ..ProofLayers::ALL }).unwrap();
    let face = prepared::output_preview(doc, &recipe, ProofLayers { cuts: false, bleed: false, artwork: true }).unwrap();
    let print = prepared::output_preview(doc, &recipe, ProofLayers { cuts: false, ..ProofLayers::ALL }).unwrap();
    assert_eq!(cut.artboards, full.artboards);
    let pieces = |d: &vectorcraft_doc::Document| d.layers[0].children().unwrap().to_vec();
    let cuts = pieces(&cut);
    let faces = pieces(&face);
    let prints = pieces(&print);
    assert_eq!((cuts.len(), faces.len(), prints.len()), (2, 2, 2));
    for ((cut, face), print) in cuts.iter().zip(&faces).zip(&prints) {
        assert!(cut.children().unwrap().iter().all(|n| n.path_data().is_some() && !n.appearance.has_visible_fill()));
        let trim = face.geometric_bounds().unwrap();
        let bleed = print.geometric_bounds().unwrap();
        assert!(bleed.contains_rect(trim) && bleed.width() > trim.width());
        assert!(trim.center().distance(cut.geometric_bounds().unwrap().center()) < 0.01);
    }
    assert_eq!(prepared::drawing(doc, Stage::Nest).unwrap().layers, full.layers);
}

#[test]
fn piece_tools_keep_design_and_holes_and_reject_a_roll_that_cannot_fit() {
    use crate::cmd::production_nest::prepared::{self, Stage};
    let (mut s, group, hole) = print_piece();
    let initial = s.doc().unwrap().doc.clone();
    s.execute("cut.setPieces", &json!({"groups":[group],"enabled":true,"holes":false,"ink":"Blade","offsetMm":0.3})).unwrap();
    let cut = prepared::drawing(&s.doc().unwrap().doc, Stage::Cut).unwrap();
    assert!(cut.node(hole).is_none());
    assert!(cut.swatches.iter().any(|s| s.name == "Blade" && s.spot));
    s.execute("bleed.setPieces", &json!({"groups":[group],"method":"solid","mm":2,"color":"#00ffff"})).unwrap();
    let mut stock = json!({"groups":[group],"widthMm":26,"marginMm":1,"gapMm":1,"copies":2,"quarterTurns":false});
    let before = s.doc().unwrap().doc.clone();
    assert!(s.execute("nest.repack", &stock).is_err());
    assert!(Arc::ptr_eq(&before, &s.doc().unwrap().doc));
    stock["quarterTurns"] = true.into();
    s.execute("nest.repack", &stock).unwrap();
    let small = s.execute("nest.inspect", &json!({})).unwrap();
    assert_eq!(small["placed"], 2);
    assert!(small["placements"].as_array().unwrap().iter().all(|p| p["degrees"].as_u64().unwrap() % 180 == 90));
    stock["gapMm"] = 9.into();
    s.execute("nest.repack", &stock).unwrap();
    let large = s.execute("nest.inspect", &json!({})).unwrap();
    assert!(large["heightMm"].as_f64().unwrap() > small["heightMm"].as_f64().unwrap());
    let doc = &s.doc().unwrap().doc;
    assert_eq!(doc.layers, initial.layers);
    assert_eq!(doc.artboards, initial.artboards);
    let saved = vectorcraft_format::load(&vectorcraft_format::save_file(doc)).unwrap();
    assert_eq!(prepared::inspect(&saved).unwrap(), large);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(s.execute("nest.inspect", &json!({})).unwrap(), small);
}
#[test]
fn mirrored_bleed_stays_outside_the_printed_face_and_stale_settings_are_rejected() {
    use crate::cmd::production_nest::prepared::{self, Stage, tools};
    let (mut s, group, _) = print_piece();
    let snapshots = s.doc().unwrap().doc.clone();
    let args = json!({"groups":[group],"method":"mirror","mm":2,"color":"#ffffff"});
    let planned = tools::plan(&snapshots, &args, Stage::Bleed).unwrap();
    s.execute("bleed.setPieces", &args).unwrap();
    assert!(planned.commit(&mut s).is_err());
    let proof = prepared::drawing(&s.doc().unwrap().doc, Stage::Bleed).unwrap();
    assert!(!proof.symbols.is_empty());
    let mut render = vectorcraft_render::Renderer::new();
    let interior = vectorcraft_geom::Rect::new(25., 25., 116., 60.);
    assert_eq!(
        render.render_region(&proof, interior, 1., false).pixels,
        render.render_region(&prepared::drawing(&snapshots, Stage::Bleed).unwrap(), interior, 1., false).pixels
    );
    assert!(prepared::pdf(&s.doc().unwrap().doc, Stage::Bleed).unwrap().starts_with(b"%PDF"));
    let before = s.doc().unwrap().doc.clone();
    assert!(s.execute("bleed.setPieces", &json!({"groups":[group],"method":"auto","mm":10,"color":"#000000"})).is_err());
    assert!(Arc::ptr_eq(&s.doc().unwrap().doc, &before));
}

#[test]
fn output_recolour_changes_the_source_and_copies_preserving_cut_and_undo() {
    use crate::cmd::production_nest::prepared::{self, Stage};
    use vectorcraft_doc::NodeId;
    let (mut s, group, hole) = print_piece();
    let setup = s.doc().unwrap().doc.clone();
    let p = &prepared::recipe(&setup).unwrap().pieces[0];
    let art = setup.node(p.group).unwrap().children().unwrap().iter().find(|n| n.id != p.frame && !p.cuts.contains(&n.id)).unwrap().id;
    s.execute("paint.setFill", &json!({"ids":[art],"color":"#25CC27"})).unwrap();
    s.execute("bleed.setPieces", &json!({"groups":[group],"method":"solid","mm":2,"color":"#00ffff"})).unwrap();
    s.execute("nest.repack", &json!({"groups":[group],"widthMm":150,"marginMm":3,"gapMm":4,"copies":2,"quarterTurns":false})).unwrap();
    let other = s.execute("shape.rectangle", &json!({"x":220,"y":20,"width":10,"height":10})).unwrap()["id"].as_u64().unwrap();
    s.execute("paint.setFill", &json!({"ids":[other],"color":"#25CC27"})).unwrap();
    let initial = s.doc().unwrap().doc.clone();
    let old_sheet = prepared::drawing(&initial, Stage::Nest).unwrap();
    let palette = s.execute("output.colors", &json!({"groups":[group]})).unwrap();
    let source =
        palette["colors"].as_array().unwrap().iter().find(|row| row["hex"].as_str().unwrap().eq_ignore_ascii_case("#25cc27")).unwrap()["key"].clone();
    assert!(!palette["colors"].to_string().contains("CutContour"));
    s.execute("output.replaceColor", &json!({"groups":[group],"from":source,"to":"#CC2932"})).unwrap();
    let doc = s.doc().unwrap().doc.clone();
    assert_ne!(doc.node(art).unwrap().appearance, initial.node(art).unwrap().appearance);
    assert_eq!(doc.node(hole), initial.node(hole));
    assert_eq!(doc.node(NodeId(other)), initial.node(NodeId(other)));
    assert_eq!(doc.artboards, initial.artboards);
    let sheet = prepared::drawing(&doc, Stage::Nest).unwrap();
    let groups = |d: &vectorcraft_doc::Document| d.layers[0].children().unwrap().clone();
    let a = groups(&old_sheet);
    let b = groups(&sheet);
    assert_eq!(a.len(), 2);
    assert!(a.iter().zip(&b).all(|(a, b)| a != b));
    assert_eq!(prepared::inspect(&initial).unwrap(), prepared::inspect(&doc).unwrap());
    let reopened = vectorcraft_format::load(&vectorcraft_format::save_file(&doc)).unwrap();
    assert_eq!(prepared::drawing(&reopened, Stage::Nest).unwrap().layers, sheet.layers);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(s.doc().unwrap().doc.layers, initial.layers);
}

#[test]
fn output_pixel_replacement_keeps_unselected_shared_images_and_cmyk_samples() {
    use vectorcraft_doc::{Document, ImageBlob, ImageObject, Node, NodeKind};
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let (selected, other, key) = s
        .edit("Place shared pixels", |doc, _| {
            let inks = vectorcraft_doc::cmyk::Inks::new(2, 1, vec![123, 0, 52, 73, 0, 77, 0, 9]).unwrap();
            let blob = ImageBlob::cmyk_tiff_at(&inks, Some((165., 165.))).unwrap();
            let key = blob.content_key();
            doc.images.insert(key.clone(), blob);
            let insert = |doc: &mut Document| {
                let n = Node::new(
                    doc.alloc_id(),
                    NodeKind::Image(Box::new(ImageObject {
                        key: key.clone(),
                        width: 2,
                        height: 1,
                        xf: vectorcraft_geom::Affine::IDENTITY,
                        link: None,
                        placement: Default::default(),
                        pixels: None,
                    })),
                );
                doc.insert(Some(doc.layers[0].id), usize::MAX, n)
            };
            Ok((insert(doc)?, insert(doc)?, key))
        })
        .unwrap();
    let p = s.execute("output.colors", &json!({"groups":[selected],"pixels":true})).unwrap();
    let rows = p["colors"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    s.execute("output.replaceColor", &json!({"groups":[selected],"pixels":true,"from":rows[1]["key"],"to":"#0000FF"})).unwrap();
    let doc = &s.doc().unwrap().doc;
    let get = |id| match &doc.node(id).unwrap().kind {
        NodeKind::Image(im) => Some(&im.key),
        _ => None,
    };
    assert_eq!(get(other), Some(&key));
    let selected_key = get(selected).unwrap();
    assert_ne!(selected_key, &key);
    let new = &doc.images[selected_key];
    let old = &doc.images[&key];
    assert_eq!(new.cmyk().unwrap().data[4..], old.cmyk().unwrap().data[4..]);
    assert_ne!(new.cmyk().unwrap().data[..4], old.cmyk().unwrap().data[..4]);
    assert_eq!(vectorcraft_doc::ppi::resolution(&new.bytes), vectorcraft_doc::ppi::resolution(&old.bytes));
}

#[test]
fn cutter_nested_preview_has_a_hole_per_copy_and_preserves_the_design() {
    let (mut s, group, _) = print_piece();
    s.execute("bleed.setPieces", &json!({"groups":[group],"method":"solid","mm":2,"color":"#00ffff"})).unwrap();
    s.execute("nest.repack", &json!({"groups":[group],"widthMm":150,"marginMm":3,"gapMm":4,"copies":2,"quarterTurns":true})).unwrap();
    let original = s.doc().unwrap().doc.clone();
    let report = s.execute("cutter.prepare", &json!({})).unwrap();
    let paths = report["paths"].as_array().unwrap();
    assert_eq!(paths.len(), 4);
    assert!(paths.iter().all(|p| p.as_array().unwrap().first() == p.as_array().unwrap().last()));
    assert!(s.execute("cutter.prepare", &json!({"settings":{"widthMm":80}})).is_err());
    assert!(Arc::ptr_eq(&original, &s.doc().unwrap().doc));
}

#[test]
fn cutter_deduplicates_reversed_and_rotated_paths_after_device_rounding() {
    let (mut s, first) = drawing("M10 10L90 10L50 50Z");
    let second = s.execute("path.create", &json!({"d":"M50 50L90 10L10 10Z"})).unwrap()["id"].clone();
    s.execute("select.set", &json!({"ids":[first,second]})).unwrap();
    let report = s.execute("cutter.prepare", &json!({"settings":{"source":"selectedArtwork","passes":2,"rotation":90,"mirror":true}})).unwrap();
    assert_eq!(report["duplicatesRemoved"], 1);
    assert_eq!(report["paths"][0], report["paths"][1]);
    let size = report["dimensionsMm"].as_array().unwrap();
    assert!(size[0].as_f64().unwrap() < size[1].as_f64().unwrap());
}

#[test]
fn cutter_scales_and_reflects_final_vertices_about_the_piece_before_placement() {
    use crate::cmd::cutter::{Settings, Source, prepare};
    let (s, _) = drawing("M0 0L7 19L30 11");
    let ids = &s.doc().unwrap().selection.objects;
    let doc = &s.doc().unwrap().doc;
    let mut settings = Settings { source: Source::SelectedArtwork, optimise: false, ..Settings::default() };
    let original = prepare(doc, ids, &settings).unwrap();
    settings.scale_percent = 200.;
    settings.mirror_vertical = true;
    settings.y_mm = 5.;
    let reflected = prepare(doc, ids, &settings).unwrap();
    let max_y = original.job.paths()[0].iter().map(|p| p.1).max().unwrap();
    let mut expected: Vec<_> = original.job.paths()[0].iter().map(|&(x, y)| (2 * x, 2 * (max_y - y) + 200)).collect();
    let mut actual = reflected.job.paths()[0].clone();
    expected.sort();
    actual.sort();
    assert_eq!(actual.len(), expected.len());
    for ((x, y), (a, b)) in actual.iter().zip(expected) {
        assert!((x - a).abs() <= 1 && (y - b).abs() <= 2);
    }
    settings.width_mm = original.dimensions[0] * 1.5;
    assert!(prepare(doc, ids, &settings).is_err());
}

#[test]
fn cutter_preserves_open_geometry_under_a_painted_clipping_mask() {
    let (mut s, line) = drawing("M0 20Q50 70 100 20");
    let mask = s.execute("path.create", &json!({"d":"M10 10H90V70H10Z"})).unwrap()["id"].clone();
    s.execute("select.set", &json!({"ids":[line,mask]})).unwrap();
    let group = s.execute("object.clippingMask.make", &json!({})).unwrap()["id"].clone();
    s.execute("select.set", &json!({"ids":[group]})).unwrap();
    let report = s.execute("cutter.prepare", &json!({"settings":{"source":"selectedArtwork","toleranceMm":0.05}})).unwrap();
    let paths = report["paths"].as_array().unwrap();
    assert_eq!(paths.len(), 1);
    let curve = paths[0].as_array().unwrap();
    assert!(curve.len() > 3);
    assert_ne!(curve.first(), curve.last());
}

#[test]
fn cutter_layer_outlines_text_and_curves_without_changing_live_type() {
    use crate::cmd::cutter::{Settings, Source, prepare};
    let (mut s, _) = drawing("M5 80L30 68Q34 67 39 73L78 88C85 90 89 86 97 79L80 95L11 88Z");
    s.execute("shape.ellipse", &json!({"x":20,"y":20,"width":24,"height":12})).unwrap();
    s.execute("text.create", &json!({"x":50,"y":48,"text":"O"})).unwrap();
    let original = s.doc().unwrap().doc.clone();
    let settings = Settings { source: Source::Layer, layer: Some(original.layers[0].id), ..Settings::default() };
    let plan = prepare(&original, &[], &settings).unwrap();
    assert!(plan.job.paths().len() >= 4);
    assert!(plan.job.paths().iter().all(|path| path.first() == path.last()));
    assert!(plan.warnings.iter().any(|w| w.contains("glyph outlines")));
    assert!(Arc::ptr_eq(&original, &s.doc().unwrap().doc));
}

#[test]
fn cutter_keeps_hidden_ancestor_hidden_and_reads_only_explicit_spot_contours() {
    use crate::cmd::cutter::{Settings, Source, prepare};
    let (s, _, _) = print_piece();
    let mut doc = (*s.doc().unwrap().doc).clone();
    doc.extra.clear();
    let plan = prepare(&doc, &[], &Settings::default()).unwrap();
    assert_eq!(plan.job.paths().len(), 2);
    let mut contours = Vec::new();
    doc.walk(|node| {
        if node.appearance.stroke().is_some() {
            contours.push(node.id);
        }
    });
    Arc::make_mut(&mut doc.layers[0]).visible = false;
    assert!(prepare(&doc, &contours, &Settings { source: Source::SelectedArtwork, ..Settings::default() }).is_err());
}

#[test]
fn cutter_orients_an_asymmetric_open_line_from_the_material_origin() {
    use crate::cmd::cutter::{Settings, Source, prepare};
    let (s, id) = drawing("M0 0L72 0L72 36");
    let doc = &s.doc().unwrap().doc;
    let ids = [vectorcraft_doc::NodeId(id.as_u64().unwrap())];
    let settings = Settings { source: Source::SelectedArtwork, margin_mm: 1., x_mm: 2., y_mm: 4., optimise: false, ..Settings::default() };
    let line = prepare(doc, &ids, &settings).unwrap();
    // 72 pt = 25.4 mm, with positive feed pointing upward on the source.
    assert_eq!(line.job.paths()[0], [(120, 708), (1136, 708), (1136, 200)]);
    let mirrored = prepare(doc, &ids, &Settings { mirror: true, ..settings.clone() }).unwrap();
    assert_eq!(mirrored.job.paths()[0], [(1136, 708), (120, 708), (120, 200)]);
    let rotated = prepare(doc, &ids, &Settings { rotation: 90, ..settings }).unwrap();
    assert_eq!(rotated.job.paths()[0], [(120, 200), (120, 1216), (628, 1216)]);
}

#[test]
fn cutter_stock_uses_fresh_sheets_at_full_scale_without_repacking_print() {
    let (mut s, group, _) = print_piece();
    s.execute("bleed.setPieces", &json!({"groups":[group],"method":"solid","mm":2,"color":"#00ffff"})).unwrap();
    s.execute("nest.repack", &json!({"groups":[group],"widthMm":150,"marginMm":3,"gapMm":4,"copies":1,"quarterTurns":true})).unwrap();
    let original = s.doc().unwrap().doc.clone();
    let mut settings = json!({"nestToStock":true,"widthMm":25,"lengthMm":50,"marginMm":2,"spacingMm":3,"copies":2,"allowRotation":false});
    assert!(s.execute("cutter.prepare", &json!({"settings":settings})).is_err());
    settings["allowRotation"] = json!(true);
    let first = s.execute("cutter.prepare", &json!({"settings":settings})).unwrap();
    assert_eq!(first["stockNest"]["sheetCounts"], json!([1, 1]));
    assert_eq!(first["stockNest"]["placements"][0]["group"], group);
    assert_eq!(first["paths"].as_array().unwrap().len(), 2, "keep the internal cut with its perimeter");
    assert!(first["dimensionsMm"][0].as_f64().unwrap() < first["dimensionsMm"][1].as_f64().unwrap());
    settings["stockSheet"] = json!(2);
    let second = s.execute("cutter.prepare", &json!({"settings":settings})).unwrap();
    assert_eq!(first["paths"], second["paths"]);
    assert_ne!(first["stockNest"]["placements"][0]["copy"], second["stockNest"]["placements"][0]["copy"]);
    settings["stockSheet"] = json!(3);
    assert!(s.execute("cutter.proof", &json!({"settings":settings})).is_err());
    assert!(Arc::ptr_eq(&original, &s.doc().unwrap().doc));
}

#[test]
fn design_pieces_are_live_before_cut_and_after_partial_preparation() {
    use crate::cmd::production_nest::prepared::{self, Stage, design, tools};
    let (mut s, group, mask, art) = clipped_drawing("M10 10H70V80H10Z");
    let shape = s.execute("shape.rectangle", &json!({"x":100,"y":18,"width":50,"height":35})).unwrap()["id"].clone();
    let before = s.doc().unwrap().doc.clone();
    let rows = s.execute("output.pieces", &json!({})).unwrap();
    let ids: Vec<_> = rows["pieces"].as_array().unwrap().iter().map(|p| p["group"].clone()).collect();
    assert_eq!(ids, [group.clone(), shape.clone()]);
    assert!(!ids.contains(&mask) && !ids.contains(&art));
    let r = design::workspace(&before).unwrap();
    assert!(!r.pieces.iter().any(prepared::Piece::cuts_enabled));
    assert_eq!(tools::silhouettes(&before, &r, Stage::Nest).unwrap().len(), 2);
    assert!(!prepared::present(&before));
    assert!(Arc::ptr_eq(&before, &s.doc().unwrap().doc));
    let stock = json!({"groups":[group,shape],"widthMm":200,"marginMm":5,"endMarginMm":13,"gapMm":2,"quarterTurns":true,"copies":2});
    assert_eq!(s.execute("nest.repack", &stock).unwrap()["placed"], 4);
    let nested = s.doc().unwrap().doc.clone();
    let sheet = s.execute("nest.inspect", &json!({})).unwrap();
    let height = sheet["heightMm"].as_f64().unwrap();
    let mm = vectorcraft_doc::Unit::Millimeters.points();
    for placed in sheet["placements"].as_array().unwrap() {
        assert!(placed["bounds"]["y0"].as_f64().unwrap() >= 13. * mm - 1e-6);
        assert!(placed["bounds"]["y1"].as_f64().unwrap() <= (height - 13.) * mm + 1e-6);
    }
    assert_eq!(nested.layers, before.layers);
    assert!(prepared::drawing(&nested, Stage::Nest).is_ok());
    assert!(prepared::pdf(&nested, Stage::Cut).is_err());
    s.execute("nest.remove", &json!({})).unwrap();
    assert!(!prepared::present(&s.doc().unwrap().doc));
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(prepared::recipe(&s.doc().unwrap().doc).unwrap().has_sheet());
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(!prepared::present(&s.doc().unwrap().doc));
    s.execute("bleed.setPieces", &json!({"groups":[shape],"method":"solid","mm":2.,"color":"#ffffff"})).unwrap();
    assert_eq!(s.execute("output.pieces", &json!({})).unwrap()["pieces"].as_array().unwrap().len(), 2);
    s.execute("cut.setPieces", &json!({"groups":[group],"enabled":true,"holes":true,"offsetMm":0.,"ink":"CutContour"})).unwrap();
    let doc = &s.doc().unwrap().doc;
    let cut = prepared::drawing(doc, Stage::Cut).unwrap();
    assert_eq!(cut.layers[0].geometric_bounds(), before.node(serde_json::from_value(mask).unwrap()).unwrap().geometric_bounds());
    assert_eq!(doc.layers, before.layers);
    let reopened = vectorcraft_format::load(&vectorcraft_format::save_file(doc)).unwrap();
    assert_eq!(prepared::drawing(&reopened, Stage::Cut).unwrap().layers, cut.layers);
    s.execute("shape.rectangle", &json!({"x":170,"y":10,"width":10,"height":15})).unwrap();
    assert_eq!(s.execute("output.pieces", &json!({})).unwrap()["pieces"].as_array().unwrap().len(), 3);
}

#[test]
fn design_library_respects_layer_visibility_and_never_cuts_a_pick_box() {
    use crate::cmd::production_nest::prepared::{self, Stage, design};
    let (mut s, open) = drawing("M10 20L50 60L80 20");
    let original = s.doc().unwrap().doc.clone();
    let r = design::workspace(&original).unwrap();
    assert_eq!(prepared::tools::silhouettes(&original, &r, Stage::Nest).unwrap().len(), 1);
    assert!(s.execute("cut.setPieces", &json!({"groups":[open],"enabled":true,"holes":true,"offsetMm":0.,"ink":"CutContour"})).is_err());
    assert!(Arc::ptr_eq(&original, &s.doc().unwrap().doc));
    let mut hidden = (*original).clone();
    Arc::make_mut(&mut hidden.layers[0]).visible = false;
    assert!(design::sources(&hidden).unwrap().is_empty());
    let mut excluded = (*original).clone();
    if let vectorcraft_doc::NodeKind::Layer { printable, .. } = &mut Arc::make_mut(&mut excluded.layers[0]).kind {
        *printable = false;
    }
    assert!(design::sources(&excluded).unwrap().is_empty());
}

#[test]
fn additional_design_artwork_does_not_change_an_existing_sheet_or_cut_plate() {
    use crate::cmd::production_nest::prepared::{self, Stage};
    let (mut s, group, _) = print_piece();
    s.execute("bleed.setPieces", &json!({"groups":[group],"method":"solid","mm":2,"color":"#00ffff"})).unwrap();
    s.execute("nest.repack", &json!({"groups":[group],"widthMm":150,"marginMm":3,"gapMm":4,"copies":2,"quarterTurns":true})).unwrap();
    let before = s.doc().unwrap().doc.clone();
    let sheet = prepared::inspect(&before).unwrap();
    let plate = prepared::drawing(&before, Stage::Cut).unwrap();
    let extra = s.execute("shape.rectangle", &json!({"x":180,"y":45,"width":10,"height":10})).unwrap()["id"].clone();
    let library = s.execute("output.pieces", &json!({})).unwrap();
    assert!(library["pieces"].as_array().unwrap().iter().any(|p| p["group"] == extra));
    let current = &s.doc().unwrap().doc;
    assert_eq!(prepared::inspect(current).unwrap(), sheet);
    assert_eq!(prepared::drawing(current, Stage::Cut).unwrap().layers[0].geometric_bounds(), plate.layers[0].geometric_bounds());
}

#[test]
fn cut_offsets_move_only_the_plate_and_nesting_reserves_the_outermost_edge() {
    use crate::cmd::production_nest::prepared::{self, ProofLayers, Stage};
    let mm = vectorcraft_doc::Unit::Millimeters.points();
    let (mut s, group) = drawing("M5 5H105V85H5Z");
    s.execute("paint.setFill", &json!({"ids":[group],"color":"#1e71b2"})).unwrap();
    s.execute("paint.setStroke", &json!({"ids":[group],"none":true,"width":0})).unwrap();
    s.execute("bleed.setPieces", &json!({"groups":[group],"method":"auto","mm":5,"color":"#ffffff"})).unwrap();
    let baseline = prepared::drawing(&s.doc().unwrap().doc, Stage::Bleed).unwrap();
    let width = |d: &vectorcraft_doc::Document| d.layers[0].geometric_bounds().unwrap().width();
    for offset in [3_f64, -2., 7.] {
        s.execute("cut.setPieces", &json!({"groups":[group],"enabled":true,"holes":true,"offsetMm":offset,"ink":"CutContour"})).unwrap();
        let doc = &s.doc().unwrap().doc;
        let print = prepared::drawing(doc, Stage::Bleed).unwrap();
        assert_eq!(print.layers, baseline.layers);
        let proof = prepared::output_preview(doc, &prepared::recipe(doc).unwrap(), ProofLayers { cuts: false, ..ProofLayers::ALL }).unwrap();
        assert_eq!(proof.layers, print.layers);
        let cut = prepared::drawing(doc, Stage::Cut).unwrap();
        assert!((width(&cut) - 100. - 2. * offset * mm).abs() < 0.01);
        assert!((width(&print) - 100. - 10. * mm).abs() < 0.01);
        if offset <= 5. {
            assert_eq!(print.artboards, baseline.artboards);
        }
        s.execute("nest.repack", &json!({"groups":[group],"widthMm":200,"marginMm":5,"gapMm":2,"copies":1,"quarterTurns":false})).unwrap();
        let b = &s.execute("nest.inspect", &json!({})).unwrap()["placements"][0]["bounds"];
        let packed = b["x1"].as_f64().unwrap() - b["x0"].as_f64().unwrap();
        assert!((packed - width(&print).max(width(&cut))).abs() < 0.01);
        s.execute("nest.remove", &json!({})).unwrap();
    }
}

#[test]
fn prepared_piece_face_and_bleed_ignore_cut_offset() {
    use crate::cmd::production_nest::prepared::{self, ProofLayers, Stage};
    let (mut s, group, _) = print_piece();
    s.execute("bleed.setPieces", &json!({"groups":[group],"method":"solid","mm":5,"color":"#00ffff"})).unwrap();
    let face = |doc: &vectorcraft_doc::Document| {
        prepared::output_preview(doc, &prepared::recipe(doc).unwrap(), ProofLayers { artwork: true, cuts: false, bleed: false }).unwrap()
    };
    let before = s.doc().unwrap().doc.clone();
    s.execute("cut.setPieces", &json!({"groups":[group],"enabled":true,"holes":false,"offsetMm":3,"ink":"CutContour"})).unwrap();
    let after = &s.doc().unwrap().doc;
    assert_eq!(face(&before).layers, face(after).layers);
    assert_eq!(prepared::drawing(&before, Stage::Bleed).unwrap().layers, prepared::drawing(after, Stage::Bleed).unwrap().layers);
}
