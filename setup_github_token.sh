#!/bin/bash

# GitHub Token Setup Script for dbus-mcp
# This script helps you set up the GH_TOKEN environment variable

set -e

echo "🔑 GitHub Token Setup for dbus-mcp"
echo "=================================="

# Check if token is already set
if [ -n "$GH_TOKEN" ]; then
    echo "✅ GH_TOKEN is already set"
    echo "Current token: ${GH_TOKEN:0:8}..."
    read -p "Do you want to update it? (y/N): " update_token
    if [[ ! $update_token =~ ^[Yy]$ ]]; then
        echo "Keeping existing token"
        exit 0
    fi
fi

echo ""
echo "📋 Please follow these steps:"
echo "1. Go to: https://github.com/settings/tokens"
echo "2. Click 'Generate new token' → 'Generate new token (classic)'"
echo "3. Name: 'dbus-mcp development'"
echo "4. Expiration: 90 days (or No expiration)"
echo "5. Select these scopes:"
echo "   ✅ repo (Full control of private repositories)"
echo "   ✅ workflow (Update GitHub Action workflows)"
echo "   ✅ write:packages (Upload packages)"
echo "   ✅ delete:packages (Delete packages)"
echo "   ✅ admin:org (Full control of orgs and teams)"
echo "   ✅ admin:public_key (Full control of user public keys)"
echo "   ✅ admin:repo_hook (Full control of repository hooks)"
echo "   ✅ admin:org_hook (Full control of organization hooks)"
echo "   ✅ gist (Create gists)"
echo "   ✅ notifications (Access notifications)"
echo "   ✅ user (Update ALL user data)"
echo "   ✅ delete_repo (Delete repositories)"
echo "   ✅ write:discussion (Write team discussions)"
echo "   ✅ read:packages (Download packages)"
echo "   ✅ admin:gpg_key (Full control of user gpg keys)"
echo "   ✅ codespace (Create and control codespaces)"
echo "6. Click 'Generate token'"
echo "7. Copy the token (you won't see it again!)"
echo ""

# Get token from user
read -p "Enter your GitHub token: " token

if [ -z "$token" ]; then
    echo "❌ No token provided. Exiting."
    exit 1
fi

# Validate token format (should be 40 characters, alphanumeric)
if [[ ! $token =~ ^[a-zA-Z0-9]{40}$ ]]; then
    echo "⚠️  Warning: Token doesn't look like a standard GitHub token (should be 40 alphanumeric characters)"
    read -p "Continue anyway? (y/N): " continue_anyway
    if [[ ! $continue_anyway =~ ^[Yy]$ ]]; then
        echo "Exiting."
        exit 1
    fi
fi

echo ""
echo "🔧 Setting up environment variable..."

# Detect shell
shell_name=$(basename "$SHELL")
echo "Detected shell: $shell_name"

# Set environment variable for current session
export GH_TOKEN="$token"
echo "✅ GH_TOKEN set for current session"

# Add to shell configuration file
case $shell_name in
    bash)
        config_file="$HOME/.bashrc"
        ;;
    zsh)
        config_file="$HOME/.zshrc"
        ;;
    fish)
        config_file="$HOME/.config/fish/config.fish"
        ;;
    *)
        echo "⚠️  Unsupported shell: $shell_name"
        echo "Please manually add this line to your shell configuration:"
        echo "export GH_TOKEN=\"$token\""
        exit 0
        ;;
esac

# Check if GH_TOKEN is already in config file
if grep -q "GH_TOKEN" "$config_file" 2>/dev/null; then
    echo "⚠️  GH_TOKEN already exists in $config_file"
    read -p "Do you want to update it? (y/N): " update_config
    if [[ $update_config =~ ^[Yy]$ ]]; then
        # Remove old GH_TOKEN line
        sed -i '/GH_TOKEN/d' "$config_file"
        echo "Removed old GH_TOKEN from $config_file"
    else
        echo "Keeping existing configuration"
        exit 0
    fi
fi

# Add GH_TOKEN to config file
echo "" >> "$config_file"
echo "# GitHub token for dbus-mcp development" >> "$config_file"
echo "export GH_TOKEN=\"$token\"" >> "$config_file"

echo "✅ Added GH_TOKEN to $config_file"

# Test the token
echo ""
echo "🧪 Testing GitHub token..."

if command -v gh &> /dev/null; then
    # Test with GitHub CLI
    if gh auth status &> /dev/null; then
        echo "✅ GitHub CLI authentication successful"
    else
        echo "⚠️  GitHub CLI not authenticated, but token is set"
        echo "You may need to run: gh auth login --with-token < <(echo \"$token\")"
    fi
else
    echo "⚠️  GitHub CLI (gh) not found. Install it with:"
    echo "   Ubuntu/Debian: sudo apt install gh"
    echo "   macOS: brew install gh"
fi

echo ""
echo "🎉 Setup complete!"
echo ""
echo "📝 Next steps:"
echo "1. Restart your terminal or run: source $config_file"
echo "2. Verify with: echo \$GH_TOKEN"
echo "3. Test with: gh auth status"
echo "4. Run the repository setup: ./simple_github_setup.sh"
echo ""
echo "🔒 Security note:"
echo "Your token is stored in $config_file"
echo "Keep this file secure and don't share it publicly!"