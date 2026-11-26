//! Starts the local agent connection in the existing window after a person chooses its file scope.
use craft::automation::{ControlRequest, security, server};
use craft::ui::runtime::windows::WindowHost;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use vectorcraft_engine::file_access::{self, AutomationRoots};

use super::App;

pub(super) struct Started {
    listener: server::Listening,
    requests: mpsc::Receiver<ControlRequest>,
    roots: Arc<AutomationRoots>,
    command: String,
}

fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Generate a shell command which references a credential file. Never put its contents in a command.
pub(super) fn setup(port: u16, credentials: &Path, roots: &AutomationRoots) -> Result<String, String> {
    let cli = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("vivid-cli");
    let quoted = |p: &Path| p.to_str().map(quote).ok_or_else(|| "Codex setup needs paths representable as UTF-8".to_owned());
    let (read, write) = roots.directories();
    let mut command =
        format!("codex mcp add vivid --env VIVID_CONTROL_TOKEN_FILE={} -- {} mcp --connect 127.0.0.1:{port}", quoted(credentials)?, quoted(&cli)?);
    for (flag, paths) in [("--automation-read-root", read), ("--automation-write-root", write)] {
        for path in paths {
            command.push_str(&format!(" {flag} {}", quoted(path)?));
        }
    }
    Ok(command)
}

fn start(folder: &Path, ctx: &egui::Context) -> Result<Started, String> {
    if !folder.is_absolute() {
        return Err("Enter the full path of an existing artwork folder".into());
    }
    let folder = folder.canonicalize().map_err(|e| format!("Cannot open artwork folder: {e}"))?;
    let roots = AutomationRoots::new(&[&folder], &[&folder])?.ok_or("Choose an artwork folder")?;
    let profile = super::prefs_dir::prefs_dir().ok_or("Vivid preferences folder is unavailable")?;
    std::fs::create_dir_all(&profile).map_err(|e| e.to_string())?;
    let dir = profile.canonicalize().map_err(|e| e.to_string())?;
    if dir.starts_with(&folder) || folder.starts_with(&dir) {
        return Err("Choose an artwork folder separate from Vivid preferences".into());
    }
    let file = dir.join("agent-control-token");
    let token = security::server_token(None, Some(&file)).map_err(|e| e.to_string())?;
    let (requests, listener) = server::listen(0, token, WindowHost::of(ctx)).map_err(|e| e.to_string())?;
    let command = setup(listener.addr.port(), &file, &roots)?;
    Ok(Started { listener, requests, roots, command })
}

pub(super) fn poll(app: &mut App, ctx: &egui::Context) {
    if std::mem::take(&mut app.app.agent.stop_requested) {
        app.app.stop_agent(ctx);
        drop(app.control_server.take());
    }
    if let Some(folder) = app.app.agent.start_folder.take() {
        let (send, rx) = mpsc::channel();
        let ctx = ctx.clone();
        match std::thread::Builder::new().name("Vivid agent setup".into()).spawn(move || {
            let _ = send.send(start(&PathBuf::from(folder), &ctx));
            ctx.request_repaint();
        }) {
            Ok(_) => app.agent_start = Some(rx),
            Err(e) => {
                app.app.agent.error = Some(e.to_string());
                app.app.agent.starting = false;
            }
        }
    }
    let Some(rx) = &app.agent_start else { return };
    let result = match rx.try_recv() {
        Ok(result) => result,
        Err(mpsc::TryRecvError::Empty) => return,
        Err(mpsc::TryRecvError::Disconnected) => Err("Agent setup stopped".into()),
    };
    app.agent_start = None;
    app.app.agent.starting = false;
    match result {
        Ok(started)
            if app.control_server.is_none()
                && app.app.agent_roots().map_or_else(
                    || file_access::confine_process(started.roots.clone()),
                    |existing| existing.directories() == started.roots.directories(),
                ) =>
        {
            app.app.agent.endpoint = Some(started.listener.addr.to_string());
            app.app.agent.setup = Some(started.command);
            app.app.enable_agent(started.requests, started.roots);
            app.control_server = Some(started.listener);
        }
        Ok(_) => app.app.agent.error = Some("This window already has an automation scope. Open a new Vivid instance to choose another.".into()),
        Err(e) => app.app.agent.error = Some(e),
    }
}
