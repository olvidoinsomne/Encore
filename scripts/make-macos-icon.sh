#!/bin/sh
# Regenerate assets/macos/Encore.icns from assets/encore.svg. Run on macOS.
# The logo is padded to Apple's icon grid (an 824 px body on a 1024 px canvas)
# and rendered with AppKit so the rounded corners stay transparent.
set -eu
encore_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if [ "$(uname -s)" != Darwin ]; then
    echo "Run this script on macOS; it uses AppKit, swiftc and iconutil." >&2
    exit 1
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM
# 124 logo units fill 824/1024 of the canvas: 124 * 1024 / 824 = 154.1.
sed -e 's/viewBox="0 0 128 128"/viewBox="-13.05 -13.05 154.1 154.1"/' \
    -e 's/width="128" height="128"/width="1024" height="1024"/' \
    "$encore_root/assets/encore.svg" > "$work/padded.svg"
cat > "$work/render.swift" <<'SWIFT'
import AppKit
let args = CommandLine.arguments
guard let svg = NSImage(contentsOf: URL(fileURLWithPath: args[1])) else {
    FileHandle.standardError.write("Cannot read \(args[1])\n".data(using: .utf8)!)
    exit(1)
}
let size = Int(args[2])!
let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size,
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
NSColor.clear.set()
NSRect(x: 0, y: 0, width: size, height: size).fill()
svg.draw(in: NSRect(x: 0, y: 0, width: size, height: size))
NSGraphicsContext.restoreGraphicsState()
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: args[3]))
SWIFT
swiftc -O "$work/render.swift" -o "$work/render"
iconset="$work/Encore.iconset"
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    "$work/render" "$work/padded.svg" "$size" "$iconset/icon_${size}x${size}.png"
    "$work/render" "$work/padded.svg" $((size * 2)) "$iconset/icon_${size}x${size}@2x.png"
done
mkdir -p "$encore_root/assets/macos"
iconutil -c icns "$iconset" -o "$encore_root/assets/macos/Encore.icns"
echo "$encore_root/assets/macos/Encore.icns"
