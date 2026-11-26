//! Local MCP presence and the most recent reviewable path move in this window.
pub(crate) mod activity;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Weak};
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Instant, SystemTime, UNIX_EPOCH};
#[cfg(target_arch = "wasm32")]
use web_time::{Instant, SystemTime, UNIX_EPOCH};

use craft::ui::buttons::Button;
use craft::ui::contract::{Props, Show};
use craft::ui::runtime::{motion, windows::WindowHost};
use craft::ui::style::Variant;
use serde_json::{Value, json};
use vectorcraft_doc::{Document, NodeId, NodeKind};
use vectorcraft_engine::DocState;

use crate::VectorcraftApp;

#[derive(Default)]
pub struct AgentPanel {
    pub(crate) open: bool,
    pub setup: Option<String>,
    pub endpoint: Option<String>,
    pub error: Option<String>,
    pub start_folder: Option<String>,
    pub starting: bool,
    pub stop_requested: bool,
    folder: String,
    peers: BTreeMap<u32, (Instant, bool)>,
    review: Option<MoveReview>,
    activity: activity::Activity,
    pub(crate) executing_activity: Option<u64>,
}

impl AgentPanel {
    pub(crate) fn clear_connection(&mut self) {
        self.endpoint = None;
        self.setup = None;
        self.peers.clear();
    }
}

struct MoveReview {
    uid: u64,
    node: NodeId,
    name: String,
    before: (f64, f64),
    after: (f64, f64),
    step: (u64, u64),
    doc: Weak<Document>,
}

impl MoveReview {
    fn can_undo(&self, state: &DocState) -> bool {
        self.uid == state.uid
            && self.step == state.history.step()
            && self.doc.ptr_eq(&Arc::downgrade(&state.doc))
            && state.interaction.is_none()
            && state.undo_group.is_none()
    }
}

/// Descriptive metadata only; the transport authenticates and confines requests before dispatch.
pub(crate) fn presence(app: &mut VectorcraftApp, params: &Value) -> Result<Value, String> {
    let Some(id) = params["pid"].as_u64().and_then(|n| u32::try_from(n).ok()) else { return Err("missing MCP process ID".into()) };
    let now = motion::now();
    app.agent.peers.retain(|_, (last, _)| now.duration_since(*last) < Duration::from_secs(15));
    if params["online"] == false {
        app.agent.peers.remove(&id);
        activity::disconnected(app, id);
    } else if app.agent.peers.len() < 32 || app.agent.peers.contains_key(&id) {
        app.agent.peers.insert(id, (now, params["codex"] == true));
        if let Some(active) = params["active"].as_u64() {
            activity::reconcile(app, id, active, now);
        }
    }
    Ok(Value::Null)
}

