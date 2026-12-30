/* ===== alang çalışma zamanı (çekirdek) ===== */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>
#include <string.h>
#include <math.h>
#include <time.h>
#include <ctype.h>
#include <errno.h>
#include <stdatomic.h>

/* Kısa kritik bölgeler için döndürmeli kilit (görevler ve tanıtıcı tablosu). */
typedef struct { atomic_flag f; } AlSpin;
static inline void al_spin_lock(AlSpin *s) { while (atomic_flag_test_and_set_explicit(&s->f, memory_order_acquire)) {} }
static inline void al_spin_unlock(AlSpin *s) { atomic_flag_clear_explicit(&s->f, memory_order_release); }
/* Aynı anda iki görev paniklerse yalnızca ilki mesaj yazıp programı bitirir. */
static atomic_flag al_dying;
static void al_die_once(void) { if (atomic_flag_test_and_set(&al_dying)) for (;;) {} }

/* Metinler referans sayımlıdır. rc < 0: ölümsüz (program içindeki sabit metinler). */
typedef struct AlStr { int64_t rc; int64_t len; char data[]; } AlStr;

static int al_argc;
static char **al_argv;

static _Noreturn void al_panic(const char *msg) {
    al_die_once();
    fflush(stdout);
    fprintf(stderr, "panik: %s\n", msg);
    exit(101);
}
static _Noreturn void al_panic_s(AlStr *s) {
    al_die_once();
    fflush(stdout);
    fputs("panik: ", stderr);
    fwrite(s->data, 1, (size_t)s->len, stderr);
    fputc('\n', stderr);
    exit(101);
}
static _Noreturn void al_oom(void) { al_panic("bellek yetersiz"); }

/* Kutulu (özyinelemeli) enum düğümlerinin bırakılması: uzun zincirlerde C yığını taşmasın diye
   iç içe bırakmalar özyineleme yerine bir iş yığınıyla yapılır. */
typedef struct { void *p; void (*f)(void *); } AlPend;
static _Thread_local AlPend *al_pend;
static _Thread_local int64_t al_pend_n, al_pend_cap;
static _Thread_local bool al_pend_on;
static void al_defer_free(void *p, void (*f)(void *)) {
    if (al_pend_on) {
        if (al_pend_n == al_pend_cap) {
            al_pend_cap = al_pend_cap ? al_pend_cap * 2 : 64;
            al_pend = realloc(al_pend, sizeof(AlPend) * (size_t)al_pend_cap);
            if (!al_pend) al_oom();
        }
        al_pend[al_pend_n++] = (AlPend){ p, f };
        return;
    }
    al_pend_on = true;
    f(p);
    while (al_pend_n) { AlPend x = al_pend[--al_pend_n]; x.f(x.p); }
    al_pend_on = false;
}
static _Noreturn void al_index_panic(int64_t i, int64_t n) {
    char m[160];
    snprintf(m, sizeof m, "indeks sınır dışı: indeks %lld, uzunluk %lld", (long long)i, (long long)n);
    al_panic(m);
}
static _Noreturn void al_slice_panic(int64_t i, int64_t j, int64_t n) {
    char m[160];
    snprintf(m, sizeof m, "geçersiz aralık: [%lld, %lld), uzunluk %lld", (long long)i, (long long)j, (long long)n);
    al_panic(m);
}

/* ---- denetimli tamsayı aritmetiği ---- */
static inline int64_t al_add(int64_t a, int64_t b) { int64_t r; if (__builtin_add_overflow(a, b, &r)) al_panic("toplama taşması"); return r; }
static inline int64_t al_sub(int64_t a, int64_t b) { int64_t r; if (__builtin_sub_overflow(a, b, &r)) al_panic("çıkarma taşması"); return r; }
static inline int64_t al_mul(int64_t a, int64_t b) { int64_t r; if (__builtin_mul_overflow(a, b, &r)) al_panic("çarpma taşması"); return r; }
static inline int64_t al_div(int64_t a, int64_t b) { if (b == 0) al_panic("sıfıra bölme"); if (a == INT64_MIN && b == -1) al_panic("bölme taşması"); return a / b; }
static inline int64_t al_mod(int64_t a, int64_t b) { if (b == 0) al_panic("sıfıra bölme"); if (a == INT64_MIN && b == -1) return 0; return a % b; }
static inline int64_t al_shl(int64_t a, int64_t b) { if (b < 0 || b > 63) al_panic("kaydırma miktarı 0 ile 63 arasında olmalı"); return (int64_t)((uint64_t)a << b); }
static inline int64_t al_shr(int64_t a, int64_t b) { if (b < 0 || b > 63) al_panic("kaydırma miktarı 0 ile 63 arasında olmalı"); return a < 0 ? ~(~a >> b) : a >> b; }
static inline int64_t al_neg(int64_t a) { if (a == INT64_MIN) al_panic("eksi taşması"); return -a; }
static inline int64_t al_abs_i(int64_t a) { if (a == INT64_MIN) al_panic("abs taşması"); return a < 0 ? -a : a; }
static inline int64_t al_to_int(double f) {
    if (!(f >= -9223372036854775808.0 && f < 9223372036854775808.0)) al_panic("float değeri int'e sığmıyor");
    return (int64_t)f;
}

