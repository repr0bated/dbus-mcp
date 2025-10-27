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
    orchestrator: Option<OrchestratorProxy<'static>>,
}

#[zbus::proxy(
    interface = "org.dbusmcp.Orchestrator",
    default_service = "org.dbusmcp.Orchestrator",
    default_path = "/org/dbusmcp/Orchestrator"
)]
trait Orchestrator {
    async fn spawn_agent(&self, agent_type: String) -> zbus::Result<String>;
    async fn send_task(&self, agent_id: String, task_json: String) -> zbus::Result<String>;
    async fn get_agent_status(&self, agent_id: String) -> zbus::Result<String>;
    async fn list_agents(&self) -> zbus::Result<Vec<String>>;
}

impl McpServer {
    async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Try to connect to orchestrator, but don't fail if it's not available
        let orchestrator = match Connection::session().await {
            Ok(conn) => {
                match OrchestratorProxy::new(&conn).await {
                    Ok(proxy) => {
                        eprintln!("Connected to orchestrator");
                        Some(proxy)
                    }
                    Err(e) => {
                        eprintln!("Warning: Could not connect to orchestrator: {}", e);
                        eprintln!("Orchestrator-dependent features will be unavailable");
                        None
                    }
                }
            }
            Err(e) => {
                eprintln!("Warning: Could not connect to D-Bus session: {}", e);
                None
            }
        };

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
                    "name": "dbus-orchestrated-mcp-server",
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
                        "name": "execute_command",
                        "description": "Execute a shell command via agent (with optional background execution)",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "command": {
                                    "type": "string",
                                    "description": "Shell command to execute"
                                },
                                "background": {
                                    "type": "boolean",
                                    "description": "Run command in background",
                                    "default": false
                                },
                                "timeout": {
                                    "type": "number",
                                    "description": "Timeout in seconds (0 = no timeout)",
                                    "default": 0
                                }
                            },
                            "required": ["command"]
                        }
                    },
                    {
                        "name": "manage_systemd_service",
                        "description": "Control systemd services (start, stop, restart, status)",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "service": {
                                    "type": "string",
                                    "description": "Service name (e.g., 'nginx', 'docker')"
                                },
                                "action": {
                                    "type": "string",
                                    "enum": ["start", "stop", "restart", "status", "enable", "disable"],
                                    "description": "Action to perform"
                                }
                            },
                            "required": ["service", "action"]
                        }
                    },
                    {
                        "name": "query_dbus_service",
                        "description": "Query or call methods on D-Bus services",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "service": {
                                    "type": "string",
                                    "description": "D-Bus service name"
                                },
                                "path": {
                                    "type": "string",
                                    "description": "Object path (optional)"
                                },
                                "method": {
                                    "type": "string",
                                    "description": "Method to call (optional)"
                                },
                                "args": {
                                    "type": "array",
                                    "description": "Method arguments (optional)"
                                }
                            },
                            "required": ["service"]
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
                                    "enum": ["executor", "systemd", "file", "monitor", "network"],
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
            "execute_command" => self.tool_execute_command(id, args).await,
            "manage_systemd_service" => self.tool_manage_systemd(id, args).await,
            "query_dbus_service" => self.tool_query_dbus(id, args).await,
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

    async fn tool_execute_command(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let command = args["command"].as_str().unwrap_or("");
        let background = args["background"].as_bool().unwrap_or(false);
        let timeout = args["timeout"].as_u64().unwrap_or(0);

        if background {
            // For background tasks, spawn via agent
            match &self.orchestrator {
                Some(orch) => {
                    let task = json!({
                        "type": "execute",
                        "command": command,
                        "timeout": timeout
                    });
                    // First spawn an executor agent
                    match orch.spawn_agent("executor".to_string()).await {
                        Ok(agent_id) => {
                            // Then send task to it
                            match orch.send_task(agent_id.clone(), task.to_string()).await {
                                Ok(result) => McpResponse {
                                    jsonrpc: "2.0".to_string(),
                                    id,
                                    result: Some(json!({
                                        "content": [{
                                            "type": "text",
                                            "text": format!("Background task started on agent {}: {}", agent_id, result)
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
                                        message: format!("Failed to send task: {}", e),
                                    }),
                                },
                            }
                        }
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
                }
                None => McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(McpError {
                        code: -32603,
                        message: "Orchestrator not available for background tasks".to_string(),
                    }),
                },
            }
        } else {
            // For immediate execution, run directly
            let output = std::process::Command::new("sh")
                .arg("-c")
                .arg(command)
                .output();

            match output {
                Ok(output) => {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    let exit_code = output.status.code().unwrap_or(-1);

                    McpResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: Some(json!({
                            "content": [{
                                "type": "text",
                                "text": format!("Exit code: {}\n\nStdout:\n{}\n\nStderr:\n{}", exit_code, stdout, stderr)
                            }]
                        })),
                        error: None,
                    }
                }
                Err(e) => McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(McpError {
                        code: -32603,
                        message: format!("Failed to execute command: {}", e),
                    }),
                },
            }
        }
    }

    async fn tool_manage_systemd(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let service = args["service"].as_str().unwrap_or("");
        let action = args["action"].as_str().unwrap_or("");

        let output = std::process::Command::new("systemctl")
            .arg(action)
            .arg(service)
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                let exit_code = output.status.code().unwrap_or(-1);

                if exit_code == 0 {
                    McpResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: Some(json!({
                            "content": [{
                                "type": "text",
                                "text": format!("systemctl {} {}: Success\n\n{}", action, service, stdout)
                            }]
                        })),
                        error: None,
                    }
                } else {
                    McpResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: None,
                        error: Some(McpError {
                            code: -32603,
                            message: format!("systemctl {} {} failed (exit {}): {}", action, service, exit_code, stderr),
                        }),
                    }
                }
            }
            Err(e) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: format!("Failed to execute systemctl: {}", e),
                }),
            },
        }
    }

    async fn tool_query_dbus(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let service = args["service"].as_str().unwrap_or("");
        let path = args["path"].as_str();
        let method = args["method"].as_str();

        // If no method specified, just introspect
        if method.is_none() {
            return self.tool_dbus_introspect(id, args).await;
        }

        // For actual method calls, we'd need to know the signature
        // For now, return a helpful message
        McpResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "content": [{
                    "type": "text",
                    "text": format!("D-Bus method calling not yet fully implemented.\n\nTo introspect service '{}', use dbus_introspect tool.\n\nRequested: service={}, path={:?}, method={:?}",
                        service, service, path, method)
                }]
            })),
            error: None,
        }
    }

    async fn tool_spawn_agent(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let agent_type = args["agent_type"].as_str().unwrap_or("");

        match &self.orchestrator {
            Some(orch) => {
                match orch.spawn_agent(agent_type.to_string()).await {
                    Ok(agent_id) => McpResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: Some(json!({
                            "content": [{
                                "type": "text",
                                "text": format!("Agent spawned successfully: {}", agent_id)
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
            }
            None => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: "Orchestrator not available. Please start wayfire-orchestrator first.".to_string(),
                }),
            },
        }
    }

    async fn tool_list_agents(&self, id: Option<Value>) -> McpResponse {
        match &self.orchestrator {
            Some(orch) => {
                match orch.list_agents().await {
                    Ok(agents) => {
                        let text = if agents.is_empty() {
                            "No agents currently running".to_string()
                        } else {
                            format!("Active agents:\n{}", agents.join("\n"))
                        };
                        McpResponse {
                            jsonrpc: "2.0".to_string(),
                            id,
                            result: Some(json!({
                                "content": [{
                                    "type": "text",
                                    "text": text
                                }]
                            })),
                            error: None,
                        }
                    }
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
            }
            None => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: "Orchestrator not available. Please start wayfire-orchestrator first.".to_string(),
                }),
            },
        }
    }

    async fn tool_dbus_introspect(&self, id: Option<Value>, args: &Value) -> McpResponse {
        let service = args["service"].as_str().unwrap_or("");

        // Use busctl for introspection as it's more reliable
        let output = std::process::Command::new("busctl")
            .arg("--user")
            .arg("introspect")
            .arg(service)
            .arg("/")
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                let exit_code = output.status.code().unwrap_or(-1);

                if exit_code == 0 {
                    McpResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: Some(json!({
                            "content": [{
                                "type": "text",
                                "text": format!("D-Bus introspection for {}:\n\n{}", service, stdout)
                            }]
                        })),
                        error: None,
                    }
                } else {
                    McpResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: None,
                        error: Some(McpError {
                            code: -32603,
                            message: format!("Failed to introspect service '{}': {}", service, stderr),
                        }),
                    }
                }
            }
            Err(e) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: format!("Failed to execute busctl: {}", e),
                }),
            },
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = McpServer::new().await?;

    eprintln!("D-Bus MCP Server started");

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
