# Introspection-Based MCP Server Architecture

## Problem with Current Approach

**Current (Monolithic)**:
- ONE MCP server with ALL tools (6 tools)
- Client sees: "dbus-automation" with mixed tools
- No clear separation of concerns
- Hard to understand which tool belongs where

## Proposed Solution: D-Bus Introspection → Dynamic MCP Generation

### Architecture Overview

```
┌─────────────────────────────────────────────────────┐
│  D-Bus System                                       │
│  ├─ org.freedesktop.systemd1                       │
│  ├─ org.freedesktop.NetworkManager                 │
│  ├─ org.dbusmcp.Agent.Executor.{id}                │
│  └─ org.example.CustomService                      │
└──────────────────┬──────────────────────────────────┘
                   │
                   │ Introspect
                   │
┌──────────────────▼──────────────────────────────────┐
│  MCP Discovery Service (dbus-mcp-discovery)         │
│  1. Scans D-Bus for services                        │
│  2. Introspects each service                        │
│  3. Generates MCP server configs                    │
│  4. Writes JSON files for client                    │
└──────────────────┬──────────────────────────────────┘
                   │
                   │ Generates
                   ▼
┌─────────────────────────────────────────────────────┐
│  ~/.config/Claude/mcp-servers/                      │
│  ├─ systemd.json        (systemd MCP server)        │
│  ├─ network.json        (network MCP server)        │
│  ├─ executor.json       (executor MCP server)       │
│  └─ custom.json         (custom service MCP)        │
└──────────────────┬──────────────────────────────────┘
                   │
                   │ Reads
                   ▼
┌─────────────────────────────────────────────────────┐
│  Claude Code                                         │
│  Sees 4 separate MCP servers:                       │
│  • systemd   - Service management tools              │
│  • network   - Network configuration tools           │
│  • executor  - Command execution tools               │
│  • custom    - Custom service tools                  │
└─────────────────────────────────────────────────────┘
```

## How It Works

### 1. D-Bus Introspection

The discovery service scans D-Bus and introspects services:

```rust
// Discover services
let services = discover_dbus_services().await;

for service in services {
    // Introspect service
    let xml = introspect_service(service).await;

    // Parse methods, properties, signals
    let capabilities = parse_introspection(xml);

    // Generate MCP config
    let mcp_config = generate_mcp_config(service, capabilities);

    // Write JSON file
    write_config_file(mcp_config);
}
```

### 2. MCP Config Generation

For each D-Bus service, generate a focused MCP server config:

**Example: systemd service**

D-Bus introspection reveals:
```xml
<node>
  <interface name="org.freedesktop.systemd1.Manager">
    <method name="StartUnit">
      <arg name="name" type="s" direction="in"/>
      <arg name="mode" type="s" direction="in"/>
      <arg name="job" type="o" direction="out"/>
    </method>
    <method name="StopUnit">
      <arg name="name" type="s" direction="in"/>
      <arg name="mode" type="s" direction="in"/>
      <arg name="job" type="o" direction="out"/>
    </method>
  </interface>
</node>
```

Generated MCP config (`~/.config/Claude/mcp-servers/systemd.json`):
```json
{
  "command": "dbus-mcp-bridge",
  "args": ["--service", "org.freedesktop.systemd1"],
  "env": {
    "DBUS_SERVICE": "org.freedesktop.systemd1",
    "MCP_NAME": "systemd"
  }
}
```

MCP tools exposed (auto-generated from introspection):
```json
{
  "tools": [
    {
      "name": "systemd_start_unit",
      "description": "Start a systemd unit",
      "inputSchema": {
        "type": "object",
        "properties": {
          "name": {"type": "string"},
          "mode": {"type": "string", "default": "replace"}
        }
      }
    },
    {
      "name": "systemd_stop_unit",
      "description": "Stop a systemd unit",
      "inputSchema": {
        "type": "object",
        "properties": {
          "name": {"type": "string"},
          "mode": {"type": "string", "default": "replace"}
        }
      }
    }
  ]
}
```

