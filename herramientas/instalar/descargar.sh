#!/usr/bin/env sh
set -eu

repo="cuevacaravacaadrian/HyperEZ"
destino="${HEZ_DESTINO:-$HOME/.hyperez/bin}"

case "$(uname -s)-$(uname -m)" in
    Linux-x86_64 | Linux-amd64) paquete="hez-linux-x86_64" ;;
    Darwin-arm64) paquete="hez-macos-arm64" ;;
    *)
        echo "No hay un binario publicado para $(uname -s) $(uname -m)."
        echo "Compila desde el código: https://github.com/$repo#desde-el-código"
        exit 1
        ;;
esac

url="${HEZ_ARCHIVO:-https://github.com/$repo/releases/latest/download/$paquete.tar.gz}"
temporal="$(mktemp -d)"
trap 'rm -rf "$temporal"' EXIT

echo "Descargando $url"
curl -fsSL "$url" -o "$temporal/hez.tar.gz"
tar -xzf "$temporal/hez.tar.gz" -C "$temporal"

mkdir -p "$destino"
cp "$temporal/hez" "$destino/hez"
chmod +x "$destino/hez"
echo "hez instalado en $destino"

case ":$PATH:" in
    *":$destino:"*) ;;
    *) echo "Añade la carpeta al PATH, por ejemplo en ~/.profile o ~/.zshrc:"
       echo "  export PATH=\"$destino:\$PATH\"" ;;
esac

if ! command -v clang >/dev/null 2>&1; then
    echo
    echo "hez necesita clang para generar ejecutables y no se ha encontrado:"
    echo "  Debian/Ubuntu: sudo apt install clang"
    echo "  Fedora:        sudo dnf install clang"
    echo "  Arch:          sudo pacman -S clang"
    echo "  macOS:         xcode-select --install"
fi

"$destino/hez" version || true
