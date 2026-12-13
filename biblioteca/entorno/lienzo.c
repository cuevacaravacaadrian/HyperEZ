#include "entorno.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void hez_lista_unica(HezLista **lugar);

static const uint8_t HEZ_FUENTE[95][7] = {
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00}, {0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04},
    {0x0A, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00}, {0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A},
    {0x04, 0x0F, 0x14, 0x0E, 0x05, 0x1E, 0x04}, {0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03},
    {0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D}, {0x04, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00},
    {0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02}, {0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08},
    {0x00, 0x04, 0x15, 0x0E, 0x15, 0x04, 0x00}, {0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00},
    {0x00, 0x00, 0x00, 0x00, 0x0C, 0x04, 0x08}, {0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00},
    {0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C}, {0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x00},
    {0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E}, {0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E},
    {0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F}, {0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E},
    {0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02}, {0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E},
    {0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E}, {0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08},
    {0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E}, {0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C},
    {0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00}, {0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x04, 0x08},
    {0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02}, {0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00},
    {0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08}, {0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04},
    {0x0E, 0x11, 0x01, 0x0D, 0x15, 0x15, 0x0E}, {0x0E, 0x11, 0x11, 0x11, 0x1F, 0x11, 0x11},
    {0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E}, {0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E},
    {0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C}, {0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F},
    {0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10}, {0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F},
    {0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11}, {0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E},
    {0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C}, {0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11},
    {0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F}, {0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11},
    {0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11}, {0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E},
    {0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10}, {0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D},
    {0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11}, {0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E},
    {0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04}, {0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E},
    {0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04}, {0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A},
    {0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11}, {0x11, 0x11, 0x11, 0x0A, 0x04, 0x04, 0x04},
    {0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F}, {0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E},
    {0x00, 0x10, 0x08, 0x04, 0x02, 0x01, 0x00}, {0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E},
    {0x04, 0x0A, 0x11, 0x00, 0x00, 0x00, 0x00}, {0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F},
    {0x08, 0x04, 0x02, 0x00, 0x00, 0x00, 0x00}, {0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F},
    {0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1E}, {0x00, 0x00, 0x0E, 0x10, 0x10, 0x11, 0x0E},
    {0x01, 0x01, 0x0D, 0x13, 0x11, 0x11, 0x0F}, {0x00, 0x00, 0x0E, 0x11, 0x1F, 0x10, 0x0E},
    {0x06, 0x09, 0x08, 0x1C, 0x08, 0x08, 0x08}, {0x00, 0x0F, 0x11, 0x11, 0x0F, 0x01, 0x0E},
    {0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11}, {0x04, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E},
    {0x02, 0x00, 0x06, 0x02, 0x02, 0x12, 0x0C}, {0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12},
    {0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E}, {0x00, 0x00, 0x1A, 0x15, 0x15, 0x11, 0x11},
    {0x00, 0x00, 0x16, 0x19, 0x11, 0x11, 0x11}, {0x00, 0x00, 0x0E, 0x11, 0x11, 0x11, 0x0E},
    {0x00, 0x00, 0x1E, 0x11, 0x1E, 0x10, 0x10}, {0x00, 0x00, 0x0D, 0x13, 0x0F, 0x01, 0x01},
    {0x00, 0x00, 0x16, 0x19, 0x10, 0x10, 0x10}, {0x00, 0x00, 0x0E, 0x10, 0x0E, 0x01, 0x1E},
    {0x08, 0x08, 0x1C, 0x08, 0x08, 0x09, 0x06}, {0x00, 0x00, 0x11, 0x11, 0x11, 0x13, 0x0D},
    {0x00, 0x00, 0x11, 0x11, 0x11, 0x0A, 0x04}, {0x00, 0x00, 0x11, 0x11, 0x15, 0x15, 0x0A},
    {0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11}, {0x00, 0x00, 0x11, 0x11, 0x0F, 0x01, 0x0E},
    {0x00, 0x00, 0x1F, 0x02, 0x04, 0x08, 0x1F}, {0x02, 0x04, 0x04, 0x08, 0x04, 0x04, 0x02},
    {0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04}, {0x08, 0x04, 0x04, 0x02, 0x04, 0x04, 0x08},
    {0x00, 0x00, 0x08, 0x15, 0x02, 0x00, 0x00},
};

