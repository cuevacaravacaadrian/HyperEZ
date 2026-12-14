#include "entorno.h"

static int hez_argc;
static char **hez_argv;
static int hez_modo_pruebas;
static jmp_buf hez_salto_prueba;
static HezTexto *hez_mensaje_fallo;

HezTexto hez_texto_vacio_obj = {HEZ_INMORTAL, 0, {0}};

void hez_escribir_bruto(const char *datos, int64_t largo, int error) {
    FILE *f = error ? stderr : stdout;
    if (largo > 0) fwrite(datos, 1, (size_t)largo, f);
}

static int hez_idioma = 0;

enum {
    HEZ_M_MEMORIA,
    HEZ_M_INDICE_BYTE,
    HEZ_M_INDICE,
    HEZ_M_DESBORDAMIENTO,
    HEZ_M_DIVISION,
    HEZ_M_AFIRMACION,
    HEZ_M_FALLO,
    HEZ_M_RESUMEN,
    HEZ_M_TOTAL
};

static const char *const hez_mensajes[6][HEZ_M_TOTAL] = {
    {"out of memory", "byte index %lld out of range (length %lld)", "index %lld out of range (length %lld)",
     "arithmetic overflow", "division by zero", "assertion failed", "FAILED", "%d of %d tests passed"},
    {"sin memoria", "índice de byte %lld fuera de rango (largo %lld)", "índice %lld fuera de rango (largo %lld)",
     "desbordamiento aritmético", "división por cero", "afirmación fallida", "FALLO", "%d de %d pruebas superadas"},
    {"mémoire insuffisante", "indice d'octet %lld hors limites (longueur %lld)", "indice %lld hors limites (longueur %lld)", "dépassement arithmétique", "division par zéro", "assertion échouée", "ÉCHEC", "%d tests réussis sur %d"},
    {"sem memória", "índice de byte %lld fora do intervalo (tamanho %lld)", "índice %lld fora do intervalo (tamanho %lld)", "estouro aritmético", "divisão por zero", "afirmação falhou", "FALHOU", "%d de %d testes aprovados"},
    {"memoria esaurita", "indice di byte %lld fuori intervallo (lunghezza %lld)", "indice %lld fuori intervallo (lunghezza %lld)", "overflow aritmetico", "divisione per zero", "asserzione fallita", "FALLITO", "%d di %d prove superate"},
    {"kein Speicher mehr", "Byte-Index %lld außerhalb des Bereichs (Länge %lld)", "Index %lld außerhalb des Bereichs (Länge %lld)", "arithmetischer Überlauf", "Division durch null", "Zusicherung fehlgeschlagen", "FEHLGESCHLAGEN", "%d von %d Tests bestanden"},
};

static const char *hez_m(int id) { return hez_mensajes[hez_idioma][id]; }

void *hez_reservar(int64_t tam) {
    if (tam <= 0) tam = 1;
    void *p = malloc((size_t)tam);
    if (!p) hez_detener_c(hez_m(HEZ_M_MEMORIA), "");
    return p;
}

int64_t hez_bytes_seguros(int64_t n, int64_t tam) {
    if (n < 0 || tam < 0 || (tam > 0 && n > INT64_MAX / tam)) hez_detener_c(hez_m(HEZ_M_MEMORIA), "");
    return n * tam;
}

void *hez_reservar_cero(int64_t tam) {
    if (tam <= 0) tam = 1;
    void *p = calloc(1, (size_t)tam);
    if (!p) hez_detener_c(hez_m(HEZ_M_MEMORIA), "");
    return p;
}

void hez_liberar_memoria(void *p) { free(p); }

void *hez_redimensionar(void *p, int64_t tam) {
    void *q = realloc(p, (size_t)(tam <= 0 ? 1 : tam));
    if (!q) hez_detener_c(hez_m(HEZ_M_MEMORIA), "");
    return q;
}

void hez_retener(void *objeto) {
    if (!objeto) return;
    int64_t *rc = (int64_t *)objeto;
    if (*rc != HEZ_INMORTAL) (*rc)++;
}