### 3. MCP Bridge Server

A lightweight bridge that translates MCP → D-Bus:

```rust
// src/mcp_bridge.rs
struct McpBridge {
    dbus_service: String,
    dbus_connection: Connection,
}

impl McpBridge {
    async fn handle_tool_call(&self, tool: String, args: Value) -> Result<Value> {
        // Parse tool name: "systemd_start_unit" → "StartUnit"
        let method = tool.replace(&format!("{}_", self.service_name()), "")
            .split('_')
            .map(|s| s.capitalize())
            .collect::<String>();

        // Call D-Bus method
        let result = self.dbus_connection
            .call_method(
                &self.dbus_service,
                "/org/freedesktop/systemd1",
                &format!("org.freedesktop.systemd1.{}", interface),
                &method,
                &args
            )
            .await?;

        Ok(result)
    }
}
```

## Benefits

### 1. Better Organization ✅

**Before**:
```
Claude sees: "dbus-automation" with 6 mixed tools
```

**After**:
```
Claude sees:
  • systemd     (3 tools) - Service management
  • network     (5 tools) - Network config
  • executor    (2 tools) - Command execution
  • dbus        (4 tools) - D-Bus introspection
```

### 2. Better Context for LLM ✅

When Claude sees separate MCP servers, it understands:
- "Use systemd server for service management"
- "Use network server for network tasks"
- "Use executor server for commands"

### 3. Automatic Discovery ✅

New D-Bus services automatically become MCP servers:
```bash
# New service appears on D-Bus
org.example.CustomApp

# Discovery service detects it
dbus-mcp-discovery --scan

# Auto-generates MCP config
~/.config/Claude/mcp-servers/customapp.json

# Claude Code automatically sees new MCP server!
```

### 4. Better Tool Naming ✅

**Before**:
```
- execute_command
- manage_systemd_service
- query_dbus_service
(All in one namespace)
```

**After**:
```
Systemd MCP:
- start_unit
- stop_unit
- restart_unit

Network MCP:
- list_connections
- activate_connection
- get_devices

Executor MCP:
- execute
- execute_background
```

## Implementation Plan

### Phase 1: D-Bus Discovery Service

```rust
// src/discovery.rs

pub struct DbusDiscovery {
    connection: Connection,
}

impl DbusDiscovery {
    pub async fn scan_services(&self) -> Vec<DbusService> {
        // 1. List all D-Bus services
        let services = self.connection.list_names().await;

        // 2. Filter interesting services
        let filtered = services.iter()
            .filter(|s| self.should_expose(s))
            .collect();

        // 3. Introspect each service
        let mut result = Vec::new();
        for service in filtered {
            let introspection = self.introspect(service).await;
            result.push(DbusService {
                name: service.clone(),
                methods: parse_methods(introspection),
                properties: parse_properties(introspection),
            });
        }

        result
    }

    fn should_expose(&self, service: &str) -> bool {
        // Configurable filter
        service.starts_with("org.freedesktop.") ||
        service.starts_with("org.dbusmcp.") ||
        self.config.allowlist.contains(service)
    }
}
```

### Phase 2: MCP Config Generator

```rust
// src/mcp_generator.rs

pub struct McpConfigGenerator;

impl McpConfigGenerator {
    pub fn generate(&self, service: &DbusService) -> McpConfig {
        McpConfig {
            command: "dbus-mcp-bridge".to_string(),
            args: vec![
                "--service".to_string(),
                service.name.clone(),
            ],
            env: HashMap::from([
                ("DBUS_SERVICE".to_string(), service.name.clone()),
                ("MCP_NAME".to_string(), self.friendly_name(&service.name)),
            ]),
            tools: self.generate_tools(service),
        }
    }

    fn generate_tools(&self, service: &DbusService) -> Vec<Tool> {
        service.methods.iter().map(|method| {
            Tool {
                name: self.method_to_tool_name(method),
                description: self.generate_description(method),
                input_schema: self.method_to_schema(method),
            }
        }).collect()
    }
}
```

