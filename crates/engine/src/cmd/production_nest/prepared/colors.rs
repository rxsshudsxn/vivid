//! Selection-scoped artwork colours. Production masks and knife paths are excluded at the root.
use super::{issue, present, recipe};
use crate::cmd::{
    colorcmds::{Recolor, Scope},
    recolor,
};
use crate::{Result, Session};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::{collections::BTreeSet, sync::Arc};
use vectorcraft_color::{Color, recolor::ColorKey};
use vectorcraft_doc::{Document, NodeId, NodeKind, cancel};
use vectorcraft_doc::{ImageBlob, Node};

struct Art {
    roots: Vec<NodeId>,
    images: BTreeMap<String, Vec<NodeId>>,
    external: bool,
}
fn art(doc: &Document, args: &Value) -> Result<Art> {
    let groups: BTreeSet<NodeId> = serde_json::from_value(args["groups"].clone()).map_err(|_| issue("Select pieces first."))?;
    if groups.is_empty() {
        return Err(issue("Select pieces first."));
    }
    let r = if present(doc) { Some(recipe(doc)?) } else { None };
    let mut roots = Vec::new();
    for id in groups {
        let group = doc.node(id).ok_or_else(|| issue("A selected piece is missing."))?;
        if let Some(r) = &r {
            let p = r.pieces.iter().find(|p| p.group == id).ok_or_else(|| issue("Select a prepared piece."))?;
            roots.extend(group.children().into_iter().flatten().filter(|n| n.id != p.frame && !p.cuts.contains(&n.id)).map(|n| n.id));
        } else if group.clips() {
            roots.extend(group.children().into_iter().flatten().skip(1).map(|n| n.id));
        } else {
            roots.push(id);
        }
    }
    let mut images = BTreeMap::<String, Vec<NodeId>>::new();
    let mut external = false;
    for root in roots.iter().filter_map(|id| doc.node(*id)) {
        root.walk(&mut |n| match &n.kind {
            NodeKind::Image(im) if im.link.is_none() && n.extras().colorize.is_none() => images.entry(im.key.clone()).or_default().push(n.id),
            NodeKind::Image(im) if im.link.is_some() => external = true,
            NodeKind::SymbolInstance { .. } | NodeKind::PlacedDocument(_) => external = true,
            _ => (),
        });
    }
    Ok(Art { roots, images, external })
}
fn pixel_color(raw: [u8; 4], cmyk: bool) -> Color {
    if cmyk {
        let [c, m, y, k] = raw.map(|v| f32::from(v) / 255.);
        Color::cmyk(c, m, y, k)
    } else {
        Color::rgb8(raw[0], raw[1], raw[2])
    }
}
fn rgb_pixels(blob: &ImageBlob) -> Result<image::RgbaImage> {
    let (image, profile) = vectorcraft_doc::decode::decode_within(&blob.bytes, vectorcraft_doc::MAX_RASTER_ALLOC)
        .map_err(|e| issue(&e.to_string()))?
        .ok_or_else(|| issue("This image is too large to decode."))?;
    if profile.is_some() || image.color().bits_per_pixel() > u16::from(image.color().channel_count()) * 8 {
        return Err(issue("Profiled or high-depth RGB images need their native image editor."));
    }
    Ok(image.into_rgba8())
}
fn histogram(blob: &ImageBlob, counts: &mut BTreeMap<(bool, [u8; 4]), usize>) -> Result<()> {
    if blob.is_separated() {
        return Err(issue("Edit separated image channels in their source."));
    }
    if blob.is_cmyk() {
        if blob.is_cmyk16() {
            return Err(issue("16-bit CMYK images need their native image editor."));
        }
        let inks = blob.cmyk().ok_or_else(|| issue("Could not decode CMYK channels."))?;
        for px in inks.data.chunks_exact(4) {
            *counts.entry((true, [px[0], px[1], px[2], px[3]])).or_default() += 1;
        }
    } else {
        for px in rgb_pixels(blob)?.pixels().filter(|p| p[3] > 0) {
            *counts.entry((false, [px[0], px[1], px[2], 0])).or_default() += 1;
        }
    }
    Ok(())
}
pub fn inspect(doc: &Document, args: &Value) -> Result<Value> {
    let a = art(doc, args)?;
    let mut notes = BTreeSet::new();
    if a.external {
        notes.insert("Linked images and resource artwork can be edited in their source.".to_owned());
    }
    let colors = if args["pixels"] == true {
        let mut counts = BTreeMap::new();
        for k in a.images.keys() {
            cancel::check()?;
            match doc.images.get(k) {
                Some(blob) => {
                    if let Err(e) = histogram(blob, &mut counts) {
                        notes.insert(e.to_string());
                    }
                }
                None => {
                    notes.insert("An embedded image is missing.".to_owned());
                }
            }
        }
        let mut rows: Vec<_> = counts.into_iter().collect();
        rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        rows.into_iter()
            .map(|((cmyk, raw), count)| {
                let c = pixel_color(raw, cmyk);
                json!({"key":ColorKey::of(&c).to_string(),"hex":c.to_hex(),"count":count})
            })
            .collect()
    } else {
        recolor::artwork_palette(doc, &a.roots)
    };
    Ok(json!({"colors":colors,"embeddedImages":a.images.len(),"notes":notes}))
}