int32_t hez_soltar_cuenta(void *objeto) {
    if (!objeto) return 0;
    int64_t *rc = (int64_t *)objeto;
    if (*rc == HEZ_INMORTAL) return 0;
    return --(*rc) == 0;
}

int32_t hez_es_unico(void *objeto) {
    if (!objeto) return 1;
    return *(int64_t *)objeto == 1;
}

HezTexto *hez_texto_nuevo(const char *datos, int64_t largo) {
    if (largo == 0) return &hez_texto_vacio_obj;
    if (largo < 0 || largo > INT64_MAX - (int64_t)sizeof(HezTexto) - 1) hez_detener_c(hez_m(HEZ_M_MEMORIA), "");
    HezTexto *t = (HezTexto *)hez_reservar((int64_t)sizeof(HezTexto) + largo + 1);
    t->rc = 1;
    t->largo = largo;
    if (datos) memcpy(t->datos, datos, (size_t)largo);
    t->datos[largo] = 0;
    return t;
}

HezTexto *hez_texto_c(const char *c) { return hez_texto_nuevo(c, (int64_t)strlen(c)); }

void hez_texto_soltar(HezTexto *t) {
    if (hez_soltar_cuenta(t)) free(t);
}

int64_t hez_texto_largo(HezTexto *t) { return t->largo; }

const char *hez_texto_datos(HezTexto *t) { return t->datos; }

HezTexto *hez_texto_concatenar(HezTexto *a, HezTexto *b) {
    if (a->largo == 0) {
        hez_retener(b);
        return b;
    }
    if (b->largo == 0) {
        hez_retener(a);
        return a;
    }
    HezTexto *t = hez_texto_nuevo(NULL, a->largo + b->largo);
    memcpy(t->datos, a->datos, (size_t)a->largo);
    memcpy(t->datos + a->largo, b->datos, (size_t)b->largo);
    t->datos[t->largo] = 0;
    return t;
}

int32_t hez_texto_comparar(HezTexto *a, HezTexto *b) {
    int64_t n = a->largo < b->largo ? a->largo : b->largo;
    int r = memcmp(a->datos, b->datos, (size_t)n);
    if (r != 0) return r < 0 ? -1 : 1;
    if (a->largo == b->largo) return 0;
    return a->largo < b->largo ? -1 : 1;
}

int32_t hez_texto_igual(HezTexto *a, HezTexto *b) {
    if (a == b) return 1;
    return a->largo == b->largo && memcmp(a->datos, b->datos, (size_t)a->largo) == 0;
}

HezTexto *hez_texto_subtexto(HezTexto *t, int64_t desde, int64_t hasta, const char *ubicacion) {
    if (desde < 0) desde = 0;
    if (hasta > t->largo) hasta = t->largo;
    if (desde >= hasta) return &hez_texto_vacio_obj;
    if (desde == 0 && hasta == t->largo) {
        hez_retener(t);
        return t;
    }
    (void)ubicacion;
    return hez_texto_nuevo(t->datos + desde, hasta - desde);
}

uint8_t hez_texto_byte(HezTexto *t, int64_t i, const char *ubicacion) {
    if (i < 0 || i >= t->largo) {
        char m[96];
        snprintf(m, sizeof m, hez_m(HEZ_M_INDICE_BYTE), (long long)i, (long long)t->largo);
        hez_detener_c(m, ubicacion);
    }
    return (uint8_t)t->datos[i];
}

int32_t hez_texto_caracter_en(HezTexto *t, int64_t *pos) {
    const unsigned char *s = (const unsigned char *)t->datos;
    int64_t i = *pos;
    uint32_t c = s[i];
    int n = 1;
    if (c >= 0xF0 && i + 3 < t->largo + 1) {
        c = ((c & 0x07) << 18) | ((s[i + 1] & 0x3F) << 12) | ((s[i + 2] & 0x3F) << 6) | (s[i + 3] & 0x3F);
        n = 4;
    } else if (c >= 0xE0) {
        c = ((c & 0x0F) << 12) | ((s[i + 1] & 0x3F) << 6) | (s[i + 2] & 0x3F);
        n = 3;
    } else if (c >= 0xC0) {
        c = ((c & 0x1F) << 6) | (s[i + 1] & 0x3F);
        n = 2;
    }
    *pos = i + n;
    return (int32_t)c;
}

