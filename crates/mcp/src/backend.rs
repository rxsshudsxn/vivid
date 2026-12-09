//! Where MCP tool calls end up: a control-channel method call.

use std::net::{SocketAddr, ToSocketAddrs};

use craft::automation::args::{ControlOptions, EnvNames};
use craft::automation::client::ControlClient;
use serde_json::Value;

/// Something that answers control-channel methods (`engine.execute`, `document.inspect`,
/// `ui.pointer`, `ui.render`, `app.export`, …). See `vectorcraft_ui_egui::control` for the list.
pub trait Backend {
    /// Call one method. `Ok` carries the `result`, `Err` the error message.
    fn call(&mut self, method: &str, params: Value) -> Result<Value, String>;
    /// True when a real UI is attached (`ui.*` methods like `ui.key` / `ui.inspect` work).
    fn has_ui(&self) -> bool;
    /// Short human description ("headless", "remote 127.0.0.1:17979").
    fn describe(&self) -> String;
    /// An MCP client completed initialization. Headless sessions have no desktop presence.
    fn client_started(&mut self, _name: &str) {}
    /// Per-tool desktop receipts. Headless sessions have no window to notify.
    fn begin_tool(&mut self, _name: &str, _args: &Value) -> Result<(), String> {
        Ok(())
    }
    fn finish_tool(&mut self, _failed: bool) {}
    fn batch_group(&mut self, command: &str, params: Value) -> Result<Value, String> {
        self.call("engine.execute", serde_json::json!({"command":command,"params":params}))
    }
    /// Between batch steps, report how many have run. False means stop before the next step.
    fn batch_checkpoint(&mut self, _done: usize, _total: usize) -> Result<bool, String> {
        Ok(true)
    }
}

/// The control token a running app was started with: `VIVID_CONTROL_TOKEN`, else the
/// trimmed content of the file `VIVID_CONTROL_TOKEN_FILE` names. One place reads it, for
/// MCP and the CLI alike.
pub fn control_token() -> Result<String, String> {
    let names = EnvNames::for_app("VIVID");
    let options = ControlOptions::from_env(&names).map_err(|e| e.to_string())?;
    let missing = || format!("no control token: set {} (or {} to a file that holds it)", names.token, names.token_file);
    if let Some(token) = options.token {
        return Ok(token);
    }
    let file = options.token_file.ok_or_else(missing)?;
    let text = std::fs::read_to_string(&file).map_err(|e| format!("cannot read the control token file {}: {e}", file.display()))?;
    match text.trim() {
        "" => Err(missing()),
        token => Ok(token.to_owned()),
    }
}

/// A running VectorCraft app, reached through its loopback control port.
pub struct Remote {
    addr: String,
    sock: SocketAddr,
    token: String,
    client: Option<ControlClient>,
    expected_roots: Option<Value>,
    presence: Option<std::sync::mpsc::Sender<()>>,
    activity: Option<u64>,
    advertised: std::sync::Arc<std::sync::atomic::AtomicU64>,
    uncertain: bool,
    submitted: bool,
    stopped: bool,
}

impl Remote {
    /// Connect to `addr` (e.g. `127.0.0.1:17979`) with the app's control `token`, failing fast when
    /// nothing is listening.
    pub fn connect(addr: &str, token: &str) -> std::io::Result<Self> {
        let sock =
            addr.to_socket_addrs()?.next().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, format!("cannot resolve {addr}")))?;
        let client = ControlClient::connect(sock, token).map_err(std::io::Error::other)?;
        Ok(Self {
            addr: addr.to_string(),
            sock,
            token: token.to_string(),
            client: Some(client),
            expected_roots: None,
            presence: None,
            activity: None,
            advertised: Default::default(),
            uncertain: false,
            submitted: false,
            stopped: false,
        })
    }

    /// Confirm the desktop enforces exactly the CLI's scope, including after reconnecting.
    pub fn with_roots(mut self, roots: &vectorcraft_engine::file_access::AutomationRoots) -> Result<Self, String> {
        let scope = serde_json::json!(roots.directories());
        if self.call("automation.matchesRoots", scope.clone())? != Value::Bool(true) {
            return Err("start Vivid and vivid-cli with matching automation read and write roots".into());
        }
        self.expected_roots = Some(scope);
        Ok(self)
    }

    pub fn addr(&self) -> &str {
        &self.addr
    }

    #[cfg(test)]
    pub(crate) fn is_usable(&self) -> bool {
        self.client.as_ref().is_some_and(ControlClient::is_usable)
    }

    /// The open connection; a new one when the app closed the last (an idle connection, a restart)
    /// or it holds a line nobody asked for.
    fn open_client(&mut self, method: &str) -> Result<&mut ControlClient, String> {
        if !self.client.as_ref().is_some_and(ControlClient::is_usable) {
            self.client = None;
            let mut client = ControlClient::connect(self.sock, &self.token)
                .map_err(|e| format!("Vivid app at {} is not reachable: {e}; `{method}`: nothing was sent", self.addr))?;
            if let Some(scope) = &self.expected_roots
                && client.call("automation.matchesRoots", scope.clone())? != Value::Bool(true)
            {
                return Err("the desktop automation roots changed; reconnect with matching roots".into());
            }
            self.client = Some(client);
        }
        self.client.as_mut().ok_or_else(|| format!("Vivid app at {} is not reachable; `{method}`: nothing was sent", self.addr))
    }
}

