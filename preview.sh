#!/usr/bin/env bash
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONTENT=""
PORT=4173
OPEN_BROWSER=true

usage() {
  cat <<'EOF'
Usage: ./preview.sh [options]

Options:
  --content <path>   Content folder to build (default: ../jmc-academic-content, or samples/content)
  --port <port>      Local preview port (default: 4173)
  --no-open          Start the server without opening a browser
  -h, --help         Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --content|-Content)
      if [[ $# -lt 2 ]]; then
        echo "Missing value for $1" >&2
        exit 1
      fi
      CONTENT="$2"
      shift 2
      ;;
    --port|-Port)
      if [[ $# -lt 2 ]]; then
        echo "Missing value for $1" >&2
        exit 1
      fi
      PORT="$2"
      shift 2
      ;;
    --no-open|-NoOpen)
      OPEN_BROWSER=false
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

cd "$REPO"

if ! command -v node >/dev/null 2>&1 || ! command -v npm >/dev/null 2>&1; then
  echo "node/npm not found on PATH. Load nvm or add Node's bin directory to PATH first." >&2
  exit 1
fi

if [[ ! -d "$REPO/node_modules/katex" ]]; then
  echo "Installing Node packages (npm ci)..."
  npm ci
fi

if [[ -z "$CONTENT" ]]; then
  if [[ -d "$REPO/../jmc-academic-content" ]]; then
    CONTENT="$REPO/../jmc-academic-content"
  else
    CONTENT="$REPO/samples/content"
  fi
fi

if [[ ! -d "$CONTENT" ]]; then
  echo "Content folder not found: $CONTENT" >&2
  exit 1
fi
CONTENT="$(cd "$CONTENT" && pwd)"

JMC="$REPO/target/release/jmc"
if [[ ! -x "$JMC" ]]; then
  if ! command -v cargo >/dev/null 2>&1; then
    echo "jmc binary not found and cargo is not on PATH." >&2
    exit 1
  fi
  echo "Building jmc (cargo build --release -p jmc-cli)..."
  cargo build --release -p jmc-cli
fi

OUT="$REPO/dist"
echo "Building site from $CONTENT ..."
"$JMC" build "$CONTENT" --out "$OUT"

SERVE_ARGS=("$REPO/scripts/serve.mjs" "$OUT" "$PORT")
if [[ "$OPEN_BROWSER" == true ]]; then
  SERVE_ARGS+=("--open")
fi

exec node "${SERVE_ARGS[@]}"