int hez_codificar_utf8(uint32_t c, char *b) {
    if (c < 0x80) {
        b[0] = (char)c;
        return 1;
    }
    if (c < 0x800) {
        b[0] = (char)(0xC0 | (c >> 6));
        b[1] = (char)(0x80 | (c & 0x3F));
        return 2;
    }
    if (c < 0x10000) {
        b[0] = (char)(0xE0 | (c >> 12));
        b[1] = (char)(0x80 | ((c >> 6) & 0x3F));
        b[2] = (char)(0x80 | (c & 0x3F));
        return 3;
    }
    b[0] = (char)(0xF0 | (c >> 18));
    b[1] = (char)(0x80 | ((c >> 12) & 0x3F));
    b[2] = (char)(0x80 | ((c >> 6) & 0x3F));
    b[3] = (char)(0x80 | (c & 0x3F));
    return 4;
}

HezTexto *hez_caracter_a_texto(int32_t c) {
    char b[4];
    int n = hez_codificar_utf8((uint32_t)c, b);
    return hez_texto_nuevo(b, n);
}

static int hez_cifras(char *destino, int64_t v, int32_t con_signo) {
    char inverso[24];
    int k = 0, n = 0;
    uint64_t u = (con_signo && v < 0) ? (uint64_t)0 - (uint64_t)v : (uint64_t)v;
    do {
        inverso[k++] = (char)('0' + u % 10);
        u /= 10;
    } while (u);
    if (con_signo && v < 0) destino[n++] = '-';
    while (k) destino[n++] = inverso[--k];
    return n;
}

HezTexto *hez_entero_a_texto(int64_t v, int32_t con_signo) {
    char b[24];
    return hez_texto_nuevo(b, hez_cifras(b, v, con_signo));
}

HezTexto *hez_texto_interpolar(int32_t n, HezTexto **textos, const int64_t *enteros, const uint8_t *clases) {
    char b[24];
    int64_t total = 0;
    for (int32_t i = 0; i < n; i++) total += clases[i] == 0 ? textos[i]->largo : hez_cifras(b, enteros[i], clases[i] == 1);
    HezTexto *t = hez_texto_nuevo(NULL, total);
    char *d = t->datos;
    for (int32_t i = 0; i < n && total > 0; i++) {
        if (clases[i] == 0) {
            memcpy(d, textos[i]->datos, (size_t)textos[i]->largo);
            d += textos[i]->largo;
        } else {
            d += hez_cifras(d, enteros[i], clases[i] == 1);
        }
    }
    return t;
}

HezTexto *hez_decimal_a_texto(double v) {
    char b[40];
    if (isnan(v)) return hez_texto_c("NaN");
    if (isinf(v)) return hez_texto_c(v > 0 ? "inf" : "-inf");
    if (v == floor(v) && fabs(v) < 1e15) {
        int n = snprintf(b, sizeof b, "%.1f", v);
        return hez_texto_nuevo(b, n);
    }
    for (int precision = 1; precision <= 17; precision++) {
        snprintf(b, sizeof b, "%.*g", precision, v);
        if (strtod(b, NULL) == v) break;
    }
    return hez_texto_c(b);
}

HezTexto *hez_logico_a_texto(int32_t v) { return hez_texto_c(v ? "true" : "false"); }

int32_t hez_texto_a_entero(HezTexto *t, int64_t *salida) {
    if (t->largo == 0) return 0;
    char *fin;
    long long v = strtoll(t->datos, &fin, 10);
    if (*fin != 0 || fin == t->datos) return 0;
    *salida = v;
    return 1;
}

int32_t hez_texto_a_decimal(HezTexto *t, double *salida) {
    if (t->largo == 0) return 0;
    char *fin;
    double v = strtod(t->datos, &fin);
    if (*fin != 0 || fin == t->datos) return 0;
    *salida = v;
    return 1;
}


HezConstructor *hez_constructor_nuevo(void) {
    HezConstructor *c = (HezConstructor *)hez_reservar(sizeof(HezConstructor));
    c->capacidad = 64;
    c->largo = 0;
    c->datos = (char *)hez_reservar(c->capacidad);
    return c;
}