pub struct Replacement {
    source: Arc<Document>,
    edited: Document,
    changed: usize,
}
impl Replacement {
    pub fn commit(&self, s: &mut Session) -> Result<Value> {
        if !Arc::ptr_eq(&s.doc()?.doc, &self.source) {
            return Err(issue("The drawing changed. Choose the colour again."));
        }
        cancel::check()?;
        s.edit("Replace piece colour", |d, _| {
            *d = self.edited.clone();
            Ok(())
        })?;
        Ok(json!({"changed":self.changed}))
    }
}
pub fn replacement(source: &Arc<Document>, args: &Value) -> Result<Replacement> {
    let a = art(source, args)?;
    let from = args["from"].as_str().and_then(ColorKey::parse).ok_or_else(|| issue("Choose an existing colour."))?;
    let to = args["to"].as_str().and_then(Color::from_hex).ok_or_else(|| issue("Enter a replacement hex colour."))?;
    let editable = source.editable();
    let mut locked = false;
    for root in a.roots.iter().filter_map(|id| source.node(*id)) {
        root.walk(&mut |n| locked |= !editable(n.id));
    }
    if locked {
        return Err(issue("Unlock the selected artwork before changing its colours."));
    }
    let original = from.color();
    let target = if matches!(original, Color::Cmyk { .. }) {
        let cms = vectorcraft_color::cms::for_document(source.color_profiles.rgb.as_deref(), source.color_profiles.cmyk.as_deref());
        let [c, m, y, k] = cms.srgb_to_cmyk(to.to_rgb_uncalibrated(), vectorcraft_color::cms::Intent::RelativeColorimetric);
        Color::cmyk(c, m, y, k)
    } else if matches!(original, Color::Gray { .. }) {
        to.in_model(source.color_mode.model())
    } else {
        to.in_model(original.model())
    };
    let mut edited = source.as_ref().clone();
    let changed = if args["pixels"] == true {
        let mut changed = 0;
        for (key, ids) in &a.images {
            cancel::check()?;
            let blob = source.images.get(key).ok_or_else(|| issue("An embedded image is missing."))?;
            if blob.is_separated() {
                return Err(issue("Edit separated image channels in their source."));
            }
            let new = if blob.is_cmyk() && matches!(original, Color::Cmyk { .. }) {
                if blob.is_cmyk16() {
                    return Err(issue("16-bit CMYK images need their native image editor."));
                }
                let mut inks = blob.cmyk().ok_or_else(|| issue("Could not decode CMYK channels."))?;
                let bytes = |x: f32| (x * 255.).round() as u8;
                let mut any = false;
                if let (Color::Cmyk { c, m, y, k }, Color::Cmyk { c: nc, m: nm, y: ny, k: nk }) = (original, target) {
                    let old = [c, m, y, k].map(bytes);
                    let new = [nc, nm, ny, nk].map(bytes);
                    for pixel in inks.data.chunks_exact_mut(4).filter(|p| **p == old && old != new) {
                        pixel.copy_from_slice(&new);
                        any = true;
                    }
                }
                if any { Some(blob.recolored_cmyk(&inks).ok_or_else(|| issue("Could not encode CMYK artwork."))?) } else { None }
            } else if !blob.is_cmyk() && matches!(original, Color::Rgb { .. }) {
                rgb_pixels(blob)?;
                let [r, g, b, _] = original.to_rgba8(1.);
                let [nr, ng, nb, _] = target.to_rgba8(1.);
                blob.map_rgb(|v| if v == [r, g, b] { [nr, ng, nb] } else { v }).map(|png| match vectorcraft_doc::ppi::resolution(&blob.bytes) {
                    Some(ppi) => ImageBlob::png(vectorcraft_doc::ppi::with_png_resolution(&png.bytes, ppi)),
                    None => png,
                })
            } else {
                None
            };
            if let Some(blob) = new {
                let key = blob.content_key();
                edited.images.entry(key.clone()).or_insert(blob);
                for id in ids {
                    if let Some(Node { kind: NodeKind::Image(im), .. }) = edited.node_mut(*id) {
                        im.key = key.clone();
                        changed += 1;
                    }
                }
            }
        }
        changed
    } else {
        let scope = Scope { fill: true, stroke: true, images: false, patterns: true };
        let map = |c| if ColorKey::of(&c) == from { target } else { c };
        Recolor::new(scope, &map).run(&mut edited, &a.roots)
    };
    if changed == 0 {
        return Err(issue("No matching editable colour changed."));
    }
    edited.drop_lookup_cache();
    Ok(Replacement { source: source.clone(), edited, changed })
}
