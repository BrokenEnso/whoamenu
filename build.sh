#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

usage() {
    echo "Usage: ./build.sh [dev|release]"
}

if (( $# > 1 )); then
    usage >&2
    exit 2
fi

args=(build --locked)
case "${1-dev}" in
    dev) ;;
    release) args+=(--release) ;;
    -h|--help) usage; exit 0 ;;
    *) usage >&2; exit 2 ;;
esac

# A host build on Linux would only produce the unsupported-platform stub.
case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*) ;;
    *) args+=(--target x86_64-pc-windows-gnu) ;;
esac

exec cargo "${args[@]}"
