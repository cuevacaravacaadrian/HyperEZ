& {
    $ErrorActionPreference = "Stop"
    $ProgressPreference = "SilentlyContinue"
    $repo = "cuevacaravacaadrian/HyperEZ"
    $destino = if ($env:HEZ_DESTINO) { $env:HEZ_DESTINO } else { Join-Path $env:LOCALAPPDATA "HyperEZ\bin" }
    $archivo = if ($env:HEZ_ARCHIVO) { $env:HEZ_ARCHIVO } else { "https://github.com/$repo/releases/latest/download/hez-windows-x86_64.zip" }

    $temporal = Join-Path ([IO.Path]::GetTempPath()) ("hez-" + [guid]::NewGuid())
    New-Item -ItemType Directory $temporal | Out-Null
    try {
        $zip = Join-Path $temporal "hez.zip"
        Write-Host "Descargando $archivo"
        $suma = Join-Path $temporal "hez.sha256"
        $haySuma = $true
        if (Test-Path $archivo) {
            Copy-Item $archivo $zip
            if (Test-Path "$archivo.sha256") { Copy-Item "$archivo.sha256" $suma } else { $haySuma = $false }
        } else {
            [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
            Invoke-WebRequest $archivo -OutFile $zip -UseBasicParsing
            try { Invoke-WebRequest "$archivo.sha256" -OutFile $suma -UseBasicParsing } catch { $haySuma = $false }
        }
        if ($haySuma) {
            $esperada = ((Get-Content $suma -Raw).Trim() -split '\s+')[0].ToLower()
            $obtenida = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
            if ($esperada -ne $obtenida) {
                throw "La suma SHA-256 no coincide: el archivo descargado está dañado o ha sido modificado."
            }
            Write-Host "Suma SHA-256 comprobada."
        } elseif (-not $env:HEZ_SIN_VERIFICAR) {
            throw "No se encontró $archivo.sha256, así que no se puede comprobar el archivo. Define HEZ_SIN_VERIFICAR=1 para instalar sin comprobarlo."
        }
        Expand-Archive $zip (Join-Path $temporal "paquete")

        New-Item -ItemType Directory -Force $destino | Out-Null
        $exe = Join-Path $destino "hez.exe"
        $viejo = Join-Path $destino "hez.old.exe"
        try { Remove-Item $viejo -Force -ErrorAction Stop } catch {}
        if (Test-Path $exe) {
            try { Remove-Item $exe -Force -ErrorAction Stop } catch { Move-Item $exe $viejo -Force }
        }
        Copy-Item (Join-Path $temporal "paquete\hez.exe") $exe -Force
        Write-Host "hez instalado en $destino"
    } finally {
        Remove-Item $temporal -Recurse -Force -ErrorAction SilentlyContinue
    }

    $ruta = [Environment]::GetEnvironmentVariable("Path", "User")
    if (-not (($ruta -split ";") -contains $destino)) {
        if ($env:HEZ_SIN_PATH) {
            Write-Host "Añade $destino al PATH para usar hez desde cualquier carpeta."
        } else {
            $nueva = if ($ruta) { "$ruta;$destino" } else { $destino }
            [Environment]::SetEnvironmentVariable("Path", $nueva, "User")
            $env:Path = "$env:Path;$destino"
            Write-Host "Añadido $destino al PATH de tu usuario. Abre una terminal nueva para usarlo."
        }
    }

    $clang = (Get-Command clang -ErrorAction SilentlyContinue) -or (Test-Path "C:\msys64\ucrt64\bin\clang.exe") -or (Test-Path "C:\msys64\clang64\bin\clang.exe")
    if (-not $clang) {
        Write-Host ""
        Write-Host "hez necesita clang para generar ejecutables y no se ha encontrado. Con MSYS2:"
        Write-Host "  winget install MSYS2.MSYS2"
        Write-Host "  C:\msys64\usr\bin\pacman.exe -S --noconfirm mingw-w64-ucrt-x86_64-clang"
    }

    & $exe version
}
