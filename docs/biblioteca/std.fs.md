# std.fs

Archivos y carpetas. Las rutas usan `/` en todos los sistemas (también se acepta `\` en Windows).

## `FileError`

```hez
FileError {
    | not_found
    | permission_denied
    | already_exists
    | other(message: Text)
}
```

Motivo por el que falló una operación con archivos.

## `FileError.to_text`

```hez
FileError.to_text() -> Text
```

Descripción legible del error.

## `read_text`

```hez
read_text(path: Text) -> Text ! FileError
```

Lee un archivo de texto completo.

## `write_text`

```hez
write_text(path: Text, content: Text) -> Bool ! FileError
```

Escribe `content` en el archivo, sustituyendo su contenido.

## `append_text`

```hez
append_text(path: Text, content: Text) -> Bool ! FileError
```

Añade `content` al final del archivo (lo crea si no existe).

## `exists`

```hez
exists(path: Text) -> Bool
```

Indica si existe un archivo o carpeta en `path`.

## `is_file`

```hez
is_file(path: Text) -> Bool
```

Indica si `path` es un archivo.

## `is_dir`

```hez
is_dir(path: Text) -> Bool
```

Indica si `path` es una carpeta.

## `size`

```hez
size(path: Text) -> Int?
```

Tamaño del archivo en bytes.

## `remove`

```hez
remove(path: Text) -> Bool ! FileError
```

Elimina un archivo o una carpeta vacía.

## `rename`

```hez
rename(from: Text, to: Text) -> Bool ! FileError
```

Cambia el nombre (o la ubicación) de un archivo.

## `create_dir`

```hez
create_dir(path: Text) -> Bool ! FileError
```

Crea una carpeta y las carpetas intermedias que falten.

## `list_dir`

```hez
list_dir(path: Text) -> [Text] ! FileError
```

Nombres de las entradas de una carpeta, en orden alfabético.

## `current_dir`

```hez
current_dir() -> Text
```

Carpeta de trabajo actual.

## `join_path`

```hez
join_path(a: Text, b: Text) -> Text
```

Une dos partes de una ruta con `/`.

## `file_name`

```hez
file_name(path: Text) -> Text
```

Nombre del archivo de una ruta (la última parte).

## `extension`

```hez
extension(path: Text) -> Text?
```

Extensión del archivo sin el punto, si tiene.