/* ---- metinler ---- */
static AlStr *al_str_alloc(int64_t len) {
    AlStr *s = malloc(sizeof(AlStr) + (size_t)len + 1);
    if (!s) al_oom();
    s->rc = 1;
    s->len = len;
    s->data[len] = 0;
    return s;
}
static AlStr *al_str_new(const char *p, int64_t len) { AlStr *s = al_str_alloc(len); if (len > 0) memcpy(s->data, p, (size_t)len); return s; }
/* Paylaşılmayan kopya (görevlere geçen değerler için); ölümsüz metinler paylaşılabilir. */
static AlStr *al_deep_s(AlStr *s) { return s->rc < 0 ? s : al_str_new(s->data, s->len); }
static AlStr *al_str_c(const char *p) { return al_str_new(p, (int64_t)strlen(p)); }
static AlStr *al_copy_s(AlStr *s) { if (s->rc >= 0) s->rc++; return s; }
static void al_drop_s(AlStr *s) { if (s->rc > 0 && --s->rc == 0) free(s); }
static bool al_eq_s(AlStr *a, AlStr *b) { return a->len == b->len && memcmp(a->data, b->data, (size_t)a->len) == 0; }
static int al_cmp_s(AlStr *a, AlStr *b) {
    int64_t n = a->len < b->len ? a->len : b->len;
    int c = memcmp(a->data, b->data, (size_t)n);
    if (c) return c < 0 ? -1 : 1;
    return (a->len > b->len) - (a->len < b->len);
}
static AlStr *al_str_concat(AlStr *a, AlStr *b) {
    AlStr *s = al_str_alloc(a->len + b->len);
    memcpy(s->data, a->data, (size_t)a->len);
    memcpy(s->data + a->len, b->data, (size_t)b->len);
    return s;
}
static AlStr *al_str_join_n(int64_t n, AlStr **parts) {
    int64_t len = 0;
    for (int64_t i = 0; i < n; i++) len += parts[i]->len;
    AlStr *s = al_str_alloc(len);
    int64_t at = 0;
    for (int64_t i = 0; i < n; i++) { memcpy(s->data + at, parts[i]->data, (size_t)parts[i]->len); at += parts[i]->len; }
    return s;
}

/* ---- metin tamponu ---- */
typedef struct { char *p; int64_t len, cap; } AlBuf;
static void al_buf_raw(AlBuf *b, const char *p, int64_t n) {
    if (n <= 0) return;
    if (b->len + n > b->cap) {
        int64_t c = b->cap ? b->cap * 2 : 32;
        while (c < b->len + n) c *= 2;
        b->p = realloc(b->p, (size_t)c);
        if (!b->p) al_oom();
        b->cap = c;
    }
    memcpy(b->p + b->len, p, (size_t)n);
    b->len += n;
}
static void al_buf_cstr(AlBuf *b, const char *p) { al_buf_raw(b, p, (int64_t)strlen(p)); }
static void al_buf_str(AlBuf *b, AlStr *s) { al_buf_raw(b, s->data, s->len); }
static void al_buf_own(AlBuf *b, AlStr *s) { al_buf_str(b, s); al_drop_s(s); }
static AlStr *al_buf_finish(AlBuf *b) { AlStr *s = al_str_new(b->p ? b->p : "", b->len); free(b->p); return s; }

