#include "entorno.h"

#include <stdlib.h>
#include <string.h>

enum {
    HEZ_EV_NINGUNO,
    HEZ_EV_CERRAR,
    HEZ_EV_TECLA_ABAJO,
    HEZ_EV_TECLA_ARRIBA,
    HEZ_EV_BOTON_ABAJO,
    HEZ_EV_BOTON_ARRIBA,
    HEZ_EV_MOVER,
    HEZ_EV_TAMANO,
    HEZ_EV_CARACTER,
    HEZ_EV_RUEDA,
};

enum {
    HEZ_T_IZQUIERDA = 1001,
    HEZ_T_DERECHA,
    HEZ_T_ARRIBA,
    HEZ_T_ABAJO,
    HEZ_T_MAYUS = 1010,
    HEZ_T_CONTROL,
    HEZ_T_ALT,
    HEZ_T_INICIO = 1020,
    HEZ_T_FIN,
    HEZ_T_RE_PAG,
    HEZ_T_AV_PAG,
    HEZ_T_F1 = 1101,
};

#define HEZ_COLA 512

typedef struct {
    int64_t tipo, a, b, c;
} HezEvento;

typedef struct HezVentana HezVentana;

static void hez_encolar(HezEvento *cola, int *inicio, int *fin, int64_t tipo, int64_t a, int64_t b, int64_t c) {
    int siguiente = (*fin + 1) % HEZ_COLA;
    if (siguiente == *inicio) *inicio = (*inicio + 1) % HEZ_COLA;
    cola[*fin] = (HezEvento){tipo, a, b, c};
    *fin = siguiente;
}

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <windowsx.h>

struct HezVentana {
    HWND hwnd;
    int abierta;
    int64_t ancho, alto;
    uint32_t *copia;
    HezEvento cola[HEZ_COLA];
    int inicio, fin;
};

static int64_t hez_tecla_win(WPARAM w) {
    if (w >= 'A' && w <= 'Z') return (int64_t)(w - 'A' + 'a');
    if (w >= '0' && w <= '9') return (int64_t)w;
    if (w >= VK_F1 && w <= VK_F12) return HEZ_T_F1 + (int64_t)(w - VK_F1);
    switch (w) {
    case VK_SPACE: return ' ';
    case VK_RETURN: return 13;
    case VK_ESCAPE: return 27;
    case VK_BACK: return 8;
    case VK_TAB: return 9;
    case VK_DELETE: return 127;
    case VK_LEFT: return HEZ_T_IZQUIERDA;
    case VK_RIGHT: return HEZ_T_DERECHA;
    case VK_UP: return HEZ_T_ARRIBA;
    case VK_DOWN: return HEZ_T_ABAJO;
    case VK_SHIFT: return HEZ_T_MAYUS;
    case VK_CONTROL: return HEZ_T_CONTROL;
    case VK_MENU: return HEZ_T_ALT;
    case VK_HOME: return HEZ_T_INICIO;
    case VK_END: return HEZ_T_FIN;
    case VK_PRIOR: return HEZ_T_RE_PAG;
    case VK_NEXT: return HEZ_T_AV_PAG;
    default: return 0;
    }
}

static void hez_escala_raton(HezVentana *v, LPARAM l, int64_t *x, int64_t *y) {
    RECT r;
    GetClientRect(v->hwnd, &r);
    int64_t w = r.right > 0 ? r.right : 1, h = r.bottom > 0 ? r.bottom : 1;
    *x = GET_X_LPARAM(l) * v->ancho / w;
    *y = GET_Y_LPARAM(l) * v->alto / h;
}

static void hez_pintar(HezVentana *v, HDC dc) {
    RECT r;
    GetClientRect(v->hwnd, &r);
    BITMAPINFO bmi;
    memset(&bmi, 0, sizeof bmi);
    bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth = (LONG)v->ancho;
    bmi.bmiHeader.biHeight = -(LONG)v->alto;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    SetStretchBltMode(dc, COLORONCOLOR);
    StretchDIBits(dc, 0, 0, r.right, r.bottom, 0, 0, (int)v->ancho, (int)v->alto, v->copia, &bmi, DIB_RGB_COLORS,
                  SRCCOPY);
}

