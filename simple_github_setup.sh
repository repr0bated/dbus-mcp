#!/bin/bash

# Simple script to set up GitHub repository
# This bypasses the complex shell environment
# Fish shell compatible version

echo "Setting up GitHub repository for dbus-mcp..."

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo "Error: Not in the dbus-mcp project directory"
    exit 1
fi

# Check if git is initialized
if [ ! -d ".git" ]; then
    echo "Error: Git repository not initialized"
    exit 1
fi

# Check if GH_TOKEN is set
if [ -z "$GH_TOKEN" ]; then
    echo "Error: GH_TOKEN environment variable is not set"
    echo "Please set it with: export GH_TOKEN=your_github_token_here"
    exit 1
fi

# Check if gh command is available
if ! command -v gh &> /dev/null; then
    echo "Error: GitHub CLI (gh) is not installed or not in PATH"
    exit 1
fi

echo "Creating GitHub repository..."

# Create the repository
gh repo create dbus-mcp \
    --public \
    --description "D-Bus MCP (Model Context Protocol) implementation for system integration" \
    --source=. \
    --remote=origin \
    --push

echo "Repository created successfully!"
echo "You can view it at: https://github.com/$(gh api user --jq .login)/dbus-mcp"