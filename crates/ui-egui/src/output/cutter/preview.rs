use super::Proof;
use egui::{Align2, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use vectorcraft_cutter::UNITS_PER_MM;
use vectorcraft_engine::cmd::cutter::Settings;

pub(super) fn draw(ui: &mut Ui, s: &Settings, proof: Option<&Result<Proof, String>>, height: f32, test: bool, travel: bool) {
    ui.strong(if test { tl!("Calibration toolpath") } else { tl!("Final toolpath") });
    let Some(result) = proof else {
        ui.label(tl!("Preparing toolpath…"));
        return;
    };
    let proof = match result {
        Ok(p) => p,
        Err(e) => {
            ui.label(e);
            return;
        }
    };
    let p = &proof.plan;
    let [w, h] = p.dimensions;
    let paths = p.job.paths();
    let summary = format!(
        "{w:.2} × {h:.2} mm   ·   {} {}   ·   {} {}",
        paths.len(),
        if paths.len() == 1 { tl!("path") } else { tl!("paths") },
        proof.bytes.len(),
        tl!("bytes")
    );
    ui.label(&summary);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), (height - 90.).max(85.)), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, format!("{} · {summary}", tl!("Material and cutting paths"))));
    let paint = ui.painter_at(rect);
    let v = ui.visuals();
    paint.rect_filled(rect, 4., v.extreme_bg_color);
    let inset = rect.shrink2(Vec2::new(16., 20.));
    let scale = (inset.width() / s.width_mm as f32).min(inset.height() / s.length_mm as f32).max(0.);
    let material = Rect::from_center_size(inset.center(), Vec2::new(s.width_mm as f32 * scale, s.length_mm as f32 * scale));
    paint.rect_filled(material, 0., v.panel_fill);
    paint.rect_stroke(material, 0., Stroke::new(1., v.weak_text_color()), StrokeKind::Inside);
    if !test && s.margin_mm > 0. {
        paint.rect_stroke(material.shrink(s.margin_mm as f32 * scale), 0., v.widgets.noninteractive.bg_stroke, StrokeKind::Inside);
    }
    let origin = material.left_bottom();
    let pos = |(x, y): (i32, i32)| Pos2::new(origin.x + x as f32 / UNITS_PER_MM as f32 * scale, origin.y - y as f32 / UNITS_PER_MM as f32 * scale);
    let mut previous = origin;
    for path in paths {
        if travel {
            paint.line_segment([previous, pos(path[0])], Stroke::new(1., v.weak_text_color()));
        }
        paint.add(egui::Shape::line(path.iter().copied().map(pos).collect(), Stroke::new(1.5, v.text_color())));
        previous = pos(path[path.len() - 1]);
    }
    paint.circle_filled(origin, 3., v.selection.stroke.color);
    paint.text(origin + Vec2::new(0., 2.), Align2::LEFT_TOP, tl!("Origin"), egui::TextStyle::Small.resolve(ui.style()), v.text_color());
    ui.label(format!("{:.0} × {:.0} mm  ·  {}", s.width_mm, s.length_mm, tl!("usable material")));
    for warning in &p.warnings {
        ui.label(warning);
    }
}
