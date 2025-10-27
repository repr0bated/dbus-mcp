# D-Bus MCP Server - Editor Support

Configuration files for Cursor, VS Code, and Claude Code.

## ✅ Supported Editors

| Editor | Config File | Status |
|--------|-------------|--------|
| **Claude Code** | `agents/dbus-orchestrator.json` | ✅ Ready |
| **Cursor** | `cursor/mcp.json` | ✅ Ready |
| **VS Code** | `vscode/mcp.json` | ✅ Ready |

---

## Quick Install

### Claude Code
```bash
cp agents/dbus-orchestrator.json ~/.config/Claude/mcp-servers/
# Restart Claude Code
```

### Cursor
```bash
mkdir -p ~/.cursor
cp cursor/mcp.json ~/.cursor/mcp.json
# Restart Cursor
```

### VS Code
1. Open Command Palette: `Ctrl+Shift+P` / `Cmd+Shift+P`
2. Run: `MCP: Open User Configuration`
3. Copy contents from `vscode/mcp.json`
4. Save and restart VS Code

---

## Configuration Differences

### Claude Code Format
```json
{
  "command": "/path/to/binary",
  "args": [],
  "env": {}
}
```

### Cursor Format
```json
{
  "mcpServers": {
    "server-name": {
      "command": "/path/to/binary",
      "args": [],
      "env": {}
    }
  }
}
```

### VS Code Format
```json
{
  "servers": {
    "server-name": {
      "command": "/path/to/binary",
      "args": [],
      "env": {}
    }
  }
}
```

**Key Difference:**
- Claude Code: No wrapper key
- Cursor: Uses `"mcpServers"`
- VS Code: Uses `"servers"`

---

## Directory Structure

```
/git/wayfire-mcp-server/
├── agents/
│   ├── dbus-orchestrator.json    ← Claude Code
│   ├── dbus-executor.json
│   └── README.md
├── cursor/
│   ├── mcp.json                  ← Cursor
│   └── README.md
├── vscode/
│   ├── mcp.json                  ← VS Code
│   └── README.md
├── systemd/
│   ├── dbus-orchestrator.service
│   └── README.md
├── INSTALL.md                    ← Installation guide
└── SETUP_COMPLETE.md             ← Setup documentation
```

---

## Testing

Run the test script to verify everything is set up correctly:

```bash
./test_configs.sh
```

This tests:
- ✅ Configuration files exist
- ✅ JSON is valid
- ✅ Binaries are built and executable
- ✅ Orchestrator service is running
- ✅ MCP server responds correctly

---

## Available Tools (All Editors)

Once installed, all editors provide these MCP tools:

| Tool | Description |
|------|-------------|
| `execute_command` | Execute shell commands |
| `manage_systemd_service` | Control systemd services |
| `query_dbus_service` | Query D-Bus services |
| `spawn_agent` | Spawn specialized agents |
| `list_agents` | List active agents |
| `dbus_introspect` | Introspect D-Bus interfaces |

### Agent Types

| Agent | Capabilities |
|-------|-------------|
| `executor` | Execute commands |
| `systemd` | Service management |
| `file` | File operations |
| `monitor` | System monitoring |
| `network` | Network operations |

---

## Editor-Specific Features

### Claude Code
- ✅ Full MCP support
- ✅ Native tool calling
- ✅ Best integration

### Cursor
- ✅ Full MCP support
- ✅ OAuth support for some servers
- ✅ One-click server installation
- ✅ Global and workspace configs

### VS Code
- ✅ MCP support via Copilot Chat
- ⚠️ Requires GitHub Copilot extension
- ⚠️ May require Insiders build or feature flag
- ✅ Settings sync support

---

## Release Build

For production use, build the release version:

```bash
cargo build --release
```

Then update the config files to use:
```
/git/wayfire-mcp-server/target/release/dbus-mcp
```

---

## Documentation

- **[INSTALL.md](INSTALL.md)** - Quick installation for all editors
- **[agents/README.md](agents/README.md)** - Claude Code specific
- **[cursor/README.md](cursor/README.md)** - Cursor specific
- **[vscode/README.md](vscode/README.md)** - VS Code specific
- **[SETUP_COMPLETE.md](SETUP_COMPLETE.md)** - Full setup guide

---

## Troubleshooting

### Server Not Showing Up

1. **Check orchestrator:**
   ```bash
   systemctl --user status dbus-orchestrator.service
   ```

2. **Check binary:**
   ```bash
   ls -l /git/wayfire-mcp-server/target/debug/dbus-mcp
   chmod +x /git/wayfire-mcp-server/target/debug/dbus-mcp
   ```

3. **Restart editor completely**

### View Logs

```bash
journalctl --user -u dbus-orchestrator.service -f
```

---

## Examples

Ask in any editor:

**Basic Commands:**
- "List all active D-Bus agents"
- "Execute the command `uptime`"
- "Show disk usage with df -h"

**System Management:**
- "Check the status of nginx service"
- "Restart the docker service"

**D-Bus Operations:**
- "Introspect NetworkManager D-Bus service"
- "List all D-Bus services"

**Agent Spawning:**
- "Spawn a file agent"
- "Spawn a monitor agent and check CPU usage"

---

## Success! 🎉

All editor configurations are ready:
- ✅ Claude Code config created
- ✅ Cursor config created
- ✅ VS Code config created
- ✅ All configs validated
- ✅ Test script available

Choose your editor and follow the [INSTALL.md](INSTALL.md) guide!
