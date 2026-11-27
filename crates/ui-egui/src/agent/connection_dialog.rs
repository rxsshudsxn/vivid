//! Local setup for the current drawing window. Registration and live presence are separate states.
use super::{AgentClient, Value, VectorcraftApp, WindowHost};
use crate::theme::Brightness;

#[derive(Default)]
pub(super) struct Dialog {
    pub open: bool,
    pub restore_focus: bool,
    focus_client: bool,
    client: AgentClient,
}

pub(super) fn open(app: &mut VectorcraftApp) {
    app.agent.dialog.open = true;
    app.agent.dialog.focus_client = true;
}

fn clients(app: &mut VectorcraftApp, ui: &mut egui::Ui) {
    for client in AgentClient::ALL {
        let label = tl!(client.name());
        let selected = client == app.agent.dialog.client;
        let button = ui.add(egui::Button::selectable(selected, label).min_size(egui::vec2(135.0, 30.0)));
        if selected && std::mem::take(&mut app.agent.dialog.focus_client) {
            button.request_focus();
        }
        if button.clicked() {
            app.agent.dialog.client = client;
        }
    }
}

fn step(ui: &mut egui::Ui, number: u8, title: &str, completed: bool) {
    ui.horizontal(|ui| {
        let (mark, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
        let fill = if completed { ui.visuals().selection.bg_fill } else { ui.visuals().faint_bg_color };
        let ink = ui.visuals().strong_text_color();
        ui.painter().circle(mark.center(), 10.5, fill, egui::Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color));
        if completed {
            let c = mark.center();
            ui.painter().line_segment([c + egui::vec2(-4., 0.), c + egui::vec2(-1., 3.)], (1.5, ink));
            ui.painter().line_segment([c + egui::vec2(-1., 3.), c + egui::vec2(4., -4.)], (1.5, ink));
        } else {
            ui.painter().text(mark.center(), egui::Align2::CENTER_CENTER, number.to_string(), egui::FontId::proportional(13.0), ink);
        }
        ui.strong(title);
    });
}

fn folder(app: &mut VectorcraftApp, ui: &mut egui::Ui, personal: bool) {
    ui.label(tl!("Choose an artwork folder only for file imports and exports."));
    ui.horizontal_wrapped(|ui| {
        if ui.add_enabled(personal && !app.agent.starting, egui::Button::new(tl!("Browse…"))).clicked() {
            crate::file_asks::ask(app, craft::host::PickRequest::folder("agent"), crate::file_asks::Owner::Free, |app, picked| {
                if let Some(path) = picked.first_path().and_then(|p| p.into_os_string().into_string().ok()) {
                    app.agent.folder = path;
                }
                Ok(Value::Null)
            });
        }
    });
}

fn manual(app: &mut VectorcraftApp, ui: &mut egui::Ui, client: AgentClient, personal: bool) {
    ui.label(match client {
        AgentClient::Codex => tl!("Run this command in Terminal, then open a fresh Codex chat."),
        AgentClient::Claude => tl!("For Claude Desktop, merge this entry into claude_desktop_config.json and restart Claude."),
        AgentClient::Cursor => tl!("Merge this entry into ~/.cursor/mcp.json, then enable vivid in Cursor’s MCP settings."),
        AgentClient::OpenCode => tl!("Merge this entry into your OpenCode 2 opencode.json or opencode.jsonc configuration."),
        AgentClient::Other => tl!("Merge this entry into your client’s MCP settings. Use its stdio format if the keys differ."),
    });
    if let Some(setup) = &app.agent.setup {
        let code = setup.manual(client);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            egui::ScrollArea::both().id_salt(("agent-config", client.name())).max_height(135.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(&code).monospace()).extend().selectable(true));
            });
        });
        let label = if client == AgentClient::Codex { tl!("Copy command") } else { tl!("Copy configuration") };
        if ui.button(label).clicked() {
            ui.ctx().copy_text(code);
        }
    } else if app.channel.is_none() {
        ui.label(tl!("Start sharing to generate settings for this window."));
        let ready = personal && !app.agent.starting;
        if ui.add_enabled(ready, egui::Button::new(tl!("Start sharing"))).clicked() {
            start_sharing(app);
        }
    } else {
        ui.label(tl!("Start sharing from Vivid with an artwork folder to generate these settings."));
    }
}

fn start_sharing(app: &mut VectorcraftApp) {
    app.agent.start_folder = Some(app.agent.folder.trim().to_owned());
    app.agent.starting = true;
    app.agent.error = None;
}

