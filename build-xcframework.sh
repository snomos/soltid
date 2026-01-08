#!/bin/bash
set -e

echo "🔨 Byggjer XCFramework for soltid..."

# Install required tools if needed
if ! command -v cargo-lipo &> /dev/null; then
    echo "Installing cargo-lipo..."
    cargo install cargo-lipo
fi

# Add iOS targets if not already added
rustup target add aarch64-apple-ios x86_64-apple-ios aarch64-apple-ios-sim 2>/dev/null || true

# Build for all iOS targets
echo "📦 Building for iOS targets..."
cargo lipo --release

# Create directories for bindings and headers
mkdir -p target/bindings
mkdir -p target/headers

# Generate Swift and C bindings using uniffi-bindgen from the crate
echo "🔧 Generating Swift bindings..."
cargo run --features=uniffi/cli --bin uniffi-bindgen generate src/soltid.udl --language swift --out-dir target/bindings

# Copy headers
echo "📋 Copying headers..."
cp target/bindings/soltidFFI.h target/headers/
cp target/bindings/soltidFFI.modulemap target/headers/module.modulemap

# Build XCFramework
echo "🏗️  Creating XCFramework..."
rm -rf target/soltid.xcframework

xcodebuild -create-xcframework \
  -library target/universal/release/libsoltid.a \
  -headers target/headers \
  -output target/soltid.xcframework

echo "✅ XCFramework laga: target/soltid.xcframework"

# Copy to Frameworks directory
echo "📁 Kopierer til Frameworks/..."
DEST_DIR="../Frameworks"
mkdir -p "$DEST_DIR"
rm -rf "$DEST_DIR/soltid.xcframework"
cp -R target/soltid.xcframework "$DEST_DIR/"

# Copy Swift bindings
echo "📝 Kopierer Swift-bindingar..."
mkdir -p "../Lokaltid/Generated"
cp target/bindings/soltid.swift "../Lokaltid/Generated/"

echo ""
echo "✅ Ferdig! No må du oppdatera Xcode-prosjektet:"
echo "1. Opna Lokaltid.xcodeproj"
echo "2. Fjern den gamle lokaltid.xcframework frå Frameworks"
echo "3. Legg til den nye soltid.xcframework"
echo "4. Oppdater Swift-koden til å bruka 'soltid' i staden for 'lokaltid'"
