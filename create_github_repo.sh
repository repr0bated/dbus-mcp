#!/bin/bash

# Clean environment script to create GitHub repository
# This script runs in a minimal environment to avoid conflicts
# Fish shell compatible version

set -e

echo "Creating GitHub repository for dbus-mcp..."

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

# Create the repository
echo "Creating repository..."
# Use single line command for fish compatibility
gh repo create dbus-mcp --public --description "D-Bus MCP (Model Context Protocol) implementation for system integration" --source=. --remote=origin --push

echo "Repository created successfully!"
echo "You can view it at: https://github.com/$(gh api user --jq .login)/dbus-mcp"