# Reconocimiento oficial

Qué hace falta para que HyperEZ aparezca como lenguaje propio en GitHub y en otras herramientas, en qué punto está
y cómo puedes ayudar.

## GitHub (Linguist)

GitHub decide el lenguaje de cada archivo y el color de la barra de lenguajes con
[Linguist](https://github.com/github-linguist/linguist). Para aceptar un lenguaje nuevo, su
[guía de contribución](https://github.com/github-linguist/linguist/blob/main/CONTRIBUTING.md) pide:

- Uso real: unos **2000 archivos** con la extensión, indexados en GitHub durante el último año, repartidos entre
  muchos usuarios y repositorios. Los repositorios del propio autor y las bifurcaciones no cuentan.
- Una gramática TextMate en un repositorio público con licencia libre.
- Ejemplos reales de código.

| Medida | Valor |
|---|---|
| Archivos `.hez` indexados en GitHub (13 de diciembre de 2026) | 18 |
| De ellos, escritos en HyperEZ | 0 |
| Necesarios | ≈ 2000 |

Enviar la solicitud antes de llegar al mínimo solo conseguiría que la cerraran. Todo lo demás está preparado en
[editores/linguist](../editores/linguist): la entrada de `languages.yml`, con su `language_id`, y las instrucciones
para enviarla. La gramática es la misma que usa la extensión de VS Code.

## Cómo ayudar

- Publica en GitHub tus proyectos en HyperEZ, con la extensión `.hez`. Cada repositorio público suma.
- Comparte ejemplos, ejercicios y bibliotecas.
- Si encuentras un error, [abre una incidencia](https://github.com/cuevacaravacaadrian/HyperEZ/issues).

No sirve crear repositorios de relleno: GitHub los detecta, va contra sus normas y Linguist descarta ese uso.

## Editores

| Editor | Estado |
|---|---|
| VS Code | Extensión completa: [editores/vscode](../editores/vscode) |
| Vim / Neovim | Resaltado, detección del tipo de archivo y sangría: [editores/vim](../editores/vim) |
| Sublime Text | Resaltado: [editores/sublime](../editores/sublime) |
| Notepad++ | Lenguaje definido por el usuario: [editores/notepad++](../editores/notepad++) |
| Cualquier editor con LSP | `hez lsp` (Neovim, Helix, Emacs, Zed…) |

Los archivos de Vim, Sublime Text y Notepad++ se generan a partir de los idiomas con
`python herramientas/editores/generar.py`.