static LRESULT CALLBACK hez_procedimiento(HWND hwnd, UINT m, WPARAM w, LPARAM l) {
    HezVentana *v = (HezVentana *)GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    if (!v) return DefWindowProcW(hwnd, m, w, l);
    int64_t x, y;
    switch (m) {
    case WM_CLOSE:
        v->abierta = 0;
        hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_CERRAR, 0, 0, 0);
        return 0;
    case WM_KEYDOWN:
    case WM_SYSKEYDOWN:
        if (hez_tecla_win(w)) hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_TECLA_ABAJO, hez_tecla_win(w), 0, 0);
        if (m == WM_SYSKEYDOWN) break;
        return 0;
    case WM_KEYUP:
    case WM_SYSKEYUP:
        if (hez_tecla_win(w)) hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_TECLA_ARRIBA, hez_tecla_win(w), 0, 0);
        if (m == WM_SYSKEYUP) break;
        return 0;
    case WM_CHAR:
        if (w >= 32 && w != 127) hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_CARACTER, (int64_t)w, 0, 0);
        return 0;
    case WM_LBUTTONDOWN:
    case WM_RBUTTONDOWN:
    case WM_MBUTTONDOWN:
        SetCapture(hwnd);
        hez_escala_raton(v, l, &x, &y);
        hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_BOTON_ABAJO, x, y,
                    m == WM_LBUTTONDOWN ? 1 : m == WM_RBUTTONDOWN ? 2 : 3);
        return 0;
    case WM_LBUTTONUP:
    case WM_RBUTTONUP:
    case WM_MBUTTONUP:
        ReleaseCapture();
        hez_escala_raton(v, l, &x, &y);
        hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_BOTON_ARRIBA, x, y,
                    m == WM_LBUTTONUP ? 1 : m == WM_RBUTTONUP ? 2 : 3);
        return 0;
    case WM_MOUSEMOVE:
        hez_escala_raton(v, l, &x, &y);
        hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_MOVER, x, y, 0);
        return 0;
    case WM_MOUSEWHEEL:
        hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_RUEDA, GET_WHEEL_DELTA_WPARAM(w) / WHEEL_DELTA, 0, 0);
        return 0;
    case WM_SIZE:
        hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_TAMANO, LOWORD(l), HIWORD(l), 0);
        return 0;
    case WM_PAINT: {
        PAINTSTRUCT ps;
        HDC dc = BeginPaint(hwnd, &ps);
        hez_pintar(v, dc);
        EndPaint(hwnd, &ps);
        return 0;
    }
    case WM_ERASEBKGND:
        return 1;
    }
    return DefWindowProcW(hwnd, m, w, l);
}

void *hez_ventana_abrir(HezTexto *titulo, int64_t ancho, int64_t alto) {
    if (ancho < 1 || alto < 1 || ancho > 16384 || alto > 16384) return NULL;
    static int registrada = 0;
    HINSTANCE instancia = GetModuleHandleW(NULL);
    if (!registrada) {
        WNDCLASSW clase;
        memset(&clase, 0, sizeof clase);
        clase.style = CS_HREDRAW | CS_VREDRAW;
        clase.lpfnWndProc = hez_procedimiento;
        clase.hInstance = instancia;
        clase.hCursor = LoadCursor(NULL, IDC_ARROW);
        clase.lpszClassName = L"HyperEZVentana";
        if (!RegisterClassW(&clase)) return NULL;
        registrada = 1;
    }
    HezVentana *v = (HezVentana *)calloc(1, sizeof(HezVentana));
    v->ancho = ancho;
    v->alto = alto;
    v->copia = (uint32_t *)calloc((size_t)(ancho * alto), sizeof(uint32_t));
    RECT r = {0, 0, (LONG)ancho, (LONG)alto};
    DWORD estilo = WS_OVERLAPPEDWINDOW;
    AdjustWindowRect(&r, estilo, FALSE);
    int n = MultiByteToWideChar(CP_UTF8, 0, titulo->datos, (int)titulo->largo, NULL, 0);
    wchar_t *ancho_titulo = (wchar_t *)calloc((size_t)n + 1, sizeof(wchar_t));
    MultiByteToWideChar(CP_UTF8, 0, titulo->datos, (int)titulo->largo, ancho_titulo, n);
    v->hwnd = CreateWindowExW(0, L"HyperEZVentana", ancho_titulo, estilo, CW_USEDEFAULT, CW_USEDEFAULT,
                              r.right - r.left, r.bottom - r.top, NULL, NULL, instancia, NULL);
    free(ancho_titulo);
    if (!v->hwnd) {
        free(v->copia);
        free(v);
        return NULL;
    }
    SetWindowLongPtrW(v->hwnd, GWLP_USERDATA, (LONG_PTR)v);
    v->abierta = 1;
    ShowWindow(v->hwnd, SW_SHOW);
    UpdateWindow(v->hwnd);
    return v;
}

static void hez_bombear(HezVentana *v) {
    MSG msg;
    while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE)) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    (void)v;
}