void hez_constructor_bytes(HezConstructor *c, const char *datos, int64_t largo) {
    if (c->largo + largo > c->capacidad) {
        while (c->largo + largo > c->capacidad) c->capacidad *= 2;
        c->datos = (char *)hez_redimensionar(c->datos, c->capacidad);
    }
    memcpy(c->datos + c->largo, datos, (size_t)largo);
    c->largo += largo;
}

void hez_constructor_agregar(HezConstructor *c, HezTexto *t) { hez_constructor_bytes(c, t->datos, t->largo); }

void hez_constructor_c(HezConstructor *c, const char *s) { hez_constructor_bytes(c, s, (int64_t)strlen(s)); }

HezTexto *hez_constructor_terminar(HezConstructor *c) {
    HezTexto *t = hez_texto_nuevo(c->datos, c->largo);
    free(c->datos);
    free(c);
    return t;
}

int64_t hez_lista_largo(HezLista *l) { return l ? l->largo : 0; }

HezLista *hez_lista_crear(int64_t capacidad, int64_t tam, HezGlue retener, HezGlue liberar) {
    HezLista *l = (HezLista *)hez_reservar(sizeof(HezLista));
    l->rc = 1;
    l->largo = 0;
    l->capacidad = capacidad;
    l->tam = tam;
    l->retener = retener;
    l->liberar = liberar;
    l->datos = (char *)hez_reservar(hez_bytes_seguros(capacidad, tam));
    return l;
}

HezLista *hez_lista_con_capacidad(int64_t capacidad, int64_t tam, HezGlue retener, HezGlue liberar) {
    if (capacidad <= 0) return NULL;
    return hez_lista_crear(capacidad, tam, retener, liberar);
}

HezLista *hez_lista_literal(int64_t n, int64_t tam, HezGlue retener, HezGlue liberar) {
    if (n == 0) return NULL;
    HezLista *l = hez_lista_crear(n, tam, retener, liberar);
    l->largo = n;
    return l;
}

void *hez_lista_datos(HezLista *l) { return l ? l->datos : NULL; }

void hez_lista_soltar(HezLista *l) {
    if (!hez_soltar_cuenta(l)) return;
    if (l->liberar) {
        for (int64_t i = 0; i < l->largo; i++) l->liberar(l->datos + i * l->tam);
    }
    free(l->datos);
    free(l);
}

static void hez_fuera_de_rango(int64_t i, int64_t largo, const char *ubicacion) {
    char m[96];
    snprintf(m, sizeof m, hez_m(HEZ_M_INDICE), (long long)i, (long long)largo);
    hez_detener_c(m, ubicacion);
}

void *hez_lista_elemento(HezLista *l, int64_t i, int64_t tam, const char *ubicacion) {
    int64_t largo = l ? l->largo : 0;
    if (i < 0 || i >= largo) hez_fuera_de_rango(i, largo, ubicacion);
    return l->datos + i * tam;
}

void hez_lista_unica(HezLista **lugar) {
    HezLista *l = *lugar;
    if (!l || l->rc == 1) return;
    HezLista *n = hez_lista_crear(l->capacidad > 0 ? l->capacidad : 1, l->tam, l->retener, l->liberar);
    n->largo = l->largo;
    memcpy(n->datos, l->datos, (size_t)(l->largo * l->tam));
    if (l->retener) {
        for (int64_t i = 0; i < n->largo; i++) l->retener(n->datos + i * n->tam);
    }
    hez_lista_soltar(l);
    *lugar = n;
}

static void hez_lista_reservar_espacio(HezLista **lugar, int64_t extra, int64_t tam, HezGlue retener, HezGlue liberar) {
    if (!*lugar) {
        *lugar = hez_lista_crear(extra > 4 ? extra : 4, tam, retener, liberar);
        return;
    }
    hez_lista_unica(lugar);
    HezLista *l = *lugar;
    if (l->largo + extra > l->capacidad) {
        int64_t c = l->capacidad > INT64_MAX / 2 ? INT64_MAX : l->capacidad * 2;
        if (c < l->largo + extra) c = l->largo + extra;
        l->datos = (char *)hez_redimensionar(l->datos, hez_bytes_seguros(c, l->tam));
        l->capacidad = c;
    }
}

