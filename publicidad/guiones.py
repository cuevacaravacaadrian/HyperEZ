IDIOMAS = [
    ("Español", """#es
saludar(nombre: Texto) -> Texto = "Hola, {nombre}!"

principal() {
    pares = [1, 2, 3, 4, 5, 6].filtrar((x) => x % 2 == 0)
    cada n en ["Ana", "Leo"] {
        escribir(saludar(n))
    }
    escribir("suma de pares: {pares.suma()}")
}
"""),
    ("English", """#en
greet(name: Text) -> Text = "Hello, {name}!"

main() {
    evens = [1, 2, 3, 4, 5, 6].filter((x) => x % 2 == 0)
    each n in ["Ana", "Leo"] {
        print(greet(n))
    }
    print("sum of evens: {evens.sum()}")
}
"""),
    ("Français", """#fr
saluer(nom: Texte) -> Texte = "Bonjour, {nom} !"

principal() {
    pairs = [1, 2, 3, 4, 5, 6].filtrer((x) => x % 2 == 0)
    chaque n dans ["Ana", "Leo"] {
        afficher(saluer(n))
    }
    afficher("somme des pairs : {pairs.somme()}")
}
"""),
    ("Português", """#pt
saudar(nome: Texto) -> Texto = "Olá, {nome}!"

principal() {
    pares = [1, 2, 3, 4, 5, 6].filtrar((x) => x % 2 == 0)
    cada n em ["Ana", "Leo"] {
        escrever(saudar(n))
    }
    escrever("soma dos pares: {pares.soma()}")
}
"""),
    ("Italiano", """#it
saluta(nome: Testo) -> Testo = "Ciao, {nome}!"

principale() {
    pari = [1, 2, 3, 4, 5, 6].filtra((x) => x % 2 == 0)
    ogni n in ["Ana", "Leo"] {
        stampa(saluta(n))
    }
    stampa("somma dei pari: {pari.somma()}")
}
"""),
    ("Deutsch", """#de
grüßen(name: Text) -> Text = "Hallo, {name}!"

haupt() {
    gerade = [1, 2, 3, 4, 5, 6].filtern((x) => x % 2 == 0)
    für n in ["Ana", "Leo"] {
        ausgeben(grüßen(n))
    }
    ausgeben("Summe gerade: {gerade.summe()}")
}
"""),
]

CIERRE = {
    "tipo": "cierre",
    "lineas": ["Gratis y de código abierto", "Windows · Linux · macOS"],
    "llamada": "¡Pruébalo hoy!",
    "voz": "HyperEZ es gratis y de código abierto. Busca HyperEZ en GitHub y pruébalo hoy. Sígueme para más.",
}

