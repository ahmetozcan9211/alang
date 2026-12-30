
/* ===== alang çalışma zamanı: süreçler, ortam, dosya sistemi ===== */
#include <sys/stat.h>
#include <dirent.h>
#ifdef _WIN32
#include <windows.h>
#include <direct.h>
#define al_mkdir1(p) _mkdir(p)
#define al_rmdir(p) _rmdir(p)
#else
#include <unistd.h>
#include <spawn.h>
#include <poll.h>
#include <sys/wait.h>
#include <signal.h>
extern char **environ;
#define al_mkdir1(p) mkdir(p, 0777)
#define al_rmdir(p) rmdir(p)
#endif

typedef struct { int64_t code; AlStr *out, *err; } AlProc;

#ifdef _WIN32
static AlStr *al_win_msg(DWORD e) {
    char buf[512];
    DWORD n = FormatMessageA(FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS, NULL, e, 0, buf, sizeof buf, NULL);
    while (n && (buf[n - 1] == '\n' || buf[n - 1] == '\r' || buf[n - 1] == ' ' || buf[n - 1] == '.')) n--;
    if (!n) return al_str_c("sistem hatası");
    return al_str_new(buf, n);
}
/* Windows komut satırı kuralına göre tırnaklama (CommandLineToArgvW ile uyumlu). */
static void al_win_quote(AlBuf *b, AlStr *a) {
    bool need = a->len == 0;
    for (int64_t i = 0; i < a->len; i++)
        if (a->data[i] == ' ' || a->data[i] == '\t' || a->data[i] == '"') need = true;
    if (!need) { al_buf_str(b, a); return; }
    al_buf_raw(b, "\"", 1);
    int64_t bs = 0;
    for (int64_t i = 0; i < a->len; i++) {
        char c = a->data[i];
        if (c == '\\') { bs++; continue; }
        if (c == '"') { for (int64_t k = 0; k < bs * 2 + 1; k++) al_buf_raw(b, "\\", 1); }
        else { for (int64_t k = 0; k < bs; k++) al_buf_raw(b, "\\", 1); }
        bs = 0;
        al_buf_raw(b, &c, 1);
    }
    for (int64_t k = 0; k < bs * 2; k++) al_buf_raw(b, "\\", 1);
    al_buf_raw(b, "\"", 1);
}
typedef struct { HANDLE h; AlBuf b; } AlReader;
static DWORD WINAPI al_win_reader(LPVOID p) {
    AlReader *r = p;
    char tmp[8192];
    DWORD n;
    while (ReadFile(r->h, tmp, sizeof tmp, &n, NULL) && n > 0) al_buf_raw(&r->b, tmp, n);
    return 0;
}
static bool al_sys_proc_run(AlStr *prog, T_As *args, AlStr *input, int64_t *out, AlStr **err) {
    AlBuf cmd = {0};
    al_win_quote(&cmd, prog);
    int64_t n = args ? args->len : 0;
    for (int64_t i = 0; i < n; i++) { al_buf_raw(&cmd, " ", 1); al_win_quote(&cmd, args->data[i]); }
    al_buf_raw(&cmd, "", 1);
    SECURITY_ATTRIBUTES sa = { sizeof sa, NULL, TRUE };
    HANDLE in_r, in_w, out_r, out_w, err_r, err_w;
    if (!CreatePipe(&in_r, &in_w, &sa, 0) || !CreatePipe(&out_r, &out_w, &sa, 0) || !CreatePipe(&err_r, &err_w, &sa, 0)) {
        free(cmd.p);
        *err = al_win_msg(GetLastError());
        return false;
    }
    SetHandleInformation(in_w, HANDLE_FLAG_INHERIT, 0);
    SetHandleInformation(out_r, HANDLE_FLAG_INHERIT, 0);
    SetHandleInformation(err_r, HANDLE_FLAG_INHERIT, 0);
    STARTUPINFOA si;
    memset(&si, 0, sizeof si);
    si.cb = sizeof si;
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdInput = in_r;
    si.hStdOutput = out_w;
    si.hStdError = err_w;
    PROCESS_INFORMATION pi;
    BOOL ok = CreateProcessA(NULL, cmd.p, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi);
    DWORD e = GetLastError();
    free(cmd.p);
    CloseHandle(in_r);
    CloseHandle(out_w);
    CloseHandle(err_w);
    if (!ok) {
        CloseHandle(in_w);
        CloseHandle(out_r);
        CloseHandle(err_r);
        char m[600];
        AlStr *msg = al_win_msg(e);
        snprintf(m, sizeof m, "'%s' çalıştırılamadı: %s", prog->data, msg->data);
        al_drop_s(msg);
        *err = al_str_c(m);
        return false;
    }
    AlReader ro = { out_r, {0} }, re = { err_r, {0} };
    HANDLE t1 = CreateThread(NULL, 0, al_win_reader, &ro, 0, NULL);
    HANDLE t2 = CreateThread(NULL, 0, al_win_reader, &re, 0, NULL);
    DWORD w;
    int64_t off = 0;
    while (off < input->len && WriteFile(in_w, input->data + off, (DWORD)(input->len - off), &w, NULL)) off += w;
    CloseHandle(in_w);
    WaitForSingleObject(t1, INFINITE);
    WaitForSingleObject(t2, INFINITE);
    CloseHandle(t1);
    CloseHandle(t2);
    WaitForSingleObject(pi.hProcess, INFINITE);
    DWORD code = 0;
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);
    CloseHandle(out_r);
    CloseHandle(err_r);
    AlProc *p = malloc(sizeof *p);
    if (!p) al_oom();
    p->code = (int64_t)code;
    p->out = al_buf_finish(&ro.b);
    p->err = al_buf_finish(&re.b);
    *out = al_h_new(AL_H_PROC, p, 0);
    return true;
}
static void al_sys_sleep_ms(int64_t ms) { if (ms > 0) Sleep((DWORD)ms); }
#else
static bool al_sys_proc_run(AlStr *prog, T_As *args, AlStr *input, int64_t *out, AlStr **err) {
    int64_t n = args ? args->len : 0;
    char **argv = malloc(sizeof(char *) * (size_t)(n + 2));
    if (!argv) al_oom();
    argv[0] = prog->data;
    for (int64_t i = 0; i < n; i++) argv[i + 1] = args->data[i]->data;
    argv[n + 1] = NULL;
    int pin[2], pout[2], perr[2];
    if (pipe(pin) != 0) { free(argv); *err = al_str_c(strerror(errno)); return false; }
    if (pipe(pout) != 0) { close(pin[0]); close(pin[1]); free(argv); *err = al_str_c(strerror(errno)); return false; }
    if (pipe(perr) != 0) { close(pin[0]); close(pin[1]); close(pout[0]); close(pout[1]); free(argv); *err = al_str_c(strerror(errno)); return false; }
    posix_spawn_file_actions_t fa;
    posix_spawn_file_actions_init(&fa);
    posix_spawn_file_actions_adddup2(&fa, pin[0], 0);
    posix_spawn_file_actions_adddup2(&fa, pout[1], 1);
    posix_spawn_file_actions_adddup2(&fa, perr[1], 2);
    int fds[6] = { pin[0], pin[1], pout[0], pout[1], perr[0], perr[1] };
    for (int i = 0; i < 6; i++) posix_spawn_file_actions_addclose(&fa, fds[i]);
    fflush(stdout);
    pid_t pid;
    int r = posix_spawnp(&pid, prog->data, &fa, NULL, argv, environ);
    posix_spawn_file_actions_destroy(&fa);
    free(argv);
    close(pin[0]);
    close(pout[1]);
    close(perr[1]);
    if (r != 0) {
        close(pin[1]);
        close(pout[0]);
        close(perr[0]);
        char m[600];
        snprintf(m, sizeof m, "'%s' çalıştırılamadı: %s", prog->data, strerror(r));
        *err = al_str_c(m);
        return false;
    }
    /* stdin'e yazarken stdout/stderr'i de oku (tampon dolup kilitlenmesin) */
    void (*old)(int) = signal(SIGPIPE, SIG_IGN);
    AlBuf bo = {0}, be = {0};
    int64_t off = 0;
    int win = pin[1];
    if (input->len == 0) { close(win); win = -1; }
    bool o_open = true, e_open = true;
    char tmp[8192];
    while (o_open || e_open || win >= 0) {
        struct pollfd pf[3];
        int k = 0, io = -1, ie = -1, iw = -1;
        if (o_open) { pf[k].fd = pout[0]; pf[k].events = POLLIN; io = k++; }
        if (e_open) { pf[k].fd = perr[0]; pf[k].events = POLLIN; ie = k++; }
        if (win >= 0) { pf[k].fd = win; pf[k].events = POLLOUT; iw = k++; }
        if (poll(pf, (nfds_t)k, -1) < 0) { if (errno == EINTR) continue; break; }
        if (io >= 0 && pf[io].revents) {
            ssize_t m = read(pout[0], tmp, sizeof tmp);
            if (m > 0) al_buf_raw(&bo, tmp, m); else if (m == 0 || errno != EINTR) o_open = false;
        }
        if (ie >= 0 && pf[ie].revents) {
            ssize_t m = read(perr[0], tmp, sizeof tmp);
            if (m > 0) al_buf_raw(&be, tmp, m); else if (m == 0 || errno != EINTR) e_open = false;
        }
        if (iw >= 0 && pf[iw].revents) {
            ssize_t m = write(win, input->data + off, (size_t)(input->len - off));
            if (m > 0) off += m;
            if (m < 0 && errno != EINTR && errno != EAGAIN) off = input->len;
            if (off >= input->len) { close(win); win = -1; }
        }
    }
    if (win >= 0) close(win);
    close(pout[0]);
    close(perr[0]);
    signal(SIGPIPE, old);
    int st = 0;
    while (waitpid(pid, &st, 0) < 0 && errno == EINTR) {}
    AlProc *p = malloc(sizeof *p);
    if (!p) al_oom();
    p->code = WIFEXITED(st) ? WEXITSTATUS(st) : WIFSIGNALED(st) ? 128 + WTERMSIG(st) : -1;
    p->out = al_buf_finish(&bo);
    p->err = al_buf_finish(&be);
    *out = al_h_new(AL_H_PROC, p, 0);
    return true;
}
static void al_sys_sleep_ms(int64_t ms) {
    if (ms <= 0) return;
    struct timespec ts = { (time_t)(ms / 1000), (long)(ms % 1000) * 1000000L };
    while (nanosleep(&ts, &ts) != 0 && errno == EINTR) {}
}
#endif

