//! Local setup for the current drawing window. Registration and live presence are separate states.
use super::{Path, Value, VectorcraftApp, WindowHost};
use crate::theme::Brightness;

pub struct ConnectionSetup {
    pub codex_args: Vec<String>,
    pub manual_command: String,
    pub stdio_json: String,
}

#[derive(Default)]
pub(super) struct Dialog {
    pub open: bool,
    pub restore_focus: bool,
    focus_client: bool,
    other_client: bool,
}

pub(super) fn open(app: &mut VectorcraftApp) {
    app.agent.dialog.open = true;
    app.agent.dialog.focus_client = true;
    if app.agent.folder.is_empty()
        && let Some(dir) = app.session.active().and_then(|d| d.path.as_deref()).and_then(|p| Path::new(p).parent())
    {
        app.agent.folder = dir.to_string_lossy().into_owned();
    }
}

fn clients(app: &mut VectorcraftApp, ui: &mut egui::Ui) {
    for (other, label) in [(false, tl!("Codex")), (true, tl!("Other MCP clients"))] {
        let selected = other == app.agent.dialog.other_client;
        let button = ui.add(egui::Button::selectable(selected, label).min_size(egui::vec2(135.0, 30.0)));
        if selected && std::mem::take(&mut app.agent.dialog.focus_client) {
            button.request_focus();
        }
        if button.clicked() {
            app.agent.dialog.other_client = other;
        }
    }
}

fn sharing(app: &mut VectorcraftApp, ui: &mut egui::Ui, personal: bool) {
    ui.strong(tl!("Share an artwork folder"));
    if app.channel.is_some() {
        ui.horizontal_wrapped(|ui| {
            ui.label(tl!(super::connection(app)));
            if ui.add_enabled(personal && !app.agent.registering, egui::Button::new(tl!("Stop sharing"))).clicked() {
                app.agent.stop_requested = true;
            }
        });
        return;
    }
    let label = ui.label(tl!("Allow this window to read and write files in this folder."));
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 90.0).max(40.0);
        ui.add(egui::TextEdit::singleline(&mut app.agent.folder).desired_width(width)).labelled_by(label.id);
        if ui.add_enabled(personal && !app.agent.starting, egui::Button::new(tl!("Browse…"))).clicked() {
            crate::file_asks::ask(app, craft::host::PickRequest::folder("agent"), crate::file_asks::Owner::Free, |app, picked| {
                if let Some(path) = picked.first_path().and_then(|p| p.into_os_string().into_string().ok()) {
                    app.agent.folder = path;
                }
                Ok(Value::Null)
            });
        }
    });
    let ready = personal && !app.agent.starting && !app.agent.folder.trim().is_empty();
    if ui.add_enabled(ready, egui::Button::new(tl!("Start sharing"))).clicked() {
        app.agent.start_folder = Some(app.agent.folder.trim().to_owned());
        app.agent.starting = true;
        app.agent.error = None;
    }
}

fn instructions(app: &mut VectorcraftApp, ui: &mut egui::Ui, personal: bool) {
    sharing(app, ui, personal);
    ui.add_space(12.0);
    let other = app.agent.dialog.other_client;
    let ready = app.agent.setup.is_some();
    ui.strong(if other { tl!("Configure an MCP client") } else { tl!("Register Vivid in Codex") });
    if other {
        ui.label(tl!("Use the stdio server settings in your client’s MCP configuration."));
        if ui.add_enabled(ready, egui::Button::new(tl!("Copy MCP configuration"))).clicked()
            && let Some(setup) = &app.agent.setup
        {
            ui.ctx().copy_text(setup.stdio_json.clone());
        }
    } else {
        ui.label(tl!("Use this window for the vivid server in your local Codex configuration."));
        let label = if app.agent.registering { tl!("Adding…") } else { tl!("Add to Codex") };
        if ui.add_enabled(personal && ready && !app.agent.registering, egui::Button::new(label)).clicked() {
            app.agent.register_requested = true;
            app.agent.error = None;
        }
        if app.agent.registered {
            ui.label(tl!("Registered. Open a new Codex chat to connect."));
        }
        ui.collapsing(tl!("Manual setup"), |ui| {
            ui.label(tl!("Run the setup command in Terminal, then open a new Codex chat."));
            if ui.add_enabled(ready, egui::Button::new(tl!("Copy command"))).clicked()
                && let Some(setup) = &app.agent.setup
            {
                ui.ctx().copy_text(setup.manual_command.clone());
            }
        });
    }
    if app.channel.is_some() && !ready {
        ui.label(tl!("To generate setup instructions, start sharing from Vivid using an artwork folder."));
    }
    ui.add_space(12.0);
    ui.strong(tl!("Check the connection"));
    let prompt = tl!("Describe the active artboard and the current selection in Vivid.");
    ui.label(prompt);
    if ui.button(tl!("Copy prompt")).clicked() {
        ui.ctx().copy_text(prompt.to_string());
    }
    if let Some(error) = &app.agent.error {
        ui.label(error);
    }
}

