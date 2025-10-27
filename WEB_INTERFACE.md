# Wayfire MCP Web Interface

Web-based management console for MCP servers, D-Bus orchestration, and agent monitoring.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Web Browser                               │
│  Dashboard │ Agent Monitor │ D-Bus Explorer │ Tool Tester   │
└────────────────────────┬────────────────────────────────────┘
                         │
                         │ WebSocket
                         │
┌────────────────────────▼────────────────────────────────────┐
│                WebSocket Bridge Server                       │
│  - Translates WebSocket ↔ MCP stdio                         │
│  - Translates WebSocket ↔ D-Bus                             │
│  - Serves static web assets                                  │
│  - Port: 8080 (HTTP) + WebSocket upgrade                    │
└────┬──────────────────┬─────────────────────────────────────┘
     │                  │
     │ stdio            │ D-Bus
     │                  │
┌────▼─────────┐   ┌────▼──────────────┐
│  MCP Server  │   │  D-Bus            │
│  (wayfire-   │   │  Orchestrator     │
│   mcp)       │   │                   │
└──────────────┘   └───┬───────────────┘
                       │
                       │ Agents...
```

## Features

### 1. Dashboard Overview
- **MCP Server Status**: Running/stopped, uptime, request count
- **Active Agents**: Live list with status indicators
- **Recent Activity**: Timeline of tool calls and agent actions
- **System Resources**: CPU, memory usage of servers/agents
- **Quick Actions**: Restart server, spawn agent, clear logs

### 2. Agent Monitor
- **Real-time Agent Grid**: All active agents with:
  - Agent ID and type
  - Status (idle, working, error)
  - Current task
  - Resource usage
  - Lifetime (spawn time, kill option)
- **Agent Logs**: Live streaming logs from each agent
- **Agent Actions**:
  - Spawn new agent (dropdown selector)
  - Kill agent
  - Send custom task
  - View agent capabilities

### 3. D-Bus Explorer
- **Service Browser**: Tree view of all D-Bus services
- **Introspection View**: Interactive exploration of:
  - Available interfaces
  - Methods with signatures
  - Properties
  - Signals
- **Method Caller**:
  - Select service → interface → method
  - Fill in parameters (form generated from signature)
  - Execute and see response
  - History of calls
- **Signal Monitor**: Subscribe to and watch D-Bus signals in real-time

### 4. Tool Tester
- **Tool List**: All available MCP tools
- **Interactive Testing**:
  - Select tool
  - Fill JSON parameters (Monaco editor)
  - Execute tool
  - See formatted response
  - Response time metrics
- **Tool History**: Previous executions with replay
- **Batch Testing**: Run multiple tool calls in sequence

### 5. Configuration Manager
- **MCP Server Config**: Edit server settings
- **Plugin Configuration**: Enable/disable client plugins
- **Orchestrator Settings**: Agent limits, timeouts
- **D-Bus Policies**: View/edit agent permissions

### 6. Logs & Monitoring
- **Unified Log Stream**: Merged logs from all components
- **Filtering**: By component, level, timestamp
- **Search**: Full-text search in logs
- **Export**: Download logs as JSON/CSV

## Technology Stack

### Backend (Rust)
```toml
[dependencies]
axum = "0.7"          # Web framework
tower-http = "0.5"    # HTTP middleware (CORS, static files)
tokio-tungstenite = "0.21"  # WebSocket
serde_json = "1.0"
zbus = "4"            # D-Bus communication
```

### Frontend (HTML/JS/CSS)
- **Framework**: Vanilla JS or Svelte (lightweight)
- **WebSocket Client**: Native WebSocket API
- **UI Components**:
  - Monaco Editor (for JSON editing)
  - D3.js (for visualizations)
  - Tailwind CSS (styling)
- **Real-time Updates**: WebSocket push for live data

## WebSocket Protocol

### Message Format
```json
{
  "type": "request",
  "id": "uuid",
  "target": "mcp|orchestrator|dbus",
  "action": "tool_call|spawn_agent|introspect",
  "payload": {}
}
```

### Response Format
```json
{
  "type": "response",
  "id": "uuid",
  "status": "success|error",
  "data": {}
}
```

### Event Stream (Server → Client)
```json
{
  "type": "event",
  "event": "agent_spawned|task_completed|progress_update",
  "data": {}
}
```

## API Endpoints

### HTTP REST API
```
GET  /api/status              - Server status
GET  /api/agents              - List all agents
POST /api/agents              - Spawn agent
DELETE /api/agents/:id        - Kill agent

GET  /api/tools               - List MCP tools
POST /api/tools/:name         - Execute tool

GET  /api/dbus/services       - List D-Bus services
GET  /api/dbus/:service       - Introspect service
POST /api/dbus/:service/:method - Call D-Bus method

