import json
import pathlib
import sys
import tomllib

RAIZ = pathlib.Path(__file__).resolve().parents[2]
CONTROL = ["if", "else", "when", "each", "in", "while", "loop", "break", "next", "return", "fail"]
DECLARACION = ["use", "pub", "var", "extern", "unsafe", "test", "as"]
CONSTANTES = ["true", "false", "none", "self"]
TIPOS = ["Int", "I8", "I16", "I32", "I64", "U8", "U16", "U32", "U64", "F32", "F64", "Bool", "Char", "Text",
         "List", "Ptr", "Option", "Result", "Map"]
GRUPOS_VSCODE = [
    (["if", "else", "when", "each", "in", "while", "loop", "break", "next", "return", "fail"], "keyword.control.hez"),
    (["use", "extern", "test"], "keyword.other.hez"),
    (["pub", "var", "unsafe"], "storage.modifier.hez"),
    (["as"], "keyword.operator.cast.hez"),
    (["true", "false"], "constant.language.boolean.hez"),
    (["none"], "constant.language.none.hez"),
    (["self"], "variable.language.self.hez"),
]


def idiomas():
    return [tomllib.loads(p.read_text(encoding="utf-8")) for p in sorted((RAIZ / "idiomas").glob("*.toml"))]


def palabras(grupo):
    salida = []
    for idioma in idiomas():
        for clave in grupo:
            valor = idioma["keywords"].get(clave)
            for v in valor if isinstance(valor, list) else [valor]:
                if v and v not in salida:
                    salida.append(v)
    return salida


def tipos():
    salida = list(TIPOS)
    for idioma in idiomas():
        for nombre, canonico in idioma.get("names", {}).items():
            if canonico in TIPOS and nombre not in salida:
                salida.append(nombre)
    return salida


def vim():
    control, declaracion, constantes = palabras(CONTROL), palabras(DECLARACION), palabras(CONSTANTES)
    return "\n".join([
        "if exists('b:current_syntax')",
        "  finish",
        "endif",
        "",
        "syn keyword hezControl " + " ".join(control),
        "syn keyword hezDeclaracion " + " ".join(declaracion),
        "syn keyword hezConstante " + " ".join(constantes),
        "syn keyword hezTipo " + " ".join(tipos()),
        "syn match hezDirectiva '^#[a-z][a-z]\\>'",
        "syn match hezAtributo '@[A-Za-z_][A-Za-z0-9_]*'",
        "syn match hezNumero '\\<\\d[0-9_]*\\(\\.\\d[0-9_]*\\)\\?\\([eE][+-]\\?\\d\\+\\)\\?\\>'",
        "syn match hezNumero '\\<0[xX][0-9A-Fa-f_]\\+\\>'",
        "syn match hezNumero '\\<0[bB][01_]\\+\\>'",
        "syn match hezCaracter \"'\\\\\\?.'\"",
        "syn region hezInterpolacion matchgroup=hezDelimitador start='{' end='}' contained contains=TOP",
        "syn match hezEscape '\\\\[nrt0\\\\\"{}]\\|\\\\u{[0-9A-Fa-f]\\+}' contained",
        "syn region hezTexto start='\"' skip='\\\\\\\\\\|\\\\\"' end='\"' contains=hezEscape,hezInterpolacion",
        "syn region hezTexto start='\"\"\"' end='\"\"\"' contains=hezEscape,hezInterpolacion",
        "syn match hezDocumentacion '---\\([^-].*\\)\\?$'",
        "syn match hezComentario '--\\([^-].*\\)\\?$'",
        "syn match hezFuncion '\\<\\h\\w*\\ze!\\?('",
        "",
        "hi def link hezControl Conditional",
        "hi def link hezDeclaracion Keyword",
        "hi def link hezConstante Constant",
        "hi def link hezTipo Type",
        "hi def link hezDirectiva PreProc",
        "hi def link hezAtributo PreProc",
        "hi def link hezNumero Number",
        "hi def link hezCaracter Character",
        "hi def link hezTexto String",
        "hi def link hezEscape SpecialChar",
        "hi def link hezDelimitador Delimiter",
        "hi def link hezComentario Comment",
        "hi def link hezDocumentacion SpecialComment",
        "hi def link hezFuncion Function",
        "",
        "let b:current_syntax = 'hez'",
        "",
    ])