/* ---- metne çevirme ---- */
static AlStr *al_str_i(int64_t v) { char t[32]; int n = snprintf(t, sizeof t, "%lld", (long long)v); return al_str_new(t, n); }

/* ---- sabit genişlikli tamsayılar (i8 ... u64): denetimli aritmetik ve dönüşümler ---- */
#define AL_INTW(T, N, MIN, MAX, SIGNED, BITS, SHMSG)                                                              \
    static inline T al_add_##N(T a, T b) { T r; if (__builtin_add_overflow(a, b, &r)) al_panic("toplama taşması"); return r; } \
    static inline T al_sub_##N(T a, T b) { T r; if (__builtin_sub_overflow(a, b, &r)) al_panic("çıkarma taşması"); return r; } \
    static inline T al_mul_##N(T a, T b) { T r; if (__builtin_mul_overflow(a, b, &r)) al_panic("çarpma taşması"); return r; } \
    static inline T al_div_##N(T a, T b) {                                                                       \
        if (b == 0) al_panic("sıfıra bölme");                                                                     \
        if (SIGNED && a == (T)(MIN) && b == (T)-1) al_panic("bölme taşması");                                       \
        return (T)(a / b);                                                                                         \
    }                                                                                                              \
    static inline T al_mod_##N(T a, T b) {                                                                       \
        if (b == 0) al_panic("sıfıra bölme");                                                                     \
        if (SIGNED && b == (T)-1) return 0;                                                                        \
        return (T)(a % b);                                                                                         \
    }                                                                                                              \
    static inline T al_neg_##N(T a) { if (a == (T)(MIN)) al_panic("eksi taşması"); return (T)-a; }                \
    static inline T al_shl_##N(T a, int64_t b) { if (b < 0 || b >= BITS) al_panic(SHMSG); return (T)((uint64_t)a << b); } \
    static inline T al_shr_##N(T a, int64_t b) { if (b < 0 || b >= BITS) al_panic(SHMSG); return (T)(a >> b); }  \
    static inline T al_to_##N(int64_t v) {                                                                       \
        if (v < (int64_t)(MIN) || (BITS < 64 && v > (int64_t)(MAX))) al_panic("değer " #N " aralığına sığmıyor");  \
        return (T)v;                                                                                               \
    }                                                                                                              \
    static inline T al_u64to_##N(uint64_t v) { if (v > (uint64_t)(MAX)) al_panic("değer " #N " aralığına sığmıyor"); return (T)v; } \
    static AlStr *al_str_##N(T v) { return al_str_i((int64_t)v); }
