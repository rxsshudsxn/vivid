//! Output uses the same navigation host, zoom commands and wheel policy as the Design canvas.
use super::{Bind, Context, Document, Proof, Ui, VectorcraftApp, piece_controls, prepared};
use craft::behavior::{CanvasView, PointerButton, PressPhase};
use craft::ui::canvas::{Canvas, ViewCommands, ViewRequest, ViewTarget, canvas_space};
use craft::ui::contract::{Props as _, ShowContainer as _};
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock, Weak};
use vectorcraft_doc::NodeId;
use vectorcraft_geom::{BezPath, PathData, Point, Rect, Shape};
pub(super) type Hits = Vec<(NodeId, BezPath)>;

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
pub(super) fn show(app: &mut VectorcraftApp, ui: &mut Ui, p: &Proof, picture: &super::Picture) {
    let drawing = picture.drawing.clone();
    let label = if p.recipe.has_sheet() { tl!("Nested sheet") } else { tl!("Output artwork") };
    sheet(app, ui, p.bounds, &p.hits, Some(&p.recipe), label, |app, ctx, view| {
        let mut shapes = vec![texture(view, &picture.texture, p.bounds)];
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
fn bounds_key() -> egui::Id {
    egui::Id::unique("output-show-bounds")
}
pub(crate) fn bounds_toggle(ui: &mut Ui) {
    let mut bounds = ui.ctx().data_mut(|m| m.get_temp(bounds_key())).unwrap_or(false);
    if ui.toggle_value(&mut bounds, tl!("Bounds")).changed() {
        ui.ctx().data_mut(|m| m.insert_temp(bounds_key(), bounds));
    }
}
/// Keep physical marks readable at any zoom. Only make labels for visible ticks.
fn rulers(ui: &Ui, view: CanvasView, bounds: Rect, labelled: bool, shapes: &mut Vec<egui::Shape>) {
    let mm = vectorcraft_doc::Unit::Millimeters.points();
    let pixels = mm * view.zoom;
    let target = 64. / pixels;
    let base = 10_f64.powf(target.log10().floor());
    let step = if target <= base * 2. {
        2. * base
    } else if target <= base * 5. {
        5. * base
    } else {
        10. * base
    };
    if !step.is_finite() || step <= 0. {
        return;
    }
    let origin = view.to_screen(bounds.origin());
    let top = if labelled { ui.text_style_height(&egui::TextStyle::Small) + 6. } else { 0. };
    let color = ui.visuals().weak_text_color();
    let font = egui::TextStyle::Small.resolve(ui.style());
    for horizontal in [true, false] {
        let (start, limit, length) = if horizontal {
            (view.rect.left() - origin.x, view.rect.right() - origin.x, bounds.width())
        } else {
            (view.rect.top() - origin.y, view.rect.bottom() - origin.y, bounds.height())
        };
        let first = (f64::from(start) / (step * pixels)).ceil().max(0.) as i64;
        let last = (f64::from(limit).min(length * view.zoom) / (step * pixels)).floor() as i64;
        for i in first..=last.min(first.saturating_add(256)) {
            let value = i as f64 * step;
            let delta = (value * pixels) as f32;
            let galley =
                ui.painter().layout_no_wrap(format!("{value:.2}").trim_end_matches('0').trim_end_matches('.').to_owned(), font.clone(), color);
            let size = galley.size();
            let (pos, tick, dir) = if horizontal {
                (origin + egui::vec2(delta - size.x * 0.5, -size.y - 8. - top), origin + egui::vec2(delta, -3. - top), egui::vec2(0., -4.))
            } else {
                (origin + egui::vec2(-size.x - 9., delta - size.y * 0.5), origin + egui::vec2(-3., delta), egui::vec2(-4., 0.))
            };
            if view.rect.contains_rect(egui::Rect::from_min_size(pos, size)) {
                shapes.push(egui::Shape::line_segment([tick, tick + dir], egui::Stroke::new(1., color)));
                shapes.push(egui::Shape::galley(pos, galley, color));
            }
        }
    }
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
                rulers(ui, space.view, bounds, !selected.is_empty(), &mut shapes);
                if ui.ctx().data_mut(|m| m.get_temp::<bool>(bounds_key())).unwrap_or(false) {
                    for (_, curve) in hits {
                        let b = curve.bounding_box();
                        let corners = [(b.x0, b.y0), (b.x1, b.y0), (b.x1, b.y1), (b.x0, b.y1)].map(|p| space.view.to_screen(p.into()));
                        shapes.push(egui::Shape::closed_line(corners.to_vec(), ui.visuals().widgets.noninteractive.fg_stroke));
                    }
                }
                let mut labels = Vec::new();
                for (id, curve) in hits.iter().filter(|(id, _)| selected.contains(id)) {
                    let b = curve.bounding_box();
                    let corners = [(b.x0, b.y0), (b.x1, b.y0), (b.x1, b.y1), (b.x0, b.y1)].map(|p| space.view.to_screen(p.into()));
                    let stroke = ui.visuals().selection.stroke;
                    shapes.push(egui::Shape::closed_line(corners.to_vec(), stroke));
                    for corner in corners {
                        let handle = egui::Rect::from_center_size(corner, egui::Vec2::splat(5.));
                        shapes.push(egui::Shape::rect_filled(handle, 0., ui.visuals().panel_fill));
                        shapes.push(egui::Shape::rect_stroke(handle, 0., stroke, egui::StrokeKind::Inside));
                    }
                    let text = super::library::name(&doc, *id);
                    let galley = ui.painter().layout_no_wrap(text, egui::TextStyle::Small.resolve(ui.style()), stroke.color);
                    let pos = corners[0] - egui::vec2(0., galley.size().y + 4.);
                    let box_rect = egui::Rect::from_min_size(pos, galley.size()).expand(2.);
                    if area.contains_rect(box_rect) && !labels.iter().any(|b: &egui::Rect| b.intersects(box_rect)) {
                        labels.push(box_rect);
                        shapes.push(egui::Shape::rect_filled(box_rect, 2., ui.visuals().panel_fill));
                        shapes.push(egui::Shape::galley(pos, galley, stroke.color));
                    }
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
                sheet(app, ui, bounds, &hits, None, "Nested sheet", |_, _, _| vec![]);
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
