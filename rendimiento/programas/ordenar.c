#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
static int cmp(const void *a, const void *b) { int64_t x = *(const int64_t *)a, y = *(const int64_t *)b; return (x > y) - (x < y); }
int main(void) {
    int n = 2000000; uint64_t s = 1;
    int64_t *xs = malloc(n * sizeof(int64_t));
    for (int i = 0; i < n; i++) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; xs[i] = (int64_t)(s % 1000000001ULL); }
    qsort(xs, n, sizeof(int64_t), cmp);
    int ok = 1;
    for (int i = 1; i < n; i++) if (xs[i - 1] > xs[i]) ok = 0;
    printf("%s %s\n", ok ? "true" : "false", xs[0] <= xs[1000000] ? "true" : "false");
    return 0;
}
