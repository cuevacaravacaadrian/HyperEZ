#include <stdbool.h>
#include <stdio.h>

static bool es_primo(int n) {
    if (n < 2) return false;
    for (int d = 2; d * d <= n; d++) {
        if (n % d == 0) return false;
    }
    return true;
}

int main(void) {
    int primos[40], cuantos = 0, suma = 0;
    for (int n = 1; n <= 40; n++) {
        if (es_primo(n)) {
            primos[cuantos++] = n;
            suma += n;
        }
    }
    printf("%d primos: [", cuantos);
    for (int i = 0; i < cuantos; i++) printf("%s%d", i ? ", " : "", primos[i]);
    printf("]\nsuman %d\n", suma);
}