void hez_ventana_mostrar(void *p, HezLista *pixeles) {
    HezVentana *v = (HezVentana *)p;
    if (!v || !v->hwnd || !pixeles || pixeles->largo < v->ancho * v->alto) return;
    memcpy(v->copia, pixeles->datos, (size_t)(v->ancho * v->alto) * sizeof(uint32_t));
    HDC dc = GetDC(v->hwnd);
    hez_pintar(v, dc);
    ReleaseDC(v->hwnd, dc);
    hez_bombear(v);
}

void hez_ventana_cerrar(void *p) {
    HezVentana *v = (HezVentana *)p;
    if (!v) return;
    if (v->hwnd) {
        SetWindowLongPtrW(v->hwnd, GWLP_USERDATA, 0);
        DestroyWindow(v->hwnd);
        v->hwnd = NULL;
    }
    v->abierta = 0;
    hez_bombear(v);
}

#else
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/keysym.h>

struct HezVentana {
    Display *pantalla;
    Window ventana;
    GC contexto;
    XImage *imagen;
    Atom borrar;
    int abierta;
    int64_t ancho, alto;
    HezEvento cola[HEZ_COLA];
    int inicio, fin;
};

static int64_t hez_tecla_x11(KeySym k) {
    if (k >= XK_a && k <= XK_z) return (int64_t)k;
    if (k >= XK_A && k <= XK_Z) return (int64_t)(k - XK_A + 'a');
    if (k >= XK_0 && k <= XK_9) return (int64_t)k;
    if (k >= XK_F1 && k <= XK_F12) return HEZ_T_F1 + (int64_t)(k - XK_F1);
    switch (k) {
    case XK_space: return ' ';
    case XK_Return: return 13;
    case XK_Escape: return 27;
    case XK_BackSpace: return 8;
    case XK_Tab: return 9;
    case XK_Delete: return 127;
    case XK_Left: return HEZ_T_IZQUIERDA;
    case XK_Right: return HEZ_T_DERECHA;
    case XK_Up: return HEZ_T_ARRIBA;
    case XK_Down: return HEZ_T_ABAJO;
    case XK_Shift_L:
    case XK_Shift_R: return HEZ_T_MAYUS;
    case XK_Control_L:
    case XK_Control_R: return HEZ_T_CONTROL;
    case XK_Alt_L:
    case XK_Alt_R: return HEZ_T_ALT;
    case XK_Home: return HEZ_T_INICIO;
    case XK_End: return HEZ_T_FIN;
    case XK_Prior: return HEZ_T_RE_PAG;
    case XK_Next: return HEZ_T_AV_PAG;
    default: return 0;
    }
}

void *hez_ventana_abrir(HezTexto *titulo, int64_t ancho, int64_t alto) {
    if (ancho < 1 || alto < 1 || ancho > 16384 || alto > 16384) return NULL;
    Display *d = XOpenDisplay(NULL);
    if (!d) return NULL;
    HezVentana *v = (HezVentana *)calloc(1, sizeof(HezVentana));
    v->pantalla = d;
    v->ancho = ancho;
    v->alto = alto;
    int s = DefaultScreen(d);
    v->ventana = XCreateSimpleWindow(d, RootWindow(d, s), 0, 0, (unsigned)ancho, (unsigned)alto, 0,
                                     BlackPixel(d, s), BlackPixel(d, s));
    XSizeHints *pistas = XAllocSizeHints();
    pistas->flags = PMinSize | PMaxSize;
    pistas->min_width = pistas->max_width = (int)ancho;
    pistas->min_height = pistas->max_height = (int)alto;
    XSetWMNormalHints(d, v->ventana, pistas);
    XFree(pistas);
    char *nombre = (char *)malloc((size_t)titulo->largo + 1);
    memcpy(nombre, titulo->datos, (size_t)titulo->largo);
    nombre[titulo->largo] = 0;
    Xutf8SetWMProperties(d, v->ventana, nombre, nombre, NULL, 0, NULL, NULL, NULL);
    free(nombre);
    XSelectInput(d, v->ventana,
                 ExposureMask | KeyPressMask | KeyReleaseMask | ButtonPressMask | ButtonReleaseMask |
                     PointerMotionMask | StructureNotifyMask);
    v->borrar = XInternAtom(d, "WM_DELETE_WINDOW", False);
    XSetWMProtocols(d, v->ventana, &v->borrar, 1);
    v->contexto = XCreateGC(d, v->ventana, 0, NULL);
    char *datos = (char *)calloc((size_t)(ancho * alto), 4);
    v->imagen = XCreateImage(d, DefaultVisual(d, s), (unsigned)DefaultDepth(d, s), ZPixmap, 0, datos, (unsigned)ancho,
                             (unsigned)alto, 32, 0);
    XMapWindow(d, v->ventana);
    XFlush(d);
    v->abierta = 1;
    return v;
}

