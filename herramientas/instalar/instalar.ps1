param(
    [string]$Destino = (Join-Path $env:LOCALAPPDATA "HyperEZ\bin"),
    [switch]$SinExtension
)

$ErrorActionPreference = "Stop"
$raiz = Resolve-Path (Join-Path $PSScriptRoot "..\..")

Write-Host "Compilando hez..."
cargo build --release -p hez --manifest-path (Join-Path $raiz "Cargo.toml")
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force $Destino | Out-Null
$exe = Join-Path $Destino "hez.exe"
$viejo = Join-Path $Destino "hez.old.exe"
try { Remove-Item $viejo -Force -ErrorAction Stop } catch {}
if (Test-Path $exe) {
    try { Remove-Item $exe -Force -ErrorAction Stop } catch { Move-Item $exe $viejo -Force }
}
Copy-Item (Join-Path $raiz "target\release\hez.exe") $exe -Force
Write-Host "hez instalado en $Destino"

$ruta = [Environment]::GetEnvironmentVariable("Path", "User")
if (-not (($ruta -split ";") -contains $Destino)) {
    Write-Host "Añade la carpeta al PATH de tu usuario con:"
    Write-Host "  [Environment]::SetEnvironmentVariable('Path', `"`$([Environment]::GetEnvironmentVariable('Path','User'));$Destino`", 'User')"
}

& (Join-Path $Destino "hez.exe") version

if (-not $SinExtension) {
    $code = Get-Command code -ErrorAction SilentlyContinue
    $npm = Get-Command npm -ErrorAction SilentlyContinue
    if ($code -and $npm) {
        Write-Host "Empaquetando la extensión de VS Code..."
        Push-Location (Join-Path $raiz "editores\vscode")
        try {
            npm install --no-audit --no-fund
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            npx vsce package --out hyperez.vsix --allow-missing-repository
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            code --install-extension hyperez.vsix --force
        } finally {
            Pop-Location
        }
    } else {
        Write-Host "No se encontraron code y npm: la extensión de VS Code no se ha instalado."
    }
}
