#!/bin/bash
# Publishes an Outerwordy release that every installed copy offers as an update.
#   scripts/release.sh 0.3.0 "What changed, in a sentence or two"
# Builds Outerwordy.app with the `ow` CLI inside it, packs Outerwordy-macos-arm64.tar.gz (what the
# in-app updater and the installer download), tags v<version>, pushes and creates the GitHub Release.
set -euo pipefail
cd "$(dirname "$0")/.."

V="${1:?usage: scripts/release.sh <version> [notes]}"
NOTES="${2:-See the commits since the previous release.}"
REPO="avocadev-labs/outerwordy"
ASSET="Outerwordy-macos-arm64.tar.gz"

[ -z "$(git status --porcelain)" ] || { echo "Commit your changes first."; exit 1; }
git rev-parse "v$V" >/dev/null 2>&1 && { echo "v$V already exists."; exit 1; }
git fetch -q origin
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || { echo "Push this commit to main first: a release is always main."; exit 1; }

# One version, three places that carry it.
sed -i '' "s/^version = \".*\"/version = \"$V\"/" Cargo.toml
sed -i '' "s/^  \"version\": \".*\"/  \"version\": \"$V\"/" apps/desktop/src-tauri/tauri.conf.json apps/desktop/package.json

cargo build --release -q -p ow
(cd apps/desktop && pnpm install --frozen-lockfile --silent && pnpm tauri build --bundles app)

APP="target/release/bundle/macos/Outerwordy.app"
[ -d "$APP" ] || { echo "The build did not produce $APP."; exit 1; }
cp target/release/ow "$APP/Contents/MacOS/ow"
codesign --force --deep --sign - "$APP"

OUT="target/release-out"
rm -rf "$OUT" && mkdir -p "$OUT"
tar -czf "$OUT/$ASSET" -C "$(dirname "$APP")" Outerwordy.app
cp scripts/install-outerwordy.sh "$OUT/install-outerwordy.sh"

git add Cargo.toml Cargo.lock apps/desktop/src-tauri/tauri.conf.json apps/desktop/package.json
git commit -q -m "Release v$V"
git tag "v$V"
git push -q origin HEAD:main
git push -q origin "v$V"
gh release create "v$V" "$OUT/$ASSET" "$OUT/install-outerwordy.sh" -R "$REPO" --title "Outerwordy $V" --notes "$NOTES

**New install:** download \`install-outerwordy.sh\` below and run \`bash ~/Downloads/install-outerwordy.sh\` in Terminal.
**Already installed:** click the green update button at the top of the window."
echo "Released v$V"