PRESENTACION = {
    "archivo": "01_que_es_hyperez",
    "semilla": 0,
    "escenas": [
        {"tipo": "portada", "titulo": "HyperEZ", "subtitulo": "Un lenguaje de programación que habla tu idioma",
         "etiquetas": ["Nativo", "Rápido", "6 idiomas", "Seguro"],
         "voz": "¿Y si pudieras programar en español, y que tu programa fuera casi tan rápido como C? Te presento HyperEZ."},
        {"tipo": "puntos", "titulo": "¿Qué es HyperEZ?",
         "puntos": [("Compila a código nativo", "Rust + LLVM, sin máquina virtual"),
                    ("Escribe en tu idioma", "español, inglés, francés, portugués..."),
                    ("Sintaxis corta y clara", "sin punto y coma ni ruido"),
                    ("Errores que te ayudan", "mensajes claros en tu idioma"),
                    ("Todo incluido", "formateador, pruebas, paquetes")],
         "voz": "HyperEZ es un lenguaje compilado. Se traduce a código máquina con LLVM, como C o Rust. "
                "Puedes escribirlo en seis idiomas, la sintaxis es corta, los errores se explican en tu idioma "
                "y trae formateador, pruebas y paquetes de serie."},
        {"tipo": "codigo", "titulo": "Así se ve", "archivo": "hola.hez",
         "codigo": "#es\nprincipal() {\n    nombre = \"mundo\"\n    escribir(\"¡Hola, {nombre}!\")\n\n    cada i en 1..3 {\n        escribir(\"{i} al cuadrado = {i * i}\")\n    }\n}\n",
         "voz": "Así se ve un programa. Sin tipos obligatorios, sin punto y coma, con textos que interpolan variables. "
                "Y esto se compila a un ejecutable nativo."},
        {"tipo": "barras", "titulo": "Rapidez real",
         "series": ["HyperEZ", "C", "Python"],
         "datos": [("criba de primos", {"HyperEZ": 0.197, "C": 0.144, "Python": 5.86}),
                   ("n cuerpos", {"HyperEZ": 0.443, "C": 0.253, "Python": 20.84}),
                   ("fibonacci", {"HyperEZ": 0.033, "C": 0.031, "Python": 0.86})],
         "nota": "Segundos, menos es mejor. Medido en el mismo PC. Programas en el repositorio.",
         "voz": "¿Y la velocidad? En estas pruebas HyperEZ va entre treinta y cuarenta y siete veces más rápido que Python, "
                "y muy cerca de C."},
        {"tipo": "metraje", "titulo": "Hecho con HyperEZ", "escena": 1, "segundos": 6, "carpeta": "galeria",
         "pie": "Gráficos 3D por software, 100% HyperEZ",
         "voz": "Y sirve para cosas grandes. Esta aplicación con gráficos 3D está escrita entera en HyperEZ."},
        CIERRE,
    ],
}

IDIOMAS_VIDEO = {
    "archivo": "02_programa_en_tu_idioma",
    "semilla": 1,
    "escenas": [
        {"tipo": "portada", "titulo": "Tu idioma", "subtitulo": "Programa en español, inglés, francés, portugués, italiano o alemán",
         "voz": "La mayoría de lenguajes te obligan a programar en inglés. HyperEZ no."},
        {"tipo": "idiomas", "titulo": "Un programa, 6 idiomas", "programas": IDIOMAS,
         "voz": "Mira: este es el mismo programa en español, inglés, francés, portugués, italiano y alemán. "
                "Cambias la primera línea y las palabras clave cambian contigo. Todos compilan al mismo ejecutable.",
         "minimo": 14},
        {"tipo": "codigo", "titulo": "Y funciona de verdad", "archivo": "hola.hez", "codigo": IDIOMAS[0][1], "ocultar_directiva": False,
         "voz": "Y no es un truco. Esto es lo que imprime al ejecutarlo."},
        {"tipo": "puntos", "titulo": "Ideal para...",
         "puntos": [("Aprender a programar", "sin pelearte con el inglés"),
                    ("Clases y colegios", "los alumnos leen el código en su lengua"),
                    ("Equipos internacionales", "cada archivo en su idioma, todos se entienden")],
         "voz": "Es ideal para aprender, para dar clase, y para equipos donde cada uno escribe en su idioma. "
                "Los archivos de distintos idiomas se pueden mezclar en el mismo proyecto."},
        CIERRE,
    ],
}