pub(crate) fn target(app: &VectorcraftApp) -> Value {
    use std::sync::OnceLock;
    static INSTANCE: OnceLock<String> = OnceLock::new();
    let instance =
        INSTANCE.get_or_init(|| format!("{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()));
    app.session
        .active()
        .map_or(Value::Null, |d| json!({"window":instance, "uid":d.uid, "revision":d.revision, "artboard":app.view().map(|v| v.artboard)}))
}

pub(crate) fn move_path(app: &mut VectorcraftApp, p: &Value) -> Result<Value, String> {
    let state = app.session.active().ok_or("Open a drawing before moving a path")?;
    if p.get("target") != Some(&target(app)) {
        return Err("The drawing or artboard changed. Inspect the document again before moving the path.".into());
    }
    let node = NodeId(p["id"].as_u64().ok_or("Specify the path ID")?);
    if state.interaction.is_some() || state.undo_group.is_some() || state.global_edit.is_some() || !state.doc.is_editable(node) {
        return Err("Finish the current edit and choose an editable path".into());
    }
    let path = state.doc.node(node).filter(|n| matches!(n.kind, NodeKind::Path { .. })).ok_or("Choose a native vector path")?;
    let name = path.name.as_ref().filter(|s| !s.trim().is_empty()).ok_or("Name the path before requesting a reviewable move")?.clone();
    let before = path.geometric_bounds().ok_or("The path has no measurable bounds")?;
    let dx = p["dx"].as_f64().ok_or("Specify numeric dx")?;
    let dy = p["dy"].as_f64().ok_or("Specify numeric dy")?;
    let step = state.history.step();
    // The Move command follows selection; Transform takes explicit IDs and leaves other objects alone.
    let result = app.run("object.transform", json!({"ids":[node],"matrix":[1,0,0,1,dx,dy],"objects":true}))?;
    let state = app.session.active().ok_or("The document closed during the move")?;
    if state.history.step() == step {
        return Ok(json!({"changed":false,"result":result}));
    }
    let after = state.doc.node(node).and_then(|n| n.geometric_bounds()).ok_or("The move completed but the path bounds are unavailable")?;
    app.agent.review = Some(MoveReview {
        uid: state.uid,
        node,
        name: name.clone(),
        before: (before.x0, before.y0),
        after: (after.x0, after.y0),
        step: state.history.step(),
        doc: Arc::downgrade(&state.doc),
    });
    app.agent.open = true;
    Ok(json!({"changed":true,"id":node,"name":name,"before":[before.x0,before.y0],"after":[after.x0,after.y0]}))
}

pub(crate) fn connection(app: &VectorcraftApp) -> &'static str {
    let now = motion::now();
    let mut live = app.agent.peers.values().filter(|(last, _)| now.duration_since(*last) < Duration::from_secs(15));
    if live.clone().any(|(_, codex)| *codex) {
        "Codex connected"
    } else if live.next().is_some() {
        "MCP client connected"
    } else if app.channel.is_some() {
        "Waiting for a client"
    } else {
        "Disconnected"
    }
}

pub(crate) fn button(app: &mut VectorcraftApp, ui: &mut egui::Ui) {
    let status = connection(app);
    if !app.agent.peers.is_empty() {
        ui.ctx().request_repaint_after(Duration::from_secs(5));
    }
    let label = match status {
        "Codex connected" => tl!("Agent · Codex"),
        "MCP client connected" => tl!("Agent · MCP"),
        _ => tl!("Agent"),
    };
    let label =
        app.agent.activity.toolbar(ui.ctx()).map(|working| format!("{} · {}", tl!("Agent"), tl!(working))).unwrap_or_else(|| label.to_string());
    if Button::new(label).variant(Variant::GHOST).tooltip(tl!(status)).show(ui).clicks > 0 {
        app.agent.open = !app.agent.open;
        if app.agent.open
            && app.agent.folder.is_empty()
            && let Some(folder) = app.session.active().and_then(|d| d.path.as_deref()).and_then(|p| Path::new(p).parent())
        {
            app.agent.folder = folder.to_string_lossy().into_owned();
        }
    }
}

pub(crate) fn show(app: &mut VectorcraftApp, ctx: &egui::Context) {
    if !app.agent.open {
        return;
    }
    let mut open = true;
    egui::Window::new(tl!("Agent"))
        .id(egui::Id::unique("vivid.agent.review"))
        .open(&mut open)
        .default_pos(egui::pos2((ctx.content_rect().right() - 365.0).max(0.0), 42.0))
        .default_width(310.0)
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.strong(tl!(connection(app)));
            if let Some(d) = app.session.active() {
                ui.label(d.title());
            }
            if let Some(endpoint) = &app.agent.endpoint {
                ui.weak(endpoint);
            }
            let personal = !WindowHost::of(ctx).injected_pass() && !app.ui.answering_control;
            if app.channel.is_some() && ui.add_enabled(personal, egui::Button::new(tl!("Stop sharing"))).clicked() {
                app.agent.stop_requested = true;
            }
            if let Some(command) = &app.agent.setup {
                if ui.button(tl!("Copy Codex setup")).clicked() {
                    ctx.copy_text(command.clone());
                }
            } else if app.channel.is_none() {
                let label = ui.label(tl!("Artwork folder for agent reads and writes"));
                ui.text_edit_singleline(&mut app.agent.folder).labelled_by(label.id);
                if ui.add_enabled(personal && !app.agent.starting, egui::Button::new(tl!("Choose folder…"))).clicked() {
                    crate::file_asks::ask(app, craft::host::PickRequest::folder("agent"), crate::file_asks::Owner::Free, |app, picked| {
                        if let Some(path) = picked.first_path().and_then(|p| p.into_os_string().into_string().ok()) {
                            app.agent.folder = path;
                        }
                        Ok(Value::Null)
                    });
                }
                let allowed = !app.agent.starting && !app.agent.folder.trim().is_empty() && personal;
                if ui.add_enabled(allowed, egui::Button::new(tl!("Enable local connection"))).clicked() {
                    app.agent.start_folder = Some(app.agent.folder.trim().to_owned());
                    app.agent.starting = true;
                    app.agent.error = None;
                }
            }
            if let Some(error) = &app.agent.error {
                ui.label(error);
            }
            activity::show(&mut app.agent, ui, personal);
            if let Some(review) = &app.agent.review {
                ui.separator();
                ui.strong(tl!("Path move"));
                ui.label(&review.name);
                let pos = |(x, y): (f64, f64)| format!("({x:.2}, {y:.2})");
                ui.monospace(format!("{}  →  {}", pos(review.before), pos(review.after)));
                let state = app.session.active();
                let here = state.is_some_and(|d| d.uid == review.uid && d.doc.node(review.node).is_some());
                let eligible = state.is_some_and(|d| review.can_undo(d)) && !app.session.in_interaction();
                let node = review.node;
                ui.horizontal(|ui| {
                    if ui.add_enabled(here, egui::Button::new(tl!("Select path"))).clicked() {
                        let _ = app.run("select.set", json!({"ids":[node]}));
                    }
                    if ui.add_enabled(eligible, egui::Button::new(tl!("Undo move"))).clicked() {
                        match app.run("edit.undo", json!({})) {
                            Ok(_) => app.agent.review = None,
                            Err(e) => app.status(e),
                        }
                    }
                });
                if !eligible {
                    ui.weak(tl!("Undo is available only while this move is the latest edit in its document."));
                }
            }
        });
    app.agent.open = open;
}