enum { HEZ_SIN_MARCA, HEZ_AGUDO, HEZ_DIERESIS, HEZ_TILDE_N };

static const uint8_t HEZ_MARCAS[4][2] = {{0x00, 0x00}, {0x02, 0x04}, {0x00, 0x0A}, {0x0D, 0x16}};

static const uint8_t HEZ_I_SIN_PUNTO[7] = {0x00, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E};
static const uint8_t HEZ_EXCLAMACION_INVERTIDA[7] = {0x04, 0x00, 0x04, 0x04, 0x04, 0x04, 0x04};
static const uint8_t HEZ_INTERROGACION_INVERTIDA[7] = {0x04, 0x00, 0x04, 0x08, 0x10, 0x11, 0x0E};

typedef struct {
    const uint8_t *filas;
    int marca;
    int mayuscula;
} HezGlifo;

static HezGlifo hez_glifo(uint32_t c) {
    HezGlifo g = {HEZ_FUENTE['?' - 32], HEZ_SIN_MARCA, 0};
    if (c >= 32 && c < 127) {
        g.filas = HEZ_FUENTE[c - 32];
        return g;
    }
    struct {
        uint32_t codigo;
        char base;
        int marca;
    } compuestos[] = {
        {0xE1, 'a', HEZ_AGUDO},   {0xE9, 'e', HEZ_AGUDO},   {0xED, 'i', HEZ_AGUDO},   {0xF3, 'o', HEZ_AGUDO},
        {0xFA, 'u', HEZ_AGUDO},   {0xFC, 'u', HEZ_DIERESIS}, {0xF1, 'n', HEZ_TILDE_N}, {0xC1, 'A', HEZ_AGUDO},
        {0xC9, 'E', HEZ_AGUDO},   {0xCD, 'I', HEZ_AGUDO},   {0xD3, 'O', HEZ_AGUDO},   {0xDA, 'U', HEZ_AGUDO},
        {0xDC, 'U', HEZ_DIERESIS}, {0xD1, 'N', HEZ_TILDE_N},
    };
    for (size_t i = 0; i < sizeof compuestos / sizeof compuestos[0]; i++) {
        if (compuestos[i].codigo == c) {
            g.filas = compuestos[i].base == 'i' ? HEZ_I_SIN_PUNTO : HEZ_FUENTE[compuestos[i].base - 32];
            g.marca = compuestos[i].marca;
            g.mayuscula = compuestos[i].base >= 'A' && compuestos[i].base <= 'Z';
            return g;
        }
    }
    if (c == 0xA1) g.filas = HEZ_EXCLAMACION_INVERTIDA;
    if (c == 0xBF) g.filas = HEZ_INTERROGACION_INVERTIDA;
    return g;
}

static uint32_t hez_siguiente_utf8(const unsigned char *s, int64_t largo, int64_t *i) {
    unsigned char b = s[*i];
    int n = b < 0x80 ? 1 : (b >> 5) == 6 ? 2 : (b >> 4) == 14 ? 3 : (b >> 3) == 30 ? 4 : 1;
    uint32_t c = n == 1 ? b : n == 2 ? (b & 0x1F) : n == 3 ? (b & 0x0F) : (b & 0x07);
    for (int k = 1; k < n && *i + k < largo; k++) c = (c << 6) | (s[*i + k] & 0x3F);
    *i += n;
    return c;
}

#define HEZ_LADO_MAXIMO 32768
#define HEZ_PIXELES_MAXIMOS (1LL << 28)

static int hez_dimensiones_validas(int64_t ancho, int64_t alto) {
    return ancho > 0 && alto > 0 && ancho <= HEZ_LADO_MAXIMO && alto <= HEZ_LADO_MAXIMO &&
           ancho * alto <= HEZ_PIXELES_MAXIMOS;
}

static uint32_t *hez_pixeles(HezLista **lugar, int64_t ancho, int64_t alto) {
    hez_lista_unica(lugar);
    HezLista *l = *lugar;
    if (!l || !hez_dimensiones_validas(ancho, alto) || l->largo < ancho * alto) return NULL;
    return (uint32_t *)l->datos;
}

