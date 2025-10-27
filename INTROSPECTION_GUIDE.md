# Complete Tool Introspection & Discovery Guide

## 🎯 Overview

This MCP server now features **automatic D-Bus service discovery** and **dynamic tool generation**. Instead of one monolithic server with all tools mixed together, you get:

- **Multiple focused MCP servers** (one per D-Bus service)
- **Automatic tool discovery** from D-Bus introspection
- **Categorized services** (system, network, automation)
- **100+ tools available** from various services

## 🚀 Quick Start

```bash
# Run the installer
./install-mcp-configs.sh

# Follow the prompts to:
# 1. Auto-detect your MCP client
# 2. Discover all D-Bus services
# 3. Choose which services to expose
# 4. Install the configuration
```

## 📊 Current Implementation Status

### ✅ What's Working

1. **Enhanced Discovery Service** (`dbus-mcp-discovery-enhanced`)
   - Scans D-Bus for all available services
   - Introspects each service to find methods
   - Generates MCP server configs for each service
   - Categorizes services (system, network, automation)
   - Limits tools per service for performance

2. **Universal MCP Bridge** (`dbus-mcp-bridge`)
   - Takes ANY D-Bus service and exposes it via MCP
   - Automatically generates tool schemas from introspection
   - Handles method calls and responses
   - Works with both XML and JSON introspection formats

3. **Smart Configuration System**
   - Auto-detects Claude Code or Cursor
   - Generates individual configs per service
   - Creates category-based configs
   - Provides master config with all services

### 📈 Available Tools & Services

After running discovery, you get:

**System Services** (50+ tools):
- `systemd1` - Full systemd management (start/stop units, etc.)
- `login1` - Session and user management

**Automation Services** (50+ tools):
- `orchestrator` - Agent lifecycle management
- `agent-executor-*` - Command execution agents
- `agent-file-*` - File operation agents
- `agent-monitor-*` - System monitoring agents
- `agent-network-*` - Network management agents
- `agent-systemd-*` - Service management agents

**Network Services** (when available):
- `networkmanager` - Network configuration
- `wpa_supplicant` - WiFi management

## 🔧 Architecture

```
┌─────────────────────────────────────┐
│  MCP Client (Claude/Cursor)         │
└──────────────┬──────────────────────┘
               │
               │ Sees multiple servers:
               │ • systemd1
               │ • orchestrator
               │ • agent-executor
               │ • agent-file
               │ ...
               │
┌──────────────▼──────────────────────┐
│  MCP Bridge Instances               │
│  (one per D-Bus service)            │
└──────────────┬──────────────────────┘
               │
               │ D-Bus
               │
┌──────────────▼──────────────────────┐
│  D-Bus Services                     │
│  • org.freedesktop.systemd1         │
│  • org.dbusmcp.Orchestrator         │
│  • org.dbusmcp.Agent.*              │
└─────────────────────────────────────┘
```

## 🛠️ Manual Setup

### 1. Build Components

```bash
# Build all components
cargo build --release

# Key binaries:
# - dbus-mcp-discovery-enhanced (discovery service)
# - dbus-mcp-bridge (universal MCP bridge)
# - dbus-orchestrator (agent orchestrator)
```

### 2. Run Discovery

```bash
# Discover all services and generate configs
./target/release/dbus-mcp-discovery-enhanced

# Output goes to ~/.config/Claude/mcp-servers/
```

### 3. Configure MCP Client

**Option A: Use All Services**
```json
// Copy ~/.config/Claude/mcp-servers/all-services.json
// to your MCP client config location
```

**Option B: Use Category**
```json
// Copy category-system.json for system tools
// Copy category-automation.json for automation tools
```

**Option C: Individual Services**
```json
// Copy individual service configs like:
// - systemd1.json
// - orchestrator.json
// - agent-executor-*.json
```

### 4. Install Bridge Binary

