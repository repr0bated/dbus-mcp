# Cursor MCP Setup - Detailed Troubleshooting

## Config File Locations Tried

We've installed the MCP config in multiple locations:

1. ✅ `~/.cursor/mcp.json` (Global user config)
2. ✅ `~/.config/Cursor/User/mcp.json` (VS Code-style location)

## Current Status

**Binary:** `/git/wayfire-mcp-server/target/debug/dbus-mcp` (executable, working)
**Orchestrator:** Running via systemd
**Config installed:** Both locations above

## Steps to Enable MCP in Cursor

### Method 1: Via Cursor UI (Recommended)

1. **Open Cursor Settings:**
   - Press `Ctrl+,` (or `Cmd+,` on Mac)
   - Or: File → Preferences → Settings

2. **Search for "MCP":**
   - Type "MCP" in the search box
   - Look for "MCP Servers" or "Model Context Protocol" settings

3. **Add Server:**
   - Click "+ Add new MCP server" or "Add Server"
   - Enter:
     - **Name:** `dbus-orchestrator`
     - **Command:** `/git/wayfire-mcp-server/target/debug/dbus-mcp`
     - **Args:** (leave empty)
     - **Env:** `RUST_LOG=info`

### Method 2: Manual JSON Edit

1. **Open Command Palette:**
   - Press `Ctrl+Shift+P` (or `Cmd+Shift+P` on Mac)

2. **Open User Settings (JSON):**
   - Type: "Preferences: Open User Settings (JSON)"
   - Press Enter

3. **Add MCP Configuration:**
   Add this to your settings:
   ```json
   {
     "mcp.servers": {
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

### Method 3: Via MCP Extension

If you have the MCP extension installed:

1. Look for the MCP icon in the sidebar
2. Click "Add Server"
3. Enter the server details

## Possible Issues

### Issue 1: MCP Not Supported in Your Cursor Version

**Symptom:** No MCP settings or options visible

**Solution:**
- Update Cursor to the latest version
- Check if you're using Cursor or VS Code (they have different MCP support)

### Issue 2: Extension Conflict

**Installed Extensions:**
- `interactive-mcp.interactive-mcp`
- `YuTengjing.vscode-mcp-bridge`

**Solution:**
- These extensions might handle MCP differently
- Try disabling them temporarily
- Or use their specific configuration method

### Issue 3: Need to Use Extension-Specific Config

If you have the vscode-mcp-bridge extension, it might expect config in:
- `~/.vscode/mcp_config.json`
- Or in workspace settings: `.vscode/mcp.json`

## Verification Commands

```bash
# Check if config exists
cat ~/.cursor/mcp.json

# Check orchestrator is running
systemctl --user status dbus-orchestrator.service

# Test MCP server directly
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | \
  /git/wayfire-mcp-server/target/debug/dbus-mcp

# Check Cursor logs
tail -f ~/.config/Cursor/logs/*/window*/exthost/exthost.log
```

## Next Steps

1. **Restart Cursor completely** (close all windows)
2. **Check Cursor Settings** for MCP section
3. **Look for MCP extensions** in Extensions panel
4. **Check extension-specific documentation** if using vscode-mcp-bridge

## Alternative: Use Claude Desktop Instead

If Cursor MCP continues to not work, you can use:
- **Claude Desktop** (native MCP support)
- **VS Code** with GitHub Copilot Chat (newer versions)

Claude Desktop config is already available at:
```bash
cp /git/wayfire-mcp-server/agents/dbus-orchestrator.json \
   ~/.config/Claude/mcp-servers/
```

## Getting Help

If still not working:
1. Check Cursor version: Help → About
2. Check for MCP-related extensions
3. Look in Cursor logs: `~/.config/Cursor/logs/*/window*/exthost/exthost.log`
4. Try Claude Desktop as alternative