#[cfg(test)]
mod tests {
    use super::*;
    use vectorcraft_engine::Session;

    #[test]
    fn only_the_inspected_path_moves_and_a_newer_edit_protects_native_undo() {
        let mut app = VectorcraftApp::new(Session::new(), Default::default());
        app.run("file.new", json!({})).unwrap();
        let id = app.run("path.create", json!({"d":"M 10 20 L 30 20 L 20 40 Z"})).unwrap()["id"].as_u64().unwrap();
        app.run("object.setProps", json!({"ids":[id],"name":"Signal stripe"})).unwrap();
        let other = app.run("shape.rectangle", json!({"x":90,"y":20,"width":15,"height":20})).unwrap()["id"].as_u64().unwrap();
        let bounds = |app: &VectorcraftApp, id| app.session.active().unwrap().doc.node(NodeId(id)).unwrap().geometric_bounds().unwrap();
        let original = bounds(&app, id);
        let rectangle = bounds(&app, other);
        let p = json!({"target":target(&app),"id":id,"dx":32,"dy":0});
        let result = move_path(&mut app, &p).unwrap();
        assert_eq!(result["changed"], true);
        assert!(bounds(&app, id).x0 > original.x0);
        assert_eq!(bounds(&app, other), rectangle);
        assert!(move_path(&mut app, &p).is_err());
        assert!(app.agent.review.as_ref().unwrap().can_undo(app.session.active().unwrap()));
        app.run("edit.undo", json!({})).unwrap();
        assert_eq!(bounds(&app, id), original);
        app.run("edit.redo", json!({})).unwrap();
        assert!(bounds(&app, id).x0 > original.x0);
        let p = json!({"target":target(&app),"id":id,"dx":2,"dy":0});
        move_path(&mut app, &p).unwrap();
        app.run("object.transform", json!({"ids":[other],"matrix":[1,0,0,1,1,0]})).unwrap();
        assert!(!app.agent.review.as_ref().unwrap().can_undo(app.session.active().unwrap()));
        app.run("file.new", json!({})).unwrap();
        assert!(move_path(&mut app, &p).is_err());
        assert!(!app.agent.review.as_ref().unwrap().can_undo(app.session.active().unwrap()));
    }
}
