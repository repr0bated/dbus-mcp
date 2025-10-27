# Contributing to D-Bus MCP

Thank you for your interest in contributing to D-Bus MCP! This document provides guidelines for contributing to the project.

## Development Setup

1. **Clone the repository**
   ```bash
   git clone https://github.com/yourusername/dbus-mcp.git
   cd dbus-mcp
   ```

2. **Install dependencies**
   ```bash
   # Install Rust (if not already installed)
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   
   # Install system dependencies
   sudo apt-get install libdbus-1-dev pkg-config
   ```

3. **Build the project**
   ```bash
   cargo build
   ```

4. **Run tests**
   ```bash
   cargo test
   ```

## Project Structure

- `src/` - Main source code
  - `main.rs` - Original MCP server
  - `bridge.rs` - Universal D-Bus to MCP bridge
  - `discovery_enhanced.rs` - Enhanced discovery service
  - `agents/` - D-Bus agent implementations
- `agents/` - Agent configuration files
- `cursor/`, `vscode/` - Client configuration examples
- `systemd/` - Systemd service files

## Contributing Guidelines

### Code Style

- Follow Rust conventions and use `cargo fmt`
- Run `cargo clippy` and fix all warnings
- Add documentation for public APIs
- Write tests for new functionality

### Commit Messages

Use clear, descriptive commit messages:
- Start with a verb in imperative mood
- Keep the first line under 50 characters
- Add more details in the body if needed

Example:
```
Add support for custom D-Bus service filtering

- Implement ServiceFilter struct
- Add include/exclude pattern matching
- Update discovery service to use filters
```

### Pull Request Process

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Add tests if applicable
5. Run the test suite (`cargo test`)
6. Commit your changes (`git commit -m 'Add amazing feature'`)
7. Push to your branch (`git push origin feature/amazing-feature`)
8. Open a Pull Request

### Areas for Contribution

- **New D-Bus Agents**: Add specialized agents for different system tasks
- **Client Support**: Add configuration examples for other MCP clients
- **Documentation**: Improve guides and examples
- **Testing**: Add more comprehensive tests
- **Performance**: Optimize D-Bus communication
- **Features**: Add new discovery or introspection capabilities

## Testing

Before submitting a PR, ensure:

- [ ] All tests pass (`cargo test`)
- [ ] Code is formatted (`cargo fmt`)
- [ ] No clippy warnings (`cargo clippy`)
- [ ] Documentation is updated
- [ ] New features have tests

## Questions?

Feel free to open an issue for questions or discussions about the project.