# Prepara el repo en Windows: skills (Python + Node) y el servidor ouranix. Se puede repetir.
#   powershell -ExecutionPolicy Bypass -File .\setup.ps1
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

function Die($m) { Write-Host "ERROR: $m" -ForegroundColor Red; exit 1 }
function Need($c, $hint) { if (-not (Get-Command $c -ErrorAction SilentlyContinue)) { Die "falta '$c'. $hint" } }
# Los programas nativos no detienen el script solos: se revisa su codigo de salida.
function Run { $exe, $rest = $args; & $exe @rest; if ($LASTEXITCODE -ne 0) { Die "fallo: $args" } }

Need git    "Instala Git desde https://git-scm.com"
Need cargo  "Instala Rust 1.89+ desde https://rustup.rs (con las Build Tools de Visual Studio C++)"
Need node   "Instala Node.js 20.19+ o 22.12+ desde https://nodejs.org"
Need npm    "Viene con Node.js"
Need pnpm   "Instalalo con: npm install -g pnpm"
Need python "Instala Python 3.10+ desde https://python.org (marca 'Add to PATH')"
node -e "const [a,b]=process.versions.node.split('.').map(Number);process.exit((a===20&&b>=19)||(a===22&&b>=12)||a>22?0:1)"
if ($LASTEXITCODE -ne 0) { Die "Node $(node -v) es antiguo: hace falta 20.19+ o 22.12+" }
python -c "import sys;sys.exit(sys.version_info<(3,10))"
if ($LASTEXITCODE -ne 0) { Die "hace falta Python 3.10+" }

Write-Host "== enlaces de .claude/skills"
# Sin symlinks en git, cada enlace llega como un archivo de texto: se cambia por una union de directorio.
foreach ($line in (git ls-files -s .claude)) {
    if (-not $line.StartsWith('120000')) { continue }
    $path = $line.Split("`t")[1]
    $item = Get-Item -LiteralPath $path -Force
    if ($item.PSIsContainer) { continue }
    $target = (Resolve-Path (Join-Path (Split-Path $path) (Get-Content -LiteralPath $path -Raw).Trim())).Path
    Run git update-index --skip-worktree $path
    Remove-Item -LiteralPath $path -Force
    New-Item -ItemType Junction -Path $path -Target $target | Out-Null
    Add-Content -Path (git rev-parse --git-path info/exclude) -Value "/$path/"
}

Write-Host "== Python (.venv)"
if (-not (Test-Path .venv\Scripts\python.exe)) { Run python -m venv --clear .venv }
Run .venv\Scripts\python.exe -m pip install -q -r requirements-skills.txt

Write-Host "== minecraft-builder-skill (npm ci)"
Push-Location .claude\skills\minecraft-builder-skill
# npm 12 ya no lee npm-shrinkwrap.json: se copia como package-lock.json (ignorado por git)
Copy-Item npm-shrinkwrap.json package-lock.json -Force
Run npm ci --omit=dev --no-audit --no-fund
Pop-Location

Write-Host "== ouranix (pnpm install + build)"
Run pnpm install --frozen-lockfile
Run pnpm run build

$dir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
Write-Host ""
Write-Host "Listo. Siguientes pasos:"
Write-Host "  1) $dir\release\ouranix.exe          # deja el servidor en 127.0.0.1:7860"
Write-Host "  2) en otra terminal: .venv\Scripts\Activate.ps1 ; claude"