RAPIDEZ = {
    "archivo": "03_hyperez_vs_c_vs_python",
    "semilla": 2,
    "escenas": [
        {"tipo": "portada", "titulo": "HyperEZ vs C", "subtitulo": "¿Y contra Python? Números reales, sin trampas",
         "voz": "HyperEZ contra C contra Python. Seis programas, el mismo ordenador. Vamos a ver quién gana."},
        {"tipo": "barras", "titulo": "Cálculo pesado",
         "series": ["HyperEZ", "C", "Python"],
         "datos": [("criba de primos", {"HyperEZ": 0.197, "C": 0.144, "Python": 5.86}),
                   ("n cuerpos", {"HyperEZ": 0.443, "C": 0.253, "Python": 20.84}),
                   ("fibonacci", {"HyperEZ": 0.033, "C": 0.031, "Python": 0.86})],
         "nota": "Segundos, menos es mejor. Mediana de 9 ejecuciones (Python: 1).",
         "voz": "En cálculo pesado, Python se queda muy atrás: hasta cuarenta y siete veces más lento. "
                "HyperEZ está a la altura de C en fibonacci y cerca en el resto."},
        {"tipo": "barras", "titulo": "Datos y textos",
         "series": ["HyperEZ", "C", "Python"],
         "datos": [("ordenar 2 millones", {"HyperEZ": 0.248, "C": 0.277, "Python": 1.66}),
                   ("diccionario", {"HyperEZ": 0.480, "C": 0.231, "Python": 1.19}),
                   ("textos", {"HyperEZ": 0.176, "C": 0.095, "Python": 0.38})],
         "nota": "Python usa aquí funciones escritas en C, por eso la diferencia es menor.",
         "voz": "Ordenando dos millones de números, HyperEZ incluso gana a C. En diccionarios y textos, C sigue delante, "
                "y Python se acerca porque usa por dentro funciones escritas en C."},
        {"tipo": "tabla", "titulo": "Comparación honesta", "columnas": ["HyperEZ", "C", "Python"],
         "filas": [("Velocidad", ["alta", "máxima", "baja"]),
                   ("Fácil de leer", [True, False, True]),
                   ("Memoria segura", [True, False, True]),
                   ("En tu idioma", [True, False, False]),
                   ("Librerías", ["pocas", "muchas", "infinitas"])],
         "nota": "HyperEZ es joven: aún no tiene el ecosistema de Python. Eso es lo que hay que construir.",
         "voz": "Resumen honesto. HyperEZ es rápido, fácil de leer y seguro con la memoria. "
                "Pero es joven, y todavía no tiene las librerías de Python. Ahí es donde puedes ayudar."},
        CIERRE,
    ],
}

TUTORIAL = {
    "archivo": "04_tutorial_60_segundos",
    "semilla": 3,
    "escenas": [
        {"tipo": "portada", "titulo": "Tutorial", "subtitulo": "Tu primer programa en HyperEZ en 60 segundos",
         "voz": "Tu primer programa en HyperEZ, en un minuto. Vamos."},
        {"tipo": "terminal", "titulo": "1. Crea el proyecto",
         "lineas": ["$ hez nuevo juego --idioma es", "creado el paquete juego", "para ejecutarlo: cd juego && hez ejecutar", "",
                    "$ cd juego", "$ hez ejecutar", "¡Hola desde juego!"],
         "voz": "Instala HyperEZ desde GitHub. Escribe hez nuevo y el nombre del proyecto. Con hez ejecutar ya lo tienes funcionando."},
        {"tipo": "codigo", "titulo": "2. Variables y funciones", "archivo": "main.hez",
         "codigo": "#es\ndoble(x: Entero) -> Entero = x * 2\n\nprincipal() {\n    var puntos = 10\n    puntos += doble(5)\n    escribir(\"Puntos: {puntos}\")\n}\n",
         "voz": "Las funciones de una línea usan un igual. Var crea una variable que puede cambiar. Y las llaves dentro del texto muestran valores."},
        {"tipo": "codigo", "titulo": "3. Listas y bucles", "archivo": "main.hez",
         "codigo": "#es\nprincipal() {\n    frutas = [\"pera\", \"kiwi\", \"uva\"]\n    cada i, f en frutas {\n        escribir(\"{i + 1}. {f}\")\n    }\n    largas = frutas.filtrar((f) => f.largo() > 3)\n    escribir(largas)\n}\n",
         "voz": "Con cada recorres una lista, y filtrar se queda con lo que cumple una condición. Mira la salida."},
        {"tipo": "codigo", "titulo": "4. Tus propios tipos", "archivo": "main.hez",
         "codigo": "#es\nJugador { nombre: Texto, vida: Entero = 100 }\n\nJugador.herir!(daño: Entero) {\n    yo.vida -= daño\n}\n\nprincipal() {\n    var j = Jugador(nombre: \"Ana\")\n    j.herir!(30)\n    escribir(\"{j.nombre} tiene {j.vida} de vida\")\n}\n",
         "voz": "Así se define un tipo, con valores por defecto. El signo de exclamación avisa de que el método cambia el objeto."},
        {"tipo": "terminal", "titulo": "5. Comparte tu programa",
         "lineas": ["$ hez construir --optimizado", "construido: juego\\objetivo\\optimizado\\juego.exe", "",
                    "$ hez probar", "  ok      main: suma básica", "1 de 1 pruebas superadas", "", "$ hez formatear --comprobar", "$"],
         "voz": "Con hez construir tienes un ejecutable que funciona sin instalar nada. Y hez probar y hez formatear prueban y ordenan tu código."},
        CIERRE,
    ],
}

