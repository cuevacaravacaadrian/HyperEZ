# std.window

Ventanas: muestran un lienzo y entregan los eventos de teclado y ratón.

En Windows usa la API de ventanas del sistema y en Linux, X11.

## `Event`

```hez
Event {
    | close
    | key_down(key: Text)
    | key_up(key: Text)
    | typed(char: Char)
    | mouse_down(x: Int, y: Int, button: Int)
    | mouse_up(x: Int, y: Int, button: Int)
    | mouse_move(x: Int, y: Int)
    | wheel(delta: Int)
    | resize(width: Int, height: Int)
}
```

Algo que ha ocurrido en la ventana. Las coordenadas del ratón son las del lienzo.

## `Window`

```hez
Window { handle: Ptr[U8], pub canvas: Canvas }
```

Una ventana abierta con su lienzo, del mismo tamaño que el área de dibujo.

## `open`

```hez
open(title: Text, width: Int, height: Int) -> Window ! Text
```

Abre una ventana de `width` × `height` píxeles.

## `Window.is_open`

```hez
Window.is_open() -> Bool
```

Indica si la ventana sigue abierta (se cierra al pulsar su botón de cerrar).

## `Window.show`

```hez
Window.show()
```

Muestra el contenido actual del lienzo.

## `Window.close`

```hez
Window.close()
```

Cierra la ventana.

## `Window.events`

```hez
Window.events() -> [Event]
```

Eventos ocurridos desde la última llamada.

## `key_name`

```hez
key_name(code: Int) -> Text
```

Nombre de una tecla: `a`…`z`, `0`…`9`, `space`, `enter`, `escape`, `left`, `f1`…

