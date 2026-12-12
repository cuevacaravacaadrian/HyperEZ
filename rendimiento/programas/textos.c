#include <stdio.h>
#include <stdlib.h>
#include <string.h>
int main(void) {
    int n = 1000000;
    char **partes = malloc(n * sizeof(char *));
    size_t total = 0;
    for (int i = 0; i < n; i++) { char b[32]; int l = snprintf(b, sizeof b, "n%d", i); partes[i] = malloc(l + 1); memcpy(partes[i], b, l + 1); total += l; }
    char *s = malloc(total + n);
    size_t p = 0;
    for (int i = 0; i < n; i++) { if (i) s[p++] = ','; size_t l = strlen(partes[i]); memcpy(s + p, partes[i], l); p += l; }
    s[p] = 0;
    size_t cuenta = 0, largo = 0, inicio = 0;
    char **trozos = malloc(n * sizeof(char *));
    for (size_t i = 0; i <= p; i++) if (i == p || s[i] == ',') { size_t l = i - inicio; trozos[cuenta] = malloc(l + 1); memcpy(trozos[cuenta], s + inicio, l); trozos[cuenta][l] = 0; largo += l; cuenta++; inicio = i + 1; }
    printf("%zu %zu %zu %s\n", p, cuenta, largo, strstr(s, "n999999") ? "true" : "false");
    return 0;
}
