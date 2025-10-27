# D-Bus MCP Server - Installation Guide

Quick installation guide for all supported editors.

## Prerequisites

1. **D-Bus Orchestrator Running**
   ```bash
   systemctl --user status dbus-orchestrator.service
   ```
   If not running, see [SETUP_COMPLETE.md](SETUP_COMPLETE.md)

2. **Binary Built**
   ```bash
   ls -l /git/wayfire-mcp-server/target/debug/dbus-mcp
   ```
   If not built: `cargo build`

---

## Claude Code

**Location:** `~/.config/Claude/mcp-servers/`

**Install:**
```bash
cp /git/wayfire-mcp-server/agents/dbus-orchestrator.json \
   ~/.config/Claude/mcp-servers/
```

**Restart:** Restart Claude Code

**Documentation:** [agents/README.md](agents/README.md)

---

## Cursor

**Location:** `~/.cursor/mcp.json` (global) or `.cursor/mcp.json` (per-project)

**Install (Global):**
```bash
mkdir -p ~/.cursor
cp /git/wayfire-mcp-server/cursor/mcp.json ~/.cursor/mcp.json
```

**Install (Per-Project):**
```bash
mkdir -p .cursor
cp /git/wayfire-mcp-server/cursor/mcp.json .cursor/mcp.json
```

**Restart:** Restart Cursor

**Documentation:** [cursor/README.md](cursor/README.md)

---

## VS Code

**Prerequisites:** VS Code with GitHub Copilot Chat (MCP support)

**Install (Global - Recommended):**
1. Open Command Palette: Ctrl+Shift+P / Cmd+Shift+P
2. Run: `MCP: Open User Configuration`
3. Copy contents from `/git/wayfire-mcp-server/vscode/mcp.json`
4. Save and restart VS Code

**Install (Per-Project):**
```bash
mkdir -p .vscode
cp /git/wayfire-mcp-server/vscode/mcp.json .vscode/mcp.json
```

**Restart:** Restart VS Code

**Documentation:** [vscode/README.md](vscode/README.md)

---

## Configuration Formats

### Claude Code
```json
{
  "command": "/git/wayfire-mcp-server/target/debug/dbus-mcp",
  "args": [],
  "env": {
    "RUST_LOG": "info"
  }
}
```

### Cursor
```json
{
  "mcpServers": {
    "dbus-orchestrator": {
      "command": "/git/wayfire-mcp-server/target/debug/dbus-mcp",
      "args": [],
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

### VS Code
```json
{
  "servers": {
    "dbus-orchestrator": {
      "command": "/git/wayfire-mcp-server/target/debug/dbus-mcp",
      "args": [],
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

---

## Using Release Build

For better performance (recommended for production):

```bash
# Build release version
cd /git/wayfire-mcp-server
cargo build --release

# Update config files to use:
# /git/wayfire-mcp-server/target/release/dbus-mcp
```

---

## Available Tools

Once installed in any editor, you get these MCP tools:

1. **execute_command** - Execute shell commands
2. **manage_systemd_service** - Control systemd services (start, stop, restart, status)
3. **query_dbus_service** - Query D-Bus services
4. **spawn_agent** - Spawn specialized agents:
   - executor - Command execution
   - systemd - Service management
   - file - File operations
   - monitor - System monitoring
   - network - Network operations
5. **list_agents** - List active agents
6. **dbus_introspect** - Introspect D-Bus interfaces

---

## Quick Test

After installation, test in your editor by asking:

**Claude Code / Cursor / VS Code:**
- "List all active D-Bus agents"
- "Execute the command `uname -a`"
- "Check the status of the nginx service"

---

## Troubleshooting

### Server Not Showing Up

1. **Check orchestrator is running:**
   ```bash
   systemctl --user status dbus-orchestrator.service
   ```

2. **Check binary exists:**
   ```bash
   ls -l /git/wayfire-mcp-server/target/debug/dbus-mcp
   ```

3. **Make binary executable:**
   ```bash
   chmod +x /git/wayfire-mcp-server/target/debug/dbus-mcp
   ```

4. **Restart your editor completely**

### View Logs

**Orchestrator logs:**
```bash
journalctl --user -u dbus-orchestrator.service -f
```

**Enable debug logging:**
Change `"RUST_LOG": "info"` to `"RUST_LOG": "debug"` in config

---

## Directory Structure

```
/git/wayfire-mcp-server/
├── agents/
│   ├── dbus-orchestrator.json  ← Claude Code config
│   └── README.md
├── cursor/
│   ├── mcp.json                ← Cursor config
│   └── README.md
├── vscode/
│   ├── mcp.json                ← VS Code config
│   └── README.md
└── systemd/
    ├── dbus-orchestrator.service
    └── README.md
```

---

## Next Steps

1. Install in your preferred editor (see above)
2. Restart the editor
3. Try asking to list agents or execute a command
4. See [SETUP_COMPLETE.md](SETUP_COMPLETE.md) for more details

## See Also

- [SETUP_COMPLETE.md](SETUP_COMPLETE.md) - Full setup documentation
- [README.md](README.md) - Project overview
- [agents/README.md](agents/README.md) - Claude Code specific docs
- [cursor/README.md](cursor/README.md) - Cursor specific docs
- [vscode/README.md](vscode/README.md) - VS Code specific docs
