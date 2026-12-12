"""Presentación de los valores de HyperEZ en gdb: textos, listas y opcionales."""

import gdb


def _nulo(valor):
    return int(valor) == 0


class Texto:
    def __init__(self, valor):
        self.valor = valor

    def to_string(self):
        if _nulo(self.valor):
            return '""'
        estructura = self.valor.dereference()
        largo = int(estructura["len"])
        datos = estructura["data"].address
        contenido = gdb.selected_inferior().read_memory(datos, largo).tobytes()
        return '"' + contenido.decode("utf-8", "replace") + '"'


class Lista:
    def __init__(self, valor):
        self.valor = valor

    def _largo(self):
        return 0 if _nulo(self.valor) else int(self.valor.dereference()["len"])

    def to_string(self):
        return "len {}".format(self._largo())

    def children(self):
        if _nulo(self.valor):
            return
        datos = self.valor.dereference()["data"]
        for i in range(self._largo()):
            yield "[{}]".format(i), (datos + i).dereference()

    def display_hint(self):
        return "array"


class Opcional:
    def __init__(self, valor):
        self.valor = valor

    def to_string(self):
        if int(self.valor["some"]) == 0:
            return "none"
        return self.valor["value"].format_string()


def buscar(valor):
    tipo = valor.type
    nombre = tipo.name or ""
    if nombre == "Text":
        return Texto(valor)
    if nombre.startswith("["):
        return Lista(valor)
    real = tipo.strip_typedefs()
    if real.code == gdb.TYPE_CODE_STRUCT and (real.name or "").endswith("?"):
        return Opcional(valor)
    return None


gdb.pretty_printers.append(buscar)
