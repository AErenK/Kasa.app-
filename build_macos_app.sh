#!/bin/zsh
set -euo pipefail

APP_NAME="Kasa"
BUNDLE_DIR="${APP_NAME}.app"

echo "Release derlemesi başlatılıyor..."
cargo build --release

rm -rf "$BUNDLE_DIR"
mkdir -p "$BUNDLE_DIR/Contents/MacOS"
mkdir -p "$BUNDLE_DIR/Contents/Resources"

cp target/release/kasa-gui "$BUNDLE_DIR/Contents/MacOS/kasa-gui"
chmod +x "$BUNDLE_DIR/Contents/MacOS/kasa-gui"

cat > "$BUNDLE_DIR/Contents/Info.plist" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key>
    <string>kasa-gui</string>
    <key>CFBundleIdentifier</key>
    <string>com.kasa.finans</string>
    <key>CFBundleName</key>
    <string>Kasa</string>
    <key>CFBundleDisplayName</key>
    <string>Kasa Finans</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.2.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
EOF

echo "Tamamlandı: $BUNDLE_DIR oluşturuldu!"
echo "Açmak için: open $BUNDLE_DIR"