static void hez_punto(uint32_t *p, int64_t ancho, int64_t alto, int64_t x, int64_t y, uint32_t color) {
    if (x < 0 || y < 0 || x >= ancho || y >= alto) return;
    uint32_t alfa = color >> 24;
    if (alfa == 0) {
        p[y * ancho + x] = color;
        return;
    }
    if (alfa == 255) return;
    uint32_t fondo = p[y * ancho + x];
    uint32_t opaco = 255 - alfa;
    uint32_t r = (((color >> 16) & 0xFF) * opaco + ((fondo >> 16) & 0xFF) * alfa) / 255;
    uint32_t g = (((color >> 8) & 0xFF) * opaco + ((fondo >> 8) & 0xFF) * alfa) / 255;
    uint32_t b = ((color & 0xFF) * opaco + (fondo & 0xFF) * alfa) / 255;
    p[y * ancho + x] = (r << 16) | (g << 8) | b;
}

static void hez_franja(uint32_t *p, int64_t ancho, int64_t alto, int64_t x0, int64_t x1, int64_t y, uint32_t color) {
    if (y < 0 || y >= alto) return;
    if (x0 < 0) x0 = 0;
    if (x1 > ancho) x1 = ancho;
    if ((color >> 24) == 0) {
        for (int64_t x = x0; x < x1; x++) p[y * ancho + x] = color;
        return;
    }
    for (int64_t x = x0; x < x1; x++) hez_punto(p, ancho, alto, x, y, color);
}

void hez_lienzo_limpiar(HezLista **lugar, int64_t ancho, int64_t alto, int64_t color) {
    uint32_t *p = hez_pixeles(lugar, ancho, alto);
    if (!p) return;
    for (int64_t i = 0; i < ancho * alto; i++) p[i] = (uint32_t)color & 0xFFFFFF;
}

void hez_lienzo_punto(HezLista **lugar, int64_t ancho, int64_t alto, int64_t x, int64_t y, int64_t color) {
    uint32_t *p = hez_pixeles(lugar, ancho, alto);
    if (p) hez_punto(p, ancho, alto, x, y, (uint32_t)color);
}

void hez_lienzo_rectangulo(HezLista **lugar, int64_t ancho, int64_t alto, int64_t x, int64_t y, int64_t w, int64_t h,
                           int64_t color) {
    uint32_t *p = hez_pixeles(lugar, ancho, alto);
    if (!p) return;
    for (int64_t f = y; f < y + h; f++) hez_franja(p, ancho, alto, x, x + w, f, (uint32_t)color);
}

void hez_lienzo_linea(HezLista **lugar, int64_t ancho, int64_t alto, int64_t x0, int64_t y0, int64_t x1, int64_t y1,
                      int64_t grosor, int64_t color) {
    uint32_t *p = hez_pixeles(lugar, ancho, alto);
    if (!p) return;
    int64_t dx = x1 > x0 ? x1 - x0 : x0 - x1;
    int64_t dy = y1 > y0 ? y0 - y1 : y1 - y0;
    int64_t sx = x0 < x1 ? 1 : -1;
    int64_t sy = y0 < y1 ? 1 : -1;
    int64_t error = dx + dy;
    int64_t medio = grosor / 2;
    for (;;) {
        for (int64_t a = -medio; a < grosor - medio; a++)
            for (int64_t b = -medio; b < grosor - medio; b++) hez_punto(p, ancho, alto, x0 + a, y0 + b, (uint32_t)color);
        if (x0 == x1 && y0 == y1) break;
        int64_t e2 = 2 * error;
        if (e2 >= dy) {
            error += dy;
            x0 += sx;
        }
        if (e2 <= dx) {
            error += dx;
            y0 += sy;
        }
    }
}