AL_INTW(int8_t, i8, INT8_MIN, INT8_MAX, 1, 8, "kaydırma miktarı 0 ile 7 arasında olmalı")
AL_INTW(int16_t, i16, INT16_MIN, INT16_MAX, 1, 16, "kaydırma miktarı 0 ile 15 arasında olmalı")
AL_INTW(int32_t, i32, INT32_MIN, INT32_MAX, 1, 32, "kaydırma miktarı 0 ile 31 arasında olmalı")
AL_INTW(uint8_t, u8, 0, UINT8_MAX, 0, 8, "kaydırma miktarı 0 ile 7 arasında olmalı")
AL_INTW(uint16_t, u16, 0, UINT16_MAX, 0, 16, "kaydırma miktarı 0 ile 15 arasında olmalı")
AL_INTW(uint32_t, u32, 0, UINT32_MAX, 0, 32, "kaydırma miktarı 0 ile 31 arasında olmalı")
static inline uint64_t al_add_u64(uint64_t a, uint64_t b) { uint64_t r; if (__builtin_add_overflow(a, b, &r)) al_panic("toplama taşması"); return r; }
static inline uint64_t al_sub_u64(uint64_t a, uint64_t b) { uint64_t r; if (__builtin_sub_overflow(a, b, &r)) al_panic("çıkarma taşması"); return r; }
static inline uint64_t al_mul_u64(uint64_t a, uint64_t b) { uint64_t r; if (__builtin_mul_overflow(a, b, &r)) al_panic("çarpma taşması"); return r; }
static inline uint64_t al_div_u64(uint64_t a, uint64_t b) { if (b == 0) al_panic("sıfıra bölme"); return a / b; }
static inline uint64_t al_mod_u64(uint64_t a, uint64_t b) { if (b == 0) al_panic("sıfıra bölme"); return a % b; }
static inline uint64_t al_shl_u64(uint64_t a, int64_t b) { if (b < 0 || b >= 64) al_panic("kaydırma miktarı 0 ile 63 arasında olmalı"); return a << b; }
static inline uint64_t al_shr_u64(uint64_t a, int64_t b) { if (b < 0 || b >= 64) al_panic("kaydırma miktarı 0 ile 63 arasında olmalı"); return a >> b; }
static inline uint64_t al_to_u64(int64_t v) { if (v < 0) al_panic("değer u64 aralığına sığmıyor"); return (uint64_t)v; }
static inline uint64_t al_u64to_u64(uint64_t v) { return v; }
static inline int64_t al_u64_to_i(uint64_t v) { if (v > (uint64_t)INT64_MAX) al_panic("değer int aralığına sığmıyor"); return (int64_t)v; }
static AlStr *al_str_u64(uint64_t v) { char t[32]; int n = snprintf(t, sizeof t, "%llu", (unsigned long long)v); return al_str_new(t, n); }
static AlStr *al_str_b(bool v) { return v ? al_str_new("true", 4) : al_str_new("false", 5); }
static AlStr *al_str_f(double v) {
    char t[64];
    if (isnan(v)) return al_str_c("nan");
    if (isinf(v)) return al_str_c(v > 0 ? "inf" : "-inf");
    int p = 1;
    for (; p <= 17; p++) { snprintf(t, sizeof t, "%.*g", p, v); if (strtod(t, NULL) == v) break; }
    char *e = strchr(t, 'e');
    if (e) {
        /* %g kısa hassasiyette 10.0'ı "1e+01" yazar; küçük üslerde düz yazıma geç */
        int x = atoi(e + 1);
        if (x >= 0 && x < 16) snprintf(t, sizeof t, "%.*g", p > x + 1 ? p : x + 1, v);
    }
    if (!strpbrk(t, ".en")) strcat(t, ".0");
    return al_str_c(t);
}
static AlStr *al_repr_s(AlStr *s) {
    AlBuf b = {0};
    al_buf_cstr(&b, "\"");
    for (int64_t i = 0; i < s->len; i++) {
        char c = s->data[i];
        switch (c) {
            case '"': al_buf_cstr(&b, "\\\""); break;
            case '\\': al_buf_cstr(&b, "\\\\"); break;
            case '\n': al_buf_cstr(&b, "\\n"); break;
            case '\t': al_buf_cstr(&b, "\\t"); break;
            case '\r': al_buf_cstr(&b, "\\r"); break;
            default: al_buf_raw(&b, &c, 1);
        }
    }
    al_buf_cstr(&b, "\"");
    return al_buf_finish(&b);
}

/* ---- çıktı ---- */
static void al_print(AlStr *s, bool nl) {
    /* satır tek bir fwrite ile yazılır; böylece görevlerin satırları birbirine karışmaz */
    if (nl && s->len < 4096) {
        char tmp[4096];
        memcpy(tmp, s->data, (size_t)s->len);
        tmp[s->len] = '\n';
        fwrite(tmp, 1, (size_t)s->len + 1, stdout);
        return;
    }
    fwrite(s->data, 1, (size_t)s->len, stdout);
    if (nl) fputc('\n', stdout);
}
static void al_print_own(AlStr *s, bool nl) { al_print(s, nl); al_drop_s(s); }

