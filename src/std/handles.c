
/* ===== alang çalışma zamanı: tanıtıcılar =====
   Soketler, süreç sonuçları ve veritabanı nesneleri programa int tanıtıcı olarak
   verilir. Tanıtıcılar yeniden kullanılmaz: kapatılmış bir tanıtıcı geçersiz kalır. */
enum { AL_H_FREE, AL_H_TCP, AL_H_LISTEN, AL_H_UDP, AL_H_PROC, AL_H_DB, AL_H_STMT };
typedef struct { int kind; int fam; void *p; int64_t i; } AlHandle;
/* Her tanıtıcı ayrı ayrılır (adresi değişmez); tablo görevler arasında kilitle korunur. */
static AlHandle **al_hs;
static int64_t al_hn, al_hcap;
static AlSpin al_hlock;
static int64_t al_h_new(int kind, void *p, int64_t i) {
    AlHandle *x = malloc(sizeof *x);
    if (!x) al_oom();
    *x = (AlHandle){ kind, 0, p, i };
    al_spin_lock(&al_hlock);
    if (al_hn == al_hcap) {
        al_hcap = al_hcap ? al_hcap * 2 : 16;
        al_hs = realloc(al_hs, (size_t)al_hcap * sizeof *al_hs);
        if (!al_hs) al_oom();
    }
    al_hs[al_hn] = x;
    int64_t id = ++al_hn;
    al_spin_unlock(&al_hlock);
    return id;
}
static AlHandle *al_h(int64_t h, int kind) {
    al_spin_lock(&al_hlock);
    AlHandle *x = (h >= 1 && h <= al_hn) ? al_hs[h - 1] : NULL;
    al_spin_unlock(&al_hlock);
    if (!x || x->kind != kind) return NULL;
    return x;
}
static AlHandle *al_h_must(int64_t h, int kind) {
    AlHandle *x = al_h(h, kind);
    if (!x) al_panic("geçersiz ya da kapatılmış tanıtıcı");
    return x;
}
static bool al_h_bad(AlStr **err) {
    *err = al_str_c("geçersiz ya da kapatılmış tanıtıcı");
    return false;
}
static bool al_fail(AlStr **err, const char *msg) {
    *err = al_str_c(msg);
    return false;
}
