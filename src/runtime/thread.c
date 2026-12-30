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
    free(al_pend); /* bu thread'in bırakma iş yığını */
    al_pend = NULL;
    al_pend_cap = 0;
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

/* ===== kanallar =====
   Kanal, görevler arasında değer taşıyan sınırsız bir FIFO kuyruğudur. Gönderen değeri
   derin kopyalayıp yığında bir yuvaya koyar; alan yuvayı sahiplenir. Böylece kanaldan geçen
   değerler de thread'ler arasında hiçbir referans sayacını paylaşmaz. */
typedef struct AlMsg {
    struct AlMsg *next;
    void *p;
} AlMsg;
typedef struct {
    AlMsg *head, *tail;
    bool closed;
#ifdef _WIN32
    CRITICAL_SECTION mu;
    CONDITION_VARIABLE cv;
#else
    pthread_mutex_t mu;
    pthread_cond_t cv;
#endif
} AlChan;
static AlChan **al_chans;
static int64_t al_cn, al_ccap;
static AlSpin al_clock;

#ifdef _WIN32
#define AL_MU_LOCK(c) EnterCriticalSection(&(c)->mu)
#define AL_MU_UNLOCK(c) LeaveCriticalSection(&(c)->mu)
#define AL_CV_WAIT(c) SleepConditionVariableCS(&(c)->cv, &(c)->mu, INFINITE)
#define AL_CV_WAKE(c) WakeAllConditionVariable(&(c)->cv)
#else
#define AL_MU_LOCK(c) pthread_mutex_lock(&(c)->mu)
#define AL_MU_UNLOCK(c) pthread_mutex_unlock(&(c)->mu)
#define AL_CV_WAIT(c) pthread_cond_wait(&(c)->cv, &(c)->mu)
#define AL_CV_WAKE(c) pthread_cond_broadcast(&(c)->cv)
#endif

static int64_t al_chan_new(void) {
    AlChan *c = calloc(1, sizeof *c);
    if (!c) al_oom();
#ifdef _WIN32
    InitializeCriticalSection(&c->mu);
    InitializeConditionVariable(&c->cv);
#else
    pthread_mutex_init(&c->mu, NULL);
    pthread_cond_init(&c->cv, NULL);
#endif
    al_spin_lock(&al_clock);
    if (al_cn == al_ccap) {
        al_ccap = al_ccap ? al_ccap * 2 : 16;
        al_chans = realloc(al_chans, (size_t)al_ccap * sizeof *al_chans);
        if (!al_chans) al_oom();
    }
    al_chans[al_cn] = c;
    int64_t id = ++al_cn;
    al_spin_unlock(&al_clock);
    return id;
}

static AlChan *al_chan_get(int64_t id) {
    al_spin_lock(&al_clock);
    AlChan *c = (id >= 1 && id <= al_cn) ? al_chans[id - 1] : NULL;
    al_spin_unlock(&al_clock);
    if (!c) al_panic("geçersiz kanal");
    return c;
}

/* p: derin kopyalanmış değeri tutan yığın yuvası; free_p kanal kapalıysa yuvayı bırakır. */
static void al_chan_send(int64_t id, void *p, void (*free_p)(void *)) {
    AlChan *c = al_chan_get(id);
    AlMsg *m = malloc(sizeof *m);
    if (!m) al_oom();
    m->next = NULL;
    m->p = p;
    AL_MU_LOCK(c);
    if (c->closed) {
        AL_MU_UNLOCK(c);
        free(m);
        free_p(p);
        al_panic("kapalı bir kanala send() yapılamaz");
    }
    if (c->tail) c->tail->next = m; else c->head = m;
    c->tail = m;
    AL_CV_WAKE(c);
    AL_MU_UNLOCK(c);
}

/* Bir değer gelene ya da kanal kapanana dek bekler. wait=false ise beklemez.
   Değer yoksa NULL döner. */
static void *al_chan_recv(int64_t id, bool wait) {
    AlChan *c = al_chan_get(id);
    AL_MU_LOCK(c);
    while (wait && !c->head && !c->closed) AL_CV_WAIT(c);
    AlMsg *m = c->head;
    void *p = NULL;
    if (m) {
        c->head = m->next;
        if (!c->head) c->tail = NULL;
        p = m->p;
    }
    AL_MU_UNLOCK(c);
    free(m);
    return p;
}

static void al_chan_close(int64_t id) {
    AlChan *c = al_chan_get(id);
    AL_MU_LOCK(c);
    bool was = c->closed;
    c->closed = true;
    AL_CV_WAKE(c);
    AL_MU_UNLOCK(c);
    if (was) al_panic("kanal zaten kapalı (close() bir kez çağrılabilir)");
}
