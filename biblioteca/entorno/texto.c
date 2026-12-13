#include "entorno.h"

int64_t hez_hash_mezclar(int64_t x) {
    uint64_t z = (uint64_t)x + 0x9e3779b97f4a7c15ULL;
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
    return (int64_t)(z ^ (z >> 31));
}

int64_t hez_hash_combinar(int64_t a, int64_t b) {
    uint64_t h = (uint64_t)a;
    h ^= (uint64_t)b + 0x9e3779b97f4a7c15ULL + (h << 6) + (h >> 2);
    return hez_hash_mezclar((int64_t)h);
}

int64_t hez_texto_hash(HezTexto *t) {
    uint64_t h = 0xcbf29ce484222325ULL;
    for (int64_t i = 0; i < t->largo; i++) {
        h ^= (uint8_t)t->datos[i];
        h *= 0x100000001b3ULL;
    }
    return hez_hash_mezclar((int64_t)h);
}

int64_t hez_lista_hash(HezLista *l, int64_t (*hash)(void *)) {
    int64_t h = hez_hash_mezclar(l ? l->largo : 0);
    if (!l) return h;
    for (int64_t i = 0; i < l->largo; i++) h = hez_hash_combinar(h, hash(l->datos + i * l->tam));
    return h;
}

static int64_t hez_buscar_desde(HezTexto *t, const char *p, int64_t n, int64_t desde) {
    if (desde < 0) desde = 0;
    if (n == 0) return desde <= t->largo ? desde : -1;
    if (n > t->largo) return -1;
    const char *datos = t->datos;
    for (int64_t i = desde; i + n <= t->largo; i++) {
        const char *q = memchr(datos + i, p[0], (size_t)(t->largo - n - i + 1));
        if (!q) return -1;
        i = q - datos;
        if (memcmp(q, p, (size_t)n) == 0) return i;
    }
    return -1;
}

int64_t hez_texto_buscar(HezTexto *t, HezTexto *p, int64_t desde) { return hez_buscar_desde(t, p->datos, p->largo, desde); }

int64_t hez_texto_buscar_ultimo(HezTexto *t, HezTexto *p) {
    if (p->largo > t->largo) return -1;
    for (int64_t i = t->largo - p->largo; i >= 0; i--) {
        if (memcmp(t->datos + i, p->datos, (size_t)p->largo) == 0) return i;
    }
    return -1;
}

int32_t hez_texto_empieza(HezTexto *t, HezTexto *p) {
    return p->largo <= t->largo && memcmp(t->datos, p->datos, (size_t)p->largo) == 0;
}

int32_t hez_texto_termina(HezTexto *t, HezTexto *p) {
    return p->largo <= t->largo && memcmp(t->datos + t->largo - p->largo, p->datos, (size_t)p->largo) == 0;
}

HezTexto *hez_texto_reemplazar(HezTexto *t, HezTexto *de, HezTexto *a) {
    if (de->largo == 0 || t->largo == 0) {
        hez_retener(t);
        return t;
    }
    int64_t i = hez_texto_buscar(t, de, 0);
    if (i < 0) {
        hez_retener(t);
        return t;
    }
    HezConstructor *c = hez_constructor_nuevo();
    int64_t previo = 0;
    while (i >= 0) {
        hez_constructor_bytes(c, t->datos + previo, i - previo);
        hez_constructor_agregar(c, a);
        previo = i + de->largo;
        i = hez_texto_buscar(t, de, previo);
    }
    hez_constructor_bytes(c, t->datos + previo, t->largo - previo);
    return hez_constructor_terminar(c);
}

static HezLista *hez_lista_textos(void) { return hez_lista_crear(4, sizeof(void *), hez_retener_texto_ptr, hez_soltar_texto_ptr); }

HezLista *hez_texto_dividir(HezTexto *t, HezTexto *sep) {
    HezLista *l = hez_lista_textos();
    if (sep->largo == 0) {
        int64_t pos = 0;
        while (pos < t->largo) {
            int64_t inicio = pos;
            hez_texto_caracter_en(t, &pos);
            hez_lista_agregar_texto(l, hez_texto_nuevo(t->datos + inicio, pos - inicio));
        }
        return l;
    }
    int64_t previo = 0;
    int64_t i = hez_texto_buscar(t, sep, 0);
    while (i >= 0) {
        hez_lista_agregar_texto(l, hez_texto_nuevo(t->datos + previo, i - previo));
        previo = i + sep->largo;
        i = hez_texto_buscar(t, sep, previo);
    }
    hez_lista_agregar_texto(l, hez_texto_nuevo(t->datos + previo, t->largo - previo));
    return l;
}