### Phase 3: MCP Bridge

```rust
// src/bridge.rs

#[tokio::main]
async fn main() -> Result<()> {
    let service = env::var("DBUS_SERVICE")?;
    let mcp_name = env::var("MCP_NAME")?;

    let bridge = McpBridge::new(service).await?;

    // Standard MCP server loop
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let request: McpRequest = serde_json::from_str(&line?)?;

        let response = match request.method.as_str() {
            "initialize" => bridge.handle_initialize(),
            "tools/list" => bridge.handle_tools_list(),
            "tools/call" => bridge.handle_tools_call(request.params).await,
            _ => bridge.handle_error("Unknown method"),
        };

        writeln!(stdout, "{}", serde_json::to_string(&response)?)?;
    }

    Ok(())
}
```

## Configuration

### Discovery Config

`~/.config/dbus-mcp/discovery.toml`:
```toml
[discovery]
# Auto-scan on startup
auto_scan = true
scan_interval = 300  # seconds

# Services to expose
[services]
allowlist = [
    "org.freedesktop.systemd1",
    "org.freedesktop.NetworkManager",
    "org.dbusmcp.*"
]
blocklist = [
    "org.freedesktop.DBus",
    "org.freedesktop.secrets"
]

# Output directory for generated configs
[output]
directory = "~/.config/Claude/mcp-servers/"
format = "claude"  # or "cursor", "gemini"
```

### Generated Client Config

Claude Code automatically sees:
```
~/.config/Claude/mcp-servers/
├── systemd.json
├── network.json
├── executor.json
└── dbus.json
```

Each shows up as a separate MCP server in Claude's UI!

## Example Usage

### Initial Setup

```bash
# 1. Start discovery service
dbus-mcp-discovery --config ~/.config/dbus-mcp/discovery.toml

# Output:
# Scanning D-Bus...
# Found: org.freedesktop.systemd1 (10 methods)
# Found: org.freedesktop.NetworkManager (15 methods)
# Found: org.dbusmcp.Agent.Executor (2 methods)
#
# Generated:
# ~/.config/Claude/mcp-servers/systemd.json
# ~/.config/Claude/mcp-servers/network.json
# ~/.config/Claude/mcp-servers/executor.json
```

### Claude Code Interaction

```
User: "Start nginx service"

Claude: [Selects "systemd" MCP server]
        [Calls "start_unit" tool]
        [Args: {name: "nginx.service", mode: "replace"}]

Result: ✅ nginx.service started

User: "Check network connections"

Claude: [Selects "network" MCP server]
        [Calls "list_connections" tool]

Result: ✅ [list of connections]
```

## Advantages Over Monolithic Approach

| Aspect | Monolithic | Introspection-based |
|--------|------------|-------------------|
| Organization | ❌ Mixed | ✅ Separated by service |
| Discoverability | ❌ Manual | ✅ Automatic |
| Scalability | ❌ Hard-coded | ✅ Dynamic |
| LLM Context | ❌ Unclear | ✅ Clear purpose |
| Maintenance | ❌ Manual updates | ✅ Auto-generated |
| Tool Naming | ❌ Verbose | ✅ Clean |

## Next Steps

1. **Implement discovery service** (`dbus-mcp-discovery`)
2. **Implement MCP bridge** (`dbus-mcp-bridge`)
3. **Create config generator**
4. **Test with systemd service**
5. **Test with multiple services**
6. **Add to startup (systemd user service)**

This architecture is **much better** because it:
- ✅ Auto-discovers D-Bus services
- ✅ Auto-generates MCP configs
- ✅ Presents focused, separate MCP servers
- ✅ Scales automatically with new services
- ✅ Gives LLM better context
