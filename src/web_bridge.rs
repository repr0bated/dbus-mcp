use axum::{
    extract::{ws::{WebSocket, WebSocketUpgrade}, State},
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::services::ServeDir;

#[derive(Clone)]
struct AppState {
    mcp_status: Arc<RwLock<McpStatus>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct McpStatus {
    running: bool,
    uptime_secs: u64,
    request_count: u64,
    active_agents: Vec<AgentInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AgentInfo {
    id: String,
    agent_type: String,
    status: String,
    task: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

pub async fn run_web_server() -> Result<(), Box<dyn std::error::Error>> {
    let state = AppState {
        mcp_status: Arc::new(RwLock::new(McpStatus {
            running: true,
            uptime_secs: 0,
            request_count: 0,
            active_agents: vec![],
        })),
    };

    let app = Router::new()
        // Web UI
        .route("/", get(dashboard_handler))

        // API endpoints
        .route("/api/status", get(api_status))
        .route("/api/agents", get(api_list_agents))
        .route("/api/agents", post(api_spawn_agent))
        .route("/api/tools", get(api_list_tools))
        .route("/api/tools/:name", post(api_execute_tool))

        // WebSocket
        .route("/ws/mcp", get(ws_mcp_handler))
        .route("/ws/events", get(ws_events_handler))

        // Static files
        .nest_service("/static", ServeDir::new("web"))

        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    println!("🌐 Web interface available at: http://127.0.0.1:8080");

    axum::serve(listener, app).await?;

    Ok(())
}

async fn dashboard_handler() -> Html<&'static str> {
    Html(r#"
<!DOCTYPE html>
<html>
<head>
    <title>Wayfire MCP Control Panel</title>
    <style>
        body {
            font-family: system-ui, -apple-system, sans-serif;
            margin: 0;
            padding: 20px;
            background: #1a1a1a;
            color: #e0e0e0;
        }
        .header {
            border-bottom: 2px solid #333;
            padding-bottom: 10px;
            margin-bottom: 20px;
        }
        .status-indicator {
            display: inline-block;
            width: 12px;
            height: 12px;
            border-radius: 50%;
            background: #4ade80;
            margin-right: 8px;
        }
        .grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
            gap: 20px;
            margin-top: 20px;
        }
        .card {
            background: #2a2a2a;
            border: 1px solid #333;
            border-radius: 8px;
            padding: 20px;
        }
        .card h3 {
            margin-top: 0;
            color: #60a5fa;
        }
        .stat {
            display: flex;
            justify-content: space-between;
            padding: 8px 0;
            border-bottom: 1px solid #333;
        }
        .agent {
            background: #1e293b;
            padding: 10px;
            margin: 8px 0;
            border-radius: 4px;
            display: flex;
            justify-content: space-between;
            align-items: center;
        }
        .agent-status {
            font-size: 12px;
            padding: 4px 8px;
            border-radius: 4px;
            background: #334155;
        }
        .agent-status.idle { background: #059669; }
        .agent-status.working { background: #d97706; }
        button {
            background: #3b82f6;
            color: white;
            border: none;
            padding: 8px 16px;
            border-radius: 4px;
            cursor: pointer;
        }
        button:hover {
            background: #2563eb;
        }
        .activity {
            font-size: 14px;
            padding: 8px;
            border-left: 3px solid #3b82f6;
            margin: 8px 0;
            background: #1e293b;
        }
        .timestamp {
            color: #94a3b8;
            font-size: 12px;
        }
    </style>
</head>
<body>
    <div class="header">
        <h1>
            <span class="status-indicator"></span>
            Wayfire MCP Control Panel
        </h1>
    </div>

    <div class="grid">
        <div class="card">
            <h3>Server Status</h3>
            <div class="stat">
                <span>Status:</span>
                <span id="server-status">Running</span>
            </div>
            <div class="stat">
                <span>Uptime:</span>
                <span id="uptime">0h 0m</span>
            </div>
            <div class="stat">
                <span>Requests:</span>
                <span id="requests">0</span>
            </div>
            <div class="stat">
                <span>CPU:</span>
                <span id="cpu">0%</span>
            </div>
        </div>

        <div class="card">
            <h3>Active Agents</h3>
            <div id="agents-list">
                <p style="color: #94a3b8;">No agents running</p>
            </div>
            <button onclick="spawnAgent()">+ Spawn Agent</button>
        </div>
    </div>

    <div class="card" style="margin-top: 20px;">
        <h3>Recent Activity</h3>
        <div id="activity-log">
            <div class="activity">
                <span class="timestamp">System started</span>
            </div>
        </div>
    </div>

    <script>
        let ws;

        function connect() {
            ws = new WebSocket('ws://localhost:8080/ws/events');

            ws.onmessage = (event) => {
                const data = JSON.parse(event.data);
                console.log('Event:', data);
                updateDashboard(data);
            };

            ws.onclose = () => {
                console.log('Disconnected, reconnecting...');
                setTimeout(connect, 1000);
            };
        }

        function updateDashboard(data) {
            if (data.type === 'status_update') {
                document.getElementById('uptime').textContent =
                    Math.floor(data.uptime / 3600) + 'h ' +
                    Math.floor((data.uptime % 3600) / 60) + 'm';
                document.getElementById('requests').textContent = data.requests;
            }

            if (data.type === 'agent_update') {
                updateAgentsList(data.agents);
            }
        }

        function updateAgentsList(agents) {
            const list = document.getElementById('agents-list');
            if (agents.length === 0) {
                list.innerHTML = '<p style="color: #94a3b8;">No agents running</p>';
                return;
            }

            list.innerHTML = agents.map(agent => `
                <div class="agent">
                    <div>
                        <strong>${agent.id}</strong>
                        <div style="font-size: 12px; color: #94a3b8;">${agent.agent_type}</div>
                    </div>
                    <span class="agent-status ${agent.status}">${agent.status}</span>
                </div>
            `).join('');
        }

        async function spawnAgent() {
            const type = prompt('Agent type:', 'dotfile');
            if (!type) return;

            const response = await fetch('/api/agents', {
                method: 'POST',
                headers: {'Content-Type': 'application/json'},
                body: JSON.stringify({agent_type: type})
            });

            const result = await response.json();
            addActivity(`Spawned agent: ${result.data.id}`);
        }

        function addActivity(message) {
            const log = document.getElementById('activity-log');
            const time = new Date().toLocaleTimeString();
            const entry = document.createElement('div');
            entry.className = 'activity';
            entry.innerHTML = `<span class="timestamp">${time}</span> ${message}`;
            log.insertBefore(entry, log.firstChild);
        }

        // Fetch initial status
        async function fetchStatus() {
            const response = await fetch('/api/status');
            const data = await response.json();
            updateDashboard({type: 'status_update', ...data.data});
        }

        connect();
        fetchStatus();
        setInterval(fetchStatus, 5000);
    </script>
</body>
</html>
    "#)
}

async fn api_status(State(state): State<AppState>) -> Json<ApiResponse<McpStatus>> {
    let status = state.mcp_status.read().await;
    Json(ApiResponse {
        success: true,
        data: Some(status.clone()),
        error: None,
    })
}

async fn api_list_agents(State(state): State<AppState>) -> Json<ApiResponse<Vec<AgentInfo>>> {
    let status = state.mcp_status.read().await;
    Json(ApiResponse {
        success: true,
        data: Some(status.active_agents.clone()),
        error: None,
    })
}

#[derive(Deserialize)]
struct SpawnAgentRequest {
    agent_type: String,
}

async fn api_spawn_agent(
    State(state): State<AppState>,
    Json(req): Json<SpawnAgentRequest>,
) -> Json<ApiResponse<AgentInfo>> {
    // TODO: Actually spawn agent via orchestrator
    let agent = AgentInfo {
        id: format!("{}-{}", req.agent_type, uuid::Uuid::new_v4().to_string()[..8].to_string()),
        agent_type: req.agent_type,
        status: "idle".to_string(),
        task: None,
    };

    let mut status = state.mcp_status.write().await;
    status.active_agents.push(agent.clone());

    Json(ApiResponse {
        success: true,
        data: Some(agent),
        error: None,
    })
}

async fn api_list_tools() -> Json<ApiResponse<Vec<String>>> {
    Json(ApiResponse {
        success: true,
        data: Some(vec![
            "deploy_dotfiles".to_string(),
            "apply_wayfire_config".to_string(),
            "wayfire_ipc".to_string(),
            "spawn_agent".to_string(),
            "list_agents".to_string(),
            "dbus_introspect".to_string(),
        ]),
        error: None,
    })
}

async fn api_execute_tool() -> Json<ApiResponse<Value>> {
    Json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({"result": "Tool execution not yet implemented"})),
        error: None,
    })
}

async fn ws_mcp_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_mcp_socket)
}

async fn handle_mcp_socket(mut socket: WebSocket) {
    while let Some(msg) = socket.recv().await {
        if let Ok(msg) = msg {
            if let axum::extract::ws::Message::Text(text) = msg {
                // Forward to MCP server via stdio
                // For now, echo back
                let response = serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": {"status": "ok"}
                });

                let _ = socket.send(axum::extract::ws::Message::Text(
                    serde_json::to_string(&response).unwrap()
                )).await;
            }
        }
    }
}

async fn ws_events_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_events_socket(socket, state))
}

async fn handle_events_socket(mut socket: WebSocket, state: AppState) {
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(5));

    loop {
        interval.tick().await;

        let status = state.mcp_status.read().await;
        let event = serde_json::json!({
            "type": "status_update",
            "uptime": status.uptime_secs,
            "requests": status.request_count,
        });

        if socket.send(axum::extract::ws::Message::Text(
            serde_json::to_string(&event).unwrap()
        )).await.is_err() {
            break;
        }
    }
}
