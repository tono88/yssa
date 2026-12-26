// Lo que el juego necesita de la consola y Rust no sabe pedir solo.
//
// Se compila con devkitA64 y se enlaza con el juego (ver tools/switch).
// Lo que empieza por `yssa_` lo llama crates/yssa_game/src/consola.rs o el
// sonido (parche de cpal); el resto son piezas de POSIX que faltan en libnx.

#include <errno.h>
#include <fcntl.h>
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <unistd.h>
#include <switch.h>

// --- lo que falta de POSIX -------------------------------------------------

struct iovec {
    void *iov_base;
    size_t iov_len;
};

ssize_t readv(int fd, const struct iovec *v, int n) {
    ssize_t total = 0;
    for (int i = 0; i < n; i++) {
        ssize_t r = read(fd, v[i].iov_base, v[i].iov_len);
        if (r < 0) return total ? total : -1;
        total += r;
        if ((size_t)r < v[i].iov_len) break;
    }
    return total;
}

ssize_t writev(int fd, const struct iovec *v, int n) {
    ssize_t total = 0;
    for (int i = 0; i < n; i++) {
        ssize_t r = write(fd, v[i].iov_base, v[i].iov_len);
        if (r < 0) return total ? total : -1;
        total += r;
        if ((size_t)r < v[i].iov_len) break;
    }
    return total;
}

long sysconf(int que) {
    switch (que) {
        case _SC_PAGESIZE: return 0x1000;
        // El cuarto núcleo es del sistema.
        case _SC_NPROCESSORS_CONF:
        case _SC_NPROCESSORS_ONLN: return 3;
        default: errno = EINVAL; return -1;
    }
}

ssize_t getrandom(void *donde, size_t cuanto, unsigned int modo) {
    (void)modo;
    randomGet(donde, cuanto);
    return (ssize_t)cuanto;
}

int getentropy(void *donde, size_t cuanto) {
    randomGet(donde, cuanto);
    return 0;
}

// No hay bibliotecas sueltas que abrir: todo va dentro del .nro.
void *dlopen(const char *f, int m) { (void)f; (void)m; return NULL; }
void *dlsym(void *h, const char *s) { (void)h; (void)s; return NULL; }
int dlclose(void *h) { (void)h; return 0; }
char *dlerror(void) { return (char *)"sin bibliotecas dinámicas"; }

// --- arranque y cierre -----------------------------------------------------

static int registro = -1;
static PadState mando;

// Abierto desde el Álbum, el programa tiene unos 400 MB: no caben los dibujos.
static void pedir_mas_memoria(void) {
    consoleInit(NULL);
    padConfigureInput(1, HidNpadStyleSet_NpadStandard);
    padInitializeDefault(&mando);
    printf("\n\n  Y si fueramos arboles\n\n"
           "  El juego no cabe en la memoria que deja el Album.\n\n"
           "  1. Pulsa + para salir.\n"
           "  2. En el menu HOME, manten pulsado R mientras abres\n"
           "     cualquier juego instalado, sin soltar R.\n"
           "  3. Abre este programa desde el menu que aparece.\n");
    while (appletMainLoop()) {
        padUpdate(&mando);
        if (padGetButtonsDown(&mando) & HidNpadButton_Plus) break;
        consoleUpdate(NULL);
    }
    consoleExit(NULL);
}

// Devuelve 0 si se puede jugar.
int yssa_empezar(void) {
    AppletType tipo = appletGetAppletType();
    if (tipo != AppletType_Application && tipo != AppletType_SystemApplication) {
        pedir_mas_memoria();
        return 1;
    }
    mkdir("sdmc:/switch", 0777);
    mkdir("sdmc:/switch/yssa", 0777);
    registro = open("sdmc:/switch/yssa/registro.txt", O_CREAT | O_TRUNC | O_WRONLY, 0666);
    if (registro >= 0) {
        dup2(registro, 1);
        dup2(registro, 2);
        // Lo que escriban las bibliotecas de C, sin esperar.
        setvbuf(stdout, NULL, _IONBF, 0);
        setvbuf(stderr, NULL, _IONBF, 0);
    }
    Result r = romfsInit();
    dprintf(2, "consola: tipo %d, romfs 0x%x\n", (int)tipo, r);
    if (R_FAILED(r)) return 2;
    padConfigureInput(1, HidNpadStyleSet_NpadStandard);
    padInitializeDefault(&mando);
    appletLockExit();
    // Que la pantalla no se apague ni se atenúe en una lectura larga.
    appletSetMediaPlaybackState(true);
    // La ventana mide siempre lo mismo; en el dock la agranda la consola.
    nwindowSetDimensions(nwindowGetDefault(), 1280, 720);
    return 0;
}