void hez_lista_agregar(HezLista **lugar, void *elemento, int64_t tam, HezGlue retener, HezGlue liberar) {
    hez_lista_reservar_espacio(lugar, 1, tam, retener, liberar);
    HezLista *l = *lugar;
    memcpy(l->datos + l->largo * tam, elemento, (size_t)tam);
    l->largo++;
}

int32_t hez_lista_quitar(HezLista **lugar, void *salida) {
    if (!*lugar || (*lugar)->largo == 0) return 0;
    hez_lista_unica(lugar);
    HezLista *l = *lugar;
    l->largo--;
    memcpy(salida, l->datos + l->largo * l->tam, (size_t)l->tam);
    return 1;
}

void hez_lista_insertar(HezLista **lugar, int64_t i, void *elemento, int64_t tam, HezGlue retener, HezGlue liberar,
                        const char *ubicacion) {
    int64_t largo = *lugar ? (*lugar)->largo : 0;
    if (i < 0 || i > largo) hez_fuera_de_rango(i, largo, ubicacion);
    hez_lista_reservar_espacio(lugar, 1, tam, retener, liberar);
    HezLista *l = *lugar;
    memmove(l->datos + (i + 1) * tam, l->datos + i * tam, (size_t)((l->largo - i) * tam));
    memcpy(l->datos + i * tam, elemento, (size_t)tam);
    l->largo++;
}

void hez_lista_eliminar(HezLista **lugar, int64_t i, void *salida, const char *ubicacion) {
    int64_t largo = *lugar ? (*lugar)->largo : 0;
    if (i < 0 || i >= largo) hez_fuera_de_rango(i, largo, ubicacion);
    hez_lista_unica(lugar);
    HezLista *l = *lugar;
    memcpy(salida, l->datos + i * l->tam, (size_t)l->tam);
    memmove(l->datos + i * l->tam, l->datos + (i + 1) * l->tam, (size_t)((l->largo - i - 1) * l->tam));
    l->largo--;
}

void hez_lista_vaciar(HezLista **lugar) {
    if (!*lugar) return;
    hez_lista_soltar(*lugar);
    *lugar = NULL;
}

int32_t hez_lista_igual(HezLista *a, HezLista *b, int32_t (*igual)(void *, void *)) {
    int64_t la = a ? a->largo : 0;
    int64_t lb = b ? b->largo : 0;
    if (la != lb) return 0;
    if (la == 0 || a == b) return 1;
    for (int64_t i = 0; i < la; i++) {
        if (!igual(a->datos + i * a->tam, b->datos + i * b->tam)) return 0;
    }
    return 1;
}

HezTexto *hez_lista_a_texto(HezLista *l, HezTexto *(*texto)(void *)) {
    HezConstructor *c = hez_constructor_nuevo();
    hez_constructor_c(c, "[");
    int64_t n = l ? l->largo : 0;
    for (int64_t i = 0; i < n; i++) {
        if (i > 0) hez_constructor_c(c, ", ");
        HezTexto *t = texto(l->datos + i * l->tam);
        hez_constructor_agregar(c, t);
        hez_texto_soltar(t);
    }
    hez_constructor_c(c, "]");
    return hez_constructor_terminar(c);
}

HezLista *hez_texto_bytes(HezTexto *t) {
    if (t->largo == 0) return NULL;
    HezLista *l = hez_lista_crear(t->largo, 1, NULL, NULL);
    memcpy(l->datos, t->datos, (size_t)t->largo);
    l->largo = t->largo;
    return l;
}

HezTexto *hez_texto_desde_bytes(HezLista *l) {
    if (!l) return &hez_texto_vacio_obj;
    return hez_texto_nuevo(l->datos, l->largo);
}

HezLista *hez_texto_caracteres(HezTexto *t) {
    if (t->largo == 0) return NULL;
    HezLista *l = hez_lista_crear(t->largo, 4, NULL, NULL);
    int64_t pos = 0;
    while (pos < t->largo) {
        int32_t c = hez_texto_caracter_en(t, &pos);
        memcpy(l->datos + l->largo * 4, &c, 4);
        l->largo++;
    }
    return l;
}

