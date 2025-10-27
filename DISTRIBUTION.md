# Wayfire MCP Distribution Strategy

## Distribution Channels

### 1. VS Code Marketplace
**Package**: VS Code Extension
**Installation**: One-click from marketplace

```json
{
  "name": "wayfire-mcp",
  "displayName": "Wayfire Desktop Control",
  "description": "Control Wayfire compositor, deploy dotfiles, manage D-Bus services",
  "publisher": "wayfire",
  "categories": ["Other"],
  "activationEvents": ["onStartupFinished"],
  "contributes": {
    "configuration": {
      "title": "Wayfire MCP",
      "properties": {
        "wayfire.enableOrchestrator": {
          "type": "boolean",
          "default": true,
          "description": "Enable D-Bus orchestration"
        }
      }
    }
  },
  "main": "./out/extension.js"
}
```

**Extension Structure**:
```
vscode-extension/
├── package.json
├── extension.js              # VS Code extension entry
├── bin/
│   ├── wayfire-mcp          # MCP server binary (Linux)
│   ├── wayfire-orchestrator # Orchestrator binary
│   └── wayfire-web          # Web UI binary
└── resources/
    └── web/                 # Web UI assets
```

**Activation**:
```javascript
// extension.js
const vscode = require('vscode');
const { spawn } = require('child_process');

function activate(context) {
    // Start MCP server
    const mcpServer = spawn('./bin/wayfire-mcp');

    // Register with VS Code MCP
    vscode.mcp.registerServer({
        command: mcpServer.stdin,
        onData: (data) => mcpServer.stdout.write(data)
    });

    // Optional: Show web UI button
    const webButton = vscode.window.createStatusBarItem();
    webButton.text = "$(globe) Wayfire Dashboard";
    webButton.command = "wayfire.openDashboard";
    webButton.show();
}
```

### 2. Cursor Marketplace
Same as VS Code - Cursor uses VS Code extension format

### 3. Claude Desktop App
**Package**: MCP Server configuration

Users add to `~/Library/Application Support/Claude/claude_desktop_config.json`:
```json
{
  "mcpServers": {
    "wayfire": {
      "command": "/usr/local/bin/wayfire-mcp",
      "args": []
    }
  }
}
```

**Installation Script**:
```bash
#!/bin/bash
# install-claude.sh

# Install binaries
cargo build --release
sudo cp target/release/wayfire-mcp /usr/local/bin/
sudo cp target/release/wayfire-orchestrator /usr/local/bin/

# Add to Claude config
CLAUDE_CONFIG="$HOME/Library/Application Support/Claude/claude_desktop_config.json"
jq '.mcpServers.wayfire = {"command": "/usr/local/bin/wayfire-mcp"}' "$CLAUDE_CONFIG" > tmp.json
mv tmp.json "$CLAUDE_CONFIG"

echo "✅ Wayfire MCP installed for Claude Desktop"
```

### 4. Web Standalone
**Package**: Self-hosted web application

```bash
# Start web server
wayfire-web

# Access at http://localhost:8080
```

**Systemd Service** (`/etc/systemd/user/wayfire-web.service`):
```ini
[Unit]
Description=Wayfire MCP Web Interface
After=network.target

[Service]
ExecStart=/usr/local/bin/wayfire-web
Restart=always

[Install]
WantedBy=default.target
```

### 5. AUR Package (Arch Linux)
**Package**: `wayfire-mcp-server-bin`

```bash
# PKGBUILD
pkgname=wayfire-mcp-server-bin
pkgver=0.1.0
pkgdesc="MCP server for Wayfire compositor control"
arch=('x86_64')
url="https://github.com/user/wayfire-mcp-server"
license=('MIT')
depends=('wayfire' 'dbus')
source=("$pkgname-$pkgver.tar.gz::$url/releases/download/v$pkgver/$pkgname-$pkgver.tar.gz")

package() {
  install -Dm755 wayfire-mcp "$pkgdir/usr/bin/wayfire-mcp"
  install -Dm755 wayfire-orchestrator "$pkgdir/usr/bin/wayfire-orchestrator"
  install -Dm755 wayfire-web "$pkgdir/usr/bin/wayfire-web"
  install -Dm644 wayfire-web.service "$pkgdir/usr/lib/systemd/user/wayfire-web.service"
}
```