/* ---- metin metotları ---- */
static AlStr *al_s_substr(AlStr *s, int64_t i, int64_t j) {
    if (i < 0 || j < i || j > s->len) al_slice_panic(i, j, s->len);
    return al_str_new(s->data + i, j - i);
}
static int64_t al_s_find(AlStr *s, AlStr *sub) {
    if (sub->len == 0) return 0;
    for (int64_t i = 0; i + sub->len <= s->len; i++)
        if (memcmp(s->data + i, sub->data, (size_t)sub->len) == 0) return i;
    return -1;
}
static bool al_s_contains(AlStr *s, AlStr *sub) { return al_s_find(s, sub) >= 0; }
static bool al_s_starts_with(AlStr *s, AlStr *p) { return p->len <= s->len && memcmp(s->data, p->data, (size_t)p->len) == 0; }
static bool al_s_ends_with(AlStr *s, AlStr *p) { return p->len <= s->len && memcmp(s->data + s->len - p->len, p->data, (size_t)p->len) == 0; }
static AlStr *al_s_trim(AlStr *s) {
    int64_t i = 0, j = s->len;
    while (i < j && isspace((unsigned char)s->data[i])) i++;
    while (j > i && isspace((unsigned char)s->data[j - 1])) j--;
    return al_str_new(s->data + i, j - i);
}
static AlStr *al_s_replace(AlStr *s, AlStr *from, AlStr *to) {
    if (from->len == 0) return al_copy_s(s);
    AlBuf b = {0};
    int64_t i = 0;
    while (i < s->len) {
        if (i + from->len <= s->len && memcmp(s->data + i, from->data, (size_t)from->len) == 0) { al_buf_str(&b, to); i += from->len; }
        else { al_buf_raw(&b, s->data + i, 1); i++; }
    }
    return al_buf_finish(&b);
}
static AlStr *al_s_repeat(AlStr *s, int64_t n) {
    if (n < 0) al_panic("repeat: negatif tekrar sayısı");
    AlBuf b = {0};
    for (int64_t k = 0; k < n; k++) al_buf_str(&b, s);
    return al_buf_finish(&b);
}

static int64_t al_s_byte(AlStr *s, int64_t i) {
    if (i < 0 || i >= s->len) al_index_panic(i, s->len);
    return (unsigned char)s->data[i];
}
static AlStr *al_from_byte(int64_t b) {
    if (b < 0 || b > 255) {
        char m[96];
        snprintf(m, sizeof m, "from_byte: bayt 0-255 aralığında olmalı, %lld verildi", (long long)b);
        al_panic(m);
    }
    char c = (char)b;
    return al_str_new(&c, 1);
}
/* Unicode kod noktasını UTF-8 olarak kodlar. */
static AlStr *al_chr(int64_t c) {
    char b[4];
    int n;
    if (c < 0 || c > 0x10FFFF || (c >= 0xD800 && c <= 0xDFFF)) {
        char m[96];
        snprintf(m, sizeof m, "chr: geçersiz kod noktası %lld", (long long)c);
        al_panic(m);
    }
    if (c < 0x80) { b[0] = (char)c; n = 1; }
    else if (c < 0x800) { b[0] = (char)(0xC0 | (c >> 6)); b[1] = (char)(0x80 | (c & 0x3F)); n = 2; }
    else if (c < 0x10000) { b[0] = (char)(0xE0 | (c >> 12)); b[1] = (char)(0x80 | ((c >> 6) & 0x3F)); b[2] = (char)(0x80 | (c & 0x3F)); n = 3; }
    else { b[0] = (char)(0xF0 | (c >> 18)); b[1] = (char)(0x80 | ((c >> 12) & 0x3F)); b[2] = (char)(0x80 | ((c >> 6) & 0x3F)); b[3] = (char)(0x80 | (c & 0x3F)); n = 4; }
    return al_str_new(b, n);
}

/* ---- ayrıştırma ---- */
static bool al_parse_int(AlStr *s, int64_t *out) {
    if (s->len == 0 || isspace((unsigned char)s->data[0])) return false;
    char *end; errno = 0;
    long long v = strtoll(s->data, &end, 10);
    if (end != s->data + s->len || errno == ERANGE) return false;
    *out = v;
    return true;
}
static bool al_parse_float(AlStr *s, double *out) {
    if (s->len == 0 || isspace((unsigned char)s->data[0])) return false;
    char *end;
    double v = strtod(s->data, &end);
    if (end != s->data + s->len) return false;
    *out = v;
    return true;
}