pub(super) fn show(app: &mut VectorcraftApp, ctx: &egui::Context) {
    let width = (ctx.content_rect().width() - 60.0).clamp(160.0, 620.0);
    let dark = matches!(Brightness::parse(&app.session.prefs.ui_brightness), Some(Brightness::Dark | Brightness::MediumDark));
    let mut style = (*ctx.style_of(if dark { egui::Theme::Dark } else { egui::Theme::Light })).clone();
    let env = craft::ui::runtime::env::Env::of_root(ctx);
    let cx = craft::ui::style::StyleCx::of_env(ctx, &env);
    let colors = &env.tokens.color;
    let divider = egui::Stroke::new(1.0, cx.color(colors.line.divider).egui());
    style.visuals.selection.bg_fill = cx.color(colors.state.selected).egui();
    style.visuals.selection.stroke.color = cx.color(colors.text.normal).egui();
    style.visuals.widgets.active.bg_stroke.color = cx.color(colors.accent.solid).egui();
    style.visuals.window_fill = cx.color(colors.surface.panel).egui();
    style.spacing.item_spacing = egui::vec2(10.0, 7.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    let frame = egui::Frame::window(&style).inner_margin(22).corner_radius(12);
    let modal = egui::Modal::new(egui::Id::unique("vivid.agent.connect")).frame(frame).show(ctx, |ui| {
        ui.set_style(style);
        ui.set_width(width);
        ui.heading(egui::RichText::new(tl!("Connect Agent")).size(22.0));
        ui.add_space(6.0);
        ui.separator();
        let personal = !WindowHost::of(ctx).injected_pass() && !app.ui.answering_control;
        egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 158.0).clamp(80.0, 420.0)).show(ui, |ui| {
            ui.add_space(8.0);
            if width >= 460.0 {
                let row = ui.horizontal_top(|ui| {
                    let rail = ui.vertical(|ui| {
                        ui.set_width(146.0);
                        clients(app, ui);
                    });
                    ui.add_space(6.0);
                    ui.vertical(|ui| instructions(app, ui, personal));
                    rail.response.rect.right() + 6.0
                });
                ui.painter().vline(row.inner, row.response.rect.y_range(), divider);
            } else {
                ui.horizontal_wrapped(|ui| clients(app, ui));
                ui.separator();
                instructions(app, ui, personal);
            }
            ui.add_space(8.0);
        });
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(tl!("Done")).clicked() {
                ui.close();
            }
            if (app.channel.is_some() || app.agent.review.is_some() || !app.agent.activity.is_empty()) && ui.button(tl!("View activity")).clicked() {
                app.agent.open = true;
                ui.close();
            }
        });
    });
    if modal.should_close() {
        app.agent.dialog.open = false;
        app.agent.dialog.restore_focus = true;
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::panel_harness::Panel;

    #[test]
    fn keyboard_setup_returns_to_the_trigger_without_starting_sharing() {
        let app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        let mut panel = Panel::new(app, |app, ui| {
            super::super::button(app, ui);
            super::super::show(app, ui.ctx());
        });
        panel.room(egui::vec2(960.0, 800.0));
        panel.focus("Connect Agent");
        panel.key(egui::Key::Space, egui::Modifiers::NONE);
        assert!(panel.app().any_dialog_open());
        assert!(panel.app().agent.start_folder.is_none());
        let prompt = panel.rect("Copy prompt");
        let footer_gap = panel.rect("Done").top() - prompt.bottom();
        let steps_height = prompt.bottom() - panel.rect("Start sharing").top();
        assert!(footer_gap < steps_height, "the footer follows the steps on a tall window");

        panel.key(egui::Key::Escape, egui::Modifiers::NONE);
        assert!(!panel.app().agent.dialog.open);
        assert!(panel.focused("Connect Agent"));
    }
}