fn connect(app: &mut VectorcraftApp, ui: &mut egui::Ui, client: AgentClient, personal: bool) {
    if app.channel.is_none() {
        ui.label(tl!("Inspect and edit the open drawing in this window."));
        if !app.agent.folder.is_empty() {
            ui.label(&app.agent.folder);
        }
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.label(tl!(super::connection(app)));
            if ui.add_enabled(personal && !app.agent.registering, egui::Button::new(tl!("Stop sharing"))).clicked() {
                app.agent.stop_requested = true;
            }
        });
    }
    let (hint, label) = match client {
        AgentClient::Codex => (tl!("Add this window to your Codex MCP servers."), tl!("Add to Codex")),
        AgentClient::Claude => (tl!("Register this window in Claude Code, or use manual setup for Claude Desktop."), tl!("Add to Claude Code")),
        AgentClient::OpenCode => (tl!("Register this window in your OpenCode 2 user configuration."), tl!("Add to OpenCode")),
        AgentClient::Cursor => (tl!("Open Cursor to review and install the Vivid MCP server."), tl!("Add to Cursor")),
        AgentClient::Other => return manual(app, ui, client, personal),
    };
    ui.label(hint);
    let can_start = app.channel.is_none();
    let ready = personal && !app.agent.starting && !app.agent.registering && (app.agent.setup.is_some() || can_start);
    if ui.add_enabled(ready, egui::Button::new(label).min_size(egui::vec2(0., 30.))).clicked() {
        if can_start {
            start_sharing(app);
        }
        app.agent.register_requested = Some(client);
        app.agent.error = None;
    }
    if app.agent.registered == Some(client) {
        ui.label(match client {
            AgentClient::Cursor => tl!("Finish the installation in Cursor, then open a chat."),
            _ => tl!("Registered. Open a fresh session in your agent to connect."),
        });
    }
    ui.push_id(client.name(), |ui| ui.collapsing(tl!("Manual setup"), |ui| manual(app, ui, client, personal)));
}

fn instructions(app: &mut VectorcraftApp, ui: &mut egui::Ui, personal: bool) {
    let client = app.agent.dialog.client;
    let connected = matches!(super::connection(app), "Codex connected" | "MCP client connected");
    step(ui, 1, tl!("Vivid desktop is running"), true);
    ui.add_space(10.0);
    let title = match client {
        AgentClient::Codex => tl!("Connect to Codex"),
        AgentClient::Claude => tl!("Connect to Claude"),
        AgentClient::OpenCode => tl!("Connect to OpenCode"),
        AgentClient::Cursor => tl!("Connect to Cursor"),
        AgentClient::Other => tl!("Connect another agent"),
    };
    step(ui, 2, title, false);
    ui.indent("client-setup", |ui| {
        connect(app, ui, client, personal);
        ui.collapsing(tl!("File access…"), |ui| {
            if app.channel.is_some() {
                if let Some(roots) = app.agent_roots() {
                    ui.label(roots.describe());
                }
                ui.label(tl!("Stop sharing to choose a different folder and reconnect."));
            } else {
                folder(app, ui, personal);
                if !app.agent.folder.is_empty() && ui.add_enabled(personal, egui::Button::new(tl!("Use private session folder"))).clicked() {
                    app.agent.folder.clear();
                }
            }
        });
        if let Some(error) = &app.agent.error {
            ui.label(error);
        }
    });
    ui.add_space(10.0);
    step(ui, 3, tl!("Try a prompt in your agent"), false);
    ui.indent("client-prompts", |ui| {
        if connected {
            ui.label(tl!("Agent Ready"));
        }
        ui.label(tl!("Choose a prompt to copy into your chat."));
        for prompt in [tl!("Describe my active artboard."), tl!("List the named paths in this drawing.")] {
            if ui.button(prompt).on_hover_text(tl!("Copy prompt")).clicked() {
                ui.ctx().copy_text(prompt.to_string());
            }
        }
    });
}

pub(super) fn show(app: &mut VectorcraftApp, ctx: &egui::Context) {
    let width = (ctx.content_rect().width() - 60.0).clamp(160.0, 700.0);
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
        ui.heading(egui::RichText::new(tl!("Connect an agent")).size(22.0));
        ui.add_space(6.0);
        ui.separator();
        let personal = !WindowHost::of(ctx).injected_pass() && !app.ui.answering_control;
        egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 158.0).clamp(80.0, 530.0)).show(ui, |ui| {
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
        let prompt = panel.rect("List the named paths in this drawing.");
        let footer_gap = panel.rect("Done").top() - prompt.bottom();
        let steps_height = prompt.bottom() - panel.rect("Add to Codex").top();
        assert!(footer_gap < steps_height, "the footer follows the steps on a tall window");

        panel.key(egui::Key::Escape, egui::Modifiers::NONE);
        assert!(!panel.app().agent.dialog.open);
        assert!(panel.focused("Connect Agent"));
    }
    #[test]
    fn one_click_from_an_untitled_drawing_uses_private_storage() {
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        app.run("file.new", serde_json::json!({})).unwrap();
        open(&mut app);
        let mut panel = Panel::new(app, |app, ui| show(app, ui.ctx()));
        panel.room(egui::vec2(960.0, 800.0));
        panel.click("Add to Codex");
        assert_eq!(panel.app().agent.start_folder.as_deref(), Some(""));
        assert_eq!(panel.app().agent.register_requested, Some(AgentClient::Codex));
    }
    #[test]
    fn ready_requires_a_live_peer_and_reverts_after_disconnect() {
        let app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        let mut panel = Panel::new(app, super::super::button);
        panel.app().agent.registered = Some(AgentClient::Codex);
        panel.frame();
        panel.rect("Connect Agent");
        for codex in [true, false] {
            super::super::presence(&mut panel.app(), &serde_json::json!({"pid":42,"codex":codex})).unwrap();
            panel.frame();
            panel.rect("Agent Ready");
            super::super::presence(&mut panel.app(), &serde_json::json!({"pid":42,"online":false})).unwrap();
            panel.frame();
            panel.rect("Connect Agent");
        }
    }
}
