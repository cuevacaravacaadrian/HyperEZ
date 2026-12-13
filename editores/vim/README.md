# HyperEZ para Vim y Neovim

Copia el contenido de esta carpeta en tu configuración:

```sh
cp -r syntax ftdetect ftplugin ~/.vim/              # Vim
cp -r syntax ftdetect ftplugin ~/.config/nvim/      # Neovim
```

Para errores, autocompletado e ir a la definición en Neovim 0.11 o posterior, añade a tu `init.lua`:

```lua
vim.lsp.config('hez', { cmd = { 'hez', 'lsp' }, filetypes = { 'hez' }, root_markers = { 'hez.toml', '.git' } })
vim.lsp.enable('hez')
```
