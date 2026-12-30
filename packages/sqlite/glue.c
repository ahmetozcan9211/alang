
/* ===== alang sqlite paketi: SQLite bağlaması =====
   sqlite3.c ayrıca derlenir (extern object) ve önbelleğe alınır. */
typedef struct sqlite3 sqlite3;
typedef struct sqlite3_stmt sqlite3_stmt;
int sqlite3_open_v2(const char *, sqlite3 **, int, const char *);
int sqlite3_close_v2(sqlite3 *);
const char *sqlite3_errmsg(sqlite3 *);
int sqlite3_exec(sqlite3 *, const char *, int (*)(void *, int, char **, char **), void *, char **);
void sqlite3_free(void *);
int sqlite3_prepare_v2(sqlite3 *, const char *, int, sqlite3_stmt **, const char **);
int sqlite3_bind_null(sqlite3_stmt *, int);
int sqlite3_bind_int64(sqlite3_stmt *, int, long long);
int sqlite3_bind_double(sqlite3_stmt *, int, double);
int sqlite3_bind_text(sqlite3_stmt *, int, const char *, int, void (*)(void *));
int sqlite3_bind_blob(sqlite3_stmt *, int, const void *, int, void (*)(void *));
int sqlite3_bind_parameter_count(sqlite3_stmt *);
int sqlite3_step(sqlite3_stmt *);
int sqlite3_column_count(sqlite3_stmt *);
const char *sqlite3_column_name(sqlite3_stmt *, int);
int sqlite3_column_type(sqlite3_stmt *, int);
long long sqlite3_column_int64(sqlite3_stmt *, int);
double sqlite3_column_double(sqlite3_stmt *, int);
const unsigned char *sqlite3_column_text(sqlite3_stmt *, int);
const void *sqlite3_column_blob(sqlite3_stmt *, int);
int sqlite3_column_bytes(sqlite3_stmt *, int);
int sqlite3_finalize(sqlite3_stmt *);
int sqlite3_changes(sqlite3 *);
int sqlite3_total_changes(sqlite3 *);
long long sqlite3_last_insert_rowid(sqlite3 *);
sqlite3 *sqlite3_db_handle(sqlite3_stmt *);
const char *sqlite3_errstr(int);
#define AL_SQLITE_TRANSIENT ((void (*)(void *)) - 1)

