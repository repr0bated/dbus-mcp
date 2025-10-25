# Wayfire MCP Server with D-Bus Orchestration

A Model Context Protocol (MCP) server that provides desktop environment control through D-Bus-based agent orchestration.

## Architecture

```
MCP Client (Claude) ←→ MCP Server ←→ D-Bus Orchestrator ←→ Agents
                        (stdio)        (org.wayfire.Orchestrator)
```

### Components

1. **MCP Server** (`wayfire-mcp`)
   - Stdio-based MCP server
   - Exposes tools to MCP clients (Claude Code, etc.)
   - Communicates with orchestrator via D-Bus

2. **D-Bus Orchestrator** (`wayfire-orchestrator`)
   - D-Bus service: `org.wayfire.Orchestrator`
   - Spawns and manages agents
   - Routes messages between agents
   - Aggregates results

3. **Agents** (D-Bus services)
   - `org.wayfire.Agent.DotfileDeployment` - Deploy dotfiles
   - `org.wayfire.Agent.ConfigManager` - Apply Wayfire configs
   - `org.wayfire.Agent.SystemInfo` - Query system state
   - `org.wayfire.Agent.WindowManager` - Control windows via IPC

## D-Bus Interface

### Orchestrator Interface

```xml
<node>
  <interface name="org.wayfire.Orchestrator">
    <!-- Spawn an agent -->
    <method name="SpawnAgent">
      <arg name="agent_type" type="s" direction="in"/>
      <arg name="agent_id" type="s" direction="out"/>
    </method>

    <!-- Send task to agent -->
    <method name="SendTask">
      <arg name="agent_id" type="s" direction="in"/>
      <arg name="task_json" type="s" direction="in"/>
      <arg name="result" type="s" direction="out"/>
    </method>

    <!-- Query agent status -->
    <method name="GetAgentStatus">
      <arg name="agent_id" type="s" direction="in"/>
      <arg name="status" type="s" direction="out"/>
    </method>

    <!-- List active agents -->
    <method name="ListAgents">
      <arg name="agents" type="as" direction="out"/>
    </method>

    <!-- Broadcast signal when task completes -->
    <signal name="TaskCompleted">
      <arg name="agent_id" type="s"/>
      <arg name="result" type="s"/>
    </signal>
  </interface>
</node>
```

### Agent Interface (implemented by all agents)

```xml
<node>
  <interface name="org.wayfire.Agent">
    <!-- Execute a task -->
    <method name="Execute">
      <arg name="task_json" type="s" direction="in"/>
      <arg name="result" type="s" direction="out"/>
    </method>

    <!-- Get agent capabilities -->
    <method name="GetCapabilities">
      <arg name="capabilities" type="as" direction="out"/>
    </method>

    <!-- Signal when ready -->
    <signal name="Ready">
      <arg name="agent_id" type="s"/>
    </signal>

    <!-- Signal progress updates -->
    <signal name="Progress">
      <arg name="percent" type="i"/>
      <arg name="message" type="s"/>
    </signal>
  </interface>
</node>
```

## MCP Tools Exposed

### 1. `deploy_dotfiles`
Deploy chezmoi-style dotfiles via D-Bus agent.

```json
{
  "name": "deploy_dotfiles",
  "arguments": {
    "repo_path": "/git/dotconfig",
    "preview": false
  }
}
```

### 2. `apply_wayfire_config`
Apply Wayfire configuration changes live.

```json
{
  "name": "apply_wayfire_config",
  "arguments": {
    "config_path": "~/.config/wayfire.ini"
  }
}
```

### 3. `wayfire_ipc`
Send raw IPC commands to Wayfire.

```json
{
  "name": "wayfire_ipc",
  "arguments": {
    "method": "window-rules/get-focused-view",
    "data": {}
  }
}
```

### 4. `orchestrate_multi_agent`
Coordinate multiple agents for complex tasks.

```json
{
  "name": "orchestrate_multi_agent",
  "arguments": {
    "task": "deploy_and_apply",
    "agents": ["dotfile", "config", "windowmgr"],
    "parameters": {
      "dotfiles_repo": "/git/dotconfig"
    }
  }
}
```

### 5. `dbus_introspect`
Introspect D-Bus services.

```json
{
  "name": "dbus_introspect",
  "arguments": {
    "service": "org.freedesktop.NetworkManager"
  }
}
```

## Agent Communication Pattern

```rust
// Agent spawns and registers
orchestrator.spawn_agent("dotfile-deploy")?;

// MCP server sends task via orchestrator
orchestrator.send_task(agent_id, task_json)?;

// Agent processes and signals progress
agent.emit_progress(50, "Deploying files...")?;

// Agent completes and signals result
agent.emit_completed(result_json)?;

// Orchestrator aggregates and returns to MCP
```

## Benefits of D-Bus Architecture

1. **System Integration**: Other tools can subscribe to signals
2. **Process Isolation**: Agent crashes don't affect MCP server
3. **Async Communication**: Non-blocking task execution
4. **Service Discovery**: Agents auto-register on system bus
5. **Standard Protocol**: Well-tested IPC mechanism
6. **Monitoring**: Use `busctl` to inspect agent communication
7. **Security**: D-Bus policies control access

## Installation

```bash
# Build MCP server and orchestrator
cargo build --release

# Install binaries
sudo cp target/release/wayfire-mcp /usr/local/bin/
sudo cp target/release/wayfire-orchestrator /usr/local/bin/

# Install D-Bus service files
sudo cp dbus/org.wayfire.Orchestrator.service /usr/share/dbus-1/services/

# Start orchestrator (will auto-start on demand via D-Bus)
wayfire-orchestrator &

# Run MCP server
wayfire-mcp
```

## Usage with Claude Code

Add to Claude Code MCP settings:

```json
{
  "mcpServers": {
    "wayfire": {
      "command": "/usr/local/bin/wayfire-mcp"
    }
  }
}
```

Now Claude can:
- Deploy dotfiles with progress tracking
- Apply Wayfire configs live
- Control windows and workspaces
- Query system state via D-Bus
- Coordinate multi-step desktop automation

## Examples

### Deploy Dotfiles with Progress

```
User: "Deploy the dotconfig repo and show me progress"

Claude: [Uses deploy_dotfiles tool]
        → MCP server calls orchestrator
        → Orchestrator spawns dotfile agent
        → Agent emits progress signals
        → MCP server streams progress to Claude
        → Claude shows: "Deploying... 35/70 files (50%)"
```

### Complex Multi-Agent Workflow

```
User: "Set up my desktop from scratch"

Claude: [Uses orchestrate_multi_agent]
        → Spawns multiple agents via orchestrator
        → DotfileAgent deploys configs
        → ConfigAgent applies Wayfire settings
        → WindowAgent arranges windows
        → All agents report via D-Bus signals
        → Results aggregated and returned
```

## Development

Watch D-Bus traffic:
```bash
# Monitor orchestrator signals
busctl monitor org.wayfire.Orchestrator

# List active agents
busctl tree org.wayfire.Orchestrator

# Call method directly
busctl call org.wayfire.Orchestrator /org/wayfire/Orchestrator \
  org.wayfire.Orchestrator ListAgents
```

## Future Enhancements

- [ ] Agent auto-discovery via D-Bus introspection
- [ ] Persistent agent pools (keep agents alive)
- [ ] Agent load balancing
- [ ] Distributed agents across network
- [ ] WebSocket bridge for web-based MCP clients
- [ ] Agent health monitoring and auto-restart
- [ ] Task queuing and prioritization
- [ ] Agent capability negotiation

## License

MIT
