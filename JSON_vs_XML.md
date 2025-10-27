# JSON vs XML Introspection - Configuration Guide

## Overview

The D-Bus MCP Discovery system supports **both** introspection formats:

1. **XML** (D-Bus standard) - For standard Linux D-Bus services
2. **JSON** (custom format) - For your own services (consistency with other systems)

## Why Support Both?

**XML (D-Bus Standard)**:
- Required for Linux system services (systemd, NetworkManager, etc.)
- Standard D-Bus introspection format
- All existing D-Bus services use this

**JSON (Your Format)**:
- Consistent with your other systems
- Easier to read/write
- More flexible schema
- Better for custom services

## Configuration

Edit `discovery_config.toml`:

```toml
[discovery]
output_dir = "~/.config/Claude/mcp-servers"
scan_interval = 300
default_format = "xml"  # or "json"

# Standard D-Bus services (use XML)
[services."org.freedesktop.systemd1"]
enabled = true
format = "xml"

# Your custom service (use JSON)
[services."com.example.MyService"]
enabled = true
format = "json"
json_file = "/etc/myservice/introspection.json"
# OR
json_endpoint = "http://localhost:8080/api/introspect"
```

## JSON Introspection Format

Your custom services should provide JSON in this format:

```json
{
  "service": "com.example.MyService",
  "version": "1.0.0",
  "description": "My custom service",
  "methods": [
    {
      "name": "GetUserInfo",
      "description": "Retrieve user information",
      "inputs": [
        {
          "name": "user_id",
          "type": "string",
          "description": "User ID"
        }
      ],
      "outputs": [
        {
          "name": "result",
          "type": "object",
          "description": "User info"
        }
      ]
    }
  ],
  "properties": [
    {
      "name": "Status",
      "type": "string",
      "access": "read",
      "description": "Service status"
    }
  ],
  "signals": [
    {
      "name": "StatusChanged",
      "args": [
        {"name": "new_status", "type": "string"}
      ]
    }
  ]
}
```

### Supported Types

| JSON Type | MCP Schema Type | Example |
|-----------|-----------------|---------|
| string | string | "hello" |
| number | number | 42, 3.14 |
| boolean | boolean | true |
| object | object | {...} |
| array | array | [...] |

### Optional Arguments

```json
{
  "name": "persist",
  "type": "boolean",
  "optional": true,  // ← Optional parameter
  "description": "Save to disk"
}
```

### Async Methods

For long-running operations:

```json
{
  "name": "ProcessData",
  "async": true,  // ← Long-running method
  "inputs": [...],
  "outputs": [...]
}
```

## How to Provide JSON Introspection

### Option 1: File-based

Create `/etc/myservice/introspection.json`:

```json
{
  "service": "com.example.MyService",
  "version": "1.0.0",
  "methods": [...]
}
```

Configure:
```toml
[services."com.example.MyService"]
format = "json"
json_file = "/etc/myservice/introspection.json"
```

### Option 2: HTTP Endpoint

Add introspection endpoint to your service:

```javascript
// In your service
app.get('/api/introspect', (req, res) => {
  res.json({
    service: "com.example.MyService",
    version: "1.0.0",
    methods: [
      {
        name: "GetUserInfo",
        inputs: [{name: "user_id", type: "string"}],
        outputs: [{name: "result", type: "object"}]
      }
    ]
  });
});
```

Configure:
```toml
[services."com.example.MyService"]
format = "json"
json_endpoint = "http://localhost:8080/api/introspect"
```

### Option 3: Dynamic Generation

Generate JSON programmatically:

```python
# generate_introspection.py
import json

introspection = {
    "service": "com.example.MyService",
    "version": "1.0.0",
    "methods": []
}

# Auto-discover methods
for method in MyService.get_public_methods():
    introspection["methods"].append({
        "name": method.name,
        "inputs": method.get_inputs(),
        "outputs": method.get_outputs()
    })

# Write to file
with open("/etc/myservice/introspection.json", "w") as f:
    json.dump(introspection, f, indent=2)
```

## Comparison

### XML (D-Bus Standard)

```xml
<node>
  <interface name="org.freedesktop.systemd1.Manager">
    <method name="StartUnit">
      <arg name="name" type="s" direction="in"/>
      <arg name="mode" type="s" direction="in"/>
      <arg name="job" type="o" direction="out"/>
    </method>
  </interface>
</node>
```