def sublime():
    def lista(xs):
        return "|".join(sorted(xs, key=len, reverse=True))

    return f"""%YAML 1.2
---
name: HyperEZ
file_extensions: [hez]
scope: source.hez

contexts:
  main:
    - match: '^#[a-z]{{2}}\\b'
      scope: meta.preprocessor.hez
    - match: '---.*$'
      scope: comment.line.documentation.hez
    - match: '--.*$'
      scope: comment.line.double-dash.hez
    - match: '\"\"\"'
      scope: punctuation.definition.string.begin.hez
      push: texto_largo
    - match: '"'
      scope: punctuation.definition.string.begin.hez
      push: texto
    - match: "'(\\\\\\\\.|[^'\\\\\\\\])'"
      scope: constant.character.hez
    - match: '@[A-Za-z_]\\w*'
      scope: storage.modifier.attribute.hez
    - match: '\\b(0[xX][0-9A-Fa-f_]+|0[bB][01_]+|\\d[0-9_]*(\\.\\d[0-9_]*)?([eE][+-]?\\d+)?)\\b'
      scope: constant.numeric.hez
    - match: '\\b({lista(palabras(CONTROL))})\\b'
      scope: keyword.control.hez
    - match: '\\b({lista(palabras(DECLARACION))})\\b'
      scope: keyword.other.hez
    - match: '\\b({lista(palabras(CONSTANTES))})\\b'
      scope: constant.language.hez
    - match: '\\b({lista(tipos())})\\b'
      scope: storage.type.hez
    - match: '\\b[A-Z]\\w*\\b'
      scope: entity.name.type.hez
    - match: '\\b([a-z_]\\w*)(!?)(?=\\()'
      captures:
        1: entity.name.function.hez
        2: keyword.operator.hez
    - match: '->|=>|\\.\\.<|\\.\\.|[-+*/%=<>!&|?]=?'
      scope: keyword.operator.hez

  texto:
    - meta_scope: string.quoted.double.hez
    - match: '\\\\([nrt0\\\\"{{}}]|u\\{{[0-9A-Fa-f]+\\}})'
      scope: constant.character.escape.hez
    - match: '\\{{'
      scope: punctuation.section.interpolation.begin.hez
      push: interpolacion
    - match: '"'
      scope: punctuation.definition.string.end.hez
      pop: true

  texto_largo:
    - meta_scope: string.quoted.triple.hez
    - match: '\\\\([nrt0\\\\"{{}}]|u\\{{[0-9A-Fa-f]+\\}})'
      scope: constant.character.escape.hez
    - match: '\\{{'
      scope: punctuation.section.interpolation.begin.hez
      push: interpolacion
    - match: '\"\"\"'
      scope: punctuation.definition.string.end.hez
      pop: true

  interpolacion:
    - meta_scope: meta.interpolation.hez
    - match: '\\}}'
      scope: punctuation.section.interpolation.end.hez
      pop: true
    - include: main
"""


def notepad():
    def esc(t):
        return t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;")

    return f"""<?xml version="1.0" encoding="UTF-8" ?>
<NotepadPlus>
    <UserLang name="HyperEZ" ext="hez" udlVersion="2.1">
        <Settings>
            <Global caseIgnored="no" allowFoldOfComments="no" foldCompact="no" forcePureLC="0" decimalSeparator="0" />
            <Prefix Keywords1="no" Keywords2="no" Keywords3="no" Keywords4="no" Keywords5="no" Keywords6="no" Keywords7="no" Keywords8="no" />
        </Settings>
        <KeywordLists>
            <Keywords name="Comments">00-- 01 02 03 04</Keywords>
            <Keywords name="Numbers, prefix1">0x 0b</Keywords>
            <Keywords name="Numbers, prefix2"></Keywords>
            <Keywords name="Numbers, extras1">A B C D E F a b c d e f _</Keywords>
            <Keywords name="Numbers, extras2"></Keywords>
            <Keywords name="Numbers, suffix1"></Keywords>
            <Keywords name="Numbers, suffix2"></Keywords>
            <Keywords name="Numbers, range"></Keywords>
            <Keywords name="Operators1">( ) [ ] , : . ? ! = + - * / % &lt; &gt; | &amp;</Keywords>
            <Keywords name="Operators2"></Keywords>
            <Keywords name="Folders in code1, open">{{</Keywords>
            <Keywords name="Folders in code1, middle"></Keywords>
            <Keywords name="Folders in code1, close">}}</Keywords>
            <Keywords name="Folders in code2, open"></Keywords>
            <Keywords name="Folders in code2, middle"></Keywords>
            <Keywords name="Folders in code2, close"></Keywords>
            <Keywords name="Folders in comment, open"></Keywords>
            <Keywords name="Folders in comment, middle"></Keywords>
            <Keywords name="Folders in comment, close"></Keywords>
            <Keywords name="Keywords1">{esc(" ".join(palabras(CONTROL)))}</Keywords>
            <Keywords name="Keywords2">{esc(" ".join(palabras(DECLARACION)))}</Keywords>
            <Keywords name="Keywords3">{esc(" ".join(palabras(CONSTANTES)))}</Keywords>
            <Keywords name="Keywords4">{esc(" ".join(tipos()))}</Keywords>
            <Keywords name="Keywords5"></Keywords>
            <Keywords name="Keywords6"></Keywords>
            <Keywords name="Keywords7"></Keywords>
            <Keywords name="Keywords8"></Keywords>
            <Keywords name="Delimiters">00&quot; 01\\ 02&quot; 03&apos; 04\\ 05&apos; 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23</Keywords>
        </KeywordLists>
        <Styles>
            <WordsStyle name="DEFAULT" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="COMMENTS" fgColor="008000" bgColor="FFFFFF" fontStyle="2" nesting="0" />
            <WordsStyle name="LINE COMMENTS" fgColor="008000" bgColor="FFFFFF" fontStyle="2" nesting="0" />
            <WordsStyle name="NUMBERS" fgColor="FF8000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="KEYWORDS1" fgColor="8000FF" bgColor="FFFFFF" fontStyle="1" nesting="0" />
            <WordsStyle name="KEYWORDS2" fgColor="0000FF" bgColor="FFFFFF" fontStyle="1" nesting="0" />
            <WordsStyle name="KEYWORDS3" fgColor="C00000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="KEYWORDS4" fgColor="008080" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="KEYWORDS5" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="KEYWORDS6" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="KEYWORDS7" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="KEYWORDS8" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="OPERATORS" fgColor="804000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="FOLDER IN CODE1" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="FOLDER IN CODE2" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="FOLDER IN COMMENT" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="DELIMITERS1" fgColor="A31515" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="DELIMITERS2" fgColor="A31515" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="DELIMITERS3" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="DELIMITERS4" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="DELIMITERS5" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="DELIMITERS6" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="DELIMITERS7" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
            <WordsStyle name="DELIMITERS8" fgColor="000000" bgColor="FFFFFF" fontStyle="0" nesting="0" />
        </Styles>
    </UserLang>
</NotepadPlus>
"""


