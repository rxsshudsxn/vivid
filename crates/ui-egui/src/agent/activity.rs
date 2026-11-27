//! In-memory receipts for live requests. Only a confirmed result settles a request.
use super::{AgentPanel, Duration, Instant, Value, VectorcraftApp, json, motion};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Running,
    Completed,
    Failed,
    Submitted,
    Stopped,
    Unknown,
}

struct Request {
    id: u64,
    pid: u32,
    started: Instant,
    title: String,
    document: String,
    reading: bool,
    editing: bool,
    batch: bool,
    stop: bool,
    displaced: bool,
    progress: Option<(u64, u64)>,
    outcome: Outcome,
    group: Option<u64>,
}

impl Request {
    fn status(&self) -> &'static str {
        match self.outcome {
            Outcome::Running if self.stop => "Stop requested",
            Outcome::Running if self.reading => "Inspecting",
            Outcome::Running if self.batch => "Running batch",
            Outcome::Running if self.editing => "Editing",
            Outcome::Running => "Working",
            Outcome::Completed => "Completed",
            Outcome::Failed => "Request failed",
            Outcome::Submitted => "Submitted to Vivid",
            Outcome::Stopped => "Stopped between steps",
            Outcome::Unknown => "Outcome unknown",
        }
    }
}

pub(super) struct Activity {
    recent: VecDeque<Request>,
    next: u64,
    announced: Option<(u64, &'static str)>,
}

impl Default for Activity {
    fn default() -> Self {
        use std::hash::BuildHasher;
        // A restarted window must not settle another window's old receipt. Keep IDs exactly representable in JSON clients.
        let seed = std::collections::hash_map::RandomState::new().hash_one(0u8) >> 13;
        Self { next: seed, recent: Default::default(), announced: None }
    }
}

impl Activity {
    pub(super) fn is_empty(&self) -> bool {
        self.recent.is_empty()
    }

    pub(crate) fn has_group(&self) -> bool {
        self.recent.iter().any(|r| r.group.is_some())
    }

    pub(super) fn toolbar(&mut self, ctx: &egui::Context) -> Option<&'static str> {
        use craft::ui::runtime::access::{Politeness, announce};
        if let Some(r) = self.recent.front() {
            let key = (r.id, r.status());
            if self.announced != Some(key) {
                announce(ctx, format!("{} · {}", tl!(r.status()), tl!(&r.title)), Politeness::Polite);
                self.announced = Some(key);
            }
        }
        self.recent.iter().find(|r| r.outcome == Outcome::Running).map(|r| r.status())
    }

    fn record(&mut self, id: &Value) -> Result<&mut Request, String> {
        self.recent.iter_mut().find(|r| Some(r.id) == id.as_u64()).ok_or_else(|| "Unknown activity in this window".into())
    }
}

pub(crate) fn begin(app: &mut VectorcraftApp, p: &Value) -> Result<Value, String> {
    let pid = p["pid"].as_u64().and_then(|n| u32::try_from(n).ok()).ok_or("Missing client ID")?;
    let title = p["title"].as_str().filter(|s| !s.is_empty() && s.len() <= 256).ok_or("Missing tool title")?;
    let document = app.session.active().map(|d| d.title()).unwrap_or_default();
    let activity = &mut app.agent.activity;
    if activity.recent.len() >= 8 {
        let removable = activity.recent.iter().rposition(|r| !matches!(r.outcome, Outcome::Running | Outcome::Unknown));
        activity.recent.remove(removable.ok_or("Review unresolved requests in the Agent panel before starting more work")?);
    }
    activity.next = activity.next.checked_add(1).ok_or("Start a new window for further requests")?;
    activity.recent.push_front(Request {
        id: activity.next,
        pid,
        started: motion::now(),
        title: title.into(),
        document,
        reading: p["read"] == true,
        editing: p["edit"] == true,
        batch: p["batch"] == true,
        stop: false,
        displaced: false,
        progress: None,
        outcome: Outcome::Running,
        group: None,
    });
    Ok(json!(activity.next))
}

