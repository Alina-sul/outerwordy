#!/bin/bash
# Outerwordy installer for Apple Silicon Macs. Send this one file; it always installs the newest
# release, and the app updates itself after that.
#
# Run it from Terminal:   bash ~/Downloads/install-outerwordy.sh
set -euo pipefail

REPO="avocadev-labs/outerwordy"
DATA_REPO="Alina-sul/outerwordy-data"
ASSET="Outerwordy-macos-arm64.tar.gz"
DATA_DIR="$HOME/outerwordy-data"
CONFIG="$HOME/Library/Application Support/outerwordy/config.json"

say()  { printf "\033[1m%s\033[0m\n" "$*"; }
note() { printf "  %s\n" "$*"; }
fail() { printf "\n\033[31m✗ %s\033[0m\n" "$*" >&2; exit 1; }

say "Outerwordy"
[ "$(uname -s)" = "Darwin" ] || fail "Outerwordy runs on macOS only."
[ "$(uname -m)" = "arm64" ] || fail "This build is for Apple Silicon Macs (M1 or newer)."
command -v git >/dev/null || fail "git is missing. Run: xcode-select --install"
command -v gh >/dev/null || fail "GitHub CLI is missing. Run: brew install gh && gh auth login"
gh auth status >/dev/null 2>&1 || fail "GitHub CLI isn't logged in. Run: gh auth login"
LOGIN="$(gh api user --jq .login)"
note "GitHub login: $LOGIN"

# Both repos are private. Accept the invitations if they are still waiting.
for id in $(gh api user/repository_invitations --jq ".[] | select(.repository.full_name==\"$REPO\" or .repository.full_name==\"$DATA_REPO\") | .id" 2>/dev/null || true); do
  gh api -X PATCH "user/repository_invitations/$id" >/dev/null && note "Accepted a repository invitation."
done
gh api "repos/$REPO" >/dev/null 2>&1 || fail "$LOGIN has no access to $REPO. Ask Alina for an invitation, then run this again."

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
say "Downloading the latest release"
gh release download -R "$REPO" -p "$ASSET" -D "$WORK" --clobber || fail "No release found on $REPO yet."
tar -xzf "$WORK/$ASSET" -C "$WORK"
xattr -cr "$WORK/Outerwordy.app" 2>/dev/null || true

# Quit a running copy so the new one can replace it.
osascript -e 'tell application id "com.outerwordy.desktop" to quit' >/dev/null 2>&1 || true
APPS="/Applications"
[ -w "$APPS" ] || { APPS="$HOME/Applications"; mkdir -p "$APPS"; }
rm -rf "$APPS/Outerwordy.app"
ditto "$WORK/Outerwordy.app" "$APPS/Outerwordy.app"
codesign --force --deep --sign - "$APPS/Outerwordy.app" >/dev/null 2>&1 || true
note "Installed $APPS/Outerwordy.app"

# The `ow` command lives inside the app, so it updates with it.
OW="$APPS/Outerwordy.app/Contents/MacOS/ow"
if [ -d /opt/homebrew/bin ] && [ -w /opt/homebrew/bin ]; then
  ln -sf "$OW" /opt/homebrew/bin/ow
else
  mkdir -p "$HOME/.local/bin"
  ln -sf "$OW" "$HOME/.local/bin/ow"
  case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) note "Add ~/.local/bin to your PATH to use the ow command in Terminal.";; esac
fi

# The shared data: one clone per Mac, synced through GitHub by the app.
if [ ! -d "$DATA_DIR/.git" ]; then
  say "Cloning the shared data"
  gh repo clone "$DATA_REPO" "$DATA_DIR" -- -q || fail "Could not clone $DATA_REPO."
fi
# First install only: an existing config keeps its data folder, language and theme.
[ -f "$CONFIG" ] || "$OW" init --data "$DATA_DIR" --user "$LOGIN" >/dev/null

command -v claude >/dev/null || note "Claude Code is not installed yet. Sessions inside Outerwordy need it: https://claude.com/claude-code"

open "$APPS/Outerwordy.app"
say ""
say "✓ Outerwordy is installed and running."
note "It is a normal Mac app: open it from Spotlight, Launchpad or the Dock."
note "When a new version is out, a green update button appears at the top of the window."