void hez_lienzo_circulo(HezLista **lugar, int64_t ancho, int64_t alto, int64_t cx, int64_t cy, int64_t radio,
                        int32_t relleno, int64_t color) {
    uint32_t *p = hez_pixeles(lugar, ancho, alto);
    if (!p || radio < 0) return;
    int64_t r2 = radio * radio + radio;
    int64_t interior = radio > 0 ? (radio - 1) * (radio - 1) + (radio - 1) : -1;
    for (int64_t y = -radio; y <= radio; y++) {
        if (relleno) {
            int64_t x = 0;
            while ((x + 1) * (x + 1) + y * y <= r2) x++;
            hez_franja(p, ancho, alto, cx - x, cx + x + 1, cy + y, (uint32_t)color);
            continue;
        }
        for (int64_t x = -radio; x <= radio; x++) {
            int64_t d = x * x + y * y;
            if (d <= r2 && d > interior) hez_punto(p, ancho, alto, cx + x, cy + y, (uint32_t)color);
        }
    }
}

static void hez_filas(uint32_t *p, int64_t ancho, int64_t alto, int64_t x, int64_t y, const uint8_t *filas, int n,
                      int64_t escala, uint32_t color) {
    for (int f = 0; f < n; f++)
        for (int c = 0; c < 5; c++)
            if (filas[f] & (0x10 >> c))
                for (int64_t a = 0; a < escala; a++)
                    hez_franja(p, ancho, alto, x + c * escala, x + (c + 1) * escala, y + f * escala + a, color);
}

int64_t hez_lienzo_texto(HezLista **lugar, int64_t ancho, int64_t alto, int64_t x, int64_t y, HezTexto *t,
                         int64_t escala, int64_t color) {
    uint32_t *p = hez_pixeles(lugar, ancho, alto);
    if (escala < 1) escala = 1;
    int64_t cx = x, maximo = 0, i = 0;
    const unsigned char *s = (const unsigned char *)t->datos;
    while (i < t->largo) {
        uint32_t c = hez_siguiente_utf8(s, t->largo, &i);
        if (c == '\n') {
            if (cx - x > maximo) maximo = cx - x;
            cx = x;
            y += 10 * escala;
            continue;
        }
        HezGlifo g = hez_glifo(c);
        if (p) {
            hez_filas(p, ancho, alto, cx, y + 2 * escala, g.filas, 7, escala, (uint32_t)color);
            if (g.marca != HEZ_SIN_MARCA) {
                int64_t arriba = g.mayuscula ? y : y + 2 * escala;
                hez_filas(p, ancho, alto, cx, arriba, HEZ_MARCAS[g.marca], 2, escala, (uint32_t)color);
            }
        }
        cx += 6 * escala;
    }
    return cx - x > maximo ? cx - x : maximo;
}

int64_t hez_lienzo_medir(HezTexto *t, int64_t escala) {
    if (escala < 1) escala = 1;
    int64_t linea = 0, maximo = 0, i = 0;
    while (i < t->largo) {
        uint32_t c = hez_siguiente_utf8((const unsigned char *)t->datos, t->largo, &i);
        if (c == '\n') {
            linea = 0;
            continue;
        }
        linea += 6 * escala;
        if (linea > maximo) maximo = linea;
    }
    return maximo;
}

void hez_lienzo_copiar(HezLista **destino, int64_t ancho, int64_t alto, HezLista *origen, int64_t ancho_o,
                       int64_t alto_o, int64_t x, int64_t y) {
    uint32_t *p = hez_pixeles(destino, ancho, alto);
    if (!p || !origen || !hez_dimensiones_validas(ancho_o, alto_o) || origen->largo < ancho_o * alto_o) return;
    const uint32_t *o = (const uint32_t *)origen->datos;
    for (int64_t f = 0; f < alto_o; f++)
        for (int64_t c = 0; c < ancho_o; c++) hez_punto(p, ancho, alto, x + c, y + f, o[f * ancho_o + c]);
}

static void hez_escribir_le(unsigned char *b, uint32_t v, int n) {
    for (int i = 0; i < n; i++) b[i] = (unsigned char)(v >> (8 * i));
}

