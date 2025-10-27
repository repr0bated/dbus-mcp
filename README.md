# D-Bus MCP Server - General Purpose Linux Automation

A Model Context Protocol (MCP) server with D-Bus orchestration for general-purpose Linux system automation. The innovation is the D-Bus-based agent architecture that enables distributed, isolated task execution.

## Overview

This MCP server can run anywhere (desktop, server, cloud) and provides AI assistants with the ability to:
- Execute shell commands (with background task support)
- Manage systemd services
- Interact with D-Bus services
- Spawn and manage persistent agents
- Orchestrate complex multi-step workflows

**The key innovation**: D-Bus orchestration allows agents to run in separate processes, crash independently, and be monitored/controlled by standard Linux tools (`busctl`, `d-feet`).

## Architecture

```
┌─────────────────────────────────────────────────────┐
│  MCP Clients (Claude Code, Cursor, etc.)           │
└──────────────────┬──────────────────────────────────┘
                   │ stdio / JSON-RPC
┌──────────────────▼──────────────────────────────────┐
│  dbus-mcp (MCP Server)                              │
│  - Exposes 6 tools to AI assistants                │
│  - Handles immediate execution                      │
└──────────────────┬──────────────────────────────────┘
                   │ D-Bus IPC
┌──────────────────▼──────────────────────────────────┐
│  dbus-orchestrator (D-Bus Service)                  │
│  Service: org.dbusmcp.Orchestrator                  │
│  - Spawns agents on demand                          │
│  - Routes tasks to agents                           │
│  - Aggregates results                               │
└────┬──────────┬──────────┬──────────┬───────────────┘
     │          │          │          │
     │ D-Bus    │ D-Bus    │ D-Bus    │ D-Bus
     │          │          │          │
┌────▼────┐ ┌──▼──────┐ ┌─▼──────┐ ┌▼────────┐
│Executor │ │ Systemd │ │  File  │ │ Monitor │
│ Agent   │ │ Agent   │ │ Agent  │ │  Agent  │
└─────────┘ └─────────┘ └────────┘ └─────────┘
```

## Components

### 1. MCP Server (`dbus-mcp`)
- **Role**: Stdio-based MCP protocol handler
- **Location**: Runs where Claude Code/Cursor can spawn it
- **Purpose**: Exposes tools to AI, routes requests

### 2. D-Bus Orchestrator (`dbus-orchestrator`)
- **Role**: Central coordinator for agent lifecycle
- **D-Bus Service**: `org.dbusmcp.Orchestrator`
- **Purpose**: Spawn agents, route tasks, aggregate results

### 3. Agents (e.g., `dbus-agent-executor`)
- **Role**: Execute specific types of tasks
- **D-Bus Services**: `org.dbusmcp.Agent.Executor.*`
- **Purpose**: Isolated execution, prevent crashes from affecting server

### 4. Web Interface (`dbus-mcp-web`) - Optional
- **Role**: HTTP/WebSocket dashboard
- **Port**: 8080
- **Purpose**: Monitor agents, test tools, visualize activity

## MCP Tools

### 1. `execute_command`
Execute shell commands directly or in background via agents.

```json
{
  "name": "execute_command",
  "arguments": {
    "command": "ls -la /tmp",
    "background": false,
    "timeout": 30
  }
}
```

**Background mode**: Spawns an executor agent for long-running tasks.

### 2. `manage_systemd_service`
Control systemd services.

```json
{
  "name": "manage_systemd_service",
  "arguments": {
    "service": "nginx",
    "action": "status"
  }
}
```

**Actions**: `start`, `stop`, `restart`, `status`, `enable`, `disable`

### 3. `query_dbus_service`
Query or introspect D-Bus services.

```json
{
  "name": "query_dbus_service",
  "arguments": {
    "service": "org.freedesktop.NetworkManager"
  }
}
```

### 4. `spawn_agent`
Manually spawn a background agent.

```json
{
  "name": "spawn_agent",
  "arguments": {
    "agent_type": "executor"
  }
}
```

**Agent types**: `executor`, `systemd`, `file`, `monitor`, `network`

### 5. `list_agents`
List all active agents.

```json
{
  "name": "list_agents",
  "arguments": {}
}
```

