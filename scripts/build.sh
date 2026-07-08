#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"

echo "🚀 Cloudreve Universal Builder"
echo "================================"

TARGET=""
BUILD_MODE="release"
SKIP_UI=false

while [[ $# -gt 0 ]]; do
  case $1 in
    --target)
      TARGET="$2"
      shift 2
      ;;
    --debug)
      BUILD_MODE="debug"
      shift
      ;;
    --skip-ui)
      SKIP_UI=true
      shift
      ;;
    --help)
      echo "Usage: $0 [options]"
      echo "  --target <target>   Target platform"
      echo "  --debug             Debug build"
      echo "  --skip-ui           Skip UI build"
      echo "  --help              Show help"
      exit 0
      ;;
    *)
      echo "Unknown argument: $1"
      exit 1
      ;;
  esac
done

if [[ -z "$TARGET" ]]; then
  TARGET=$(rustc -vV | sed -n 's|host: ||p')
  echo "📦 Auto-detected target: $TARGET"
else
  echo "📦 Target: $TARGET"
fi

echo "🔧 Build mode: $BUILD_MODE"

if [[ "$SKIP_UI" == false ]]; then
  echo "📱 Building UI..."
  cd "$ROOT_DIR/apps/desktop/ui"
  npm install
  npm run build
  echo "✅ UI built"
fi

echo "💻 Building desktop..."
cd "$ROOT_DIR/apps/desktop/src-tauri"

if [[ "$BUILD_MODE" == "release" ]]; then
  cargo build --release --target "$TARGET"
else
  cargo build --target "$TARGET"
fi

echo "✅ Desktop build complete"

echo ""
echo "🎉 Build success!"
