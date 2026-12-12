#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
typedef struct { int64_t k, v; int usado; } E;
static uint64_t mez(uint64_t z) { z += 0x9e3779b97f4a7c15ULL; z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL; z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL; return z ^ (z >> 31); }
static E *t; static int64_t cap = 8, cnt = 0;
static void poner(int64_t k, int64_t v);
static void crecer(void) {
    E *viejo = t; int64_t vc = cap; cap *= 2; t = calloc(cap, sizeof(E)); cnt = 0;
    for (int64_t i = 0; i < vc; i++) if (viejo[i].usado) poner(viejo[i].k, viejo[i].v);
    free(viejo);
}
static void poner(int64_t k, int64_t v) {
    if ((cnt + 1) * 4 > cap * 3) crecer();
    int64_t i = mez(k) & (cap - 1);
    while (t[i].usado && t[i].k != k) i = (i + 1) & (cap - 1);
    if (!t[i].usado) { cnt++; t[i].usado = 1; t[i].k = k; }
    t[i].v = v;
}
static int obtener(int64_t k, int64_t *v) {
    int64_t i = mez(k) & (cap - 1);
    while (t[i].usado) { if (t[i].k == k) { *v = t[i].v; return 1; } i = (i + 1) & (cap - 1); }
    return 0;
}
int main(void) {
    t = calloc(cap, sizeof(E));
    int64_t n = 2000000, total = 0, v;
    for (int64_t i = 0; i < n; i++) poner(i * 7919 % n, i);
    for (int64_t i = 0; i < n; i++) if (obtener(i, &v)) total += v;
    printf("%lld %lld\n", (long long)cnt, (long long)total);
    return 0;
}
