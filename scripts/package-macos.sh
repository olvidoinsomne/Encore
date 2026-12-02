#!/bin/sh
# Package an already-built native macOS binary into an unsigned .app and ZIP.
set -eu
encore_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
. "$encore_root/scripts/package-common.sh"
if [ "$(uname -s)" != Darwin ]; then
    echo "Run this script on macOS with a native macOS binary." >&2
    exit 1
fi
encore_binary=${1:-"$encore_root/target/release/encore"}
encore_output=${2:-"$encore_root/dist"}
if [ ! -f "$encore_binary" ]; then
    echo "Build first with cargo build --release --locked, or pass the binary path." >&2
    exit 1
fi
mkdir -p "$encore_output"
encore_output=$(CDPATH= cd -- "$encore_output" && pwd)
encore_version_string=$(encore_version)
encore_name="Encore-$encore_version_string-macos-$(uname -m)"
encore_stage=$(mktemp -d "$encore_output/.encore-package.XXXXXX")
trap 'rm -rf "$encore_stage"' EXIT HUP INT TERM
encore_bundle="$encore_stage/Encore.app"
mkdir -p "$encore_bundle/Contents/MacOS" "$encore_bundle/Contents/Resources"
# macOS names the application menu and its About/Hide/Quit items after the
# executable, so the bundle uses the capitalized product name.
cp "$encore_binary" "$encore_bundle/Contents/MacOS/Encore"
chmod +x "$encore_bundle/Contents/MacOS/Encore"
cp -R "$encore_root/assets" "$encore_bundle/Contents/Resources/"
cp "$encore_root/assets/macos/Encore.icns" "$encore_bundle/Contents/Resources/Encore.icns"
encore_copy_source "$encore_bundle/Contents/Resources/source"
# The source can be rebuilt in place with the same assets used by the app.
ln -s ../assets "$encore_bundle/Contents/Resources/source/assets"
cat > "$encore_bundle/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>Encore</string>
  <key>CFBundleIconFile</key><string>Encore</string>
  <key>CFBundleIdentifier</key><string>org.encore-score.Encore</string>
  <key>CFBundleName</key><string>Encore</string>
  <key>CFBundleDisplayName</key><string>Encore</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$encore_version_string</string>
  <key>CFBundleVersion</key><string>$encore_version_string</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$encore_bundle/Contents/Info.plist"
encore_zip="$encore_output/$encore_name.zip"
if [ -n "${ENCORE_SIGN_IDENTITY:-}" ]; then
    # Developer ID signing with the hardened runtime and a secure timestamp, as
    # notarization requires. The executable is signed first, then the bundle
    # that seals it and the resources.
    codesign --force --options runtime --timestamp \
        --sign "$ENCORE_SIGN_IDENTITY" "$encore_bundle/Contents/MacOS/Encore"
    codesign --force --options runtime --timestamp \
        --sign "$ENCORE_SIGN_IDENTITY" "$encore_bundle"
else
    # Seal the whole bundle with an ad-hoc signature. The linker signs only the
    # executable on Apple silicon, which leaves the bundle's resources unsealed
    # and fails verification. This is not Developer ID signing or notarization.
    codesign --force --sign - --timestamp=none "$encore_bundle"
fi
codesign --verify --strict --verbose=1 "$encore_bundle"
ditto -c -k --sequesterRsrc --keepParent "$encore_bundle" "$encore_zip"
if [ -n "${ENCORE_NOTARY_PROFILE:-}" ]; then
    if [ -z "${ENCORE_SIGN_IDENTITY:-}" ]; then
        echo "Notarization needs ENCORE_SIGN_IDENTITY set to a Developer ID Application identity." >&2
        exit 1
    fi
    # Submit to Apple's notary service, wait for the verdict, attach the ticket
    # to the app so it opens offline, and zip the stapled app.
    xcrun notarytool submit "$encore_zip" --keychain-profile "$ENCORE_NOTARY_PROFILE" --wait
    xcrun stapler staple "$encore_bundle"
    xcrun stapler validate "$encore_bundle"
    rm -f "$encore_zip"
    ditto -c -k --sequesterRsrc --keepParent "$encore_bundle" "$encore_zip"
    spctl --assess --type execute --verbose=2 "$encore_bundle"
fi
echo "$encore_zip"
