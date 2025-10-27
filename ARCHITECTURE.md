# Wayfire MCP Server Architecture

## Overview

Multi-layer architecture combining MCP protocol, D-Bus orchestration, and pluggable client adapters.

```
┌─────────────────────────────────────────────────────────────┐
│                    MCP Clients                               │
│  Claude Code  │  Cursor  │  Gemini  │  Custom Clients       │
└────────┬─────────┬────────┬─────────┬────────────────────────┘
         │         │        │         │
         │ stdio   │ stdio  │ stdio   │ WebSocket/HTTP
         │         │        │         │
┌────────▼─────────▼────────▼─────────▼────────────────────────┐
│              Client Plugin Layer                              │
│  - Protocol adapters for different clients                    │
│  - Request/response transformation                            │
│  - Client-specific features (streaming, progress)             │
└────────────────────────────┬──────────────────────────────────┘
                             │
                             │ Unified Internal API
                             │
┌────────────────────────────▼──────────────────────────────────┐
│                    MCP Server Core                            │
│  - Tool registration and discovery                            │
│  - Request routing                                            │
│  - Response aggregation                                       │
└────────────────────────────┬──────────────────────────────────┘
                             │
                             │ D-Bus calls
                             │
┌────────────────────────────▼──────────────────────────────────┐
│              D-Bus Orchestrator Service                       │
│  org.wayfire.Orchestrator                                    │
│  - Agent lifecycle management                                 │
│  - Task distribution                                          │
│  - Signal aggregation                                         │
└──┬──────────┬──────────┬──────────┬─────────────────────────┘
   │          │          │          │
   │ D-Bus    │ D-Bus    │ D-Bus    │ D-Bus
   │          │          │          │
┌──▼─────┐ ┌─▼──────┐ ┌─▼──────┐ ┌─▼───────┐
│ Agent  │ │ Agent  │ │ Agent  │ │ Wayfire │
│Dotfile │ │ Config │ │ Window │ │   IPC   │
└────────┘ └────────┘ └────────┘ └─────────┘
```

## Client Plugin System

### Plugin Interface

Each client adapter implements the `ClientPlugin` trait:

```rust
#[async_trait]
pub trait ClientPlugin: Send + Sync {
    /// Client identifier
    fn client_id(&self) -> &str;

    /// Transform incoming request from client-specific format to internal format
    async fn transform_request(&self, raw: Vec<u8>) -> Result<InternalRequest>;

    /// Transform internal response to client-specific format
    async fn transform_response(&self, response: InternalResponse) -> Result<Vec<u8>>;

    /// Handle client-specific features (e.g., streaming, progress updates)
    async fn handle_feature(&self, feature: ClientFeature) -> Result<()>;

    /// Client capabilities
    fn capabilities(&self) -> ClientCapabilities;
}
```

### Supported Client Plugins

#### 1. Claude Code Plugin
```rust
struct ClaudeCodePlugin {
    // Claude Code expects standard MCP over stdio
    supports_streaming: true,
    supports_progress: true,
}
```

Features:
- Full MCP 2024-11-05 protocol
- Streaming tool results
- Progress notifications
- Stdio transport

#### 2. Cursor Plugin
```rust
struct CursorPlugin {
    // Cursor may have custom extensions
    custom_tools: Vec<String>,
    api_key: Option<String>,
}
```

Features:
- MCP protocol with Cursor extensions
- Custom tool namespacing
- API authentication support
- Stdio transport

#### 3. Gemini Plugin
```rust
struct GeminiPlugin {
    // Gemini uses function calling format
    project_id: String,
    location: String,
}
```

Features:
- Google Function Calling format translation
- Gemini-specific tool schemas
- HTTP/gRPC transport
- OAuth2 authentication

#### 4. Generic MCP Plugin
```rust
struct GenericMcpPlugin {
    // Standard MCP for any compliant client
}
```

Features:
- Pure MCP 2024-11-05 protocol
- No extensions
- Stdio/HTTP/WebSocket transport

### Plugin Configuration

`~/.config/wayfire-mcp/plugins.toml`:

```toml
[plugins.claude]
enabled = true
transport = "stdio"
features = ["streaming", "progress"]

[plugins.cursor]
enabled = true
transport = "stdio"
custom_namespacing = true

[plugins.gemini]
enabled = false
transport = "http"
endpoint = "https://us-central1-aiplatform.googleapis.com"
project_id = "my-project"
credentials_file = "~/.config/gcloud/credentials.json"

[plugins.generic]
enabled = true
transport = "stdio"
```

### Plugin Discovery

Plugins auto-register at startup:

```rust
let mut registry = PluginRegistry::new();

registry.register(Box::new(ClaudeCodePlugin::new()))?;
registry.register(Box::new(CursorPlugin::new()))?;
registry.register(Box::new(GeminiPlugin::new()))?;

// Load dynamic plugins from ~/.config/wayfire-mcp/plugins/
registry.load_dynamic_plugins("~/.config/wayfire-mcp/plugins")?;
```

## D-Bus Agent System

### Agent Types

1. **Dotfile Deployment Agent**
   - Service: `org.wayfire.Agent.Dotfile`
   - Capabilities: Deploy, preview, rollback dotfiles
   - State: Stateless

2. **Config Management Agent**
   - Service: `org.wayfire.Agent.Config`
   - Capabilities: Apply, validate, backup configs
   - State: Tracks config versions

3. **Window Management Agent**
   - Service: `org.wayfire.Agent.Window`
   - Capabilities: Query, move, resize windows
   - State: Maintains window tree cache

4. **System Info Agent**
   - Service: `org.wayfire.Agent.SysInfo`
   - Capabilities: Query hardware, processes, D-Bus
   - State: Polling system metrics

### Agent Communication Patterns

#### Request-Response
```
Client → MCP Server → Orchestrator → Agent
                                       ↓
Client ← MCP Server ← Orchestrator ← Agent
```

#### Streaming Progress
```
Agent emits Progress signals →
  Orchestrator aggregates →
    MCP Server transforms →
      Client receives updates
```

#### Multi-Agent Coordination
```
MCP Server → Orchestrator.SpawnMultiple([dotfile, config, window])
               ↓
           Agents execute in parallel
               ↓
           Orchestrator.TaskCompleted signals
               ↓
           MCP Server aggregates results
               ↓
           Client receives combined result
```

## Tool Execution Flow

### Example: Deploy Dotfiles with Progress

```
1. Claude sends: {"method": "tools/call", "params": {"name": "deploy_dotfiles", ...}}
2. ClaudeCodePlugin.transform_request() → InternalRequest
3. MCP Server routes to Orchestrator
4. Orchestrator spawns DotfileAgent via D-Bus
5. DotfileAgent starts deployment, emits Progress(10%, "Parsing repo...")
6. Orchestrator receives signal, forwards to MCP Server
7. MCP Server transforms to client format via ClaudeCodePlugin
8. Claude receives progress update: "10% - Parsing repo..."
9. (repeat for 20%, 30%, ... 100%)
10. DotfileAgent emits Completed signal with results
11. Full response flows back through stack to Claude
```

## Extensibility

### Adding New Client Support

1. Implement `ClientPlugin` trait
2. Add to plugin registry
3. Configure in `plugins.toml`
4. Restart MCP server

### Adding New Agent

1. Implement D-Bus service with `org.wayfire.Agent` interface
2. Register agent type in Orchestrator
3. Add MCP tool that uses the agent
4. Agent auto-discovered via D-Bus

### Adding New Tool

1. Define tool schema in MCP server
2. Implement tool handler
3. Route to appropriate agent(s)
4. Tool automatically available to all clients

## Benefits

1. **Client Agnostic**: Support any MCP client with plugin
2. **Process Isolation**: Agents can't crash server
3. **Parallel Execution**: Multiple agents work concurrently
4. **System Integration**: D-Bus enables OS-level integration
5. **Extensible**: New plugins/agents without core changes
6. **Observable**: Use `busctl` to monitor all communication
7. **Secure**: D-Bus policies control agent permissions

## Future Enhancements

- **Remote Agents**: Agents over network D-Bus
- **Agent Pooling**: Pre-spawn agents for faster response
- **Load Balancing**: Distribute tasks across agent instances
- **Circuit Breakers**: Automatic agent restart on failure
- **Metrics**: Prometheus/OpenTelemetry integration
- **Plugin Marketplace**: Download community plugins
- **WASM Plugins**: Sandboxed plugins via WebAssembly