int32_t hez_lienzo_guardar_bmp(HezTexto *ruta, HezLista *pixeles, int64_t ancho, int64_t alto) {
    if (!pixeles || !hez_dimensiones_validas(ancho, alto) || pixeles->largo < ancho * alto) return 0;
    int64_t fila = (ancho * 3 + 3) & ~3;
    unsigned char *linea = (unsigned char *)calloc((size_t)fila, 1);
    if (!linea) return 0;
    FILE *f = hez_abrir_archivo(ruta, 1);
    if (!f) {
        free(linea);
        return 0;
    }
    unsigned char cabecera[54] = {'B', 'M'};
    hez_escribir_le(cabecera + 2, (uint32_t)(54 + fila * alto), 4);
    hez_escribir_le(cabecera + 10, 54, 4);
    hez_escribir_le(cabecera + 14, 40, 4);
    hez_escribir_le(cabecera + 18, (uint32_t)ancho, 4);
    hez_escribir_le(cabecera + 22, (uint32_t)alto, 4);
    hez_escribir_le(cabecera + 26, 1, 2);
    hez_escribir_le(cabecera + 28, 24, 2);
    hez_escribir_le(cabecera + 34, (uint32_t)(fila * alto), 4);
    int bien = fwrite(cabecera, 1, 54, f) == 54;
    const uint32_t *p = (const uint32_t *)pixeles->datos;
    for (int64_t y = alto - 1; y >= 0; y--) {
        for (int64_t x = 0; x < ancho; x++) {
            uint32_t c = p[y * ancho + x];
            linea[x * 3] = (unsigned char)c;
            linea[x * 3 + 1] = (unsigned char)(c >> 8);
            linea[x * 3 + 2] = (unsigned char)(c >> 16);
        }
        bien = bien && fwrite(linea, 1, (size_t)fila, f) == (size_t)fila;
    }
    free(linea);
    return (fclose(f) == 0) && bien;
}

static uint32_t hez_leer_le(const unsigned char *b, int n) {
    uint32_t v = 0;
    for (int i = n - 1; i >= 0; i--) v = (v << 8) | b[i];
    return v;
}

int32_t hez_lienzo_leer_bmp(HezTexto *ruta, HezLista **destino, int64_t *ancho, int64_t *alto) {
    FILE *f = hez_abrir_archivo(ruta, 0);
    if (!f) return 0;
    unsigned char cabecera[54];
    int32_t bien = 0;
    if (fread(cabecera, 1, 54, f) == 54 && cabecera[0] == 'B' && cabecera[1] == 'M') {
        uint32_t datos = hez_leer_le(cabecera + 10, 4);
        int64_t w = (int32_t)hez_leer_le(cabecera + 18, 4);
        int64_t h = (int32_t)hez_leer_le(cabecera + 22, 4);
        uint32_t bits = hez_leer_le(cabecera + 28, 2);
        uint32_t compresion = hez_leer_le(cabecera + 30, 4);
        int abajo_arriba = h > 0;
        if (h < 0) h = -h;
        if (hez_dimensiones_validas(w, h) && datos >= 54 && (bits == 24 || bits == 32) &&
            (compresion == 0 || compresion == 3) && fseek(f, (long)datos, SEEK_SET) == 0) {
            int64_t bpp = bits / 8;
            int64_t fila = (w * bpp + 3) & ~3;
            unsigned char *linea = (unsigned char *)malloc((size_t)fila);
            hez_lista_unica(destino);
            HezLista *l = *destino;
            if (!linea) {
                bien = 0;
            } else if (l && l->largo >= w * h) {
                uint32_t *p = (uint32_t *)l->datos;
                bien = 1;
                for (int64_t y = 0; y < h && bien; y++) {
                    if (fread(linea, 1, (size_t)fila, f) != (size_t)fila) {
                        bien = 0;
                        break;
                    }
                    int64_t destino_y = abajo_arriba ? h - 1 - y : y;
                    for (int64_t x = 0; x < w; x++) {
                        unsigned char *q = linea + x * bpp;
                        p[destino_y * w + x] = ((uint32_t)q[2] << 16) | ((uint32_t)q[1] << 8) | q[0];
                    }
                }
            } else {
                *ancho = w;
                *alto = h;
                bien = 2;
            }
            free(linea);
            if (bien == 1) {
                *ancho = w;
                *alto = h;
            }
        }
    }
    fclose(f);
    return bien;
}