def vscode():
    ruta = RAIZ / "editores/vscode/syntaxes/hez.tmLanguage.json"
    g = json.loads(ruta.read_text(encoding="utf-8"))
    borde_i, borde_d = "(?<![\\p{L}\\p{N}_.])", "(?![\\p{L}\\p{N}_])"
    g["repository"]["palabras"] = {"patterns": [
        {"match": f"{borde_i}(?:{'|'.join(palabras(grupo))}){borde_d}", "name": nombre} for grupo, nombre in GRUPOS_VSCODE
    ]}
    g["repository"]["tipos"] = {"patterns": [
        {"match": f"(?<![\\p{{L}}\\p{{N}}_])(?:{'|'.join(tipos())}){borde_d}", "name": "support.type.primitive.hez"},
        {"match": "(?<![\\p{L}\\p{N}_])[\\p{Lu}][\\p{L}\\p{N}_]*", "name": "entity.name.type.hez"},
    ]}
    largo = json.loads(json.dumps(g["repository"]["textos"]))
    largo["begin"] = largo["end"] = '"""'
    largo["name"] = "string.quoted.triple.hez"
    g["repository"]["textos-largos"] = largo
    if {"include": "#textos-largos"} not in g["patterns"]:
        g["patterns"].insert(g["patterns"].index({"include": "#textos"}), {"include": "#textos-largos"})
    return json.dumps(g, ensure_ascii=False, indent=2) + "\n"


ARCHIVOS = {
    "editores/vim/syntax/hez.vim": vim,
    "editores/vim/ftdetect/hez.vim": lambda: "au BufRead,BufNewFile *.hez setfiletype hez\n",
    "editores/vim/ftplugin/hez.vim": lambda: "setlocal commentstring=--\\ %s\nsetlocal expandtab shiftwidth=4 softtabstop=4\n",
    "editores/sublime/HyperEZ.sublime-syntax": sublime,
    "editores/notepad++/HyperEZ.xml": notepad,
    "editores/vscode/syntaxes/hez.tmLanguage.json": vscode,
}


def main():
    comprobar = "--check" in sys.argv
    distintos = []
    for ruta, generar in ARCHIVOS.items():
        destino = RAIZ / ruta
        contenido = generar()
        actual = destino.read_text(encoding="utf-8") if destino.exists() else None
        if actual != contenido:
            distintos.append(ruta)
            if not comprobar:
                destino.parent.mkdir(parents=True, exist_ok=True)
                destino.write_text(contenido, encoding="utf-8", newline="\n")
    if comprobar and distintos:
        print("desactualizados:", ", ".join(distintos))
        sys.exit(1)
    print("al día" if comprobar else f"generados: {len(ARCHIVOS)}")


if __name__ == "__main__":
    main()
