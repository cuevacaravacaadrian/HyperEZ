#ifndef HEZ_ENTORNO_H
#define HEZ_ENTORNO_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <setjmp.h>
#include <math.h>

#ifdef _WIN32
#include <windows.h>
#include <io.h>
#include <fcntl.h>
#else
#include <time.h>
#include <unistd.h>
#include <sys/resource.h>
#endif

#define HEZ_INMORTAL INT64_MIN

typedef struct {
    int64_t rc;
    int64_t largo;
    char datos[];
} HezTexto;

typedef void (*HezGlue)(void *);

typedef struct {
    int64_t rc;
    int64_t largo;
    int64_t capacidad;
    int64_t tam;
    HezGlue retener;
    HezGlue liberar;
    char *datos;
} HezLista;

typedef struct {
    int64_t rc;
    void (*liberar)(void *);
} HezEntorno;

typedef struct {
    char *datos;
    int64_t largo;
    int64_t capacidad;
} HezConstructor;

extern HezTexto hez_texto_vacio_obj;

void *hez_reservar(int64_t tam);
void *hez_reservar_cero(int64_t tam);
void *hez_redimensionar(void *p, int64_t tam);
void hez_retener(void *objeto);
int32_t hez_soltar_cuenta(void *objeto);
int32_t hez_es_unico(void *objeto);
HezTexto *hez_texto_nuevo(const char *datos, int64_t largo);
HezTexto *hez_texto_c(const char *c);
void hez_texto_soltar(HezTexto *t);
int hez_codificar_utf8(uint32_t c, char *b);
int32_t hez_texto_caracter_en(HezTexto *t, int64_t *pos);
HezConstructor *hez_constructor_nuevo(void);
void hez_constructor_bytes(HezConstructor *c, const char *datos, int64_t largo);
void hez_constructor_agregar(HezConstructor *c, HezTexto *t);
void hez_constructor_c(HezConstructor *c, const char *s);
HezTexto *hez_constructor_terminar(HezConstructor *c);
HezLista *hez_lista_crear(int64_t capacidad, int64_t tam, HezGlue retener, HezGlue liberar);
void hez_retener_texto_ptr(void *p);
void hez_soltar_texto_ptr(void *p);
void hez_lista_agregar_texto(HezLista *l, HezTexto *t);
void hez_detener_c(const char *mensaje, const char *ubicacion);
FILE *hez_abrir_archivo(HezTexto *ruta, int32_t escribir);
extern int hez_aislado;
void hez_aislar(void);
int64_t hez_bytes_seguros(int64_t n, int64_t tam);
HezTexto *hez_texto_interpolar(int32_t n, HezTexto **textos, const int64_t *enteros, const uint8_t *clases);

void hez_perfil_iniciar(const char **nombres, int32_t cantidad, int32_t idioma);
void hez_perfil_entrar(int32_t id);
void hez_perfil_salir(int32_t id);
#ifdef _WIN32
char **hez_argumentos_utf8(int *argc);
#endif

#endif