pub(crate) fn progress(app: &mut VectorcraftApp, p: &Value) -> Result<Value, String> {
    let r = app.agent.activity.record(&p["id"])?;
    let done = p["done"].as_u64().ok_or("Missing step count")?;
    let total = p["total"].as_u64().ok_or("Missing batch length")?;
    if !r.batch || done > total || r.progress.is_some_and(|(prev, n)| done < prev || total != n) {
        return Err("Invalid batch progress".into());
    }
    r.progress = Some((done, total));
    Ok(json!(r.outcome == Outcome::Running && !r.stop))
}

pub(crate) fn end(app: &mut VectorcraftApp, p: &Value) -> Result<Value, String> {
    let r = app.agent.activity.record(&p["id"])?;
    r.outcome = match p["state"].as_str() {
        Some("completed") => Outcome::Completed,
        Some("failed") => Outcome::Failed,
        Some("stopped") => Outcome::Stopped,
        Some("submitted") => Outcome::Submitted,
        Some("unknown") => Outcome::Unknown,
        _ => return Err("Invalid activity result".into()),
    };
    close_owned_group(&mut app.session, r);
    Ok(Value::Null)
}

fn close_owned_group(session: &mut vectorcraft_engine::Session, r: &mut Request) {
    if let Some(group) = r.group.take()
        && session.explicit_group_generation() == Some(group)
    {
        session.end_undo_group(false);
    }
}

/// A canvas gesture or another command gets a separate undo entry.
pub(crate) fn yield_group(app: &mut VectorcraftApp) {
    for r in &mut app.agent.activity.recent {
        if r.group.is_some() && app.agent.executing_activity != Some(r.id) {
            close_owned_group(&mut app.session, r);
            r.stop = true;
            r.displaced = true;
        }
    }
}

pub(crate) fn before_command(app: &mut VectorcraftApp, id: &str) -> Result<(), String> {
    if let Some(origin) = app.agent.executing_activity
        && app.agent.activity.recent.iter().any(|r| r.id == origin && r.displaced)
    {
        return Err("The batch stopped because a separate edit began".into());
    }
    if app.agent.activity.has_group()
        && vectorcraft_engine::find_command(id).is_none_or(|cmd| {
            cmd.journal || matches!(id, "edit.undo" | "edit.redo" | "edit.undoGroup.begin" | "edit.undoGroup.end" | "document.activate")
        })
    {
        yield_group(app);
    }
    Ok(())
}

pub(crate) fn group_command(app: &mut VectorcraftApp, request: &Value, command: &str, params: Value) -> Result<Value, String> {
    let r = app.agent.activity.record(request)?;
    if !r.batch {
        return Err("Undo grouping requires a batch".into());
    }
    if command == "edit.undoGroup.begin" {
        if r.outcome != Outcome::Running
            || app.session.explicit_group_generation().is_some()
            || app.session.documents().iter().any(|d| d.undo_group.is_some() || d.interaction.is_some())
        {
            return Err("Finish the current edit before starting an undo group".into());
        }
        let result = app.run(command, params)?;
        app.agent.activity.record(request)?.group = app.session.explicit_group_generation();
        Ok(result)
    } else if r.displaced {
        Ok(Value::Null) // Already closed before the other edit began.
    } else if r.group.is_some() && r.group.take() == app.session.explicit_group_generation() {
        app.run(command, params)
    } else {
        Err("The batch undo group has already closed".into())
    }
}

pub(crate) fn expire(app: &mut VectorcraftApp, now: Instant) {
    for r in &mut app.agent.activity.recent {
        if r.outcome != Outcome::Running {
            continue;
        }
        let last = app.agent.peers.get(&r.pid).map_or(r.started, |(seen, _)| *seen);
        if app.channel.is_none() || now.saturating_duration_since(last) >= Duration::from_secs(15) {
            r.outcome = Outcome::Unknown;
            close_owned_group(&mut app.session, r);
        }
    }
}

/// A live client has moved on while its terminal receipt never arrived.
pub(crate) fn reconcile(app: &mut VectorcraftApp, pid: u32, active: u64, now: Instant) {
    for r in &mut app.agent.activity.recent {
        if r.pid == pid && r.id != active && r.outcome == Outcome::Running && now.saturating_duration_since(r.started) >= Duration::from_secs(8) {
            r.outcome = Outcome::Unknown;
            close_owned_group(&mut app.session, r);
        }
    }
}