void *hez_entorno_nuevo(int64_t tam, void (*liberar)(void *)) {
    HezEntorno *e = (HezEntorno *)hez_reservar(tam);
    e->rc = 1;
    e->liberar = liberar;
    return e;
}

void hez_entorno_soltar(void *p) {
    if (!p) return;
    HezEntorno *e = (HezEntorno *)p;
    if (hez_soltar_cuenta(e)) {
        if (e->liberar) e->liberar(e);
        free(e);
    }
}

void hez_escribir(HezTexto *t, int32_t salto) {
    hez_escribir_bruto(t->datos, t->largo, 0);
    if (salto) fputc('\n', stdout);
}

int32_t hez_leer_linea(HezTexto **salida) {
    fflush(stdout);
    HezConstructor *c = hez_constructor_nuevo();
    int ch;
    int leido = 0;
    while ((ch = fgetc(stdin)) != EOF) {
        leido = 1;
        if (ch == '\n') break;
        char b = (char)ch;
        hez_constructor_bytes(c, &b, 1);
    }
    if (c->largo > 0 && c->datos[c->largo - 1] == '\r') c->largo--;
    HezTexto *t = hez_constructor_terminar(c);
    if (!leido) {
        hez_texto_soltar(t);
        return 0;
    }
    *salida = t;
    return 1;
}

void hez_retener_texto_ptr(void *p) { hez_retener(*(void **)p); }
void hez_soltar_texto_ptr(void *p) { hez_texto_soltar(*(HezTexto **)p); }

void hez_lista_agregar_texto(HezLista *l, HezTexto *t) {
    if (l->largo == l->capacidad) {
        l->capacidad = l->capacidad ? l->capacidad * 2 : 4;
        l->datos = (char *)hez_redimensionar(l->datos, l->capacidad * (int64_t)sizeof(void *));
    }
    memcpy(l->datos + l->largo * (int64_t)sizeof(void *), &t, sizeof(void *));
    l->largo++;
}

HezLista *hez_argumentos(void) {
    if (hez_argc <= 1) return NULL;
    HezLista *l = hez_lista_crear(hez_argc - 1, sizeof(void *), hez_retener_texto_ptr, hez_soltar_texto_ptr);
    for (int i = 1; i < hez_argc; i++) {
        HezTexto *t = hez_texto_c(hez_argv[i]);
        memcpy(l->datos + l->largo * sizeof(void *), &t, sizeof(void *));
        l->largo++;
    }
    return l;
}

int64_t hez_reloj_ns(void) {
#ifdef _WIN32
    LARGE_INTEGER f, c;
    QueryPerformanceFrequency(&f);
    QueryPerformanceCounter(&c);
    return (int64_t)((double)c.QuadPart * 1e9 / (double)f.QuadPart);
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (int64_t)ts.tv_sec * 1000000000LL + ts.tv_nsec;
#endif
}

void hez_salir(int32_t codigo) {
    fflush(stdout);
    exit(codigo);
}

void hez_detener_c(const char *mensaje, const char *ubicacion) {
    fflush(stdout);
    if (hez_modo_pruebas) {
        HezConstructor *c = hez_constructor_nuevo();
        hez_constructor_c(c, mensaje);
        if (ubicacion && *ubicacion) {
            hez_constructor_c(c, " (");
            hez_constructor_c(c, ubicacion);
            hez_constructor_c(c, ")");
        }
        hez_mensaje_fallo = hez_constructor_terminar(c);
        longjmp(hez_salto_prueba, 1);
    }
    fprintf(stderr, "\nerror: %s", mensaje);
    if (ubicacion && *ubicacion) fprintf(stderr, "\n  --> %s", ubicacion);
    fprintf(stderr, "\n");
    fflush(stderr);
    exit(101);
}

void hez_detener(HezTexto *mensaje, const char *ubicacion) { hez_detener_c(mensaje->datos, ubicacion); }

void hez_desbordamiento(const char *ubicacion) { hez_detener_c(hez_m(HEZ_M_DESBORDAMIENTO), ubicacion); }

