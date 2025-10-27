# Quick Reference - Introspection Architecture

## TL;DR

**Problem**: One monolithic MCP server with mixed tools
**Solution**: Auto-discover D-Bus services → generate separate focused MCP servers

## Commands

```bash
# Discover services & generate MCP configs
./target/debug/dbus-mcp-discovery

# Convert XML introspection to JSON
./target/debug/introspection-parser org.freedesktop.systemd1

# Run MCP bridge for a service
DBUS_SERVICE=org.freedesktop.systemd1 ./target/debug/dbus-mcp-bridge
```

## Configuration

```toml
# discovery_config.toml

[services."org.freedesktop.systemd1"]
format = "xml"  # D-Bus standard

[services."com.example.MyService"]
format = "json"  # Your custom service
json_file = "/etc/myservice.json"
```

## JSON Format (for your services)

```json
{
  "service": "com.example.MyService",
  "version": "1.0",
  "methods": [
    {
      "name": "DoSomething",
      "inputs": [{"name": "param", "type": "string"}],
      "outputs": [{"name": "result", "type": "string"}]
    }
  ]
}
```

## Result

Claude Code sees separate MCP servers:
- `systemd` (service management)
- `network` (network config)
- `myservice` (your service)

Instead of one `dbus-automation` with 20 mixed tools!

## Status

✅ Discovery service - Working
✅ XML parser - Working
✅ JSON parser - Working
⏳ Bridge - Needs type fixes
⏳ End-to-end test - TODO

## Files

- `INTROSPECTION_ARCHITECTURE.md` - Full architecture
- `JSON_vs_XML.md` - Format guide
- `INTROSPECTION_SUMMARY.md` - Complete summary
- `discovery_config.toml` - Config template

## Next Steps

1. Fix bridge type issues
2. Test end-to-end
3. Add HTTP fetching for JSON
4. Polish for production

**This is the right architecture!** 🎯