pub(crate) fn disconnected(app: &mut VectorcraftApp, pid: u32) {
    for r in &mut app.agent.activity.recent {
        if r.pid == pid && r.outcome == Outcome::Running {
            r.outcome = Outcome::Unknown;
            close_owned_group(&mut app.session, r);
        }
    }
}

pub(crate) fn inspect(panel: &AgentPanel) -> Value {
    panel.activity.recent.iter().map(|r| json!({"id":r.id,"title":r.title,"document":r.document,"status":r.status(),"steps":r.progress})).collect()
}

pub(super) fn show(panel: &mut AgentPanel, ui: &mut egui::Ui, personal: bool) {
    if panel.activity.recent.is_empty() {
        return;
    }
    ui.separator();
    ui.strong(tl!("Recent activity"));
    let mut dismiss = None;
    egui::ScrollArea::vertical().max_height(170.0).show(ui, |ui| {
        for r in &mut panel.activity.recent {
            ui.push_id(r.id, |ui| {
                ui.label(format!("{} · {}", tl!(r.status()), tl!(&r.title)));
                if !r.document.is_empty() {
                    ui.label(&r.document);
                }
                if let Some((done, total)) = r.progress {
                    ui.label(format!("{done} / {total} {}", tl!("steps processed")));
                }
                if r.batch
                    && r.outcome == Outcome::Running
                    && ui.add_enabled(personal && !r.stop, egui::Button::new(tl!("Stop after current step"))).clicked()
                {
                    r.stop = true;
                }
                if r.outcome == Outcome::Unknown {
                    ui.label(tl!("Check the drawing and its history before retrying."));
                    if ui.add_enabled(personal, egui::Button::new(tl!("Mark reviewed"))).clicked() {
                        dismiss = Some(r.id);
                    }
                }
            });
        }
    });
    if let Some(id) = dismiss {
        panel.activity.recent.retain(|r| r.id != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vectorcraft_engine::Session;

    #[test]
    fn a_lost_batch_keeps_its_edits_and_can_never_close_a_later_group() {
        let mut app = VectorcraftApp::new(Session::new(), Default::default());
        app.run("file.new", json!({})).unwrap();
        let batch = || json!({"pid":1,"title":"Run several commands","batch":true});
        let first = begin(&mut app, &batch()).unwrap();
        group_command(&mut app, &first, "edit.undoGroup.begin", json!({})).unwrap();
        app.agent.executing_activity = first.as_u64();
        app.run("path.create", json!({"d":"M0 0 L20 20"})).unwrap();
        app.agent.executing_activity = None;
        let edited = app.session.active().unwrap().doc.clone();
        disconnected(&mut app, 1);
        assert!(app.session.explicit_group_generation().is_none());
        assert_eq!(inspect(&app.agent)[0]["status"], "Outcome unknown");
        assert!(std::sync::Arc::ptr_eq(&app.session.active().unwrap().doc, &edited));
        app.run("edit.undo", json!({})).unwrap();
        assert!(!std::sync::Arc::ptr_eq(&app.session.active().unwrap().doc, &edited));
        let second = begin(&mut app, &batch()).unwrap();
        group_command(&mut app, &second, "edit.undoGroup.begin", json!({})).unwrap();
        let current = app.session.explicit_group_generation().unwrap();
        assert!(group_command(&mut app, &first, "edit.undoGroup.end", json!({})).is_err());
        end(&mut app, &json!({"id":first,"state":"unknown"})).unwrap();
        assert_eq!(app.session.explicit_group_generation(), Some(current));
        app.agent.executing_activity = second.as_u64();
        app.run("path.create", json!({"d":"M20 20 L30 30"})).unwrap();
        let prefix = app.session.active().unwrap().doc.clone();
        app.agent.executing_activity = None;
        app.run("shape.rectangle", json!({"x":0,"y":0,"width":20,"height":10})).unwrap();
        assert!(app.session.explicit_group_generation().is_none());
        app.agent.executing_activity = second.as_u64();
        assert!(app.run("path.create", json!({"d":"M30 30 L40 40"})).is_err());
        group_command(&mut app, &second, "edit.undoGroup.end", json!({})).unwrap();
        app.agent.executing_activity = None;
        app.run("edit.undo", json!({})).unwrap();
        assert!(std::sync::Arc::ptr_eq(&app.session.active().unwrap().doc, &prefix));
    }
}
