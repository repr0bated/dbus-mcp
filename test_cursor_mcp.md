# Testing MCP Server in Cursor

## Status Check ✅

The D-Bus MCP server is successfully added to Cursor and working!

### What's Working:
1. ✅ MCP config file: `~/.cursor/mcp.json` (properly formatted)
2. ✅ MCP server binary: `/git/wayfire-mcp-server/target/debug/dbus-mcp` (executable)
3. ✅ MCP processes running: Multiple `dbus-mcp` processes active
4. ✅ MCP extension: `anysphere.cursor-mcp` activated in Cursor
5. ✅ Server responding: All 6 tools available

### Available Tools:
- `execute_command` - Run shell commands
- `manage_systemd_service` - Control systemd services
- `query_dbus_service` - Query D-Bus services
- `spawn_agent` - Create new D-Bus agents
- `list_agents` - Show active agents
- `dbus_introspect` - Introspect D-Bus interfaces

## How to Use in Cursor

### 1. Open Cursor Chat
- Press `Ctrl+L` or click the chat icon
- Or use Command Palette: `Ctrl+Shift+P` → "Cursor: Open Chat"

### 2. Test the MCP Tools
Try these commands in Cursor Chat:

```
List all active D-Bus agents
```

```
Execute the command: uname -a
```

```
Check the status of the dbus-orchestrator service
```

```
Spawn a new systemd agent
```

### 3. Check MCP Status
- Go to Settings (`Ctrl+,`)
- Search for "MCP" or "Tools & MCP"
- You should see "dbus-orchestrator" listed with tools available

## Troubleshooting

If tools don't appear in chat:

1. **Reload Cursor Window:**
   - `Ctrl+Shift+P` → "Developer: Reload Window"

2. **Check MCP Server Status:**
   ```bash
   ps aux | grep dbus-mcp | grep -v grep
   ```

3. **Test MCP Server Directly:**
   ```bash
   echo '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | /git/wayfire-mcp-server/target/debug/dbus-mcp
   ```

4. **Check Cursor Logs:**
   ```bash
   tail -f ~/.config/Cursor/logs/*/window*/exthost/exthost.log | grep -i mcp
   ```

## Success! 🎉

Your D-Bus MCP server is now integrated with Cursor and ready to use!