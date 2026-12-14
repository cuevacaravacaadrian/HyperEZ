if exists('b:current_syntax')
  finish
endif

syn keyword hezControl wenn sonst prüfe pruefe für fuer in solange schleife abbrechen weiter zurück zurueck scheitern if else when each while loop break next return fail si sino según segun cada en mientras repetir salir siguiente devolver fallar sinon selon chaque dans tantque boucle sortir suivant retourner échouer echouer se altrimenti secondo ogni mentre ripeti esci prossimo ritorna fallisci senão senao conforme em enquanto parar continuar retornar falhar
syn keyword hezDeclaracion nutze pub var extern unsicher test als use unsafe as usar externo inseguro prueba como utiliser externe risqué comme usa esterno insicuro prova come teste
syn keyword hezConstante wahr falsch nichts selbst true false none self verdadero falso nada yo vrai faux rien moi vero niente io verdadeiro eu
syn keyword hezTipo Int I8 I16 I32 I64 U8 U16 U32 U64 F32 F64 Bool Char Text List Ptr Option Result Map Ganzzahl Kommazahl Wahrheitswert Zeichen Liste Ergebnis Wörterbuch Woerterbuch Texto Entero Real Lógico Logico Carácter Caracter Opción Opcion Lista Puntero Diccionario Resultado Texte Entier Réel Reel Booléen Booleen Caractère Caractere Résultat Resultat Dictionnaire Testo Intero Reale Booleano Carattere Opzione Risultato Dizionario Inteiro Opção Opcao Dicionário Dicionario
syn match hezDirectiva '^#[a-z][a-z]\>'
syn match hezAtributo '@[A-Za-z_][A-Za-z0-9_]*'
syn match hezNumero '\<\d[0-9_]*\(\.\d[0-9_]*\)\?\([eE][+-]\?\d\+\)\?\>'
syn match hezNumero '\<0[xX][0-9A-Fa-f_]\+\>'
syn match hezNumero '\<0[bB][01_]\+\>'
syn match hezCaracter "'\\\?.'"
syn region hezInterpolacion matchgroup=hezDelimitador start='{' end='}' contained contains=TOP
syn match hezEscape '\\[nrt0\\"{}]\|\\u{[0-9A-Fa-f]\+}' contained
syn region hezTexto start='"' skip='\\\\\|\\"' end='"' contains=hezEscape,hezInterpolacion
syn region hezTexto start='"""' end='"""' contains=hezEscape,hezInterpolacion
syn match hezDocumentacion '---\([^-].*\)\?$'
syn match hezComentario '--\([^-].*\)\?$'
syn match hezFuncion '\<\h\w*\ze!\?('

hi def link hezControl Conditional
hi def link hezDeclaracion Keyword
hi def link hezConstante Constant
hi def link hezTipo Type
hi def link hezDirectiva PreProc
hi def link hezAtributo PreProc
hi def link hezNumero Number
hi def link hezCaracter Character
hi def link hezTexto String
hi def link hezEscape SpecialChar
hi def link hezDelimitador Delimiter
hi def link hezComentario Comment
hi def link hezDocumentacion SpecialComment
hi def link hezFuncion Function

let b:current_syntax = 'hez'
