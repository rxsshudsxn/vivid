//! Client-specific installation formats derived from one live window's MCP launch settings.
use serde_json::json;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AgentClient {
    #[default]
    Codex,
    Claude,
    OpenCode,
    Cursor,
    Other,
}

impl AgentClient {
    pub(super) const ALL: [Self; 5] = [Self::Codex, Self::Claude, Self::OpenCode, Self::Cursor, Self::Other];

    pub fn name(self) -> &'static str {
        match self {
            Self::Codex => "Codex",
            Self::Claude => "Claude",
            Self::OpenCode => "OpenCode",
            Self::Cursor => "Cursor",
            Self::Other => "Other",
        }
    }

    pub fn executable(self) -> Option<&'static str> {
        match self {
            Self::Codex => Some("codex"),
            Self::Claude => Some("claude"),
            Self::OpenCode => Some("opencode"),
            Self::Cursor | Self::Other => None,
        }
    }
}

pub struct ConnectionSetup {
    pub command: String,
    pub args: Vec<String>,
    pub credential_file: String,
}

impl ConnectionSetup {
    fn entry(&self) -> serde_json::Value {
        json!({"command": self.command, "args": self.args, "env": {"VIVID_CONTROL_TOKEN_FILE": self.credential_file}})
    }

    pub fn registration_args(&self, client: AgentClient) -> Vec<String> {
        let mut args = vec!["mcp".to_owned(), "add".to_owned(), "vivid".to_owned()];
        match client {
            AgentClient::Claude => {
                return vec!["mcp".into(), "add-json".into(), "--scope".into(), "user".into(), "vivid".into(), self.entry().to_string()];
            }
            AgentClient::OpenCode => args.push("--global".into()),
            AgentClient::Codex => {}
            AgentClient::Cursor | AgentClient::Other => return Vec::new(),
        }
        args.extend(["--env".into(), format!("VIVID_CONTROL_TOKEN_FILE={}", self.credential_file), "--".into(), self.command.clone()]);
        args.extend_from_slice(&self.args);
        args
    }

    pub(super) fn manual(&self, client: AgentClient) -> String {
        match client {
            AgentClient::Codex => {
                let args = self.registration_args(client).into_iter().map(|arg| format!("'{}'", arg.replace('\'', "'\\''"))).collect::<Vec<_>>();
                format!("codex {}", args.join(" "))
            }
            AgentClient::OpenCode => {
                let command: Vec<_> = std::iter::once(&self.command).chain(&self.args).collect();
                format!(
                    "{:#}",
                    json!({"mcp":{"servers":{"vivid":{"type":"local","command":command,"environment":{"VIVID_CONTROL_TOKEN_FILE": self.credential_file}}}}})
                )
            }
            _ => format!("{:#}", json!({"mcpServers":{"vivid":self.entry()}})),
        }
    }

    pub fn cursor_install_url(&self) -> String {
        let encoded = vectorcraft_format::base64_encode(self.entry().to_string().as_bytes());
        let query = encoded.replace('+', "%2B").replace('/', "%2F").replace('=', "%3D");
        format!("cursor://anysphere.cursor-deeplink/mcp/install?name=vivid&config={query}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn client_formats_launch_the_same_window_with_the_same_file_scope() {
        let s = ConnectionSetup {
            command: "/Test Apps/Vivid.app/vivid-cli".into(),
            args: [
                "mcp",
                "--connect",
                "127.0.0.1:19461",
                "--automation-read-root",
                "/Proofs/Pat's kit",
                "--automation-write-root",
                "/Proofs/Pat's kit",
            ]
            .map(String::from)
            .to_vec(),
            credential_file: "/Test Profile/local-token-file".into(),
        };
        let generic: Value = serde_json::from_str(&s.manual(AgentClient::Other)).unwrap();
        let entry = &generic["mcpServers"]["vivid"];
        let claude = s.registration_args(AgentClient::Claude);
        assert_eq!(&serde_json::from_str::<Value>(claude.last().unwrap()).unwrap(), entry);
        for client in [AgentClient::Codex, AgentClient::OpenCode] {
            let args = s.registration_args(client);
            let command = args.iter().position(|arg| arg == "--").unwrap() + 1;
            assert_eq!(args[command], entry["command"]);
            assert_eq!(json!(args[command + 1..]), entry["args"]);
            assert!(args.contains(&format!("VIVID_CONTROL_TOKEN_FILE={}", s.credential_file)));
        }
        let open: Value = serde_json::from_str(&s.manual(AgentClient::OpenCode)).unwrap();
        let open = &open["mcp"]["servers"]["vivid"];
        assert_eq!(open["environment"], entry["env"]);
        assert_eq!(&open["command"].as_array().unwrap()[1..], entry["args"].as_array().unwrap());
        let link = s.cursor_install_url();
        let data = link.split_once("&config=").unwrap().1.replace("%2B", "+").replace("%2F", "/").replace("%3D", "=");
        let decoded = vectorcraft_format::base64_decode(&data).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&decoded).unwrap(), *entry);
    }
}
