/* ===== alang çalışma zamanı: görevler (thread'ler) =====
   spawn ile başlatılan her görev ayrı bir işletim sistemi thread'inde çalışır.
   Göreve verilen kapanış önceden derin kopyalanır; böylece görevler hiçbir değeri
   paylaşmaz ve referans sayaçları thread'ler arasında yarışmaz. Görevin sonucu,
   görev bittikten sonra join ile çağırana geçer. */
#ifdef _WIN32
#include <windows.h>
#include <process.h>
#else
#include <pthread.h>
#include <unistd.h>
#endif

enum { AL_T_RUN, AL_T_DONE, AL_T_JOINED, AL_T_DETACHED };
typedef struct {
    void *(*run)(void *);
    void *arg;
    void (*free_res)(void *);
    void *res;
    int state;
#ifdef _WIN32
    HANDLE th;
#else
    pthread_t th;
#endif
} AlTask;
static AlTask **al_tasks;
static int64_t al_tn, al_tcap;
static AlSpin al_tlock;

#ifdef _WIN32
static unsigned __stdcall al_task_main(void *p) {
#else
static void *al_task_main(void *p) {
#endif
    AlTask *t = p;
    void *r = t->run(t->arg);
    al_spin_lock(&al_tlock);
    if (t->state == AL_T_DETACHED) {
        al_spin_unlock(&al_tlock);
        if (r && t->free_res) t->free_res(r);
    } else {
        t->res = r;
        t->state = AL_T_DONE;
        al_spin_unlock(&al_tlock);
    }
    return 0;
}

static int64_t al_task_spawn(void *(*run)(void *), void *arg, void (*free_res)(void *)) {
    AlTask *t = calloc(1, sizeof *t);
    if (!t) al_oom();
    t->run = run;
    t->arg = arg;
    t->free_res = free_res;
    al_spin_lock(&al_tlock);
    if (al_tn == al_tcap) {
        al_tcap = al_tcap ? al_tcap * 2 : 16;
        al_tasks = realloc(al_tasks, (size_t)al_tcap * sizeof *al_tasks);
        if (!al_tasks) al_oom();
    }
    al_tasks[al_tn] = t;
    int64_t id = ++al_tn;
    al_spin_unlock(&al_tlock);
    /* derin özyineleme için ana thread'e yakın bir yığın (8 MB) */
#ifdef _WIN32
    uintptr_t h = _beginthreadex(NULL, 8u << 20, al_task_main, t, STACK_SIZE_PARAM_IS_A_RESERVATION, NULL);
    if (!h) al_panic("görev başlatılamadı");
    t->th = (HANDLE)h;
#else
    pthread_attr_t at;
    pthread_attr_init(&at);
    pthread_attr_setstacksize(&at, 8u << 20);
    int e = pthread_create(&t->th, &at, al_task_main, t);
    pthread_attr_destroy(&at);
    if (e) al_panic("görev başlatılamadı");
#endif
    return id;
}

static AlTask *al_task_get(int64_t id, int *state) {
    al_spin_lock(&al_tlock);
    AlTask *t = (id >= 1 && id <= al_tn) ? al_tasks[id - 1] : NULL;
    if (t) *state = t->state;
    al_spin_unlock(&al_tlock);
    if (!t) al_panic("geçersiz görev");
    return t;
}

/* Görevin bitmesini bekler ve sonucunu (yığında bir yuva) döndürür. */
static void *al_task_join(int64_t id) {
    int st;
    AlTask *t = al_task_get(id, &st);
    if (st == AL_T_JOINED || st == AL_T_DETACHED) al_panic("görev zaten beklendi ya da bırakıldı (join/detach bir kez çağrılabilir)");
#ifdef _WIN32
    WaitForSingleObject(t->th, INFINITE);
    CloseHandle(t->th);
#else
    pthread_join(t->th, NULL);
#endif
    al_spin_lock(&al_tlock);
    void *r = t->res;
    t->res = NULL;
    t->state = AL_T_JOINED;
    al_spin_unlock(&al_tlock);
    return r;
}

/* Görevi bekleme: bitince sonucu kendisi bırakır. */
static void al_task_detach(int64_t id) {
    int st;
    AlTask *t = al_task_get(id, &st);
    if (st == AL_T_JOINED || st == AL_T_DETACHED) al_panic("görev zaten beklendi ya da bırakıldı (join/detach bir kez çağrılabilir)");
    al_spin_lock(&al_tlock);
    void *r = NULL;
    if (t->state == AL_T_DONE) {
        r = t->res;
        t->res = NULL;
    }
    t->state = AL_T_DETACHED;
    al_spin_unlock(&al_tlock);
    if (r && t->free_res) t->free_res(r);
#ifdef _WIN32
    CloseHandle(t->th);
#else
    pthread_detach(t->th);
#endif
}

static int64_t al_cpu_count(void) {
#ifdef _WIN32
    SYSTEM_INFO si;
    GetSystemInfo(&si);
    return si.dwNumberOfProcessors > 0 ? (int64_t)si.dwNumberOfProcessors : 1;
#else
    long n = sysconf(_SC_NPROCESSORS_ONLN);
    return n > 0 ? (int64_t)n : 1;
#endif
}
