#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
int main(void) {
    int64_t n = 20000000;
    unsigned char *p = malloc(n + 1);
    for (int64_t k = 0; k <= n; k++) p[k] = 1;
    p[0] = p[1] = 0;
    for (int64_t i = 2; i * i <= n; i++)
        if (p[i])
            for (int64_t j = i * i; j <= n; j += i) p[j] = 0;
    int64_t c = 0;
    for (int64_t k = 0; k <= n; k++) c += p[k];
    printf("%lld\n", (long long)c);
    free(p);
    return 0;
}
