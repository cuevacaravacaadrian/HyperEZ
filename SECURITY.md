# Seguridad

## Informar de una vulnerabilidad

No abras una incidencia pública. Usa el informe privado de GitHub:
[Security → Report a vulnerability](https://github.com/cuevacaravacaadrian/HyperEZ/security/advisories/new).

Incluye, si puedes, la versión (`hez version`), el sistema, un programa o archivo que reproduzca el problema y qué
consecuencias tiene. Recibirás respuesta en cuanto sea posible. Cuando haya una corrección, se publicará una
versión nueva y un aviso de seguridad con el reconocimiento que prefieras.

## Versiones con soporte

| Versión | Soporte |
|---|---|
| 2.x | ✅ |
| 1.x | ❌ |

## Qué se considera vulnerabilidad

- Fallos de memoria en el entorno de ejecución (`biblioteca/entorno`) que un programa correcto o un archivo de datos
  pueda provocar: escrituras fuera de rango, desbordamientos en el cálculo de tamaños, lecturas de BMP mal formados…
- Ejecución de órdenes no deseadas al compilar, al resolver dependencias (`hez.toml`, `hez.lock`) o al abrir una
  carpeta en VS Code.
- Instaladores que acepten binarios alterados.

## Medidas actuales

- El entorno de ejecución comprueba límites de listas y textos, y los productos de tamaños antes de reservar memoria.
- Las URL y referencias git de las dependencias se validan antes de llamar a git, y los commits de `hez.lock` deben
  ser identificadores completos.
- `HEZ_SIN_DESCARGAS=1` impide cualquier descarga. La extensión de VS Code lo activa en carpetas que no son de
  confianza y, en ellas, no compila ni ejecuta código ni usa ejecutables o ajustes de la propia carpeta.
- La extensión ejecuta `hez` directamente, sin pasar por un intérprete de órdenes.
- Los instaladores comprueban la suma SHA-256 de cada archivo publicado.
- Dependabot vigila las dependencias de Rust, npm y GitHub Actions.
