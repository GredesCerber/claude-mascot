#!/bin/sh
# Claude Mascot for Linux (x86-64): download, check and install it into the home
# folder of the user. No root. Again: the newest version over the old one.
#
#   curl -fsSL https://github.com/GredesCerber/claude-mascot/releases/latest/download/install-linux.sh | sh
#   ... | sh -s -- --autostart     start after signing in, too
#
# Remove it again: claude-mascot --uninstall
set -eu

from=${CLAUDE_MASCOT_FROM:-https://github.com/GredesCerber/claude-mascot/releases/latest/download}
file=claude-mascot-linux-x86_64

say() { printf '%s\n' "$*"; }
stop() { say "Not installed: $*" >&2; exit 1; }

load() { # load NAME: from the release into the working folder
    if command -v curl >/dev/null 2>&1; then
        curl --proto '=https,file' --proto-redir '=https' --tlsv1.2 -fsSL --max-time 300 -o "$work/$1" "$from/$1"
    elif command -v wget >/dev/null 2>&1; then
        wget --https-only -q -T 60 -O "$work/$1" "$from/$1"
    else
        stop "curl or wget is needed"
    fi || stop "could not download $1"
}

main() {
    [ "$(id -u)" != 0 ] || stop "run it as yourself, not as root"
    [ "$(uname -s)" = Linux ] || stop "this is not Linux"
    case $(uname -m) in
        x86_64 | amd64) ;;
        *) stop "there is no ready version for $(uname -m); build it from the source" ;;
    esac
    command -v sha256sum >/dev/null 2>&1 || stop "sha256sum is needed"
    options=
    case ${1:-} in
        '') ;;
        --autostart) options=--autostart ;;
        *) stop "unknown option $1" ;;
    esac

    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    trap 'exit 1' INT TERM
    say "Downloading Claude Mascot..."
    load SHA256SUMS
    load "$file"
    # Exactly one line of the list has to name this file.
    grep -E "^[0-9a-f]{64}  $file\$" "$work/SHA256SUMS" >"$work/expected" || stop "the list of checksums does not name $file"
    [ "$(wc -l <"$work/expected")" -eq 1 ] || stop "the list of checksums is ambiguous"
    (cd "$work" && sha256sum -c expected >/dev/null 2>&1) || stop "the download is damaged (SHA-256)"
    chmod 755 "$work/$file"
    "$work/$file" --version >/dev/null || stop "the program does not run on this system"
    # shellcheck disable=SC2086 # empty or one word
    "$work/$file" --install $options
    case ":$PATH:" in
        *":$HOME/.local/bin:"*) ;;
        *) say "In a terminal: $HOME/.local/bin/claude-mascot" ;;
    esac
}

# All of the script is here before anything runs, even if the line breaks off.
main "$@"
