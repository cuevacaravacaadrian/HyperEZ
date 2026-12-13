# Entrada para Linguist

Material para pedir que GitHub reconozca HyperEZ cuando haya uso suficiente. Requisitos y estado actual:
[docs/reconocimiento.md](../../docs/reconocimiento.md).

- `languages.yml`: la entrada que se añade a `lib/linguist/languages.yml`. `language_id` es
  `sha256("HyperEZ") mod (2³⁰ − 1)`, como pide Linguist.
- Gramática: [editores/vscode/syntaxes/hez.tmLanguage.json](../vscode/syntaxes/hez.tmLanguage.json). Linguist la
  necesita en un repositorio público propio, que se añade como submódulo en `vendor/grammars`.
- Ejemplos: programas de [ejemplos/](../../ejemplos), copiados a `samples/HyperEZ/`.

## Pasos

1. Crear un repositorio público con la gramática (por ejemplo `hyperez-grammar`) y su licencia.
2. Bifurcar `github-linguist/linguist` y, en la bifurcación:
   - añadir la entrada de `languages.yml` en orden alfabético;
   - añadir la gramática con `script/add-grammar https://github.com/<usuario>/hyperez-grammar`;
   - copiar dos o tres ejemplos a `samples/HyperEZ/`;
   - ejecutar las pruebas (`bundle exec rake test`).
3. Abrir la solicitud enlazando una búsqueda de GitHub que muestre el uso de `.hez`.