static int64_t al_sys_proc_code(int64_t h) { return ((AlProc *)al_h_must(h, AL_H_PROC)->p)->code; }
static AlStr *al_sys_proc_stdout(int64_t h) { return al_copy_s(((AlProc *)al_h_must(h, AL_H_PROC)->p)->out); }
static AlStr *al_sys_proc_stderr(int64_t h) { return al_copy_s(((AlProc *)al_h_must(h, AL_H_PROC)->p)->err); }
static void al_sys_proc_free(int64_t h) {
    AlHandle *x = al_h(h, AL_H_PROC);
    if (!x) return;
    AlProc *p = x->p;
    al_drop_s(p->out);
    al_drop_s(p->err);
    free(p);
    x->kind = AL_H_FREE;
    x->p = NULL;
}

static bool al_sys_env_get(AlStr *name, AlStr **out, AlStr **err) {
    const char *v = getenv(name->data);
    if (!v) {
        char m[300];
        snprintf(m, sizeof m, "ortam değişkeni tanımlı değil: %s", name->data);
        *err = al_str_c(m);
        return false;
    }
    *out = al_str_c(v);
    return true;
}

/* ---- dosya sistemi ---- */
static bool al_sys_fs_exists(AlStr *path) { struct stat st; return stat(path->data, &st) == 0; }
static bool al_sys_fs_is_dir(AlStr *path) { struct stat st; return stat(path->data, &st) == 0 && S_ISDIR(st.st_mode); }
static bool al_errno_fail(AlStr *path, AlStr **err) {
    char m[600];
    snprintf(m, sizeof m, "%s: %s", path->data, strerror(errno));
    *err = al_str_c(m);
    return false;
}
static bool al_sys_fs_remove(AlStr *path, int64_t *out, AlStr **err) {
    int r = al_sys_fs_is_dir(path) ? al_rmdir(path->data) : remove(path->data);
    if (r != 0) return al_errno_fail(path, err);
    *out = 0;
    return true;
}
/* üst klasörleriyle birlikte oluşturur; zaten varsa hata değildir */
static bool al_sys_fs_mkdir(AlStr *path, int64_t *out, AlStr **err) {
    AlStr *p = al_str_new(path->data, path->len);
    for (int64_t i = 1; i <= p->len; i++) {
        if (i == p->len || p->data[i] == '/' || p->data[i] == '\\') {
            char c = p->data[i];
            p->data[i] = 0;
            if (al_mkdir1(p->data) != 0 && errno != EEXIST && !(i < p->len && errno == EACCES)) {
                p->data[i] = c;
                al_drop_s(p);
                return al_errno_fail(path, err);
            }
            p->data[i] = c;
        }
    }
    al_drop_s(p);
    if (!al_sys_fs_is_dir(path)) return al_fail(err, "klasör oluşturulamadı (aynı adda bir dosya var)");
    *out = 0;
    return true;
}
static int al_cmp_cstr(const void *a, const void *b) { return strcmp(*(char *const *)a, *(char *const *)b); }
static bool al_sys_fs_list(AlStr *path, AlStr **out, AlStr **err) {
    DIR *d = opendir(path->data);
    if (!d) return al_errno_fail(path, err);
    char **names = NULL;
    size_t n = 0, cap = 0;
    struct dirent *e;
    while ((e = readdir(d))) {
        if (!strcmp(e->d_name, ".") || !strcmp(e->d_name, "..")) continue;
        if (n == cap) { cap = cap ? cap * 2 : 16; names = realloc(names, cap * sizeof *names); if (!names) al_oom(); }
        size_t l = strlen(e->d_name);
        names[n] = malloc(l + 1);
        if (!names[n]) al_oom();
        memcpy(names[n++], e->d_name, l + 1);
    }
    closedir(d);
    if (n) qsort(names, n, sizeof *names, al_cmp_cstr);
    AlBuf b = {0};
    for (size_t i = 0; i < n; i++) {
        if (i) al_buf_raw(&b, "\n", 1);
        al_buf_cstr(&b, names[i]);
        free(names[i]);
    }
    free(names);
    *out = al_buf_finish(&b);
    return true;
}
static bool al_sys_fs_append(AlStr *path, AlStr *data, int64_t *out, AlStr **err) {
    FILE *f = fopen(path->data, "ab");
    if (!f) return al_errno_fail(path, err);
    size_t n = fwrite(data->data, 1, (size_t)data->len, f);
    fclose(f);
    if ((int64_t)n != data->len) return al_fail(err, "yazma tamamlanamadı");
    *out = data->len;
    return true;
}
