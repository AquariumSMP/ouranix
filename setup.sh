#!/usr/bin/env bash
# Prepara el repo tras clonarlo: skills (Python + Node) y el servidor ouranix. Se puede repetir.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0" 2>/dev/null || echo "$0")")"

die() { echo "ERROR: $*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "falta '$1'. $2"; }

need cargo "Instala Rust 1.89+ desde https://rustup.rs"
need node "Instala Node.js 20.19+ o 22.12+ desde https://nodejs.org"
need npm "Viene con Node.js"
need pnpm "Instálalo con: npm install -g pnpm"
need python3 "Instala Python 3.10+"
node -e 'const [a,b]=process.versions.node.split(".").map(Number);process.exit((a===20&&b>=19)||(a===22&&b>=12)||a>22?0:1)' \
  || die "Node $(node -v) es antiguo: hace falta 20.19+ o 22.12+"
python3 -c 'import sys;sys.exit(sys.version_info<(3,10))' || die "$(python3 -V): hace falta 3.10+"
python3 -c 'import venv, ensurepip' 2>/dev/null || die "falta el módulo venv (en Debian/Ubuntu: sudo apt install python3-venv)"
[ -L .claude/skills/_shared ] && [ -d .claude/skills/_shared ] \
  || die "los enlaces de .claude/skills no se crearon (en Windows: git config --global core.symlinks true y vuelve a clonar)"

echo "== Python (.venv)"
[ -x .venv/bin/python ] || python3 -m venv --clear .venv
.venv/bin/python -m pip install -q -r requirements-skills.txt

echo "== minecraft-builder-skill (npm ci)"
# npm 12 ya no lee npm-shrinkwrap.json: se copia como package-lock.json (ignorado por git)
(cd .claude/skills/minecraft-builder-skill && cp npm-shrinkwrap.json package-lock.json && npm ci --omit=dev --no-audit --no-fund)

echo "== ouranix (pnpm install + build)"
pnpm install --frozen-lockfile
pnpm run build

bin="${CARGO_TARGET_DIR:-target}/release/ouranix"
echo
echo "Listo. Siguientes pasos:"
echo "  1) $bin                 # deja el servidor en 127.0.0.1:7860"
echo "  2) en otra terminal: source .venv/bin/activate && claude"
