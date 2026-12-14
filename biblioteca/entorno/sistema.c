#include "entorno.h"
#include <errno.h>
#include <sys/stat.h>

#ifdef _WIN32
#include <direct.h>
#include <shellapi.h>
#else
#include <dirent.h>
#include <sys/time.h>
#include <sys/wait.h>
#endif

enum { HEZ_ES_BIEN, HEZ_ES_NO_EXISTE, HEZ_ES_PERMISO, HEZ_ES_YA_EXISTE, HEZ_ES_OTRO };

static void hez_poner_texto(HezTexto **lugar, HezTexto *t) {
    hez_texto_soltar(*lugar);
    *lugar = t;
}

static int32_t hez_error_de(int e, HezTexto **error) {
    switch (e) {
    case ENOENT:
    case ENOTDIR: return HEZ_ES_NO_EXISTE;
    case EACCES:
    case EPERM: return HEZ_ES_PERMISO;
    case EEXIST: return HEZ_ES_YA_EXISTE;
    default:
        if (error) hez_poner_texto(error, hez_texto_c(strerror(e)));
        return HEZ_ES_OTRO;
    }
}

#ifdef _WIN32
static wchar_t *hez_ancho(HezTexto *t) {
    int n = MultiByteToWideChar(CP_UTF8, 0, t->datos, (int)t->largo, NULL, 0);
    wchar_t *w = (wchar_t *)hez_reservar((int64_t)(n + 1) * (int64_t)sizeof(wchar_t));
    MultiByteToWideChar(CP_UTF8, 0, t->datos, (int)t->largo, w, n);
    w[n] = 0;
    return w;
}

static HezTexto *hez_desde_ancho(const wchar_t *w) {
    int n = WideCharToMultiByte(CP_UTF8, 0, w, -1, NULL, 0, NULL, NULL);
    if (n <= 1) return &hez_texto_vacio_obj;
    HezTexto *t = hez_texto_nuevo(NULL, n - 1);
    WideCharToMultiByte(CP_UTF8, 0, w, -1, t->datos, n, NULL, NULL);
    return t;
}

static FILE *hez_abrir(HezTexto *ruta, const wchar_t *modo) {
    wchar_t *w = hez_ancho(ruta);
    FILE *f = _wfopen(w, modo);
    free(w);
    return f;
}

static int hez_estado(HezTexto *ruta, struct _stat64 *st) {
    wchar_t *w = hez_ancho(ruta);
    int r = _wstat64(w, st);
    free(w);
    return r;
}
#else
static FILE *hez_abrir(HezTexto *ruta, const char *modo) { return fopen(ruta->datos, modo); }

static int hez_estado(HezTexto *ruta, struct stat *st) { return stat(ruta->datos, st); }
#endif

static int hez_archivos_aislados = 0;