Installation:
```bash
yay -S wayfire-mcp-server-bin
```

### 6. Cargo (Rust ecosystem)
**Package**: Published to crates.io

```bash
cargo install wayfire-mcp-server
```

Adds binaries to `~/.cargo/bin/`:
- `wayfire-mcp`
- `wayfire-orchestrator`
- `wayfire-web`

## Auto-Discovery

### Plugin Introspection
Plugins auto-discover available tools via D-Bus:

```javascript
// VS Code Extension
async function discoverTools() {
    // Query D-Bus for available services
    const services = await mcpServer.call('dbus_list_services');

    // Generate tools from D-Bus introspection
    const tools = [];
    for (const service of services) {
        const methods = await mcpServer.call('dbus_introspect', {service});
        tools.push(...generateToolsFromDbus(methods));
    }

    // Register discovered tools with IDE
    return tools;
}
```

### Marketplace Listing

**VS Code Marketplace JSON**:
```json
{
  "tools": [
    {
      "id": "deploy_dotfiles",
      "name": "Deploy Dotfiles",
      "description": "Deploy chezmoi-style dotfiles repository",
      "category": "Configuration",
      "icon": "$(file-directory)"
    },
    {
      "id": "wayfire_ipc",
      "name": "Wayfire Control",
      "description": "Send IPC commands to Wayfire compositor",
      "category": "Desktop",
      "icon": "$(desktop-download)"
    },
    {
      "id": "dbus_introspect",
      "name": "D-Bus Explorer",
      "description": "Introspect D-Bus services",
      "category": "System",
      "icon": "$(database)"
    }
  ]
}
```

**Cursor**: Same format, different marketplace URL

**Gemini**: Function calling schema auto-generated from MCP tools

## Installation Workflows

### For Developers (VS Code/Cursor)
1. Open VS Code/Cursor
2. Go to Extensions marketplace
3. Search "Wayfire MCP"
4. Click Install
5. Extension auto-starts MCP server
6. Tools appear in AI assistant

### For Claude Users
1. Download release binary or `cargo install`
2. Run `./install-claude.sh`
3. Restart Claude Desktop
4. Tools available in Claude

### For Web UI Users
1. Install via package manager or cargo
2. Enable systemd service: `systemctl --user enable wayfire-web`
3. Access dashboard: `http://localhost:8080`
4. Manage MCP servers from web interface

## Monetization (Optional)

### Free Tier
- Core MCP tools
- Basic web dashboard
- Single server management

### Pro Features ($5/month)
- Multi-server management
- Advanced orchestration (agent pooling, load balancing)
- Workflow automation builder
- Cloud sync for configurations
- Mobile app access

### Enterprise ($50/month)
- Remote agent management
- Team collaboration
- Audit logging
- SLA support
- Custom agent development

## Marketing

### Taglines
- "Your Desktop, Your AI's Playground"
- "Automate Anything with MCP + D-Bus"
- "Dotfiles Meet AI"

### Demo Video Script
1. Show VS Code with Wayfire MCP installed
2. Ask Claude: "Deploy my dotfiles from GitHub"
3. Watch real-time deployment with progress
4. Ask: "Apply my Wayfire config"
5. Desktop updates live without restart
6. Show web dashboard with agent monitoring
7. Introspect D-Bus services from IDE

### Target Audience
- Linux power users
- Wayland/Wayfire users
- Dotfile enthusiasts
- System administrators
- Desktop environment developers

## Distribution Timeline

**Week 1-2**: Package for cargo
**Week 3-4**: Create VS Code extension
**Week 5**: Submit to VS Code marketplace
**Week 6**: Submit to AUR
**Week 7**: Create demo video
**Week 8**: Marketing push (Reddit, HN, Mastodon)

## Success Metrics

- Downloads: >1000 in first month
- Active users: >100 daily
- GitHub stars: >500
- Marketplace rating: >4.5/5
- Community plugins: >10

## Support Channels

- GitHub Issues
- Discord server
- Email support
- Documentation site
- Video tutorials