static void hez_bombear(HezVentana *v) {
    while (v->pantalla && XPending(v->pantalla)) {
        XEvent e;
        XNextEvent(v->pantalla, &e);
        switch (e.type) {
        case ClientMessage:
            if ((Atom)e.xclient.data.l[0] == v->borrar) {
                v->abierta = 0;
                hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_CERRAR, 0, 0, 0);
            }
            break;
        case KeyPress:
        case KeyRelease: {
            char texto[8] = {0};
            KeySym k = 0;
            int n = XLookupString(&e.xkey, texto, sizeof texto, &k, NULL);
            int64_t t = hez_tecla_x11(k);
            if (e.type == KeyRelease && XEventsQueued(v->pantalla, QueuedAfterReading)) {
                XEvent siguiente;
                XPeekEvent(v->pantalla, &siguiente);
                if (siguiente.type == KeyPress && siguiente.xkey.time == e.xkey.time &&
                    siguiente.xkey.keycode == e.xkey.keycode)
                    break;
            }
            if (t)
                hez_encolar(v->cola, &v->inicio, &v->fin, e.type == KeyPress ? HEZ_EV_TECLA_ABAJO : HEZ_EV_TECLA_ARRIBA,
                            t, 0, 0);
            if (e.type == KeyPress && n == 1 && (unsigned char)texto[0] >= 32 && texto[0] != 127)
                hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_CARACTER, (unsigned char)texto[0], 0, 0);
            break;
        }
        case ButtonPress:
        case ButtonRelease:
            if (e.xbutton.button == Button4 || e.xbutton.button == Button5) {
                if (e.type == ButtonPress)
                    hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_RUEDA, e.xbutton.button == Button4 ? 1 : -1, 0, 0);
                break;
            }
            hez_encolar(v->cola, &v->inicio, &v->fin, e.type == ButtonPress ? HEZ_EV_BOTON_ABAJO : HEZ_EV_BOTON_ARRIBA,
                        e.xbutton.x, e.xbutton.y,
                        e.xbutton.button == Button1 ? 1 : e.xbutton.button == Button3 ? 2 : 3);
            break;
        case MotionNotify:
            hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_MOVER, e.xmotion.x, e.xmotion.y, 0);
            break;
        case ConfigureNotify:
            hez_encolar(v->cola, &v->inicio, &v->fin, HEZ_EV_TAMANO, e.xconfigure.width, e.xconfigure.height, 0);
            break;
        case Expose:
            XPutImage(v->pantalla, v->ventana, v->contexto, v->imagen, 0, 0, 0, 0, (unsigned)v->ancho,
                      (unsigned)v->alto);
            break;
        }
    }
}

void hez_ventana_mostrar(void *p, HezLista *pixeles) {
    HezVentana *v = (HezVentana *)p;
    if (!v || !v->pantalla || !pixeles || pixeles->largo < v->ancho * v->alto) return;
    memcpy(v->imagen->data, pixeles->datos, (size_t)(v->ancho * v->alto) * 4);
    XPutImage(v->pantalla, v->ventana, v->contexto, v->imagen, 0, 0, 0, 0, (unsigned)v->ancho, (unsigned)v->alto);
    XFlush(v->pantalla);
    hez_bombear(v);
}

void hez_ventana_cerrar(void *p) {
    HezVentana *v = (HezVentana *)p;
    if (!v || !v->pantalla) return;
    XDestroyImage(v->imagen);
    XFreeGC(v->pantalla, v->contexto);
    XDestroyWindow(v->pantalla, v->ventana);
    XCloseDisplay(v->pantalla);
    v->pantalla = NULL;
    v->abierta = 0;
}
#endif

int32_t hez_ventana_abierta(void *p) { return p && ((HezVentana *)p)->abierta; }

int64_t hez_ventana_evento(void *p, int64_t *a, int64_t *b, int64_t *c) {
    HezVentana *v = (HezVentana *)p;
    if (!v) return HEZ_EV_NINGUNO;
    if (v->inicio == v->fin) hez_bombear(v);
    if (v->inicio == v->fin) return HEZ_EV_NINGUNO;
    HezEvento e = v->cola[v->inicio];
    v->inicio = (v->inicio + 1) % HEZ_COLA;
    *a = e.a;
    *b = e.b;
    *c = e.c;
    return e.tipo;
}