LIMITADOR = {
    "archivo": "05_app_3d_hecha_en_hyperez",
    "semilla": 4,
    "escenas": [
        {"tipo": "portada", "titulo": "Limitador", "subtitulo": "Una app 3D entera escrita en HyperEZ",
         "voz": "¿Se puede hacer algo serio con HyperEZ? Esta aplicación está escrita entera en HyperEZ, sin librerías gráficas."},
        {"tipo": "metraje", "titulo": "Motor 3D propio", "escena": 1, "segundos": 6, "carpeta": "galeria",
         "pie": "Rasterizado, profundidad, luz y niebla",
         "voz": "Un motor 3D hecho desde cero: matrices, triángulos, búfer de profundidad, luz y niebla."},
        {"tipo": "metraje", "titulo": "Terreno infinito", "escena": 2, "segundos": 5, "carpeta": "terreno",
         "pie": "Ruido fractal generado al vuelo",
         "voz": "Un terreno generado con ruido fractal, sobrevolado en tiempo real."},
        {"tipo": "metraje", "titulo": "Física y partículas", "escena": 4, "segundos": 5, "carpeta": "fisica",
         "pie": "Cientos de cuerpos chocando",
         "voz": "Un motor de física con cientos de bolas chocando entre sí."},
        {"tipo": "metraje", "titulo": "Fractal de Mandelbrot", "escena": 5, "segundos": 5, "carpeta": "fractal",
         "pie": "Zoom en tiempo real",
         "voz": "Un fractal de Mandelbrot con zoom, calculado píxel a píxel."},
        {"tipo": "metraje", "titulo": "Juego de la vida", "escena": 6, "segundos": 4, "carpeta": "vida",
         "pie": "Autómata celular",
         "voz": "Y el juego de la vida de Conway."},
        {"tipo": "puntos", "titulo": "Por dentro",
         "puntos": [("2.700 líneas de HyperEZ", "organizadas en carpetas y módulos"),
                    ("7 escenas a 60 FPS", "en Windows y Linux"),
                    ("25 pruebas automáticas", "con hez test"),
                    ("Código abierto", "carpeta limitador del repositorio")],
         "voz": "Son dos mil setecientas líneas de HyperEZ, siete escenas a sesenta fotogramas por segundo y veinticinco pruebas. "
                "Y el código está en el repositorio para que lo estudies."},
        CIERRE,
    ],
}