```bash
# Install the bridge that translates MCP ↔ D-Bus
sudo cp ./target/release/dbus-mcp-bridge /usr/local/bin/
sudo chmod +x /usr/local/bin/dbus-mcp-bridge
```

## 🔍 How Tool Discovery Works

### 1. Service Discovery
```rust
// The discovery service scans D-Bus
let all_services = dbus.list_names().await?;

// Filters by patterns (org.freedesktop.*, org.dbusmcp.*, etc.)
let relevant = filter_services(all_services);
```

### 2. Introspection
```rust
// For each service, get its interface definition
let xml = busctl_introspect(service_name);

// Parse methods from XML
let methods = parse_methods(xml);
// Result: StartUnit, StopUnit, GetUnit, etc.
```

### 3. MCP Tool Generation
```rust
// Each D-Bus method becomes an MCP tool
"StartUnit" → tool: "start_unit"
"GetUnitStatus" → tool: "get_unit_status"

// With automatic schema generation:
{
  "name": "start_unit",
  "inputSchema": {
    "properties": {
      "name": {"type": "string"},
      "mode": {"type": "string"}
    }
  }
}
```

### 4. Client Configuration
```json
// Each service gets its own MCP server entry
{
  "mcpServers": {
    "systemd1": {
      "command": "dbus-mcp-bridge",
      "args": ["--service", "org.freedesktop.systemd1"]
    },
    "orchestrator": {
      "command": "dbus-mcp-bridge",
      "args": ["--service", "org.dbusmcp.Orchestrator"]
    }
  }
}
```

## 📋 Testing Tool Discovery

### Test Discovery
```bash
# See what services are available
busctl --user list | grep -E "org\.(freedesktop|dbusmcp)"

# Run discovery
./target/release/dbus-mcp-discovery-enhanced
```

### Test Individual Bridge
```bash
# Test systemd bridge
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | \
  ./target/release/dbus-mcp-bridge --service org.freedesktop.systemd1

# Should return 50+ tools
```

### Test with MCP Client
```bash
# Start orchestrator (for agent services)
./target/release/dbus-orchestrator &

# Configure and restart your MCP client
# Tools should appear automatically!
```

## 🎯 Benefits of This Approach

1. **Better Organization**: Each service is a separate MCP server
2. **Clearer Context**: LLM understands which tools belong together
3. **Automatic Discovery**: No manual tool definition needed
4. **Scalable**: Add new D-Bus services without code changes
5. **Performance**: Limit tools per service to avoid overload
6. **Flexibility**: Choose which services to expose

## 🔮 Future Enhancements

### Near Term
- [ ] Web dashboard for tool exploration
- [ ] Tool search and filtering
- [ ] Usage statistics and monitoring
- [ ] Hot-reload configuration

### Long Term
- [ ] Plugin system for custom tool transformations
- [ ] Remote D-Bus service support
- [ ] Tool composition and workflows
- [ ] AI-suggested tool combinations

## 🐛 Troubleshooting

### Services Not Found
```bash
# Check if D-Bus services are running
busctl --user list

# Start orchestrator if needed
./target/release/dbus-orchestrator
```

### Tools Not Appearing
```bash
# Test the bridge directly
echo '{"jsonrpc":"2.0","id":1,"method":"initialize"}' | \
  ./target/release/dbus-mcp-bridge --service <service-name>

# Check generated configs
ls ~/.config/Claude/mcp-servers/
```

### Permission Issues
```bash
# Bridge needs to be in PATH
which dbus-mcp-bridge

# If not found, install it:
sudo cp ./target/release/dbus-mcp-bridge /usr/local/bin/
```

## 📝 Summary

The new introspection system provides:

- **7+ MCP servers** automatically discovered
- **100+ tools** available to AI models
- **Zero configuration** needed for new D-Bus services
- **Better organization** with categorized services
- **Full automation** from discovery to configuration

This makes ALL D-Bus services on your system available as MCP tools, giving AI assistants unprecedented access to system functionality!