# std.canvas

Lienzos: imágenes en memoria para dibujar figuras y texto, y leer o guardar archivos BMP.

Los colores son enteros `0xRRGGBB`. El byte alto indica la transparencia: 0 es opaco y 255, invisible.

## `BLACK`

```hez
BLACK = 0x000000
```

Negro.

## `WHITE`

```hez
WHITE = 0xffffff
```

Blanco.

## `RED`

```hez
RED = 0xff0000
```

Rojo.

## `GREEN`

```hez
GREEN = 0x00c000
```

Verde.

## `BLUE`

```hez
BLUE = 0x0000ff
```

Azul.

## `YELLOW`

```hez
YELLOW = 0xffff00
```

Amarillo.

## `ORANGE`

```hez
ORANGE = 0xff8000
```

Naranja.

## `PURPLE`

```hez
PURPLE = 0x8000ff
```

Morado.

## `GRAY`

```hez
GRAY = 0x808080
```

Gris.

## `rgb`

```hez
rgb(r: Int, g: Int, b: Int) -> Int
```

Color a partir de sus componentes rojo, verde y azul (0 a 255).

## `rgba`

```hez
rgba(r: Int, g: Int, b: Int, alpha: Int) -> Int
```

Color con opacidad `alpha` (255 opaco, 0 invisible).

## `Canvas`

```hez
Canvas { pub width: Int, pub height: Int, pub pixels: [U32] }
```

Una imagen de `width` × `height` píxeles.

## `canvas`

```hez
canvas(width: Int, height: Int) -> Canvas
```

Lienzo nuevo, relleno de negro.

## `Canvas.clear`

```hez
Canvas.clear!(color: Int)
```

Rellena todo el lienzo de un color.

## `Canvas.pixel`

```hez
Canvas.pixel!(x: Int, y: Int, color: Int)
```

Pinta un píxel.

## `Canvas.get`

```hez
Canvas.get(x: Int, y: Int) -> Int?
```

Color del píxel (`x`, `y`), o `none` si está fuera del lienzo.

## `Canvas.rect`

```hez
Canvas.rect!(x: Int, y: Int, w: Int, h: Int, color: Int)
```

Rectángulo relleno con la esquina superior izquierda en (`x`, `y`).

## `Canvas.frame`

```hez
Canvas.frame!(x: Int, y: Int, w: Int, h: Int, color: Int)
```

Borde de un rectángulo.

## `Canvas.line`

```hez
Canvas.line!(x0: Int, y0: Int, x1: Int, y1: Int, color: Int)
```

Línea de un píxel de grosor.

## `Canvas.thick_line`

```hez
Canvas.thick_line!(x0: Int, y0: Int, x1: Int, y1: Int, thickness: Int, color: Int)
```

Línea del grosor indicado.

## `Canvas.circle`

```hez
Canvas.circle!(cx: Int, cy: Int, r: Int, color: Int)
```

Circunferencia con centro (`cx`, `cy`).

## `Canvas.disc`

```hez
Canvas.disc!(cx: Int, cy: Int, r: Int, color: Int)
```

Círculo relleno.

## `Canvas.text`

```hez
Canvas.text!(x: Int, y: Int, text: Text, color: Int, scale: Int) -> Int
```

Escribe `text` con la fuente incluida (6 × 10 píxeles por carácter, multiplicados por `scale`) y devuelve el ancho dibujado.

## `Canvas.draw`

```hez
Canvas.draw!(image: Canvas, x: Int, y: Int)
```

Copia otro lienzo con su esquina superior izquierda en (`x`, `y`), respetando la transparencia.

## `Canvas.save_bmp`

```hez
Canvas.save_bmp(path: Text) -> Bool ! Text
```

Guarda el lienzo como BMP de 24 bits.

## `text_width`

```hez
text_width(text: Text, scale: Int) -> Int
```

Ancho en píxeles que ocupa `text` con la escala dada.

## `load_bmp`

```hez
load_bmp(path: Text) -> Canvas ! Text
```

Lee un BMP sin comprimir de 24 o 32 bits.

