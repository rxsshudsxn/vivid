//! Starts the local agent connection in the existing window after a person chooses its file scope.
use craft::automation::{ControlRequest, security, server};
use craft::ui::runtime::windows::WindowHost;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use vectorcraft_engine::file_access::{self, AutomationRoots};

use super::App;
use vectorcraft_ui_egui::agent::{AgentClient, ConnectionSetup};

pub(super) struct Started {
    listener: server::Listening,
    requests: mpsc::Receiver<ControlRequest>,
    roots: Arc<AutomationRoots>,
    setup: ConnectionSetup,
    scratch: Arc<tempfile::TempDir>,
    fallback: Arc<AutomationRoots>,
    credentials: tempfile::TempDir,
}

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
    Ok(ConnectionSetup { command: cli, args, credential_file: credentials })
}

fn register(client: AgentClient, args: Vec<String>, cursor_url: Option<String>) -> Result<(), String> {
    let mut command = if let Some(url) = cursor_url {
        let mut cmd = std::process::Command::new("/usr/bin/open");
        cmd.arg(url);
        cmd
    } else {
        let binary = client.executable().ok_or("Use manual setup for this client.")?;
        let mut dirs: Vec<_> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).filter(|dir| dir.is_absolute()).collect();
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
        if let Some(home) = std::env::var_os("HOME") {
            dirs.extend([".local/bin", ".opencode/bin"].map(|dir| PathBuf::from(&home).join(dir)));
        }
        if client == AgentClient::Codex {
            dirs.push("/Applications/Codex.app/Contents/Resources".into());
        }
        let path = dirs
            .iter()
            .map(|dir| dir.join(binary))
            .find(|path| path.is_file())
            .ok_or_else(|| format!("Could not find {binary}. Use Manual setup below."))?;
        let mut cmd = std::process::Command::new(path);
        cmd.args(args);
        cmd
    };
    let status = command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("Could not start {}: {e}", client.name()))?;
    if status.success() { Ok(()) } else { Err(format!("{} setup failed ({status}). Use Manual setup below.", client.name())) }
}

pub(super) struct Registration {
    client: AgentClient,
    endpoint: Option<String>,
    result: mpsc::Receiver<Result<(), String>>,
}

fn poll_registration(app: &mut App, ctx: &egui::Context) {
    if !app.app.agent.starting
        && app.agent_registration.is_none()
        && let Some(client) = app.app.agent.register_requested.take()
        && let Some(setup) = &app.app.agent.setup
    {
        let args = setup.registration_args(client);
        let cursor_url = (client == AgentClient::Cursor).then(|| setup.cursor_install_url());
        let (send, rx) = mpsc::channel();
        let repaint = ctx.clone();
        match std::thread::Builder::new().name("Register Vivid client".into()).spawn(move || {
            let _ = send.send(register(client, args, cursor_url));
            repaint.request_repaint();
        }) {
            Ok(_) => {
                app.app.agent.registering = true;
                app.app.agent.registered = None;
                app.agent_registration = Some(Registration { client, endpoint: app.app.agent.endpoint.clone(), result: rx });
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
            Ok(()) => app.app.agent.registered = Some(registration.client),
            Err(e) => app.app.agent.error = Some(e),
        }
    }
    app.app.agent.registering = false;
    app.agent_registration = None;
}

fn private_directory(parent: &Path) -> Result<tempfile::TempDir, String> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("vivid-session-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    builder.tempdir_in(parent).map_err(|e| e.to_string())
}

fn start(folder: &Path, scratch: Option<Arc<tempfile::TempDir>>, ctx: &egui::Context) -> Result<Started, String> {
    let scratch = match scratch {
        Some(dir) => dir,
        None => Arc::new(private_directory(&std::env::temp_dir())?),
    };
    let fallback = AutomationRoots::new(&[scratch.path()], &[scratch.path()])?.ok_or("Session storage unavailable")?;
    let folder = if folder.as_os_str().is_empty() { scratch.path() } else { folder };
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
    let credentials = private_directory(&dir)?;
    let file = credentials.path().join("agent-control-token");
    let token = security::server_token(None, Some(&file)).map_err(|e| e.to_string())?;
    let (requests, listener) = server::listen(0, token, WindowHost::of(ctx)).map_err(|e| e.to_string())?;
    let setup = setup(listener.addr.port(), &file, &roots)?;
    Ok(Started { listener, requests, roots, setup, scratch, fallback, credentials })
}

pub(super) fn poll(app: &mut App, ctx: &egui::Context) {
    poll_registration(app, ctx);
    if std::mem::take(&mut app.app.agent.stop_requested) {
        app.app.stop_agent(ctx);
        drop(app.control_server.take());
        app.agent_credentials = None;
    }
    if let Some(folder) = app.app.agent.start_folder.take() {
        let (send, rx) = mpsc::channel();
        let scratch = app.agent_scratch.clone();
        let ctx = ctx.clone();
        match std::thread::Builder::new().name("Vivid agent setup".into()).spawn(move || {
            let _ = send.send(start(&PathBuf::from(folder), scratch, &ctx));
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
                    || file_access::confine_process(started.fallback.clone()),
                    |existing| app.agent_scratch.is_some() || existing.directories() == started.roots.directories(),
                ) =>
        {
            if app.app.agent_roots().is_none() || app.agent_scratch.is_some() {
                app.agent_scratch = Some(started.scratch);
            }
            app.agent_credentials = Some(started.credentials);
            app.app.agent.endpoint = Some(started.listener.addr.to_string());
            app.app.agent.setup = Some(started.setup);
            app.app.enable_agent(started.requests, started.roots);
            app.control_server = Some(started.listener);
        }
        Ok(_) => app.app.agent.error = Some("This window already has an automation scope. Open a new Vivid instance to choose another.".into()),
        Err(e) => app.app.agent.error = Some(e),
    }
}
