//! Output uses the same navigation host, zoom commands and wheel policy as the Design canvas.
use super::{Bind, Context, Document, Proof, Ui, VectorcraftApp, piece_controls, prepared};
use craft::behavior::{CanvasView, IconId, PointerButton, PressPhase};
use craft::ui::buttons::IconButton;
use craft::ui::canvas::{Canvas, ViewCommands, ViewRequest, ViewTarget, canvas_space};
use craft::ui::contract::{Props as _, Show as _, ShowContainer as _};
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock, Weak};
use vectorcraft_doc::NodeId;
use vectorcraft_geom::{BezPath, PathData, Point, Rect, Shape};
pub(super) type Hits = Vec<(NodeId, BezPath)>;

pub(crate) fn rail(app: &mut VectorcraftApp, ui: &mut Ui) {
    ui.vertical(|ui| {
        ui.set_width(ui.spacing().interact_size.y + 2. * ui.spacing().button_padding.x);
        for (tool, icon, label) in
            [("selection", "tool-selection", tl!("Selection")), ("hand", "tool-hand", tl!("Hand")), ("zoom", "tool-zoom", tl!("Zoom"))]
        {
            let tip = match tool {
                "hand" => tl!("Hand (H)"),
                "zoom" => tl!("Zoom (Z)"),
                _ => tl!("Selection (V)"),
            };
            if IconButton::new(IconId::new(crate::icons::tool_icon(icon)))
                .label(label)
                .tooltip(tip)
                .selected(app.session.tool_id() == tool)
                .show(ui)
                .clicked()
                && let Err(e) = app.run("tool.select", json!({"tool":tool}))
            {
                app.status(e);
            }
        }
        ui.separator();
        if IconButton::new(IconId::new("scan")).label(tl!("Fit to view")).tooltip(tl!("Fit to view")).show(ui).clicked() {
            app.request_view(ViewRequest::Place(ViewCommands::FitArtboard), None);
        }
        if IconButton::new(IconId::new("artboard")).label(tl!("Artboards")).tooltip(tl!("Artboards")).show(ui).clicked()
            && let Err(e) = app.run("window.panel", json!({"panel":"artboards"}))
        {
            app.status(e);
        }
    });
}
fn saved_id(uid: u64) -> egui::Id {
    egui::Id::unique(("output-design-view", uid))
}
pub(crate) fn restore(app: &mut VectorcraftApp, ctx: &Context) {
    if let Some(st) = app.session.active() {
        let id = saved_id(st.uid);
        if let Some(saved) = ctx.data_mut(|m| m.remove_temp::<crate::state::View>(id))
            && let Some(v) = app.view_mut()
        {
            *v = saved;
        }
    }
}
fn texture(view: CanvasView, tex: &egui::TextureHandle, b: Rect) -> egui::Shape {
    let mut mesh = egui::Mesh::with_texture(tex.id());
    for (x, y, u, v) in [(b.x0, b.y0, 0., 0.), (b.x1, b.y0, 1., 0.), (b.x1, b.y1, 1., 1.), (b.x0, b.y1, 0., 1.)] {
        mesh.vertices.push(egui::epaint::Vertex { pos: view.to_screen(Point::new(x, y)), uv: egui::pos2(u, v), color: egui::Color32::WHITE });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    egui::Shape::mesh(mesh)
}
#[derive(Clone)]
struct Detail {
    source: Weak<Document>,
    bounds: Rect,
    scale: f64,
    image: Arc<OnceLock<egui::TextureHandle>>,
}
fn detail(app: &VectorcraftApp, ctx: &Context, doc: &Arc<Document>, view: CanvasView, stock: Rect) -> Option<Detail> {
    let scale = view.zoom * f64::from(ctx.pixels_per_point());
    if stock.width().max(stock.height()) * scale <= 2200. {
        return None;
    }
    let mut visible = Rect::from_points(view.to_doc(view.rect.left_top()), view.to_doc(view.rect.right_bottom()));
    for corner in [view.rect.left_bottom(), view.rect.right_top()] {
        visible = visible.union_pt(view.to_doc(corner));
    }
    let screen = visible.intersect(stock);
    if screen.width() <= 0. || screen.height() <= 0. {
        return None;
    }
    let id = egui::Id::unique("output-view-detail");
    if let Some(job) = ctx.data_mut(|m| m.get_temp::<Detail>(id))
        && job.source.ptr_eq(&Arc::downgrade(doc))
    {
        if job.bounds.contains_rect(screen) && (scale / job.scale - 1.).abs() < 0.15 {
            return Some(job);
        }
        job.image.get()?;
    }
    let b = screen.inflate(screen.width() * 0.15, screen.height() * 0.15).intersect(stock);
    let raster_scale = scale.min(4096. / b.width().max(b.height()));
    let d = Detail { source: Arc::downgrade(doc), bounds: b, scale, image: Arc::default() };
    let ready = d.image.clone();
    let source = doc.clone();
    let context = ctx.clone();
    app.jobs().spawn(
        "vivid-output-detail",
        Box::new(move || {
            let img = vectorcraft_render::Renderer::new().render_region(&source, b, raster_scale, true);
            let _ = ready.set(context.load_texture("Output detail", crate::canvas::color_image_owned(img), egui::TextureOptions::LINEAR));
            context.request_repaint();
        }),
    );
    ctx.data_mut(|m| m.insert_temp(id, d.clone()));
    Some(d)
}
pub(super) fn show(app: &mut VectorcraftApp, ui: &mut Ui, p: &Proof) {
    let drawing = p.drawing.clone();
    let label = if p.recipe.has_sheet() { tl!("Nested sheet") } else { tl!("Output artwork") };
    sheet(app, ui, p.bounds, &p.hits, Some(&p.recipe), label, |app, ctx, view| {
        let mut shapes = vec![texture(view, &p.texture, p.bounds)];
        if let Some(job) = detail(app, ctx, &drawing, view, p.bounds)
            && let Some(tile) = job.image.get()
        {
            shapes.push(texture(view, tile, job.bounds));
        }
        shapes
    });
}
pub(crate) fn legacy(app: &mut VectorcraftApp, ui: &mut Ui, b: Rect, hits: &Hits, textures: &[(egui::TextureHandle, Rect)]) {
    sheet(app, ui, b, hits, None, tl!("Nested sheet"), |_, _, view| {
        let mut shapes = Vec::new();
        let corners = [(b.x0, b.y0), (b.x1, b.y0), (b.x1, b.y1), (b.x0, b.y1)].map(|p| view.to_screen(p.into()));
        shapes.push(egui::Shape::convex_polygon(corners.to_vec(), egui::Color32::WHITE, egui::Stroke::NONE));
        shapes.extend(textures.iter().map(|(tex, b)| texture(view, tex, *b)));
        shapes
    });
}
fn sheet(
    app: &mut VectorcraftApp,
    ui: &mut Ui,
    bounds: Rect,
    hits: &Hits,
    recipe: Option<&prepared::Recipe>,
    label: &'static str,
    mut paint: impl FnMut(&VectorcraftApp, &Context, CanvasView) -> Vec<egui::Shape>,
) {
    if craft::ui::runtime::measure::active(ui.ctx()) {
        ui.allocate_space(ui.available_size());
        return;
    }
    let Some(st) = app.session.active() else {
        return;
    };
    let doc = st.doc.clone();
    let uid = st.uid;
    let area = ui.available_rect_before_wrap();
    if !area.is_positive() {
        return;
    }
    let scale = app.ui_scaling();
    let nav = crate::app::view::navigation(&app.session.prefs);
    let Some(v) = app.view_mut() else {
        return;
    };
    let id = saved_id(uid);
    let first = ui.ctx().data_mut(|m| {
        let fresh = m.get_temp::<crate::state::View>(id).is_none();
        if fresh {
            m.insert_temp(id, *v);
        }
        fresh
    });
    let old_bounds = ui.ctx().data_mut(|m| m.get_temp::<Rect>(id.with("bounds")));
    let mut queued: Vec<_> = v.request.take().map(|(req, _)| req).into_iter().collect();
    if first || old_bounds != Some(bounds) {
        queued.push(ViewRequest::Place(ViewCommands::FitArtboard));
        ui.ctx().data_mut(|m| m.insert_temp(id.with("bounds"), bounds));
    }
    let mut cv = v.canvas(scale, area);
    let tool = app.session.tool_id().to_owned();
    let hand = tool == "hand" || ui.input(|i| i.key_down(egui::Key::Space));
    let mut selected = if let Some(r) = recipe {
        piece_controls::canvas_selection(app, ui, &doc, r, None)
    } else {
        app.session.active().map(|s| s.selection.objects.iter().copied().collect()).unwrap_or_default()
    };
    let shown = Canvas::new(label)
        .id(id.with("canvas"))
        .view(Bind::bound(&mut cv))
        .document(ViewTarget::new(bounds.size()).artboard(bounds))
        .queued(&queued)
        .navigation(nav)
        .show(ui, |ui, env| {
            if let Some(space) = canvas_space(&env.env) {
                let mut shapes = paint(app, ui.ctx(), space.view);
                for (_, curve) in hits.iter().filter(|(id, _)| selected.contains(id)) {
                    let mut points = vec![];
                    vectorcraft_geom::flatten(curve.clone(), (0.6 / space.view.zoom).max(0.01), |el| match el {
                        vectorcraft_geom::PathEl::MoveTo(p) => {
                            if points.len() > 1 {
                                shapes.push(egui::Shape::line(std::mem::take(&mut points), ui.visuals().selection.stroke));
                            }
                            points.push(space.view.to_screen(p));
                        }
                        vectorcraft_geom::PathEl::LineTo(p) => points.push(space.view.to_screen(p)),
                        vectorcraft_geom::PathEl::ClosePath => {
                            if let Some(p) = points.first().copied() {
                                points.push(p);
                            }
                        }
                        _ => (),
                    });
                    if points.len() > 1 {
                        shapes.push(egui::Shape::line(points, ui.visuals().selection.stroke));
                    }
                }
                space.paint_picture(ui.ctx(), shapes);
            }
        })
        .output;
    let Some(space) = shown.space else {
        return;
    };
    let view = space.view;
    let mut next = shown.view.unwrap_or(cv);
    let toggle = ui.input(|i| i.modifiers.shift || i.modifiers.command);
    let phase = shown.press.phase;
    if shown.response.hovered() {
        ui.ctx().set_cursor_icon(if hand {
            egui::CursorIcon::Grab
        } else if tool == "zoom" {
            egui::CursorIcon::ZoomIn
        } else {
            egui::CursorIcon::Default
        });
    }
    let primary = phase.start().is_some_and(|s| s.button == PointerButton::Primary);
    if primary {
        match phase {
            PressPhase::Drag { pos, delta, .. } if hand => {
                next.center += view.to_doc(pos - delta) - view.to_doc(pos);
            }
            PressPhase::DragStart { start, pos, .. } if hand => {
                next.center += view.to_doc(start.origin) - view.to_doc(pos);
            }
            PressPhase::Drag { start, pos, .. } | PressPhase::DragStart { start, pos, .. } if !hand && tool != "zoom" => {
                let r = egui::Rect::from_two_pos(start.origin, pos);
                ui.painter().with_clip_rect(area).rect_stroke(r, 0., ui.visuals().selection.stroke, egui::StrokeKind::Inside);
            }
            PressPhase::Release { start, pos, click, .. } if !hand => {
                if tool == "zoom" {
                    let at = view.to_doc(pos);
                    next.zoom = (next.zoom * if ui.input(|i| i.modifiers.alt) { 0.5 } else { 2. }).clamp(0.001, 640.);
                    next.center += at - next.to_doc(pos);
                } else {
                    let ids = if click {
                        hits.iter().rev().find(|(_, p)| p.contains(view.to_doc(pos))).map(|(id, _)| *id).into_iter().collect()
                    } else {
                        let rect = egui::Rect::from_two_pos(start.origin, pos);
                        let target = Rect::new(rect.left() as f64, rect.top() as f64, rect.right() as f64, rect.bottom() as f64);
                        hits.iter()
                            .filter(|(_, p)| {
                                p.contains(view.to_doc(rect.center()))
                                    || vectorcraft_geom::hit::intersects_rect(&PathData::from_bezpath(&(view.affine() * p.clone())), target)
                            })
                            .map(|(id, _)| *id)
                            .collect::<BTreeSet<_>>()
                    };
                    if let Some(r) = recipe {
                        piece_controls::canvas_selection(app, ui, &doc, r, Some((ids, toggle)));
                    } else {
                        if !toggle {
                            selected.clear();
                        }
                        for id in ids {
                            if !toggle || !selected.remove(&id) {
                                selected.insert(id);
                            }
                        }
                        if let Err(e) = app.run("select.set", json!({"ids":selected})) {
                            app.status(e);
                        }
                    }
                    ui.ctx().request_repaint();
                }
            }
            _ => (),
        }
    }
    if let Some(v) = app.view_mut() {
        v.rect = area;
        v.fitted = true;
        v.set_canvas(&next, scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton};

    #[test]
    fn sheet_supports_pointer_selection_marquee_and_pinch() {
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        app.session.execute("file.new", &json!({"width":400,"height":300})).unwrap();
        let mut hits = Vec::new();
        for x in [40., 160.] {
            let args = json!({"x":x,"y":30.,"width":50.,"height":70.});
            let id = app.session.execute("shape.rectangle", &args).unwrap()["id"].as_u64().unwrap();
            hits.push((NodeId(id), Rect::new(x, 30., x + 50., 100.).to_path(0.1)));
        }
        let ctx = crate::testing::ui_context();
        let bounds = Rect::new(0., 0., 400., 300.);
        let frame = |app: &mut VectorcraftApp, events| {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.))),
                events,
                ..Default::default()
            };
            crate::testing::part_frame(app, &ctx, raw, |app, ui| {
                ui.horizontal_top(|ui| {
                    rail(app, ui);
                    ui.separator();
                    ui.allocate_ui_with_layout(ui.available_size(), egui::Layout::top_down(egui::Align::Min), |ui| {
                        sheet(app, ui, bounds, &hits, None, "Nested sheet", |_, _, _| vec![]);
                    });
                });
            });
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let view = app.canvas_view().unwrap();
        assert!(view.rect.width() > view.rect.height());
        let pointer = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        let a = view.to_screen(Point::new(60., 50.));
        frame(&mut app, vec![Event::PointerMoved(a), pointer(a, true)]);
        frame(&mut app, vec![pointer(a, false)]);
        assert_eq!(app.session.active().unwrap().selection.objects, vec![hits[0].0]);
        let start = view.to_screen(Point::new(25., 15.));
        let end = view.to_screen(Point::new(220., 110.));
        frame(&mut app, vec![Event::PointerMoved(start), pointer(start, true)]);
        frame(&mut app, vec![Event::PointerMoved(end)]);
        frame(&mut app, vec![pointer(end, false)]);
        assert_eq!(app.session.active().unwrap().selection.objects.len(), 2);
        frame(&mut app, vec![Event::PointerMoved(a), Event::Zoom(1.5)]);
        assert!(app.canvas_view().unwrap().zoom > view.zoom);
    }
}
