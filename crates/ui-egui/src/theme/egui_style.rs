//! Bridge app-owned egui surfaces to the same resolved desktop palette as Craft controls.
use super::Brightness;
use craft::ui::{runtime::env::Env, style::StyleCx};
use egui::{Stroke, TextStyle, Ui};

pub(crate) fn install(ui: &mut Ui, prefs: &vectorcraft_engine::Prefs) {
    let ctx = ui.ctx();
    let env = Env::of_root(ctx);
    let t = &env.tokens;
    let theme = match Brightness::parse(&prefs.ui_brightness) {
        Some(Brightness::Dark | Brightness::MediumDark) => egui::Theme::Dark,
        _ => egui::Theme::Light,
    };
    let key = (t.key(), theme == egui::Theme::Dark);
    let id = egui::Id::unique("vivid.egui.resolved-style");
    if ctx.data(|data| data.get_temp::<(u64, bool)>(id)) != Some(key) {
        let cx = StyleCx::of_env(ctx, &env);
        let color = |c| cx.color(c).egui();
        let c = &t.color;
        let mut style = (*ctx.style_of(theme)).clone();
        let v = &mut style.visuals;
        v.window_shadow = cx.surface(craft::ui::style::SurfaceKind::Floating).shadow.unwrap_or_default();
        v.popup_shadow = cx.surface(craft::ui::style::SurfaceKind::Popup).shadow.unwrap_or_default();
        v.window_fill = color(c.surface.raised);
        v.panel_fill = color(c.surface.panel);
        v.window_stroke = Stroke::new(t.stroke.thin, color(c.line.border));
        v.window_corner_radius = t.shape.radius.window.into();
        v.menu_corner_radius = t.shape.radius.surface.into();
        v.extreme_bg_color = color(c.surface.sunken);
        v.text_edit_bg_color = Some(color(c.surface.sunken));
        v.code_bg_color = color(c.surface.control);
        v.faint_bg_color = color(c.state.stripe);
        v.weak_text_color = Some(color(c.text.muted));
        v.selection.bg_fill = color(c.state.selected);
        v.selection.stroke = Stroke::new(t.stroke.focus, color(c.line.focus));
        v.hyperlink_color = color(c.accent.text);
        v.error_fg_color = color(c.status.bad.fg);
        v.warn_fg_color = color(c.status.warn.fg);
        let w = &mut v.widgets;
        for (widget, fill, edge) in [
            (&mut w.noninteractive, c.surface.panel, c.line.divider),
            (&mut w.inactive, c.surface.control, c.line.control_edge),
            (&mut w.hovered, c.state.hover, c.line.outline),
            (&mut w.active, c.state.pressed, c.line.focus),
            (&mut w.open, c.state.selected, c.line.outline),
        ] {
            widget.bg_fill = color(fill);
            widget.weak_bg_fill = color(fill);
            widget.bg_stroke = Stroke::new(t.stroke.thin, color(edge));
            widget.fg_stroke.color = color(c.text.normal);
            widget.corner_radius = t.shape.radius.control.into();
        }
        for (role, size) in [
            (TextStyle::Body, t.typography.body.size),
            (TextStyle::Button, t.typography.label.size),
            (TextStyle::Small, t.typography.caption.size),
            (TextStyle::Heading, t.typography.heading.size),
            (TextStyle::Monospace, t.typography.mono.size),
        ] {
            if let Some(font) = style.text_styles.get_mut(&role) {
                font.size = size;
            }
        }
        style.text_styles.insert(TextStyle::Heading, super::semibold(t.typography.heading.size));
        style.spacing.item_spacing = egui::vec2(t.space.gap.item, t.space.gap.row);
        style.spacing.button_padding = egui::vec2(t.space.pad.regular, t.space.gap.inline);
        ctx.set_style_of(theme, style);
        ctx.set_theme(theme);
        ctx.data_mut(|data| data.insert_temp(id, key));
    }
    ui.set_style(ctx.style_of(theme));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{VectorcraftApp, tests::panel_harness::Panel};
    use craft::theme::{Appearance, Contrast, Mode, Size, TextSize, contrast_ratio, resolve_sized};

    #[test]
    fn studio_chrome_preserves_legible_labels_and_visible_keyboard_focus() {
        let theme = crate::theme::vivid_theme().unwrap();
        for mode in [Mode::Light, Mode::Dark] {
            let appearance =
                Appearance { mode, contrast: Contrast::Standard, size: Size::Compact, text_size: TextSize::Small, reduced_motion: false };
            let c = resolve_sized(&theme, appearance, None, &crate::theme::app_sizes()).tokens.color;
            for fill in [c.surface.panel, c.surface.control, c.surface.raised, c.surface.sunken] {
                assert!(contrast_ratio(c.text.normal, fill) >= 4.5);
                assert!(contrast_ratio(c.text.muted, fill) >= 4.5);
                assert!(contrast_ratio(c.line.focus, fill) >= 3.0);
                assert!(contrast_ratio(c.line.control_edge, fill) >= 3.0);
            }
            for fill in [c.accent.strong, c.accent.strong_hover, c.accent.strong_pressed] {
                assert!(contrast_ratio(c.text.on_strong, fill) >= 4.5);
            }
            assert!(contrast_ratio(c.text.on_selected, c.state.selected) >= 4.5);
        }
    }

    #[test]
    fn raw_dialogs_follow_appearance_changes_in_an_open_window() {
        let app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        let mut panel = Panel::new(app, |app, ui| {
            install(ui, &app.session.prefs);
            assert_eq!(ui.visuals().panel_fill, ui.ctx().global_style().visuals.panel_fill);
        });
        panel.app().session.prefs.ui_brightness = "dark".into();
        panel.frame();
        assert!(panel.ctx().global_style().visuals.dark_mode);
        panel.app().session.prefs.ui_brightness = "light".into();
        panel.frame();
        assert!(!panel.ctx().global_style().visuals.dark_mode);
    }
}