GET  /api/logs                - Stream logs (SSE)
GET  /api/config              - Get configuration
PUT  /api/config              - Update configuration
```

### WebSocket Endpoints
```
WS /ws/mcp        - MCP protocol over WebSocket
WS /ws/events     - Server-sent events stream
WS /ws/dbus       - D-Bus signal subscription
```

## UI Mockup

```
┌─────────────────────────────────────────────────────────────┐
│ Wayfire MCP Control Panel                    🟢 Connected   │
├─────────────────────────────────────────────────────────────┤
│ ┌─────────┬──────────┬────────────┬────────────┬──────────┐ │
│ │Dashboard│  Agents  │D-Bus Explor│Tool Tester │   Logs   │ │
│ └─────────┴──────────┴────────────┴────────────┴──────────┘ │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  Server Status                    Active Agents              │
│  ┌─────────────────┐             ┌──────────────────────┐   │
│  │ ● Running       │             │ dotfile-a3f2  ⚙️ Work│   │
│  │ Uptime: 2h 34m  │             │ config-b8e1   ✅ Idle│   │
│  │ Requests: 1,247 │             │ window-c4d9   ✅ Idle│   │
│  │ CPU: 2.3%       │             │                       │   │
│  └─────────────────┘             │ [+ Spawn Agent ▼]    │   │
│                                   └──────────────────────┘   │
│  Recent Activity                                             │
│  ┌────────────────────────────────────────────────────────┐ │
│  │ 14:32:15 Tool: deploy_dotfiles → Success (2.3s)       │ │
│  │ 14:31:48 Agent spawned: dotfile-a3f2                  │ │
│  │ 14:30:22 Tool: apply_wayfire_config → Success (0.8s) │ │
│  └────────────────────────────────────────────────────────┘ │
│                                                               │
│  Quick Actions                                               │
│  [ Restart Server ] [ Clear Logs ] [ Export Config ]        │
└─────────────────────────────────────────────────────────────┘
```

## Implementation Plan

### Phase 1: WebSocket Bridge (Week 1)
- Create axum HTTP server
- WebSocket → MCP stdio translation
- WebSocket → D-Bus message translation
- Basic static file serving

### Phase 2: Dashboard (Week 2)
- Server status endpoint
- Agent listing endpoint
- Real-time event stream
- Simple HTML/JS dashboard

### Phase 3: Agent Monitor (Week 3)
- Agent management UI
- Spawn/kill controls
- Live agent logs
- Agent resource monitoring

### Phase 4: D-Bus Explorer (Week 4)
- Service tree browser
- Introspection viewer
- Method call interface
- Signal monitoring

### Phase 5: Tool Tester (Week 5)
- Tool list UI
- JSON parameter editor
- Execution and response display
- Tool history

### Phase 6: Polish (Week 6)
- Configuration manager
- Log search/filter
- Mobile responsive design
- Dark mode
- Error handling improvements

## File Structure

```
wayfire-mcp-server/
├── src/
│   ├── main.rs              # MCP server
│   ├── orchestrator.rs      # D-Bus orchestrator
│   ├── web_bridge.rs        # WebSocket bridge (NEW)
│   └── web_api.rs           # HTTP REST API (NEW)
├── web/
│   ├── index.html           # Main dashboard
│   ├── css/
│   │   └── style.css
│   ├── js/
│   │   ├── websocket.js     # WS client
│   │   ├── dashboard.js     # Dashboard logic
│   │   ├── agents.js        # Agent monitor
│   │   ├── dbus.js          # D-Bus explorer
│   │   └── tools.js         # Tool tester
│   └── assets/
│       └── icons/
└── Cargo.toml
```

## Running the Web Interface

```bash
# Start the web bridge (includes MCP server)
cargo run --bin wayfire-web

# Or run separately
wayfire-orchestrator &           # D-Bus orchestrator
wayfire-mcp | wayfire-web        # Web bridge wraps MCP server

# Access web interface
firefox http://localhost:8080
```

## Security Considerations

1. **Authentication**: Optional JWT-based auth for multi-user
2. **CORS**: Configurable allowed origins
3. **D-Bus Policies**: Enforce system D-Bus permissions
4. **Rate Limiting**: Prevent tool abuse
5. **TLS**: Optional HTTPS support
6. **Audit Logging**: Track all tool executions

## Future Enhancements

- **Multi-server Management**: Manage multiple MCP servers from one UI
- **Agent Templates**: Save/load agent configurations
- **Workflow Builder**: Visual tool chaining
- **Metrics Dashboard**: Grafana-style visualizations
- **Plugin Marketplace**: Browse/install MCP plugins
- **Remote Access**: Expose over network with auth
- **Mobile App**: React Native client
- **Desktop App**: Tauri-based desktop wrapper
