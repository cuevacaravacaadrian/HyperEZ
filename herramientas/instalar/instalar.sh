#!/usr/bin/env sh
set -eu

destino="${HEZ_DESTINO:-$HOME/.hyperez/bin}"
raiz="$(cd "$(dirname "$0")/../.." && pwd)"

echo "Compilando hez..."
cargo build --release -p hez --manifest-path "$raiz/Cargo.toml"

mkdir -p "$destino"
cp "$raiz/target/release/hez" "$destino/hez"
echo "hez instalado en $destino"

case ":$PATH:" in
    *":$destino:"*) ;;
    *) echo "Añade la carpeta al PATH, por ejemplo en ~/.profile:"
       echo "  export PATH=\"$destino:\$PATH\"" ;;
esac

"$destino/hez" version

if [ "${1:-}" != "--sin-extension" ] && command -v code >/dev/null 2>&1 && command -v npm >/dev/null 2>&1; then
    echo "Empaquetando la extensión de VS Code..."
    cd "$raiz/editores/vscode"
    npm install --no-audit --no-fund
    npx vsce package --out hyperez.vsix --allow-missing-repository
    code --install-extension hyperez.vsix --force
elif [ "${1:-}" != "--sin-extension" ]; then
    echo "No se encontraron code y npm: la extensión de VS Code no se ha instalado."
fi
