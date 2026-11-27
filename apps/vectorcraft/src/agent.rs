//! Starts the local agent connection in the existing window after a person chooses its file scope.
use craft::automation::{ControlRequest, security, server};
use craft::ui::runtime::windows::WindowHost;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use vectorcraft_engine::file_access::{self, AutomationRoots};

use super::App;
use vectorcraft_ui_egui::agent::ConnectionSetup;

pub(super) struct Started {
    listener: server::Listening,
    requests: mpsc::Receiver<ControlRequest>,
    roots: Arc<AutomationRoots>,
    setup: ConnectionSetup,
}

fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Generate a shell command which references a credential file. Never put its contents in a command.
pub(super) fn setup(port: u16, credentials: &Path, roots: &AutomationRoots) -> Result<ConnectionSetup, String> {
    let cli = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("vivid-cli");
    let utf8 = |p: &Path| p.to_str().map(str::to_owned).ok_or_else(|| "Agent setup needs paths representable as UTF-8".to_owned());
    let cli = utf8(&cli)?;
    let credentials = utf8(credentials)?;
    let mut args = vec!["mcp".to_owned(), "--connect".to_owned(), format!("127.0.0.1:{port}")];
    let (read, write) = roots.directories();
    for (flag, paths) in [("--automation-read-root", read), ("--automation-write-root", write)] {
        for path in paths {
            args.extend([flag.to_owned(), utf8(path)?]);
        }
    }
    let config = serde_json::json!({"mcpServers":{"vivid":{"command":cli,"args":args,"env":{"VIVID_CONTROL_TOKEN_FILE":credentials}}}});
    let stdio_json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    let mut codex_args =
        vec!["mcp".into(), "add".into(), "vivid".into(), "--env".into(), format!("VIVID_CONTROL_TOKEN_FILE={credentials}"), "--".into(), cli];
    codex_args.extend(args);
    let manual_command = format!("codex {}", codex_args.iter().map(|arg| quote(arg)).collect::<Vec<_>>().join(" "));
    Ok(ConnectionSetup { codex_args, manual_command, stdio_json })
}

fn register(args: Vec<String>) -> Result<(), String> {
    let mut paths = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("codex"))
        .collect::<Vec<_>>();
    paths.extend(["/opt/homebrew/bin/codex", "/usr/local/bin/codex", "/Applications/Codex.app/Contents/Resources/codex"].map(PathBuf::from));
    let codex =
        paths.into_iter().find(|path| path.is_file()).ok_or("Codex CLI could not be found. Use Manual setup in a terminal with Codex installed.")?;
    let status = std::process::Command::new(codex)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("Could not start Codex: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("Codex registration failed ({status}). Run the manual command in Terminal for details.")) }
}

pub(super) struct Registration {
    endpoint: Option<String>,
    result: mpsc::Receiver<Result<(), String>>,
}

fn poll_registration(app: &mut App, ctx: &egui::Context) {
    if std::mem::take(&mut app.app.agent.register_requested)
        && app.agent_registration.is_none()
        && let Some(setup) = &app.app.agent.setup
    {
        let args = setup.codex_args.clone();
        let (send, rx) = mpsc::channel();
        let repaint = ctx.clone();
        match std::thread::Builder::new().name("Register Vivid in Codex".into()).spawn(move || {
            let _ = send.send(register(args));
            repaint.request_repaint();
        }) {
            Ok(_) => {
                app.app.agent.registering = true;
                app.app.agent.registered = false;
                app.agent_registration = Some(Registration { endpoint: app.app.agent.endpoint.clone(), result: rx });
            }
            Err(e) => app.app.agent.error = Some(e.to_string()),
        }
    }
    let Some(registration) = &app.agent_registration else { return };
    let result = match registration.result.try_recv() {
        Ok(result) => result,
        Err(mpsc::TryRecvError::Empty) => return,
        Err(mpsc::TryRecvError::Disconnected) => Err("Registration stopped. Try again or use Manual setup.".into()),
    };
    if registration.endpoint == app.app.agent.endpoint {
        match result {
            Ok(()) => app.app.agent.registered = true,
            Err(e) => app.app.agent.error = Some(e),
        }
    }
    app.app.agent.registering = false;
    app.agent_registration = None;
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
    let setup = setup(listener.addr.port(), &file, &roots)?;
    Ok(Started { listener, requests, roots, setup })
}

pub(super) fn poll(app: &mut App, ctx: &egui::Context) {
    poll_registration(app, ctx);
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
            app.app.agent.setup = Some(started.setup);
            app.app.enable_agent(started.requests, started.roots);
            app.control_server = Some(started.listener);
        }
        Ok(_) => app.app.agent.error = Some("This window already has an automation scope. Open a new Vivid instance to choose another.".into()),
        Err(e) => app.app.agent.error = Some(e),
    }
}