### 6. `dbus_introspect`
Introspect D-Bus services using `busctl`.

```json
{
  "name": "dbus_introspect",
  "arguments": {
    "service": "org.freedesktop.systemd1"
  }
}
```

## Installation

### Build from Source

```bash
# Clone repository
cd /git/wayfire-mcp-server  # (rename pending)

# Build all binaries
cargo build --release

# Binaries will be in target/release/:
# - dbus-mcp (MCP server)
# - dbus-orchestrator (orchestrator)
# - dbus-mcp-web (web interface)
# - dbus-agent-executor (executor agent)
```

### Install System-Wide

```bash
# Install binaries
sudo cp target/release/dbus-mcp /usr/local/bin/
sudo cp target/release/dbus-orchestrator /usr/local/bin/
sudo cp target/release/dbus-agent-executor /usr/local/bin/
sudo cp target/release/dbus-mcp-web /usr/local/bin/

# Make executable
sudo chmod +x /usr/local/bin/dbus-*
```

## Usage

### 1. Start the Orchestrator

The orchestrator must be running before the MCP server can spawn agents.

```bash
# Terminal 1: Start orchestrator
dbus-orchestrator

# Output:
# Starting Wayfire D-Bus Orchestrator...
# Orchestrator ready on D-Bus: org.dbusmcp.Orchestrator
# Listening for agent spawn requests...
```

### 2. Configure Claude Code / Cursor

Add to your MCP settings file:

**Claude Code** (`~/.config/Claude/claude_desktop_config.json`):
```json
{
  "mcpServers": {
    "dbus-automation": {
      "command": "/usr/local/bin/dbus-mcp"
    }
  }
}
```

**Cursor** (similar location):
```json
{
  "mcp": {
    "servers": {
      "dbus-automation": {
        "command": "/usr/local/bin/dbus-mcp"
      }
    }
  }
}
```

### 3. (Optional) Start Web Interface

```bash
# Terminal 2: Start web dashboard
dbus-mcp-web

# Open browser to http://localhost:8080
```

## Usage Examples

### Example 1: Check System Status

```
User: "Check if nginx is running"

Claude: [Calls manage_systemd_service]
→ Arguments: {"service": "nginx", "action": "status"}
→ Result: "● nginx.service - A high performance web server..."
```

### Example 2: Background Task

```
User: "Run a long backup script in the background"

Claude: [Calls execute_command with background: true]
→ Spawns executor agent
→ Agent runs: /usr/local/bin/backup.sh
→ Returns: "Background task started on agent executor-a3f4b2c1"
```

### Example 3: D-Bus Introspection

```
User: "What D-Bus services are available for NetworkManager?"

Claude: [Calls dbus_introspect]
→ Arguments: {"service": "org.freedesktop.NetworkManager"}
→ Returns: Full D-Bus XML interface
```

## D-Bus Interface

### Orchestrator Interface

**Service**: `org.dbusmcp.Orchestrator`
**Path**: `/org/dbusmcp/Orchestrator`

**Methods**:
- `SpawnAgent(agent_type: String) → agent_id: String`
- `SendTask(agent_id: String, task_json: String) → result: String`
- `GetAgentStatus(agent_id: String) → status: String`
- `ListAgents() → agents: Vec<String>`

**Signals**:
- `TaskCompleted(agent_id: String, result: String)`

### Agent Interface (Executor Example)

**Service**: `org.dbusmcp.Agent.Executor.<agent_id>`
**Path**: `/org/dbusmcp/Agent/Executor/<agent_id>`

**Methods**:
- `Execute(task_json: String) → result: String`
- `GetStatus() → status: String`

**Signals**:
- `TaskCompleted(result: String)`

## Testing

### Quick System Test

Run the automated test suite:

```bash
./test_system.sh
```

This test:
1. Builds all binaries
2. Starts the orchestrator
3. Tests MCP protocol initialization
4. Tests direct command execution
5. Tests background task execution via agents
6. Verifies D-Bus service registration

### Web Interface Test

Start the web dashboard:

```bash
./test_web.sh
```

Then open http://127.0.0.1:8080 in your browser to:
- View real-time server status
- Spawn and monitor agents
- See activity logs
- Test tool execution

### Manual Testing