void hez_division_por_cero(const char *ubicacion) { hez_detener_c(hez_m(HEZ_M_DIVISION), ubicacion); }

void hez_afirmacion(HezTexto *mensaje, const char *ubicacion) {
    if (mensaje && mensaje->largo > 0) {
        HezConstructor *c = hez_constructor_nuevo();
        hez_constructor_c(c, hez_m(HEZ_M_AFIRMACION));
        hez_constructor_c(c, ": ");
        hez_constructor_agregar(c, mensaje);
        HezTexto *t = hez_constructor_terminar(c);
        hez_detener_c(t->datos, ubicacion);
    }
    hez_detener_c(hez_m(HEZ_M_AFIRMACION), ubicacion);
}

void hez_iniciar(int argc, char **argv, int32_t idioma) {
    hez_idioma = idioma >= 0 && idioma < 6 ? idioma : 0;
    hez_argc = argc;
    hez_argv = argv;
#ifdef _WIN32
    int n = 0;
    char **utf8 = hez_argumentos_utf8(&n);
    if (utf8) {
        hez_argc = n;
        hez_argv = utf8;
    }
#endif
#ifdef _WIN32
    SetConsoleOutputCP(65001);
    SetConsoleCP(65001);
#endif
    static char bufer[1 << 16];
    setvbuf(stdout, bufer, _IOFBF, sizeof bufer);
}

int hez_aislado = 0;

static int64_t hez_limite(const char *nombre, int64_t defecto) {
    const char *v = getenv(nombre);
    if (!v || !*v) return defecto;
    int64_t n = strtoll(v, NULL, 10);
    return n > 0 ? n : defecto;
}

void hez_aislar(void) {
    hez_aislado = 1;
    int64_t memoria = hez_limite("HEZ_LIMITE_MEMORIA", 256) * 1024 * 1024;
    int64_t cpu = hez_limite("HEZ_LIMITE_CPU", 10);
#ifdef _WIN32
    HANDLE trabajo = CreateJobObjectW(NULL, NULL);
    if (trabajo) {
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION info;
        memset(&info, 0, sizeof info);
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_PROCESS_TIME |
                                                JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        info.BasicLimitInformation.ActiveProcessLimit = 1;
        info.BasicLimitInformation.PerProcessUserTimeLimit.QuadPart = cpu * 10000000LL;
        info.ProcessMemoryLimit = (SIZE_T)memoria;
        if (SetInformationJobObject(trabajo, JobObjectExtendedLimitInformation, &info, sizeof info))
            AssignProcessToJobObject(trabajo, GetCurrentProcess());
    }
#else
    struct rlimit r;
    r.rlim_cur = r.rlim_max = (rlim_t)memoria;
    setrlimit(RLIMIT_AS, &r);
    r.rlim_cur = r.rlim_max = (rlim_t)cpu;
    setrlimit(RLIMIT_CPU, &r);
    r.rlim_cur = r.rlim_max = (rlim_t)(16 * 1024 * 1024);
    setrlimit(RLIMIT_FSIZE, &r);
    r.rlim_cur = r.rlim_max = 0;
    setrlimit(RLIMIT_CORE, &r);
#endif
}

void hez_terminar(void) { fflush(stdout); }

void hez_resumen_pruebas(int32_t superadas, int32_t total) {
    fprintf(stdout, "\n");
    fprintf(stdout, hez_m(HEZ_M_RESUMEN), superadas, total);
    fprintf(stdout, "\n");
    fflush(stdout);
}

int32_t hez_ejecutar_prueba(void (*prueba)(void), const char *nombre) {
    hez_modo_pruebas = 1;
    fflush(stdout);
    if (setjmp(hez_salto_prueba) == 0) {
        prueba();
        fprintf(stdout, "  ok      %s\n", nombre);
        fflush(stdout);
        return 1;
    }
    fprintf(stdout, "  %-7s %s\n          %s\n", hez_m(HEZ_M_FALLO), nombre, hez_mensaje_fallo ? hez_mensaje_fallo->datos : "");
    fflush(stdout);
    return 0;
}