void *yssa_ventana(void) { return nwindowGetDefault(); }

// 0 cuando la consola pide cerrar.
int yssa_sigue(void) { return appletMainLoop(); }

int yssa_con_foco(void) { return appletGetFocusState() == AppletFocusState_InFocus; }

// Lo que el juego tiene pedido y todo lo que le da la consola, en bytes.
void yssa_memoria(u64 *pedida, u64 *toda) {
    *pedida = mallinfo().uordblks;
    *toda = 0;
    svcGetInfo(toda, InfoType_TotalMemorySize, CUR_PROCESS_HANDLE, 0);
}

void yssa_guardar_registro(void) {
    if (registro >= 0) fsync(registro);
}

// Con hilos del motor aún vivos no se puede volver al lanzador: se cierra el
// proceso entero, y la consola vuelve a su menú.
void yssa_salir(void) {
    if (registro >= 0) {
        fsync(registro);
        close(registro);
    }
    appletUnlockExit();
    svcExitProcess();
}

// --- mandos ----------------------------------------------------------------

typedef struct {
    u64 botones;
    float izquierda[2];
    float derecha[2];
} YssaMando;

void yssa_mando(YssaMando *m) {
    padUpdate(&mando);
    HidAnalogStickState i = padGetStickPos(&mando, 0), d = padGetStickPos(&mando, 1);
    m->botones = padGetButtons(&mando);
    m->izquierda[0] = i.x / (float)JOYSTICK_MAX;
    m->izquierda[1] = i.y / (float)JOYSTICK_MAX;
    m->derecha[0] = d.x / (float)JOYSTICK_MAX;
    m->derecha[1] = d.y / (float)JOYSTICK_MAX;
}

// --- sonido ----------------------------------------------------------------

// Cuatro trozos de 1024 muestras a 48 kHz: unos 85 ms de margen.
#define TROZOS 4
#define BYTES (1024 * 2 * sizeof(s16))
static AudioOutBuffer trozos[TROZOS];
static u32 llenos = 0;

int yssa_sonido_abrir(void) {
    if (R_FAILED(audoutInitialize())) return -1;
    if (R_FAILED(audoutStartAudioOut())) {
        audoutExit();
        return -1;
    }
    for (int i = 0; i < TROZOS; i++) {
        trozos[i].buffer = memalign(0x1000, BYTES);
        if (!trozos[i].buffer) return -1;
        trozos[i].buffer_size = BYTES;
        trozos[i].data_size = BYTES;
    }
    llenos = 0;
    // Por delante de los demás hilos: si se retrasa, se oye.
    svcSetThreadPriority(CUR_THREAD_HANDLE, 0x2C);
    return 0;
}

// Entrega 1024 muestras estéreo; espera si aún no hay sitio.
void yssa_sonido_dar(const s16 *muestras) {
    AudioOutBuffer *libre = NULL;
    u32 cuantos = 0;
    if (llenos < TROZOS) {
        libre = &trozos[llenos++];
    } else {
        while (!libre) {
            if (R_FAILED(audoutWaitPlayFinish(&libre, &cuantos, 1000000000ULL))) {
                svcSleepThread(20000000ULL);
                libre = NULL;
            }
        }
    }
    memcpy(libre->buffer, muestras, BYTES);
    armDCacheFlush(libre->buffer, BYTES);
    audoutAppendAudioOutBuffer(libre);
}
