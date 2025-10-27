# D-Bus MCP Server - Quick Start Guide

Get up and running with the D-Bus MCP Server in 5 minutes.

## Prerequisites

- Rust toolchain (`cargo`)
- D-Bus session bus (standard on Linux)
- Linux system (tested on Arch/Debian/Ubuntu)

## Installation

### Option 1: Build from Source (Development)

```bash
cd /git/wayfire-mcp-server
cargo build --release

# Binaries will be in target/release/:
ls target/release/dbus-*
```

### Option 2: Install to System

```bash
cargo build --release
sudo cp target/release/dbus-mcp /usr/local/bin/
sudo cp target/release/dbus-orchestrator /usr/local/bin/
sudo cp target/release/dbus-mcp-web /usr/local/bin/
sudo cp target/release/dbus-agent-executor /usr/local/bin/
```

## Basic Usage

### 1. Start the Orchestrator

The orchestrator must be running before using the MCP server.

```bash
# Development:
./target/debug/dbus-orchestrator

# Or if installed:
dbus-orchestrator

# Output:
# Starting Wayfire D-Bus Orchestrator...
# Orchestrator ready on D-Bus: org.dbusmcp.Orchestrator
```

### 2. Test the MCP Server

```bash
# Initialize
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | ./target/debug/dbus-mcp

# List tools
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | ./target/debug/dbus-mcp

# Execute command
echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"execute_command","arguments":{"command":"echo Hello World"}}}' | ./target/debug/dbus-mcp
```

### 3. Launch Web Dashboard (Optional)

```bash
./target/debug/dbus-mcp-web

# Open in browser: http://127.0.0.1:8080
```

## Configure with Claude Code

Add to `~/.config/Claude/claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "dbus-automation": {
      "command": "/path/to/target/release/dbus-mcp"
    }
  }
}
```

**Important**: Start the orchestrator in a separate terminal before launching Claude Code:

```bash
dbus-orchestrator &
```

## Configure with Cursor

Add to Cursor's MCP settings (similar location):

```json
{
  "mcp": {
    "servers": {
      "dbus-automation": {
        "command": "/path/to/target/release/dbus-mcp"
      }
    }
  }
}
```

## Available Tools

### 1. execute_command

Execute shell commands directly or in background.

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

**Background mode**: Set `"background": true` to spawn an agent.

### 2. manage_systemd_service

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

Actions: `start`, `stop`, `restart`, `status`, `enable`, `disable`

### 3. spawn_agent

Manually spawn a background agent.

```json
{
  "name": "spawn_agent",
  "arguments": {
    "agent_type": "executor"
  }
}
```

Types: `executor`, `systemd`, `file`, `monitor`, `network`

### 4. list_agents

List all active agents.

```json
{
  "name": "list_agents",
  "arguments": {}
}
```

### 5. dbus_introspect

Introspect D-Bus services.

```json
{
  "name": "dbus_introspect",
  "arguments": {
    "service": "org.freedesktop.NetworkManager"
  }
}
```

### 6. query_dbus_service

Query D-Bus services (basic introspection).

```json
{
  "name": "query_dbus_service",
  "arguments": {
    "service": "org.freedesktop.systemd1"
  }
}
```

## Example Usage with Claude

```
You: "Check if nginx is running"
Claude: [Uses manage_systemd_service with action=status]

You: "Run a backup script in the background"
Claude: [Uses execute_command with background=true]

You: "List all active agents"
Claude: [Uses list_agents]

You: "What D-Bus services are available for NetworkManager?"
Claude: [Uses dbus_introspect with service=org.freedesktop.NetworkManager]
```

## Monitoring

### Check D-Bus Services

```bash
# List all dbusmcp services
busctl --user list | grep dbusmcp

# Monitor orchestrator
busctl --user monitor org.dbusmcp.Orchestrator

# Introspect orchestrator
busctl --user introspect org.dbusmcp.Orchestrator /org/dbusmcp/Orchestrator
```

### View Logs

The MCP server and orchestrator log to stderr:

```bash
# Run with logs visible
./target/debug/dbus-orchestrator 2>&1 | tee orchestrator.log
./target/debug/dbus-mcp 2>&1 | tee mcp.log
```

### Web Dashboard

View real-time status at http://127.0.0.1:8080:
- Server uptime and request count
- Active agents with status
- Recent activity log
- Spawn new agents
- System metrics

## Troubleshooting

### "Orchestrator not available"

**Problem**: MCP server can't connect to orchestrator.

**Solution**: Start the orchestrator first:
```bash
./target/debug/dbus-orchestrator &
```

### "Failed to spawn agent: No such file or directory"

**Problem**: Agent binary not found.

**Solution**: Build the project or check binary location:
```bash
cargo build
ls target/debug/dbus-agent-*
```

### "Permission denied" on D-Bus

**Problem**: D-Bus session bus not available or permissions issue.

**Solution**: Ensure you're running in a user session with D-Bus:
```bash
echo $DBUS_SESSION_BUS_ADDRESS
# Should show something like: unix:path=/run/user/1000/bus
```

### Web dashboard not loading

**Problem**: Port 8080 already in use.

**Solution**: Change port in `src/web_bridge.rs` line 107 or stop other service:
```bash
lsof -i :8080
kill <PID>
```

## Running Tests

```bash
# Quick system test (automated)
./test_system.sh

# Web interface test (requires browser)
./test_web.sh

# Unit tests (coming soon)
cargo test
```

## Next Steps

1. **Try it with Claude Code/Cursor**: Follow configuration steps above
2. **Explore the web dashboard**: Run `./test_web.sh` and open browser
3. **Create custom agents**: See `src/agents/executor.rs` as template
4. **Read architecture**: Check `ARCHITECTURE.md` for details
5. **Contribute**: See issues on GitHub

## Need Help?

- **Documentation**: See `README.md`, `ARCHITECTURE.md`, `STATUS.md`
- **Issues**: GitHub issues (coming soon)
- **D-Bus debugging**: Use `busctl`, `dbus-monitor`, `d-feet`

## License

MIT
