// Lo primero que abre Android. Carga el juego más nuevo que haya bajado el propio juego o, si no hay, el que viene en el APK.
// Si una versión bajada se cierra dos veces antes de alcanzar a jugar, se descarta y se vuelve a la del APK.
// <datos>/motor/activa: "0.5.0 juego.so"   ·   <datos>/motor/intentos: un dígito que el juego borra cuando todo va bien.
typedef unsigned long usize;
struct Act { void *cb, *vm, *env, *clase; const char *datos; };
typedef void (*Crear)(struct Act*, void*, usize);
extern void* dlopen(const char*, int); extern void* dlsym(void*, const char*);
extern int open(const char*, int, ...); extern int close(int); extern long read(int, void*, usize); extern long write(int, const void*, usize); extern int unlink(const char*);
extern int __android_log_write(int, const char*, const char*);
#ifndef VERSION
#define VERSION "0.0.0"
#endif
static char* unir(char* d, const char* a) { while ((*d = *a)) { d++; a++; } return d; }
static int leer(const char* ruta, char* d, int max) { int f = open(ruta, 0); if (f < 0) return 0; long n = read(f, d, max - 1); close(f); if (n < 0) n = 0; d[n] = 0; return (int)n; }
static const char* numero(const char* s, long* n) { *n = 0; while (*s >= '0' && *s <= '9') *n = *n * 10 + (*s++ - '0'); return *s == '.' ? s + 1 : s; }
static int mayor(const char* a, const char* b) { for (int i = 0; i < 3; i++) { long x, y; a = numero(a, &x); b = numero(b, &y); if (x != y) return x > y; } return 0; }
__attribute__((visibility("default"))) void ANativeActivity_onCreate(struct Act* a, void* g, usize n) {
    static Crear crear;
    if (!crear) {
        char dir[1024], ruta[1024], activa[1024], cont[1024], t[256], c[8];
        usize l = 0; while (a->datos[l]) l++;
        if (l < 700) {
            char* f = unir(unir(dir, a->datos), "/motor/");
            unir(unir(activa, dir), "activa"); unir(unir(cont, dir), "intentos"); (void)f;
            if (leer(activa, t, 200) && mayor(t, VERSION)) {
                char k = leer(cont, c, 4) ? c[0] : '0';
                char* p = t; while (*p && *p != ' ') p++;
                char* q = p; while (*q && *q != '\n') q++;
                *q = 0;
                if (k < '2' && *p) {
                    k++; int d = open(cont, 01 | 0100 | 01000, 0600); if (d >= 0) { write(d, &k, 1); close(d); }
                    unir(unir(ruta, dir), p + 1);
                    void* h = dlopen(ruta, 2);
                    if (h) crear = (Crear)dlsym(h, "ANativeActivity_onCreate");
                    __android_log_write(4, "Nalcaria", crear ? "cargada la versión bajada" : "no se pudo cargar la versión bajada");
                }
                if (!crear) { unlink(activa); unlink(cont); }
            }
        }
        if (!crear) { void* h = dlopen("libjuego_nalcaria.so", 2); if (h) crear = (Crear)dlsym(h, "ANativeActivity_onCreate"); }
        if (!crear) { __android_log_write(6, "Nalcaria", "falta libjuego_nalcaria.so"); return; }
    }
    crear(a, g, n);
}