ERRORES = {
    "archivo": "06_errores_que_ayudan",
    "semilla": 5,
    "escenas": [
        {"tipo": "portada", "titulo": "Sin sustos", "subtitulo": "Errores claros y código que no se rompe",
         "voz": "Lo peor de programar son los errores que no entiendes. HyperEZ te los explica en tu idioma."},
        {"tipo": "codigo", "titulo": "Error de tipos", "archivo": "main.hez", "orden": ("check",),
         "etiqueta_salida": "hez check",
         "codigo": "#es\nprincipal() {\n    edad: Entero = \"veinte\"\n    escribir(edad)\n}\n",
         "voz": "Si te equivocas de tipo, el compilador te dice exactamente dónde y qué esperaba. En español."},
        {"tipo": "codigo", "titulo": "Nada de null", "archivo": "main.hez",
         "codigo": "#es\nbuscar(xs: [Texto], v: Texto) -> Entero? {\n    cada i, x en xs {\n        si x == v { devolver i }\n    }\n    nada\n}\n\nprincipal() {\n    pos = buscar([\"a\", \"b\"], \"z\") sino -1\n    escribir(pos)\n}\n",
         "voz": "No existe el valor nulo que rompe programas. Si algo puede faltar, el tipo lleva una interrogación y tienes que decidir qué hacer."},
        {"tipo": "codigo", "titulo": "Errores como valores", "archivo": "main.hez",
         "codigo": "#es\ndividir(a: Entero, b: Entero) -> Entero ! Texto {\n    si b == 0 { fallar \"división por cero\" }\n    a / b\n}\n\nprincipal() {\n    escribir(dividir(10, 2))\n    escribir(dividir(1, 0))\n}\n",
         "voz": "Y las funciones que pueden fallar lo dicen en su firma. Nada de excepciones escondidas."},
        CIERRE,
    ],
}

POR_QUE = {
    "archivo": "07_por_que_hyperez",
    "semilla": 6,
    "escenas": [
        {"tipo": "portada", "titulo": "¿Por qué?", "subtitulo": "5 razones para probar HyperEZ",
         "voz": "Cinco razones para probar HyperEZ hoy."},
        {"tipo": "puntos", "titulo": "5 razones",
         "puntos": [("1. Rápido como un compilado", "nativo con LLVM, hasta 47x Python"),
                    ("2. Fácil como un script", "se lee casi como pseudocódigo"),
                    ("3. En tu idioma", "6 idiomas y mezclables"),
                    ("4. Seguro", "sin null, sin desbordes silenciosos"),
                    ("5. Herramientas incluidas", "editor, formato, pruebas, paquetes")],
         "voz": "Uno, es rápido porque compila a código nativo. Dos, es fácil, se lee casi como pseudocódigo. "
                "Tres, lo escribes en tu idioma. Cuatro, es seguro: sin nulos y sin desbordamientos silenciosos. "
                "Y cinco, trae todo: extensión para editores, formateador, pruebas y paquetes."},
        {"tipo": "tabla", "titulo": "¿Cuándo usarlo?", "columnas": ["HyperEZ", "Python", "C"],
         "filas": [("Aprender", [True, True, False]),
                   ("Herramientas", [True, True, True]),
                   ("Juegos 2D/3D", [True, False, True]),
                   ("IA y datos", [False, True, False]),
                   ("Webs", [False, True, False])],
         "nota": "Para IA o webs hoy te conviene Python. Para aprender, herramientas rápidas y gráficos, HyperEZ.",
         "voz": "¿Cuándo usarlo? Para aprender, para herramientas rápidas y para gráficos o juegos. "
                "Si necesitas inteligencia artificial o webs, hoy Python tiene más librerías. Seamos sinceros."},
        {"tipo": "codigo", "titulo": "Pruébalo así", "archivo": "main.hez",
         "codigo": "#es\nprincipal() {\n    var total = 0\n    cada n en 1..100 {\n        si n % 3 == 0 { total += n }\n    }\n    escribir(\"Múltiplos de 3 hasta 100: {total}\")\n}\n",
         "voz": "Empieza con algo así de corto, y en minutos tendrás tu primer ejecutable."},
        CIERRE,
    ],
}

VIDEOS = [PRESENTACION, IDIOMAS_VIDEO, RAPIDEZ, TUTORIAL, LIMITADOR, ERRORES, POR_QUE]