static int hez_nombre_aislado(HezTexto *ruta) {
    if (ruta->largo > 64 || ruta->datos[0] == '.') return 0;
    for (int64_t i = 0; i < ruta->largo; i++) {
        char c = ruta->datos[i];
        if (!((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_' || c == '-' || c == '.'))
            return 0;
    }
    return 1;
}

FILE *hez_abrir_archivo(HezTexto *ruta, int32_t escribir) {
    if (ruta->largo == 0) {
        errno = ENOENT;
        return NULL;
    }
    if (hez_aislado && (!hez_nombre_aislado(ruta) || (escribir && ++hez_archivos_aislados > 8))) {
        errno = EACCES;
        return NULL;
    }
#ifdef _WIN32
    return hez_abrir(ruta, escribir ? L"wb" : L"rb");
#else
    return hez_abrir(ruta, escribir ? "wb" : "rb");
#endif
}

int32_t hez_archivo_leer(HezTexto *ruta, HezTexto **salida) {
    if (ruta->largo == 0) return hez_error_de(ENOENT, salida);
#ifdef _WIN32
    FILE *f = hez_abrir(ruta, L"rb");
#else
    FILE *f = hez_abrir(ruta, "rb");
#endif
    if (!f) return hez_error_de(errno, salida);
    HezConstructor *c = hez_constructor_nuevo();
    char b[65536];
    size_t n;
    while ((n = fread(b, 1, sizeof b, f)) > 0) hez_constructor_bytes(c, b, (int64_t)n);
    int fallo = ferror(f);
    fclose(f);
    HezTexto *t = hez_constructor_terminar(c);
    if (fallo) {
        hez_texto_soltar(t);
        return hez_error_de(EIO, salida);
    }
    hez_poner_texto(salida, t);
    return HEZ_ES_BIEN;
}

int32_t hez_archivo_escribir(HezTexto *ruta, HezTexto *datos, int32_t agregar, HezTexto **error) {
#ifdef _WIN32
    FILE *f = hez_abrir(ruta, agregar ? L"ab" : L"wb");
#else
    FILE *f = hez_abrir(ruta, agregar ? "ab" : "wb");
#endif
    if (!f) return hez_error_de(errno, error);
    size_t n = fwrite(datos->datos, 1, (size_t)datos->largo, f);
    int e = errno;
    if (fclose(f) != 0 || n != (size_t)datos->largo) return hez_error_de(e ? e : EIO, error);
    return HEZ_ES_BIEN;
}

int32_t hez_archivo_tipo(HezTexto *ruta) {
#ifdef _WIN32
    struct _stat64 st;
#else
    struct stat st;
#endif
    if (hez_estado(ruta, &st) != 0) return 0;
    return (st.st_mode & S_IFMT) == S_IFDIR ? 2 : 1;
}

int64_t hez_archivo_tamano(HezTexto *ruta) {
#ifdef _WIN32
    struct _stat64 st;
#else
    struct stat st;
#endif
    if (hez_estado(ruta, &st) != 0) return -1;
    return (int64_t)st.st_size;
}

int32_t hez_archivo_eliminar(HezTexto *ruta, HezTexto **error) {
    int carpeta = hez_archivo_tipo(ruta) == 2;
#ifdef _WIN32
    wchar_t *w = hez_ancho(ruta);
    int r = carpeta ? _wrmdir(w) : _wremove(w);
    free(w);
#else
    int r = carpeta ? rmdir(ruta->datos) : remove(ruta->datos);
#endif
    return r == 0 ? HEZ_ES_BIEN : hez_error_de(errno, error);
}

int32_t hez_archivo_renombrar(HezTexto *de, HezTexto *a, HezTexto **error) {
#ifdef _WIN32
    wchar_t *wd = hez_ancho(de);
    wchar_t *wa = hez_ancho(a);
    int r = MoveFileExW(wd, wa, MOVEFILE_REPLACE_EXISTING | MOVEFILE_COPY_ALLOWED) ? 0 : -1;
    free(wd);
    free(wa);
    if (r != 0) return hez_error_de(EACCES, error);
    return HEZ_ES_BIEN;
#else
    return rename(de->datos, a->datos) == 0 ? HEZ_ES_BIEN : hez_error_de(errno, error);
#endif
}

static int hez_crear_una(const char *ruta, int64_t largo) {
    HezTexto *t = hez_texto_nuevo(ruta, largo);
#ifdef _WIN32
    wchar_t *w = hez_ancho(t);
    int r = _wmkdir(w);
    free(w);
#else
    int r = mkdir(t->datos, 0777);
#endif
    hez_texto_soltar(t);
    return r == 0 || errno == EEXIST ? 0 : errno;
}

int32_t hez_carpeta_crear(HezTexto *ruta, HezTexto **error) {
    for (int64_t i = 1; i <= ruta->largo; i++) {
        if (i == ruta->largo || ruta->datos[i] == '/' || ruta->datos[i] == '\\') {
            if (i >= 2 && ruta->datos[i - 1] == ':') continue;
            int e = hez_crear_una(ruta->datos, i);
            if (e) return hez_error_de(e, error);
        }
    }
    return HEZ_ES_BIEN;
}

int32_t hez_carpeta_listar(HezTexto *ruta, HezLista **salida, HezTexto **error) {
    HezLista *l = hez_lista_crear(8, sizeof(void *), hez_retener_texto_ptr, hez_soltar_texto_ptr);
#ifdef _WIN32
    HezConstructor *c = hez_constructor_nuevo();
    hez_constructor_agregar(c, ruta);
    hez_constructor_c(c, "\\*");
    HezTexto *patron = hez_constructor_terminar(c);
    wchar_t *w = hez_ancho(patron);
    hez_texto_soltar(patron);
    WIN32_FIND_DATAW d;
    HANDLE h = FindFirstFileW(w, &d);
    free(w);
    if (h == INVALID_HANDLE_VALUE) {
        free(l->datos);
        free(l);
        return hez_error_de(ENOENT, error);
    }
    do {
        if (wcscmp(d.cFileName, L".") != 0 && wcscmp(d.cFileName, L"..") != 0)
            hez_lista_agregar_texto(l, hez_desde_ancho(d.cFileName));
    } while (FindNextFileW(h, &d));
    FindClose(h);
#else
    DIR *dir = opendir(ruta->datos);
    if (!dir) {
        int e = errno;
        free(l->datos);
        free(l);
        return hez_error_de(e, error);
    }
    struct dirent *d;
    while ((d = readdir(dir)) != NULL) {
        if (strcmp(d->d_name, ".") != 0 && strcmp(d->d_name, "..") != 0) hez_lista_agregar_texto(l, hez_texto_c(d->d_name));
    }
    closedir(dir);
#endif
    if (*salida) {
        HezLista *viejo = *salida;
        if (hez_soltar_cuenta(viejo)) {
            for (int64_t i = 0; i < viejo->largo; i++) hez_texto_soltar(((HezTexto **)viejo->datos)[i]);
            free(viejo->datos);
            free(viejo);
        }
    }
    *salida = l;
    return HEZ_ES_BIEN;
}

int32_t hez_variable_entorno(HezTexto *nombre, HezTexto **salida) {
#ifdef _WIN32
    wchar_t *w = hez_ancho(nombre);
    DWORD n = GetEnvironmentVariableW(w, NULL, 0);
    if (n == 0) {
        free(w);
        return 0;
    }
    wchar_t *v = (wchar_t *)hez_reservar((int64_t)n * (int64_t)sizeof(wchar_t));
    GetEnvironmentVariableW(w, v, n);
    free(w);
    hez_poner_texto(salida, hez_desde_ancho(v));
    free(v);
    return 1;
#else
    const char *v = getenv(nombre->datos);
    if (!v) return 0;
    hez_poner_texto(salida, hez_texto_c(v));
    return 1;
#endif
}

int32_t hez_ejecutar_orden(HezTexto *orden) {
    fflush(stdout);
#ifdef _WIN32
    wchar_t *w = hez_ancho(orden);
    int r = _wsystem(w);
    free(w);
    return r;
#else
    int r = system(orden->datos);
    if (r == -1) return -1;
    return WIFEXITED(r) ? WEXITSTATUS(r) : 128 + WTERMSIG(r);
#endif
}

void hez_dormir_ms(int64_t ms) {
    if (ms <= 0) return;
    fflush(stdout);
#ifdef _WIN32
    Sleep((DWORD)ms);
#else
    struct timespec ts = {(time_t)(ms / 1000), (long)(ms % 1000) * 1000000L};
    nanosleep(&ts, NULL);
#endif
}

int64_t hez_tiempo_unix_ms(void) {
#ifdef _WIN32
    FILETIME ft;
    GetSystemTimeAsFileTime(&ft);
    uint64_t t = ((uint64_t)ft.dwHighDateTime << 32) | ft.dwLowDateTime;
    return (int64_t)((t - 116444736000000000ULL) / 10000ULL);
#else
    struct timeval tv;
    gettimeofday(&tv, NULL);
    return (int64_t)tv.tv_sec * 1000 + tv.tv_usec / 1000;
#endif
}

HezTexto *hez_carpeta_actual(void) {
#ifdef _WIN32
    DWORD n = GetCurrentDirectoryW(0, NULL);
    wchar_t *w = (wchar_t *)hez_reservar((int64_t)(n + 1) * (int64_t)sizeof(wchar_t));
    GetCurrentDirectoryW(n + 1, w);
    HezTexto *t = hez_desde_ancho(w);
    free(w);
    return t;
#else
    char b[4096];
    if (!getcwd(b, sizeof b)) return &hez_texto_vacio_obj;
    return hez_texto_c(b);
#endif
}

int64_t hez_semilla(void) {
    static int64_t contador = 0;
    int64_t x = hez_tiempo_unix_ms() ^ (int64_t)(intptr_t)&contador;
#ifdef _WIN32
    LARGE_INTEGER c;
    QueryPerformanceCounter(&c);
    x ^= (int64_t)c.QuadPart << 17;
    x ^= (int64_t)GetCurrentProcessId() << 33;
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    x ^= (int64_t)ts.tv_nsec << 17;
    x ^= (int64_t)getpid() << 33;
#endif
    contador++;
    return x + contador * 0x9e3779b97f4a7c15LL;
}

int32_t hez_es_windows(void) {
#ifdef _WIN32
    return 1;
#else
    return 0;
#endif
}

#ifdef _WIN32
char **hez_argumentos_utf8(int *argc) {
    int n = 0;
    wchar_t **w = CommandLineToArgvW(GetCommandLineW(), &n);
    if (!w) return NULL;
    char **a = (char **)hez_reservar((int64_t)(n + 1) * (int64_t)sizeof(char *));
    for (int i = 0; i < n; i++) {
        HezTexto *t = hez_desde_ancho(w[i]);
        a[i] = (char *)hez_reservar(t->largo + 1);
        memcpy(a[i], t->datos, (size_t)t->largo + 1);
        hez_texto_soltar(t);
    }
    a[n] = NULL;
    LocalFree(w);
    *argc = n;
    return a;
}
#endif