**Pros**:
- ✅ Standard D-Bus format
- ✅ Works with all D-Bus tools
- ✅ Required for system services

**Cons**:
- ❌ Verbose XML syntax
- ❌ Cryptic type signatures (s, o, etc.)
- ❌ Less human-readable

### JSON (Custom Format)

```json
{
  "service": "com.example.MyService",
  "methods": [
    {
      "name": "StartUnit",
      "inputs": [
        {"name": "name", "type": "string"},
        {"name": "mode", "type": "string"}
      ],
      "outputs": [
        {"name": "job", "type": "string"}
      ]
    }
  ]
}
```

**Pros**:
- ✅ Clean, readable format
- ✅ Consistent with other systems
- ✅ Easy to generate
- ✅ Flexible schema
- ✅ Better descriptions

**Cons**:
- ❌ Custom format (not D-Bus standard)
- ❌ Only for your services

## Mixed Configuration Example

```toml
# discovery_config.toml

# Standard Linux services (XML)
[services."org.freedesktop.systemd1"]
format = "xml"
enabled = true

[services."org.freedesktop.NetworkManager"]
format = "xml"
enabled = true

# Your custom services (JSON)
[services."com.example.UserService"]
format = "json"
json_file = "/etc/services/user.json"
enabled = true

[services."com.example.DataService"]
format = "json"
json_endpoint = "http://localhost:8000/introspect"
enabled = true

[services."com.example.AuthService"]
format = "json"
json_file = "/etc/services/auth.json"
enabled = true
```

Result: Claude sees 5 separate MCP servers:
- `systemd1` (from XML)
- `networkmanager` (from XML)
- `userservice` (from JSON)
- `dataservice` (from JSON)
- `authservice` (from JSON)

## Migration Path

If you have D-Bus services using XML and want to switch to JSON:

### Step 1: Export current XML introspection

```bash
# Get XML from D-Bus
busctl introspect --xml com.example.MyService / > current.xml
```

### Step 2: Convert to JSON

```bash
# Use converter tool (we'll build this)
xml-to-json-introspection current.xml > myservice.json
```

### Step 3: Update configuration

```toml
[services."com.example.MyService"]
format = "json"  # Changed from "xml"
json_file = "/etc/myservice.json"
```

### Step 4: Rediscover

```bash
dbus-mcp-discovery --config discovery_config.toml
```

Now your service uses JSON! 🎉

## Best Practices

### For System Services
Use **XML** (it's the standard):
```toml
[services."org.freedesktop.systemd1"]
format = "xml"
```

### For Your Custom Services
Use **JSON** (consistency):
```toml
[services."com.yourcompany.*"]
format = "json"
json_file = "/etc/yourcompany/introspection.json"
```

### For Third-party Services
Check their format:
- If they provide D-Bus XML → use `format = "xml"`
- If they provide custom JSON → use `format = "json"`

## Validation

Validate your JSON introspection:

```bash
# Check JSON syntax
jq . < /etc/myservice/introspection.json

# Validate schema (tool we'll build)
validate-introspection /etc/myservice/introspection.json
```

## Testing

Test your JSON introspection:

```bash
# 1. Create test JSON
cat > /tmp/test.json << EOF
{
  "service": "com.test.Example",
  "version": "1.0",
  "methods": [
    {
      "name": "Hello",
      "inputs": [{"name": "name", "type": "string"}],
      "outputs": [{"name": "greeting", "type": "string"}]
    }
  ]
}
EOF

# 2. Add to config
cat >> discovery_config.toml << EOF
[services."com.test.Example"]
format = "json"
json_file = "/tmp/test.json"
enabled = true
EOF

# 3. Run discovery
dbus-mcp-discovery --config discovery_config.toml

# 4. Check generated MCP config
cat ~/.config/Claude/mcp-servers/example.json
```

## Summary

| Use Case | Format | Config |
|----------|--------|--------|
| Linux system services | XML | `format = "xml"` |
| Your custom services | JSON | `format = "json"` + file/endpoint |
| Third-party D-Bus | XML | `format = "xml"` |
| Consistency with other systems | JSON | `format = "json"` |

**Recommendation**: Use **JSON for your services**, **XML for system services**. The discovery system handles both seamlessly! 🚀
