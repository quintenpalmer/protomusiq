#!/bin/bash

# Musiq Setup Script for macOS
# This script automates the setup process for the Musiq music player on macOS systems.
# For other operating systems, you'll need to adapt the dependency installation commands.

set -e

echo "=========================================="
echo "Musiq Setup Script (macOS only)"
echo "=========================================="
echo ""

# Check if running on macOS
if [[ "$OSTYPE" != "darwin"* ]]; then
    echo "Error: This setup script is designed for macOS only."
    echo "Please manually install dependencies for your operating system:"
    echo "  - D-Bus (libdbus-1-dev on Linux)"
    echo "  - pkg-config"
    echo "  - ffmpeg"
    exit 1
fi

# Check if Homebrew is installed
if ! command -v brew &> /dev/null; then
    echo "Error: Homebrew is not installed."
    echo "Please install Homebrew first: https://brew.sh"
    exit 1
fi

# Install system dependencies
echo "Installing system dependencies via Homebrew..."
brew install dbus pkg-config ffmpeg

# Start D-Bus service
echo "Starting D-Bus service..."
brew services start dbus

# Build the project
echo "Building the project..."
cargo build

# Create necessary directories
echo "Creating application directories..."
mkdir -p ~/.config/musiqapp
mkdir -p ~/.local/share/musiq/v1/data/tracker
mkdir -p ~/.local/share/musiq/v1/data/prehistory
mkdir -p ~/.local/share/musiq/v1/data/playlists
mkdir -p ~/.local/share/musiq/v1/data/showtracker
mkdir -p ~/.local/share/musiq/v1/cache/metadata
mkdir -p path_to_movies

# Create default config if it doesn't exist
if [ ! -f ~/.config/musiqapp/config.json ]; then
    echo "Creating default configuration..."
    cat > ~/.config/musiqapp/config.json <<EOF
{
  "library_path": "$(pwd)/path_to_music",
  "movie_path": "$(pwd)/path_to_movies",
  "hostname": "localhost",
  "grid_layout_width": 4,
  "grid_layout_height": 3,
  "grid_layout_track_multiplier": 2
}
EOF
    echo "Config created at: ~/.config/musiqapp/config.json"
else
    echo "Config already exists at: ~/.config/musiqapp/config.json"
fi

# Create initial tracker file if it doesn't exist
if [ ! -f ~/.local/share/musiq/v1/data/tracker/localhost.json ]; then
    echo "Creating initial tracker file..."
    echo "[]" > ~/.local/share/musiq/v1/data/tracker/localhost.json
fi

# Generate sample music if it doesn't exist
if [ ! -d "path_to_music/The Rockers/Making A Point" ]; then
    echo "Generating sample music tracks..."
    bash scripts/gen_tracks.sh

    # Copy cover art for the new album
    if [ -f "path_to_music/The Rockers/Party Time/cover.jpg" ] && [ ! -f "path_to_music/The Rockers/Making A Point/cover.jpg" ]; then
        cp "path_to_music/The Rockers/Party Time/cover.jpg" "path_to_music/The Rockers/Making A Point/cover.jpg"
    fi
else
    echo "Sample music already exists."
fi

echo ""
echo "=========================================="
echo "Setup complete!"
echo "=========================================="
echo ""
echo "To run the music player:"
echo "  cargo run --bin musiqapp"
echo ""
echo "To run in release mode (faster):"
echo "  cargo run --release --bin musiqapp"
echo ""
echo "Other available binaries:"
echo "  cargo run --bin musiqwebserver"
echo "  cargo run --bin musiqinspector"
echo "  cargo run --bin playhistoryimport"
echo "  cargo run --bin ytimporter"
echo ""
