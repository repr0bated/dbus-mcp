# D-Bus MCP - Universal Linux System Automation

[![CI](https://github.com/yourusername/dbus-mcp/workflows/CI/badge.svg)](https://github.com/yourusername/dbus-mcp/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)

A Model Context Protocol (MCP) server with automatic D-Bus service discovery and universal tool introspection. Exposes 100+ tools from any D-Bus service on Linux systems with zero configuration required.

## 🚀 Features

- **🔍 Automatic Discovery** - Finds all D-Bus services and exposes them as MCP tools
- **🛠️ Universal Bridge** - Any D-Bus service becomes MCP-accessible instantly
- **📊 100+ Tools** - Auto-discovered from systemd, NetworkManager, and custom services
- **🎯 Smart Organization** - Services grouped by category (system, network, automation)
- **⚡ Zero Configuration** - New D-Bus services work without code changes
- **🤖 AI-Ready** - Perfect context for AI assistants to understand tool relationships

## 📋 Quick Start

### One-Command Setup

```bash
# Clone and run the installer
git clone https://github.com/yourusername/dbus-mcp.git
cd dbus-mcp
./install-mcp-configs.sh
```

The installer will:
- Build all components
- Discover D-Bus services
- Generate MCP configurations
- Configure your MCP client (Claude Code/Cursor)
- Show you what's available

### Manual Setup

```bash
# Build the project
cargo build --release

# Run discovery
./target/release/dbus-mcp-discovery-enhanced

# Install bridge system-wide
sudo cp ./target/release/dbus-mcp-bridge /usr/local/bin/

# Configure your MCP client with generated configs
cp ~/.config/Claude/mcp-servers/*.json ~/.config/Claude/
```

## 🏗️ Architecture

```
┌─────────────────────────────────────┐
│  MCP Clients (Claude/Cursor)        │
│  See multiple organized servers:     │
│  • systemd (50 tools)                │
│  • orchestrator (10 tools)           │  
│  • executor-agent (8 tools)          │
│  • file-agent (8 tools)              │
│  • monitor-agent (8 tools)           │
│  • network-agent (8 tools)           │
│  • systemd-agent (8 tools)           │
└──────────────┬──────────────────────┘
               │
               │ MCP Protocol (stdio)
               │
┌──────────────▼──────────────────────┐
│  MCP Bridge Instances                │
│  (One per D-Bus service)             │
│  • Dynamic tool generation           │
│  • Automatic schema creation         │
│  • Type conversion                   │
└──────────────┬──────────────────────┘
               │
               │ D-Bus
               │
┌──────────────▼──────────────────────┐
│  D-Bus Services                     │
│  • org.freedesktop.systemd1         │
│  • org.dbusmcp.Orchestrator         │
│  • org.dbusmcp.Agent.*              │
│  • Any future service (auto-works!)  │
└─────────────────────────────────────┘
```

## 🛠️ Available Tools

### System Management (systemd)
- `start_unit` - Start systemd services
- `stop_unit` - Stop systemd services
- `restart_unit` - Restart systemd services
- `get_unit_status` - Check service status
- `list_units` - List all services
- *...and 45+ more systemd tools*

### Automation Orchestrator
- `spawn_agent` - Create new automation agents
- `send_task` - Send tasks to agents
- `list_agents` - View active agents
- `get_agent_status` - Check agent health

### Specialized Agents
- **Executor Agents** - Shell command execution
- **File Agents** - File system operations
- **Monitor Agents** - System monitoring
- **Network Agents** - Network management
- **Systemd Agents** - Service management

## 📖 Documentation

- **[INTROSPECTION_GUIDE.md](INTROSPECTION_GUIDE.md)** - Complete technical guide
- **[NEXT_STEPS.md](NEXT_STEPS.md)** - Development roadmap
- **[OPUS-REVIEW.md](OPUS-REVIEW.md)** - Project review and achievements
- **[CONTRIBUTING.md](CONTRIBUTING.md)** - How to contribute

## 🔧 Configuration

### Discovery Configuration

Edit `discovery_config.toml` to customize which services to expose:

```toml
[services."org.freedesktop.systemd1"]
enabled = true
format = "xml"

[services."org.freedesktop.NetworkManager"]
enabled = true
format = "xml"

[services."org.dbusmcp.*"]
enabled = true
format = "xml"
```

### MCP Client Configuration

**Claude Code** (`~/.config/Claude/claude_desktop_config.json`):
```json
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

**Cursor** (similar configuration):
```json
{
  "mcp": {
    "servers": {
      "systemd1": {
        "command": "dbus-mcp-bridge",
        "args": ["--service", "org.freedesktop.systemd1"]
      }
    }
  }
}
```

## 🧪 Testing

```bash
# Run all tests
cargo test

# Test discovery
./test_discovery.sh

# Test individual bridge
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | \
  ./target/release/dbus-mcp-bridge --service org.freedesktop.systemd1

# Test system integration
./test_system.sh
```

## 🚀 Usage Examples

### Start a Service
```bash
# Via MCP client, call systemd1.start_unit
{
  "name": "start_unit",
  "arguments": {
    "name": "nginx.service",
    "mode": "replace"
  }
}
```

### Execute Commands
```bash
# Via MCP client, call executor agent
{
  "name": "execute",
  "arguments": {
    "command": "ls -la /tmp",
    "background": false
  }
}
```

### Monitor System
```bash
# Via MCP client, call monitor agent
{
  "name": "get_system_info",
  "arguments": {}
}
```

## 🤝 Contributing

We welcome contributions! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Areas for Contribution
- New D-Bus agents for specialized tasks
- Client configuration examples
- Documentation improvements
- Performance optimizations
- Additional discovery patterns

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built with [Rust](https://www.rust-lang.org/) and [zbus](https://github.com/dbus2/zbus-rs)
- Inspired by the [Model Context Protocol](https://modelcontextprotocol.io/)
- Leverages the power of [D-Bus](https://www.freedesktop.org/wiki/Software/dbus/) for system integration

## 📊 Project Status

- ✅ **Core Discovery** - Automatic D-Bus service discovery
- ✅ **Universal Bridge** - Any service becomes MCP-accessible
- ✅ **100+ Tools** - Auto-discovered and working
- ✅ **Client Integration** - Works with Claude Code and Cursor
- ✅ **Documentation** - Comprehensive guides and examples
- 🔄 **Active Development** - New features and improvements ongoing

---

**Transform any Linux system into an AI-controllable automation platform with zero configuration!**