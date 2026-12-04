#!/bin/sh
set -eu

cd "$(dirname "$0")/../.."
ROOT=$(pwd)

TARGET=aarch64-apple-ios
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
export IPHONEOS_DEPLOYMENT_TARGET=15.0

OUT="$ROOT/target/ios"
APP="$OUT/Payload/rustudio.app"
IPA="$OUT/rustudio-$VERSION-ios.ipa"

rm -rf "$OUT"
mkdir -p "$APP"

rustup target add "$TARGET" >/dev/null 2>&1 || true
cargo build -p rustudio --bin rustudio --release --target "$TARGET"
cp "target/$TARGET/release/rustudio" "$APP/rustudio"

cp api-dump.json "$APP/"
[ ! -d plugins ] || cp -R plugins "$APP/plugins"

for spec in 60x60@2x:120 60x60@3x:180 76x76@2x:152 83.5x83.5@2x:167; do
    name=${spec%%:*}
    px=${spec##*:}
    sips -z "$px" "$px" assets/icons/rustudio-1024.png --out "$APP/AppIcon$name.png" >/dev/null
done

sed "s/@VERSION@/${VERSION%%[-+]*}/g; s/@MINOS@/$IPHONEOS_DEPLOYMENT_TARGET/g" tools/ios/Info.plist > "$APP/Info.plist"
plutil -lint "$APP/Info.plist" >/dev/null

rm -f "$IPA"
(cd "$OUT" && zip -qry "$IPA" Payload)

unzip -l "$IPA" | grep -q 'Payload/rustudio.app/rustudio$'
unzip -l "$IPA" | grep -q 'Payload/rustudio.app/Info.plist$'
unzip -l "$IPA" | grep -q 'Payload/rustudio.app/api-dump.json$'
echo "$IPA"