static int hez_es_espacio(unsigned char c) { return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\v' || c == '\f'; }

HezLista *hez_texto_palabras(HezTexto *t) {
    HezLista *l = hez_lista_textos();
    int64_t i = 0;
    while (i < t->largo) {
        while (i < t->largo && hez_es_espacio((unsigned char)t->datos[i])) i++;
        int64_t inicio = i;
        while (i < t->largo && !hez_es_espacio((unsigned char)t->datos[i])) i++;
        if (i > inicio) hez_lista_agregar_texto(l, hez_texto_nuevo(t->datos + inicio, i - inicio));
    }
    return l;
}

HezLista *hez_texto_lineas(HezTexto *t) {
    HezLista *l = hez_lista_textos();
    int64_t inicio = 0;
    for (int64_t i = 0; i < t->largo; i++) {
        if (t->datos[i] == '\n') {
            int64_t fin = i > inicio && t->datos[i - 1] == '\r' ? i - 1 : i;
            hez_lista_agregar_texto(l, hez_texto_nuevo(t->datos + inicio, fin - inicio));
            inicio = i + 1;
        }
    }
    if (inicio < t->largo) {
        int64_t fin = t->datos[t->largo - 1] == '\r' ? t->largo - 1 : t->largo;
        hez_lista_agregar_texto(l, hez_texto_nuevo(t->datos + inicio, fin - inicio));
    }
    return l;
}

HezTexto *hez_texto_recortar(HezTexto *t, int32_t modo) {
    int64_t inicio = 0;
    int64_t fin = t->largo;
    if (modo != 2)
        while (inicio < fin && hez_es_espacio((unsigned char)t->datos[inicio])) inicio++;
    if (modo != 1)
        while (fin > inicio && hez_es_espacio((unsigned char)t->datos[fin - 1])) fin--;
    if (inicio == 0 && fin == t->largo) {
        hez_retener(t);
        return t;
    }
    return hez_texto_nuevo(t->datos + inicio, fin - inicio);
}

static uint32_t hez_cambiar_caso(uint32_t c, int mayusculas) {
    if (mayusculas) {
        if (c >= 'a' && c <= 'z') return c - 32;
        if ((c >= 0xE0 && c <= 0xFE && c != 0xF7)) return c - 32;
        if (c >= 0x100 && c <= 0x17F && (c & 1) && c != 0x131 && c != 0x138 && c != 0x149 && c != 0x17F) {
            if ((c >= 0x139 && c <= 0x148) || (c >= 0x179 && c <= 0x17E)) return c;
            return c - 1;
        }
        if (((c >= 0x139 && c <= 0x148) || (c >= 0x179 && c <= 0x17E)) && !(c & 1)) return c - 1;
        if (c >= 0x3B1 && c <= 0x3C9 && c != 0x3C2) return c - 32;
        if (c >= 0x430 && c <= 0x44F) return c - 32;
        if (c >= 0x450 && c <= 0x45F) return c - 80;
    } else {
        if (c >= 'A' && c <= 'Z') return c + 32;
        if ((c >= 0xC0 && c <= 0xDE && c != 0xD7)) return c + 32;
        if (c >= 0x100 && c <= 0x17F && !(c & 1) && c != 0x130 && c != 0x138) {
            if ((c >= 0x139 && c <= 0x148) || (c >= 0x179 && c <= 0x17E)) return c;
            return c + 1;
        }
        if (((c >= 0x139 && c <= 0x148) || (c >= 0x179 && c <= 0x17E)) && (c & 1)) return c + 1;
        if (c >= 0x391 && c <= 0x3A9 && c != 0x3A2) return c + 32;
        if (c >= 0x410 && c <= 0x42F) return c + 32;
        if (c >= 0x400 && c <= 0x40F) return c + 80;
    }
    return c;
}

HezTexto *hez_texto_caso(HezTexto *t, int32_t mayusculas) {
    HezConstructor *c = hez_constructor_nuevo();
    int64_t pos = 0;
    char b[4];
    while (pos < t->largo) {
        uint32_t ch = (uint32_t)hez_texto_caracter_en(t, &pos);
        int n = hez_codificar_utf8(hez_cambiar_caso(ch, mayusculas), b);
        hez_constructor_bytes(c, b, n);
    }
    return hez_constructor_terminar(c);
}

int32_t hez_caracter_caso(int32_t c, int32_t mayusculas) { return (int32_t)hez_cambiar_caso((uint32_t)c, mayusculas); }

HezTexto *hez_texto_repetir(HezTexto *t, int64_t n) {
    if (n <= 0 || t->largo == 0) return &hez_texto_vacio_obj;
    HezTexto *r = hez_texto_nuevo(NULL, hez_bytes_seguros(t->largo, n));
    for (int64_t i = 0; i < n; i++) memcpy(r->datos + i * t->largo, t->datos, (size_t)t->largo);
    return r;
}

HezTexto *hez_texto_unir(HezLista *partes, HezTexto *sep) {
    if (!partes || partes->largo == 0) return &hez_texto_vacio_obj;
    int64_t total = sep->largo * (partes->largo - 1);
    HezTexto **p = (HezTexto **)partes->datos;
    for (int64_t i = 0; i < partes->largo; i++) total += p[i]->largo;
    HezTexto *r = hez_texto_nuevo(NULL, total);
    if (total == 0) return r;
    char *d = r->datos;
    for (int64_t i = 0; i < partes->largo; i++) {
        if (i > 0) {
            memcpy(d, sep->datos, (size_t)sep->largo);
            d += sep->largo;
        }
        memcpy(d, p[i]->datos, (size_t)p[i]->largo);
        d += p[i]->largo;
    }
    return r;
}

int64_t hez_texto_contar_caracteres(HezTexto *t) {
    int64_t n = 0;
    for (int64_t i = 0; i < t->largo; i++) n += ((unsigned char)t->datos[i] & 0xC0) != 0x80;
    return n;
}

int64_t hez_texto_contar(HezTexto *t, HezTexto *p) {
    if (p->largo == 0) return 0;
    int64_t n = 0;
    int64_t i = hez_texto_buscar(t, p, 0);
    while (i >= 0) {
        n++;
        i = hez_texto_buscar(t, p, i + p->largo);
    }
    return n;
}

HezTexto *hez_texto_invertir(HezTexto *t) {
    HezTexto *r = hez_texto_nuevo(NULL, t->largo);
    if (t->largo == 0) return r;
    int64_t pos = 0;
    int64_t destino = t->largo;
    while (pos < t->largo) {
        int64_t inicio = pos;
        hez_texto_caracter_en(t, &pos);
        destino -= pos - inicio;
        memcpy(r->datos + destino, t->datos + inicio, (size_t)(pos - inicio));
    }
    return r;
}

HezTexto *hez_decimal_a_texto_precision(double v, int64_t decimales) {
    char b[64];
    if (decimales < 0) decimales = 0;
    if (decimales > 30) decimales = 30;
    snprintf(b, sizeof b, "%.*f", (int)decimales, v);
    return hez_texto_c(b);
}

HezTexto *hez_entero_a_texto_base(int64_t v, int64_t base) {
    if (base < 2 || base > 36) base = 10;
    char b[72];
    int i = 71;
    b[i] = 0;
    uint64_t u = v < 0 ? (uint64_t)0 - (uint64_t)v : (uint64_t)v;
    do {
        b[--i] = "0123456789abcdefghijklmnopqrstuvwxyz"[u % (uint64_t)base];
        u /= (uint64_t)base;
    } while (u);
    if (v < 0) b[--i] = '-';
    return hez_texto_c(b + i);
}

int32_t hez_caracter_es(int32_t c, int32_t clase) {
    switch (clase) {
    case 0: return c >= '0' && c <= '9';
    case 1: return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= 0xC0 && c <= 0x24F && c != 0xD7 && c != 0xF7) ||
                   (c >= 0x370 && c <= 0x3FF) || (c >= 0x400 && c <= 0x4FF);
    case 2: return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\v' || c == '\f' || c == 0xA0;
    case 3: return hez_cambiar_caso((uint32_t)c, 0) != (uint32_t)c;
    case 4: return hez_cambiar_caso((uint32_t)c, 1) != (uint32_t)c;
    default: return 0;
    }
}