/* ---- giriş/çıkış ---- */
static AlStr *al_read_line(void) {
    AlBuf b = {0};
    int c;
    bool any = false;
    while ((c = getchar()) != EOF) {
        any = true;
        if (c == '\n') break;
        char ch = (char)c;
        al_buf_raw(&b, &ch, 1);
    }
    if (!any) { free(b.p); return NULL; }
    if (b.len && b.p[b.len - 1] == '\r') b.len--;
    return al_buf_finish(&b);
}
static bool al_read_file(AlStr *path, AlStr **out) {
    FILE *f = fopen(path->data, "rb");
    if (!f) { *out = al_str_c(strerror(errno)); return false; }
    AlBuf b = {0};
    char tmp[8192];
    size_t n;
    while ((n = fread(tmp, 1, sizeof tmp, f)) > 0) al_buf_raw(&b, tmp, (int64_t)n);
    fclose(f);
    *out = al_buf_finish(&b);
    return true;
}
static bool al_write_file(AlStr *path, AlStr *content, AlStr **err) {
    FILE *f = fopen(path->data, "wb");
    if (!f) { *err = al_str_c(strerror(errno)); return false; }
    size_t n = fwrite(content->data, 1, (size_t)content->len, f);
    fclose(f);
    if ((int64_t)n != content->len) { *err = al_str_c("yazma tamamlanamadı"); return false; }
    return true;
}

/* ---- diğer ---- */
static int64_t al_rand(int64_t lo, int64_t hi) {
    static _Thread_local uint64_t st = 0;
    if (lo > hi) al_panic("rand: alt sınır üst sınırdan büyük");
    if (!st) { st = (uint64_t)time(NULL) * 0x9E3779B97F4A7C15ull ^ (uint64_t)clock(); if (!st) st = 88172645463325252ull; }
    st ^= st << 13; st ^= st >> 7; st ^= st << 17;
    uint64_t range = (uint64_t)hi - (uint64_t)lo + 1;
    return range ? (int64_t)((uint64_t)lo + st % range) : (int64_t)st;
}
static int64_t al_clock_ms(void) {
    struct timespec ts;
    timespec_get(&ts, TIME_UTC);
    return (int64_t)ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
}

/* ---- fonksiyon değerleri (kapanışlar) ----
   Her fonksiyon değeri { çağrı işaretçisi, ortam } çiftidir. Ortam, yakalanan
   değerlerin kopyalarını tutan referans sayımlı bir bloktur (yakalama yoksa NULL). */
typedef struct AlFnHdr { int64_t rc; void (*drop)(struct AlFnHdr *); struct AlFnHdr *(*clone)(struct AlFnHdr *); } AlFnHdr;
static inline AlFnHdr *al_env_alloc(size_t size, void (*drop)(AlFnHdr *), AlFnHdr *(*clone)(AlFnHdr *)) {
    AlFnHdr *h = malloc(size);
    if (!h) al_oom();
    h->rc = 1;
    h->drop = drop;
    h->clone = clone;
    return h;
}
/* dyn Trait değerleri: { kutu, metot tablosu }. Kutu bir AlFnHdr başlığı taşır; tablonun
   başında her tip için ortak eşitlik, hash ve gösterim fonksiyonları bulunur. */
typedef struct { bool (*eq)(AlFnHdr *, AlFnHdr *); uint64_t (*hash)(AlFnHdr *); struct AlStr *(*repr)(AlFnHdr *); } AlVtBase;
static inline void al_env_retain(AlFnHdr *h) { if (h) h->rc++; }
static inline void al_env_release(AlFnHdr *h) { if (h && --h->rc == 0) h->drop(h); }

/* ---- hash ---- */
static inline uint64_t al_mix(uint64_t h) {
    h ^= h >> 33; h *= 0xff51afd7ed558ccdULL;
    h ^= h >> 33; h *= 0xc4ceb9fe1a85ec53ULL;
    h ^= h >> 33;
    return h;
}
static inline uint64_t al_hash_comb(uint64_t a, uint64_t b) { return al_mix(a * 31 + b + 0x9e3779b97f4a7c15ULL); }
static inline uint64_t al_hash_i(int64_t x) { return al_mix((uint64_t)x); }
static inline uint64_t al_hash_b(bool x) { return al_mix(x ? 1 : 2); }
static inline uint64_t al_hash_f(double x) {
    if (x == 0) x = 0; /* -0.0 ve 0.0 eşittir */
    uint64_t u; memcpy(&u, &x, sizeof u);
    return al_mix(u);
}
static inline uint64_t al_hash_s(AlStr *s) {
    uint64_t h = 1469598103934665603ULL;
    for (int64_t i = 0; i < s->len; i++) { h ^= (unsigned char)s->data[i]; h *= 1099511628211ULL; }
    return al_mix(h);
}
static inline int64_t al_hash_out(uint64_t h) { return (int64_t)(h >> 1); }