impl Backend for Remote {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let mut params = params;
        if method == "engine.execute"
            && let Some(id) = self.activity
        {
            params["originActivity"] = Value::from(id);
        }
        let addr = self.addr.clone();
        let client = self.open_client(method)?;
        // The app can't stop what it runs, but a cancelled call stops waiting for it.
        let cancellable = vectorcraft_engine::cancel::is_cancellable();
        let result =
            if cancellable { client.call_until(method, params, &vectorcraft_engine::cancel::is_cancelled) } else { client.call(method, params) };
        match result {
            Ok(value) => {
                self.submitted |= value["background"] == true || value.get("pending").is_some_and(|v| !v.is_null() && v != false);
                Ok(value)
            }
            // The connection survived: the app answered with this error.
            Err(e) if !client.is_broken() => Err(e),
            Err(_) if cancellable && vectorcraft_engine::cancel::is_cancelled() => {
                self.uncertain = true;
                Err(format!(
                    "Vivid app at {addr}: `{method}` cancelled; the app may still finish what it was asked, which can't be stopped from here"
                ))
            }
            Err(e) => {
                self.uncertain = true;
                Err(format!("Vivid app at {addr}: `{method}` failed: {e}; operation may have completed; inspect state before retrying"))
            }
        }
    }

    fn begin_tool(&mut self, name: &str, args: &Value) -> Result<(), String> {
        if self.presence.is_none() {
            return Ok(());
        }
        self.uncertain = false;
        self.submitted = false;
        self.stopped = false;
        static TOOLS: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
        let Some(tool) = TOOLS.get_or_init(crate::tools::tool_definitions).iter().find(|t| t["name"] == name) else { return Ok(()) };
        let command = match name {
            "run_command" | "invoke_menu" => args["command"].as_str(),
            "command_run" => args["id"].as_str(),
            _ => None,
        }
        .and_then(vectorcraft_engine::cmd::find_command);
        let params = serde_json::json!({"pid": std::process::id(), "title": command.map(|c| c.label).or(tool["title"].as_str()),
            "edit": command.is_some_and(|c| c.journal) || matches!(name, "review_path_move" | "draw_path" | "draw_shape" | "set_paint" | "add_text" | "transform" | "apply_effect"),
            "read": tool["annotations"]["readOnlyHint"], "batch": name == "command_batch"});
        match self.open_client("agent.activity.begin")?.call("agent.activity.begin", params) {
            Ok(id) => {
                let id = id.as_u64().ok_or("Invalid desktop activity ID")?;
                self.activity = Some(id);
                self.advertised.store(id, std::sync::atomic::Ordering::Release);
            }
            Err(e) if e.contains("unknown method `agent.activity.begin`") => (), // Older desktop.
            Err(e) => return Err(e),
        }
        Ok(())
    }

    fn finish_tool(&mut self, failed: bool) {
        let Some(id) = self.activity.take() else { return };
        let state = if self.uncertain {
            "unknown"
        } else if self.stopped {
            "stopped"
        } else if failed {
            "failed"
        } else if self.submitted {
            "submitted"
        } else {
            "completed"
        };
        // The client's cancellation scope must not suppress the receipt for work that stopped.
        if let Ok(c) = self.open_client("agent.activity.end") {
            let _ = c.call("agent.activity.end", serde_json::json!({"id":id,"state":state}));
        }
        self.advertised.store(0, std::sync::atomic::Ordering::Release);
    }

    fn batch_group(&mut self, command: &str, params: Value) -> Result<Value, String> {
        let mut request = serde_json::json!({"command":command,"params":params});
        if let Some(id) = self.activity {
            request["agentActivity"] = Value::from(id);
        }
        self.call("engine.execute", request)
    }

    fn batch_checkpoint(&mut self, done: usize, total: usize) -> Result<bool, String> {
        let mut proceed = !vectorcraft_engine::cancel::is_cancelled();
        if let Some(id) = self.activity {
            let c = self.open_client("agent.activity.progress")?;
            let reply = c.call("agent.activity.progress", serde_json::json!({"id":id,"done":done,"total":total}))?;
            proceed &= reply == true;
        }
        self.stopped = !proceed && done < total;
        Ok(proceed)
    }

    fn client_started(&mut self, name: &str) {
        let Some(roots) = self.expected_roots.clone() else { return };
        if self.presence.is_some() {
            return;
        }
        let (stop, stopped) = std::sync::mpsc::channel();
        let (sock, token) = (self.sock, self.token.clone());
        let advertised = self.advertised.clone();
        let codex = name.to_ascii_lowercase().contains("codex");
        // Presence is independent of tool throughput. Abruptly lost clients expire in the window.
        if std::thread::Builder::new()
            .name("MCP desktop presence".into())
            .spawn(move || {
                use std::sync::mpsc::RecvTimeoutError;
                let mut client = None;
                let mut online = true;
                loop {
                    if client.is_none() && online {
                        client = ControlClient::connect(sock, &token).ok().filter(|c| c.is_usable());
                        if let Some(c) = &mut client
                            && c.call("automation.matchesRoots", roots.clone()).ok() != Some(Value::Bool(true))
                        {
                            client = None;
                        }
                    }
                    if let Some(c) = &mut client
                        && c.call("agent.presence", serde_json::json!({"pid":std::process::id(),"online":online,"codex":codex,"active":advertised.load(std::sync::atomic::Ordering::Acquire)})).is_err()
                    {
                        client = None;
                    }
                    if !online {
                        break;
                    }
                    online = matches!(stopped.recv_timeout(std::time::Duration::from_secs(4)), Err(RecvTimeoutError::Timeout));
                }
            })
            .is_ok()
        {
            self.presence = Some(stop);
        }
    }

    fn has_ui(&self) -> bool {
        true
    }

    fn describe(&self) -> String {
        format!("remote {}", self.addr)
    }
}
