#include "entorno.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef _WIN32
#include <windows.h>
#else
#include <time.h>
#endif

typedef struct {
    int32_t id;
    uint64_t inicio;
    uint64_t hijos;
} HezMarco;

static const char **perfil_nombres = NULL;
static int32_t perfil_cantidad = 0;
static int32_t perfil_idioma = 0;
static uint64_t *perfil_llamadas = NULL;
static uint64_t *perfil_propio = NULL;
static uint64_t *perfil_total = NULL;
static int32_t *perfil_activas = NULL;
static HezMarco *perfil_pila = NULL;
static size_t perfil_altura = 0;
static size_t perfil_capacidad = 0;
static uint64_t perfil_comienzo = 0;

static uint64_t perfil_ahora(void) {
#ifdef _WIN32
    static LARGE_INTEGER frecuencia;
    LARGE_INTEGER t;
    if (frecuencia.QuadPart == 0) QueryPerformanceFrequency(&frecuencia);
    QueryPerformanceCounter(&t);
    return (uint64_t)((double)t.QuadPart * 1e9 / (double)frecuencia.QuadPart);
#else
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (uint64_t)t.tv_sec * 1000000000ull + (uint64_t)t.tv_nsec;
#endif
}

static int perfil_comparar(const void *a, const void *b) {
    int32_t x = *(const int32_t *)a, y = *(const int32_t *)b;
    if (perfil_propio[x] != perfil_propio[y]) return perfil_propio[x] < perfil_propio[y] ? 1 : -1;
    return x - y;
}

static void perfil_informe(void) {
    uint64_t fin = perfil_ahora();
    while (perfil_altura > 0) hez_perfil_salir(perfil_pila[perfil_altura - 1].id);
    double total = (double)(fin - perfil_comienzo);
    if (total <= 0) total = 1;
    int32_t *orden = malloc(sizeof(int32_t) * (size_t)(perfil_cantidad > 0 ? perfil_cantidad : 1));
    if (!orden) return;
    int32_t n = 0;
    for (int32_t i = 0; i < perfil_cantidad; i++)
        if (perfil_llamadas[i] > 0) orden[n++] = i;
    qsort(orden, (size_t)n, sizeof(int32_t), perfil_comparar);
    fflush(stdout);
    const char *titulo = perfil_idioma == 1 ? "perfil: %.3f ms en total\n" : "profile: %.3f ms total\n";
    const char *cabecera = "%8s %12s %12s %12s  %s\n";
    fprintf(stderr, titulo, total / 1e6);
    if (perfil_idioma == 1)
        fprintf(stderr, cabecera, "% propio", "llamadas", "propio ms", "total ms", "función");
    else
        fprintf(stderr, cabecera, "% self", "calls", "self ms", "total ms", "function");
    for (int32_t k = 0; k < n; k++) {
        int32_t i = orden[k];
        fprintf(stderr, "%7.2f%% %12llu %12.3f %12.3f  %s\n", 100.0 * (double)perfil_propio[i] / total,
                (unsigned long long)perfil_llamadas[i], (double)perfil_propio[i] / 1e6,
                (double)perfil_total[i] / 1e6, perfil_nombres[i]);
    }
    free(orden);
}

void hez_perfil_iniciar(const char **nombres, int32_t cantidad, int32_t idioma) {
    perfil_nombres = nombres;
    perfil_cantidad = cantidad;
    perfil_idioma = idioma;
    size_t n = (size_t)(cantidad > 0 ? cantidad : 1);
    perfil_llamadas = calloc(n, sizeof(uint64_t));
    perfil_propio = calloc(n, sizeof(uint64_t));
    perfil_total = calloc(n, sizeof(uint64_t));
    perfil_activas = calloc(n, sizeof(int32_t));
    if (!perfil_llamadas || !perfil_propio || !perfil_total || !perfil_activas) {
        perfil_cantidad = 0;
        return;
    }
    perfil_comienzo = perfil_ahora();
    atexit(perfil_informe);
}

void hez_perfil_entrar(int32_t id) {
    if (id < 0 || id >= perfil_cantidad) return;
    if (perfil_altura == perfil_capacidad) {
        size_t nueva = perfil_capacidad ? perfil_capacidad * 2 : 256;
        HezMarco *p = realloc(perfil_pila, nueva * sizeof(HezMarco));
        if (!p) return;
        perfil_pila = p;
        perfil_capacidad = nueva;
    }
    perfil_llamadas[id]++;
    perfil_activas[id]++;
    perfil_pila[perfil_altura++] = (HezMarco){id, perfil_ahora(), 0};
}

void hez_perfil_salir(int32_t id) {
    if (perfil_altura == 0 || perfil_pila[perfil_altura - 1].id != id) return;
    HezMarco m = perfil_pila[--perfil_altura];
    uint64_t transcurrido = perfil_ahora() - m.inicio;
    perfil_propio[id] += transcurrido > m.hijos ? transcurrido - m.hijos : 0;
    if (--perfil_activas[id] == 0) perfil_total[id] += transcurrido;
    if (perfil_altura > 0) perfil_pila[perfil_altura - 1].hijos += transcurrido;
}
