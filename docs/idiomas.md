# Programar en varios idiomas

HyperEZ trae seis idiomas: inglés (`en`), español (`es`), francés (`fr`), portugués (`pt`), italiano (`it`) y
alemán (`de`). Cada idioma es un archivo TOML de
[`idiomas/`](../idiomas) con tres partes:

- `[keywords]`: las palabras clave (`if` → `si`).
- `[names]`: nombres alternativos para la biblioteca estándar (`print` → `escribir`).
- `[messages]`: los mensajes de error del compilador y del programa en ejecución.

## Elegir el idioma de un archivo

La primera línea `#es` indica que el archivo está escrito en español. Sin ella, se usa el idioma del paquete
(`language` en `hez.toml`) o, en un archivo suelto, el inglés.

```hez
#es

Cuenta { titular: Texto, saldo: Entero }

Cuenta.ingresar!(cantidad: Entero) -> Entero ! Texto {
    si cantidad <= 0 { fallar "cantidad no válida" }
    yo.saldo += cantidad
    yo.saldo
}

principal() {
    var c = Cuenta(titular: "Ana", saldo: 100)
    escribir(c.ingresar!(50))
    escribir(c.ingresar!(-1))
    cada n en [1, 2, 3] {
        según n {
            1 => escribir("uno"),
            _ => escribir("otro"),
        }
    }
}
```

```salida
ok(150)
err("cantidad no válida")
uno
otro
otro
```

El mismo tipo de programa en francés:

```hez
#fr

Compte { titulaire: Texte, solde: Entier }

Compte.déposer!(montant: Entier) -> Entier ! Texte {
    si montant <= 0 { échouer "montant invalide" }
    moi.solde += montant
    moi.solde
}

principal() {
    var c = Compte(titulaire: "Léa", solde: 10)
    afficher(c.déposer!(5), c.déposer!(0))
    chaque n dans [1, 2, 3] {
        selon n {
            2 => afficher("deux"),
            _ => {},
        }
    }
    afficher([3, 1, 2].trié(), "abc".longueur())
}
```

```salida
ok(15) err("montant invalide")
deux
[1, 2, 3] 3
```

## Cómo se combinan

- Un archivo en cualquier idioma reconoce los nombres de ese idioma y también los ingleses. Un archivo en inglés
  solo reconoce los ingleses.
- Los nombres que define el programa se usan tal como se escribieron, desde cualquier idioma. Un módulo en español
  que exporta `Tarea` se usa como `Tarea` desde un módulo en inglés.
- Cada palabra clave tiene una forma por idioma, y algunas admiten variantes sin tilde: `según` o `segun`.
- Los mensajes del compilador se muestran en el idioma de `--lang`, de la variable `HEZ_IDIOMA` o del paquete, en
  ese orden de preferencia. Los mensajes en tiempo de ejecución, como un índice fuera de rango, usan el idioma del
  archivo principal.
- `true` y `false` se escriben siempre así al mostrarse, sea cual sea el idioma.

## Palabras clave

| Inglés | Español | Francés | Portugués | Italiano | Alemán |
|---|---|---|---|---|---|
| `use` | `usar` | `utiliser` | `usar` | `usa` | `nutze` |
| `pub` | `pub` | `pub` | `pub` | `pub` | `pub` |
| `var` | `var` | `var` | `var` | `var` | `var` |
| `if` / `else` | `si` / `sino` | `si` / `sinon` | `se` / `senão` | `se` / `altrimenti` | `wenn` / `sonst` |
| `when` | `según` | `selon` | `conforme` | `secondo` | `prüfe` |
| `each` … `in` | `cada` … `en` | `chaque` … `dans` | `cada` … `em` | `ogni` … `in` | `für` … `in` |
| `while` | `mientras` | `tantque` | `enquanto` | `mentre` | `solange` |
| `loop` | `repetir` | `boucle` | `repetir` | `ripeti` | `schleife` |
| `break` / `next` | `salir` / `siguiente` | `sortir` / `suivant` | `parar` / `continuar` | `esci` / `prossimo` | `abbrechen` / `weiter` |
| `return` | `devolver` | `retourner` | `retornar` | `ritorna` | `zurück` |
| `fail` | `fallar` | `échouer` | `falhar` | `fallisci` | `scheitern` |
| `true` / `false` | `verdadero` / `falso` | `vrai` / `faux` | `verdadeiro` / `falso` | `vero` / `falso` | `wahr` / `falsch` |
| `none` | `nada` | `rien` | `nada` | `niente` | `nichts` |
| `self` | `yo` | `moi` | `eu` | `io` | `selbst` |
| `extern` | `externo` | `externe` | `externo` | `esterno` | `extern` |
| `unsafe` | `inseguro` | `risqué` | `inseguro` | `insicuro` | `unsicher` |
| `as` | `como` | `comme` | `como` | `come` | `als` |
| `test` | `prueba` | `test` | `teste` | `prova` | `test` |

Algunas palabras admiten también una forma sin tildes ni diéresis: `segun`, `echouer`, `senao`, `pruefe`, `fuer`,
`zurueck`.

## Nombres de la biblioteca

El español traduce casi toda la biblioteca estándar; el francés, el portugués, el italiano y el alemán traducen los
nombres más usados (unos 120 cada uno). En cualquier idioma se pueden usar además los nombres ingleses.

| Inglés | Español | Francés | Portugués | Italiano | Alemán |
|---|---|---|---|---|---|
| `main` | `principal` | `principal` | `principal` | `principale` | `haupt` |
| `print` | `escribir` | `afficher` | `escrever` | `stampa` | `ausgeben` |
| `Int` | `Entero` | `Entier` | `Inteiro` | `Intero` | `Ganzzahl` |
| `Text` | `Texto` | `Texte` | `Texto` | `Testo` | `Text` |
| `List` | `Lista` | `Liste` | `Lista` | `Lista` | `Liste` |
| `some` | `algo` | `certain` | `algum` | `qualche` | `etwas` |
| `ok` | `bien` | `bon` | `sucesso` | `successo` | `erfolg` |
| `err` | `mal` | `erreur` | `erro` | `errore` | `fehler` |
| `len` | `largo` | `longueur` | `tamanho` | `lunghezza` | `länge` |
| `push` | `agregar` | `ajouter` | `adicionar` | `aggiungi` | `anhängen` |
| `map` | `mapear` | `transformer` | `mapear` | `mappa` | `abbilden` |
| `filter` | `filtrar` | `filtrer` | `filtrar` | `filtra` | `filtern` |
| `sort` | `ordenar` | `trier` | `ordenar` | `ordina` | `sortieren` |
| `math` | `matematicas` | `maths` | `matemática` | `matematica` | `mathe` |
| `canvas` | `lienzo` | `toile` | `tela` | `tela` | `leinwand` |
| `window` | `ventana` | `fenêtre` | `janela` | `finestra` | `fenster` |

El servidor de lenguaje también ofrece estos nombres al autocompletar, según el idioma del archivo.

## Añadir un idioma

1. Copia `idiomas/en.toml` con el código del idioma nuevo y traduce `[keywords]`, `[words]` y `[messages]`.
2. Añade los nombres que quieras en `[names]`, siempre en la forma `nombre_traducido = "nombre_inglés"`.
3. Registra el archivo en `compilador/idiomas/src/lib.rs`, junto a los demás, y sus mensajes de ejecución en
   `biblioteca/entorno/entorno.c`.
4. Ejecuta `python herramientas/editores/generar.py` para que los editores resalten sus palabras clave.
5. `cargo test -p idiomas` comprueba que estén todos los mensajes y que la gramática de VS Code conozca las palabras
   clave.