static bool al_db_fail(sqlite3 *db, AlStr **err) {
    *err = al_str_c(db ? sqlite3_errmsg(db) : "veritabanı hatası");
    return false;
}
static bool al_sqlite_open(AlStr *path, int64_t *out, AlStr **err) {
    sqlite3 *db = NULL;
    int r = sqlite3_open_v2(path->data, &db, 0x2 | 0x4 | 0x40, NULL); /* READWRITE | CREATE | URI */
    if (r != 0) {
        *err = al_str_c(db ? sqlite3_errmsg(db) : sqlite3_errstr(r));
        if (db) sqlite3_close_v2(db);
        return false;
    }
    *out = al_h_new(AL_H_DB, db, 0);
    return true;
}
static void al_sqlite_close(int64_t h) {
    AlHandle *x = al_h(h, AL_H_DB);
    if (!x) return;
    sqlite3_close_v2((sqlite3 *)x->p);
    x->kind = AL_H_FREE;
    x->p = NULL;
}
static bool al_sqlite_exec(int64_t h, AlStr *sql, int64_t *out, AlStr **err) {
    AlHandle *x = al_h(h, AL_H_DB);
    if (!x) return al_h_bad(err);
    sqlite3 *db = x->p;
    int before = sqlite3_total_changes(db);
    char *msg = NULL;
    if (sqlite3_exec(db, sql->data, NULL, NULL, &msg) != 0) {
        *err = al_str_c(msg ? msg : sqlite3_errmsg(db));
        sqlite3_free(msg);
        return false;
    }
    *out = sqlite3_total_changes(db) - before;
    return true;
}
static bool al_sqlite_prepare(int64_t h, AlStr *sql, int64_t *out, AlStr **err) {
    AlHandle *x = al_h(h, AL_H_DB);
    if (!x) return al_h_bad(err);
    sqlite3 *db = x->p;
    sqlite3_stmt *st = NULL;
    const char *tail = NULL;
    if (sqlite3_prepare_v2(db, sql->data, (int)sql->len, &st, &tail) != 0) return al_db_fail(db, err);
    if (!st) return al_fail(err, "boş sorgu");
    while (tail && *tail && (isspace((unsigned char)*tail) || *tail == ';')) tail++;
    if (tail && *tail) {
        sqlite3_finalize(st);
        return al_fail(err, "sorgu birden fazla deyim içeriyor (birden fazla deyim için exec kullanın)");
    }
    *out = al_h_new(AL_H_STMT, st, 0);
    return true;
}
static bool al_bind_check(int64_t h, int64_t i, sqlite3_stmt **st, AlStr **err) {
    AlHandle *x = al_h(h, AL_H_STMT);
    if (!x) return al_h_bad(err);
    *st = x->p;
    if (i < 1 || i > sqlite3_bind_parameter_count(*st)) {
        char m[120];
        snprintf(m, sizeof m, "parametre sayısı uyuşmuyor: sorguda %d '?' var", sqlite3_bind_parameter_count(*st));
        *err = al_str_c(m);
        return false;
    }
    return true;
}
static bool al_bind_done(sqlite3_stmt *st, int r, int64_t *out, AlStr **err) {
    if (r != 0) return al_db_fail(sqlite3_db_handle(st), err);
    *out = 0;
    return true;
}
static bool al_sqlite_bind_null(int64_t h, int64_t i, int64_t *out, AlStr **err) {
    sqlite3_stmt *st;
    if (!al_bind_check(h, i, &st, err)) return false;
    return al_bind_done(st, sqlite3_bind_null(st, (int)i), out, err);
}
static bool al_sqlite_bind_int(int64_t h, int64_t i, int64_t v, int64_t *out, AlStr **err) {
    sqlite3_stmt *st;
    if (!al_bind_check(h, i, &st, err)) return false;
    return al_bind_done(st, sqlite3_bind_int64(st, (int)i, (long long)v), out, err);
}
static bool al_sqlite_bind_float(int64_t h, int64_t i, double v, int64_t *out, AlStr **err) {
    sqlite3_stmt *st;
    if (!al_bind_check(h, i, &st, err)) return false;
    return al_bind_done(st, sqlite3_bind_double(st, (int)i, v), out, err);
}
static bool al_sqlite_bind_text(int64_t h, int64_t i, AlStr *v, int64_t *out, AlStr **err) {
    sqlite3_stmt *st;
    if (!al_bind_check(h, i, &st, err)) return false;
    return al_bind_done(st, sqlite3_bind_text(st, (int)i, v->data, (int)v->len, AL_SQLITE_TRANSIENT), out, err);
}
static bool al_sqlite_bind_blob(int64_t h, int64_t i, AlStr *v, int64_t *out, AlStr **err) {
    sqlite3_stmt *st;
    if (!al_bind_check(h, i, &st, err)) return false;
    return al_bind_done(st, sqlite3_bind_blob(st, (int)i, v->data, (int)v->len, AL_SQLITE_TRANSIENT), out, err);
}
static bool al_sqlite_step(int64_t h, bool *out, AlStr **err) {
    AlHandle *x = al_h(h, AL_H_STMT);
    if (!x) return al_h_bad(err);
    int r = sqlite3_step(x->p);
    if (r == 100) { *out = true; return true; }  /* SQLITE_ROW */
    if (r == 101) { *out = false; return true; } /* SQLITE_DONE */
    return al_db_fail(sqlite3_db_handle(x->p), err);
}
static int64_t al_sqlite_columns(int64_t h) { return sqlite3_column_count(al_h_must(h, AL_H_STMT)->p); }
static AlStr *al_sqlite_column_name(int64_t h, int64_t i) {
    const char *n = sqlite3_column_name(al_h_must(h, AL_H_STMT)->p, (int)i);
    return al_str_c(n ? n : "");
}
static int64_t al_sqlite_column_type(int64_t h, int64_t i) { return sqlite3_column_type(al_h_must(h, AL_H_STMT)->p, (int)i); }
static int64_t al_sqlite_column_int(int64_t h, int64_t i) { return sqlite3_column_int64(al_h_must(h, AL_H_STMT)->p, (int)i); }
static double al_sqlite_column_float(int64_t h, int64_t i) { return sqlite3_column_double(al_h_must(h, AL_H_STMT)->p, (int)i); }
static AlStr *al_sqlite_column_text(int64_t h, int64_t i) {
    sqlite3_stmt *st = al_h_must(h, AL_H_STMT)->p;
    const void *p = sqlite3_column_type(st, (int)i) == 4 ? sqlite3_column_blob(st, (int)i) : (const void *)sqlite3_column_text(st, (int)i);
    int n = sqlite3_column_bytes(st, (int)i);
    return al_str_new(p ? p : "", p ? n : 0);
}
static void al_sqlite_finalize(int64_t h) {
    AlHandle *x = al_h(h, AL_H_STMT);
    if (!x) return;
    sqlite3_finalize(x->p);
    x->kind = AL_H_FREE;
    x->p = NULL;
}
static int64_t al_sqlite_changes(int64_t h) { return sqlite3_changes(al_h_must(h, AL_H_DB)->p); }
static int64_t al_sqlite_last_id(int64_t h) { return sqlite3_last_insert_rowid(al_h_must(h, AL_H_DB)->p); }