```bash
# Terminal 1: Start orchestrator
./target/debug/dbus-orchestrator

# Terminal 2: Test MCP server
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | ./target/debug/dbus-mcp

# Test command execution
echo '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"execute_command","arguments":{"command":"echo test"}}}' | ./target/debug/dbus-mcp

# Test background execution
echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"execute_command","arguments":{"command":"sleep 5 && echo done","background":true}}}' | ./target/debug/dbus-mcp

# Monitor D-Bus
busctl --user list | grep dbusmcp
```

## Development

### Monitor D-Bus Traffic

```bash
# List all D-Bus services
busctl list | grep dbusmcp

# Monitor orchestrator
busctl monitor org.dbusmcp.Orchestrator

# Call method directly
busctl call org.dbusmcp.Orchestrator \
  /org/dbusmcp/Orchestrator \
  org.dbusmcp.Orchestrator \
  ListAgents

# Introspect orchestrator
busctl introspect org.dbusmcp.Orchestrator \
  /org/dbusmcp/Orchestrator
```

### Test MCP Server Manually

```bash
# Start MCP server (reads JSON-RPC from stdin)
dbus-mcp

# Send initialize request
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | dbus-mcp

# List tools
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | dbus-mcp

# Call execute_command tool
echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"execute_command","arguments":{"command":"echo hello"}}}' | dbus-mcp
```

### Build and Run Development Mode

```bash
# Build in dev mode (faster compile, debug symbols)
cargo build

# Run orchestrator
./target/debug/dbus-orchestrator

# Run MCP server
./target/debug/dbus-mcp

# Run web interface
./target/debug/dbus-mcp-web
```

## Why D-Bus?

**Advantages**:
1. **Native Linux Integration**: Already used by systemd, NetworkManager, desktop environments
2. **Process Isolation**: Agents crash independently without affecting the MCP server
3. **Service Discovery**: Agents auto-register; orchestrator finds them by name
4. **Standard Tools**: Use `busctl`, `d-feet`, `dbus-monitor` to inspect
5. **Security**: D-Bus policies control which processes can communicate
6. **Asynchronous**: Non-blocking task execution with signals
7. **Observable**: External tools can subscribe to agent signals

**Use Cases**:
- **Desktop**: Control window managers, desktop environments
- **Server**: Manage systemd services, monitor system health
- **Cloud**: Orchestrate containers, coordinate distributed tasks
- **IoT**: Communicate with hardware services via D-Bus

## Project Status

**Current State**: ~80% complete

**Working**:
- ✅ MCP server with 6 tools
- ✅ D-Bus orchestrator with agent spawning
- ✅ Executor agent (command execution)
- ✅ **Agent task routing via D-Bus** (NEW!)
- ✅ **End-to-end background task execution** (NEW!)
- ✅ Web interface with real-time dashboard
- ✅ Direct command execution
- ✅ systemd service management
- ✅ D-Bus introspection
- ✅ Auto-discovery of agent binaries (dev/release/installed)
- ✅ WebSocket events for dashboard updates
- ✅ API endpoints for agent management

**Pending**:
- ⏳ Additional agents (systemd, file, monitor, network)
- ⏳ Progress streaming from agents via D-Bus signals
- ⏳ Agent health monitoring
- ⏳ Persistent agent pools
- ⏳ Distribution packaging (AUR, cargo, VS Code marketplace)

## Future Enhancements

- [ ] **More Agents**: systemd, file, monitor, network agents
- [ ] **Task Routing**: Orchestrator actually sends tasks to agents (currently mock)
- [ ] **Progress Streaming**: Real-time progress signals from agents
- [ ] **Agent Pooling**: Keep agents alive for faster response
- [ ] **Load Balancing**: Distribute tasks across multiple agent instances
- [ ] **Remote Agents**: Agents over network D-Bus
- [ ] **Health Monitoring**: Auto-restart crashed agents
- [ ] **Distribution**: AUR, cargo, VS Code marketplace
- [ ] **Plugin System**: Dynamic agent loading

## License

MIT

## Contributing

This is an experimental project demonstrating D-Bus-orchestrated MCP servers. Contributions welcome!

**Key Areas**:
- Implementing additional agents
- Completing orchestrator → agent task routing
- Adding progress streaming
- Testing with different MCP clients
- Documentation improvements
