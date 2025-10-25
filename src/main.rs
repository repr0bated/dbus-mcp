use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use zbus::Connection;

#[derive(Debug, Serialize, Deserialize)]
struct McpRequest {
    jsonrpc: String,
    id: Option<Value>,
    method: String,
    params: Option<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct McpResponse {
    jsonrpc: String,
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<McpError>,
}

#[derive(Debug, Serialize, Deserialize)]
struct McpError {
    code: i32,
    message: String,
}

struct McpServer {
    orchestrator: Option<zbus::Proxy<'static>>,
}

impl McpServer {
    async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let connection = Connection::session().await?;

        let orchestrator = zbus::ProxyBuilder::new(&connection)
            .destination("org.wayfire.Orchestrator")?
            .path("/org/wayfire/Orchestrator")?
            .interface("org.wayfire.Orchestrator")?
            .build()
            .await
            .ok();

        Ok(Self { orchestrator })
    }

    async fn handle_request(&self, request: McpRequest) -> McpResponse {
        match request.method.as_str() {
            "initialize" => self.handle_initialize(request.id),
            "tools/list" => self.handle_tools_list(request.id),
            "tools/call" => self.handle_tools_call(request.id, request.params).await,
            _ => McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(McpError {
                    code: -32601,
                    message: format!("Method not found: {}", request.method),
                }),
            },
        }
    }

    fn handle_initialize(&self, id: Option<Value>) -> McpResponse {
        McpResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": "wayfire-mcp-server",
                    "version": "0.1.0"
                }
            })),
            error: None,
        }
    }

    fn handle_tools_list(&self, id: Option<Value>) -> McpResponse {
        McpResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "tools": [
                    {
                        "name": "deploy_dotfiles",
                        "description": "Deploy chezmoi-style dotfiles to home directory",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "repo_path": {
                                    "type": "string",
                                    "description": "Path to dotfiles repository"
                                },
                                "preview": {
                                    "type": "boolean",
                                    "description": "Preview deployment without making changes",
                                    "default": false
                                }
                            },
                            "required": ["repo_path"]
                        }
                    },
                    {
                        "name": "apply_wayfire_config",
                        "description": "Apply Wayfire configuration changes live without restart",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "config_path": {
                                    "type": "string",
                                    "description": "Path to wayfire.ini config file"
                                }
                            },
                            "required": ["config_path"]
                        }
                    },
                    {
                        "name": "wayfire_ipc",
                        "description": "Send IPC command to Wayfire compositor",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "method": {
                                    "type": "string",
                                    "description": "IPC method name (e.g., 'window-rules/get-focused-view')"
                                },
                                "data": {
                                    "type": "object",
                                    "description": "Optional data payload for the method"
                                }
                            },
                            "required": ["method"]
                        }
                    },
                    {
                        "name": "spawn_agent",
                        "description": "Spawn a D-Bus agent for background tasks",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "agent_type": {
                                    "type": "string",
                                    "enum": ["dotfile", "config", "windowmgr", "sysinfo"],
                                    "description": "Type of agent to spawn"
                                }
                            },
                            "required": ["agent_type"]
                        }
                    },
                    {
                        "name": "list_agents",
                        "description": "List all active D-Bus agents",
                        "inputSchema": {
                            "type": "object",
                            "properties": {}
                        }
                    },
                    {
                        "name": "dbus_introspect",
                        "description": "Introspect D-Bus service",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "service": {
                                    "type": "string",
                                    "description": "D-Bus service name (e.g., 'org.freedesktop.NetworkManager')"
                                }
                            },
                            "required": ["service"]
                        }
                    }
                ]
            })),
            error: None,
        }
    }

    async fn handle_tools_call(&self, id: Option<Value>, params: Option<Value>) -> McpResponse {
        let params = match params {
            Some(p) => p,
            None => {
                return McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(McpError {
                        code: -32602,
                        message: "Missing params".to_string(),
                    }),
                };
            }
        };

        let tool_name = params["name"].as_str().unwrap_or("");
        let args = &params["arguments"];

        match tool_name {
            "deploy_dotfiles" => self.tool_deploy_dotfiles(id, args).await,
            "apply_wayfire_config" => self.tool_apply_config(id, args).await,
            "wayfire_ipc" => self.tool_wayfire_ipc(id, args).await,
            "spawn_agent" => self.tool_spawn_agent(id, args).await,
            "list_agents" => self.tool_list_agents(id).await,
            "dbus_introspect" => self.tool_dbus_introspect(id, args).await,
            _ => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32602,
                    message: format!("Unknown tool: {}", tool_name),
                }),
            },
        }
    }

    async fn tool_deploy_dotfiles(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let repo_path = args["repo_path"].as_str().unwrap_or("");
        let preview = args["preview"].as_bool().unwrap_or(false);

        let cmd = if preview { "deploy-preview" } else { "deploy" };

        let output = std::process::Command::new("wf-ipc")
            .arg(cmd)
            .arg(repo_path)
            .output();

        match output {
            Ok(output) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(json!({
                    "content": [{
                        "type": "text",
                        "text": String::from_utf8_lossy(&output.stdout)
                    }]
                })),
                error: None,
            },
            Err(e) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: format!("Failed to deploy dotfiles: {}", e),
                }),
            },
        }
    }

    async fn tool_apply_config(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let config_path = args["config_path"].as_str().unwrap_or("~/.config/wayfire.ini");

        let output = std::process::Command::new("wf-ipc")
            .arg("apply-config")
            .arg(config_path)
            .output();

        match output {
            Ok(output) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(json!({
                    "content": [{
                        "type": "text",
                        "text": String::from_utf8_lossy(&output.stdout)
                    }]
                })),
                error: None,
            },
            Err(e) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: format!("Failed to apply config: {}", e),
                }),
            },
        }
    }

    async fn tool_wayfire_ipc(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let method = args["method"].as_str().unwrap_or("");
        let data = args["data"].to_string();

        let output = std::process::Command::new("wf-ipc")
            .arg("send")
            .arg(method)
            .arg(&data)
            .output();

        match output {
            Ok(output) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(json!({
                    "content": [{
                        "type": "text",
                        "text": String::from_utf8_lossy(&output.stdout)
                    }]
                })),
                error: None,
            },
            Err(e) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: format!("Failed to send IPC: {}", e),
                }),
            },
        }
    }

    async fn tool_spawn_agent(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let agent_type = args["agent_type"].as_str().unwrap_or("");

        if let Some(ref orch) = self.orchestrator {
            match orch.call_method("SpawnAgent", &(agent_type,)).await {
                Ok(agent_id) => McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: Some(json!({
                        "content": [{
                            "type": "text",
                            "text": format!("Spawned agent: {:?}", agent_id)
                        }]
                    })),
                    error: None,
                },
                Err(e) => McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(McpError {
                        code: -32603,
                        message: format!("Failed to spawn agent: {}", e),
                    }),
                },
            }
        } else {
            McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: "Orchestrator not available".to_string(),
                }),
            }
        }
    }

    async fn tool_list_agents(&self, id: Option<Value>) -> McpResponse {
        if let Some(ref orch) = self.orchestrator {
            match orch.call_method::<Vec<String>>("ListAgents", &()).await {
                Ok(agents) => McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: Some(json!({
                        "content": [{
                            "type": "text",
                            "text": format!("Active agents:\n{}", agents.join("\n"))
                        }]
                    })),
                    error: None,
                },
                Err(e) => McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(McpError {
                        code: -32603,
                        message: format!("Failed to list agents: {}", e),
                    }),
                },
            }
        } else {
            McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: "Orchestrator not available".to_string(),
                }),
            }
        }
    }

    async fn tool_dbus_introspect(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let service = args["service"].as_str().unwrap_or("");

        let output = std::process::Command::new("wf-ipc")
            .arg("dbus-introspect")
            .arg(service)
            .output();

        match output {
            Ok(output) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(json!({
                    "content": [{
                        "type": "text",
                        "text": String::from_utf8_lossy(&output.stdout)
                    }]
                })),
                error: None,
            },
            Err(e) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: format!("Failed to introspect: {}", e),
                }),
            },
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = McpServer::new().await?;

    eprintln!("Wayfire MCP Server started");

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;

        if line.trim().is_empty() {
            continue;
        }

        let request: McpRequest = match serde_json::from_str(&line) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Failed to parse request: {}", e);
                continue;
            }
        };

        let response = server.handle_request(request).await;
        let response_json = serde_json::to_string(&response)?;

        writeln!(stdout, "{}", response_json)?;
        stdout.flush()?;
    }

    Ok(())
}
