
/* ===== alang çalışma zamanı: ağ (TCP, UDP, DNS) ===== */
#ifdef _WIN32
#include <winsock2.h>
#include <ws2tcpip.h>
typedef SOCKET al_sock;
#define AL_BADSOCK INVALID_SOCKET
#define al_closesock closesocket
#define AL_NOSIG 0
static void al_net_init(void) {
    static int done;
    if (!done) { WSADATA w; WSAStartup(MAKEWORD(2, 2), &w); done = 1; }
}
static int al_net_errno(void) { return WSAGetLastError(); }
static bool al_net_timedout(int e) { return e == WSAETIMEDOUT || e == WSAEWOULDBLOCK; }
static AlStr *al_net_msg(int e) {
    char buf[512];
    DWORD n = FormatMessageA(FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS, NULL, (DWORD)e, 0, buf, sizeof buf, NULL);
    while (n && (buf[n - 1] == '\n' || buf[n - 1] == '\r' || buf[n - 1] == ' ' || buf[n - 1] == '.')) n--;
    if (!n) return al_str_c("ağ hatası");
    return al_str_new(buf, n);
}
static void al_set_blocking(al_sock s, bool on) { u_long nb = on ? 0 : 1; ioctlsocket(s, FIONBIO, &nb); }
#define AL_INPROGRESS(e) ((e) == WSAEWOULDBLOCK || (e) == WSAEINPROGRESS)
#else
#include <sys/types.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <sys/select.h>
#include <netinet/in.h>
#include <netdb.h>
#include <fcntl.h>
#include <unistd.h>
typedef int al_sock;
#define AL_BADSOCK (-1)
#define al_closesock close
#ifdef MSG_NOSIGNAL
#define AL_NOSIG MSG_NOSIGNAL
#else
#define AL_NOSIG 0
#endif
static void al_net_init(void) {}
static int al_net_errno(void) { return errno; }
static bool al_net_timedout(int e) { return e == EAGAIN || e == EWOULDBLOCK || e == ETIMEDOUT; }
static AlStr *al_net_msg(int e) { return al_str_c(strerror(e)); }
static void al_set_blocking(al_sock s, bool on) {
    int fl = fcntl(s, F_GETFL, 0);
    fcntl(s, F_SETFL, on ? (fl & ~O_NONBLOCK) : (fl | O_NONBLOCK));
}
#define AL_INPROGRESS(e) ((e) == EINPROGRESS)
#endif

static void al_sock_prep(al_sock s) {
#ifdef SO_NOSIGPIPE
    int one = 1;
    setsockopt(s, SOL_SOCKET, SO_NOSIGPIPE, (const char *)&one, sizeof one);
#else
    (void)s;
#endif
}
static bool al_net_fail(AlStr **err) {
    int e = al_net_errno();
    *err = al_net_timedout(e) ? al_str_c("zaman aşımı") : al_net_msg(e);
    return false;
}
static bool al_port_ok(int64_t port, bool allow0, AlStr **err) {
    if (port < (allow0 ? 0 : 1) || port > 65535) {
        char m[96];
        snprintf(m, sizeof m, "geçersiz port: %lld", (long long)port);
        *err = al_str_c(m);
        return false;
    }
    return true;
}
static bool al_resolve(const char *host, int64_t port, int fam, int type, bool passive, struct addrinfo **res, AlStr **err) {
    al_net_init();
    struct addrinfo hints;
    memset(&hints, 0, sizeof hints);
    hints.ai_family = fam;
    hints.ai_socktype = type;
    if (passive) hints.ai_flags = AI_PASSIVE;
    char ps[16];
    snprintf(ps, sizeof ps, "%lld", (long long)port);
    int r = getaddrinfo(host && *host ? host : NULL, ps, &hints, res);
    if (r != 0) {
#ifdef _WIN32
        *err = al_net_msg(r);
#else
        char m[300];
        snprintf(m, sizeof m, "adres çözümlenemedi: %s (%s)", host ? host : "", gai_strerror(r));
        *err = al_str_c(m);
#endif
        return false;
    }
    return true;
}
static AlStr *al_addr_str(const struct sockaddr *sa, socklen_t len) {
    char h[NI_MAXHOST], p[NI_MAXSERV], out[NI_MAXHOST + NI_MAXSERV + 4];
    if (getnameinfo(sa, len, h, sizeof h, p, sizeof p, NI_NUMERICHOST | NI_NUMERICSERV) != 0) return al_str_c("");
    if (sa->sa_family == AF_INET6) snprintf(out, sizeof out, "[%s]:%s", h, p);
    else snprintf(out, sizeof out, "%s:%s", h, p);
    return al_str_c(out);
}
static AlHandle *al_sock_h(int64_t h) {
    al_spin_lock(&al_hlock);
    AlHandle *x = (h >= 1 && h <= al_hn) ? al_hs[h - 1] : NULL;
    al_spin_unlock(&al_hlock);
    return (x && (x->kind == AL_H_TCP || x->kind == AL_H_LISTEN || x->kind == AL_H_UDP)) ? x : NULL;
}

/* bağlantı kur (zaman aşımı ms, 0 = işletim sisteminin varsayılanı) */
static bool al_sys_tcp_connect(AlStr *host, int64_t port, int64_t timeout, int64_t *out, AlStr **err) {
    if (!al_port_ok(port, false, err)) return false;
    struct addrinfo *res, *ai;
    if (!al_resolve(host->data, port, AF_UNSPEC, SOCK_STREAM, false, &res, err)) return false;
    int last = 0;
    for (ai = res; ai; ai = ai->ai_next) {
        al_sock s = socket(ai->ai_family, ai->ai_socktype, ai->ai_protocol);
        if (s == AL_BADSOCK) { last = al_net_errno(); continue; }
        al_sock_prep(s);
        int ok;
        if (timeout > 0) {
            al_set_blocking(s, false);
            ok = connect(s, ai->ai_addr, (socklen_t)ai->ai_addrlen) == 0;
            if (!ok && AL_INPROGRESS(al_net_errno())) {
                fd_set w;
                FD_ZERO(&w);
                FD_SET(s, &w);
                struct timeval tv = { (long)(timeout / 1000), (long)(timeout % 1000) * 1000 };
                int r = select((int)s + 1, NULL, &w, NULL, &tv);
                if (r > 0) {
                    int e = 0;
                    socklen_t el = sizeof e;
                    getsockopt(s, SOL_SOCKET, SO_ERROR, (char *)&e, &el);
                    ok = e == 0;
                    if (!ok) last = e;
                } else {
#ifdef _WIN32
                    last = WSAETIMEDOUT;
#else
                    last = ETIMEDOUT;
#endif
                }
            } else if (!ok) {
                last = al_net_errno();
            }
            al_set_blocking(s, true);
        } else {
            ok = connect(s, ai->ai_addr, (socklen_t)ai->ai_addrlen) == 0;
            if (!ok) last = al_net_errno();
        }
        if (ok) {
            freeaddrinfo(res);
            *out = al_h_new(AL_H_TCP, NULL, (int64_t)s);
            return true;
        }
        al_closesock(s);
    }
    freeaddrinfo(res);
    *err = al_net_timedout(last) ? al_str_c("zaman aşımı") : al_net_msg(last);
    return false;
}
static bool al_sys_tcp_listen(AlStr *host, int64_t port, int64_t *out, AlStr **err) {
    if (!al_port_ok(port, true, err)) return false;
    struct addrinfo *res, *ai;
    if (!al_resolve(host->data, port, AF_UNSPEC, SOCK_STREAM, true, &res, err)) return false;
    int last = 0;
    for (ai = res; ai; ai = ai->ai_next) {
        al_sock s = socket(ai->ai_family, ai->ai_socktype, ai->ai_protocol);
        if (s == AL_BADSOCK) { last = al_net_errno(); continue; }
#ifndef _WIN32
        int one = 1;
        setsockopt(s, SOL_SOCKET, SO_REUSEADDR, (const char *)&one, sizeof one);
#endif
        if (bind(s, ai->ai_addr, (socklen_t)ai->ai_addrlen) == 0 && listen(s, 128) == 0) {
            freeaddrinfo(res);
            *out = al_h_new(AL_H_LISTEN, NULL, (int64_t)s);
            return true;
        }
        last = al_net_errno();
        al_closesock(s);
    }
    freeaddrinfo(res);
    *err = al_net_msg(last);
    return false;
}
static bool al_sys_tcp_accept(int64_t h, int64_t *out, AlStr **err) {
    AlHandle *x = al_h(h, AL_H_LISTEN);
    if (!x) return al_h_bad(err);
    al_sock c;
    do { c = accept((al_sock)x->i, NULL, NULL); } while (c == AL_BADSOCK && al_net_errno() == EINTR);
    if (c == AL_BADSOCK) return al_net_fail(err);
    al_sock_prep(c);
    *out = al_h_new(AL_H_TCP, NULL, (int64_t)c);
    return true;
}
static bool al_sys_tcp_send(int64_t h, AlStr *data, int64_t *out, AlStr **err) {
    AlHandle *x = al_h(h, AL_H_TCP);
    if (!x) return al_h_bad(err);
    int64_t sent = 0;
    while (sent < data->len) {
        int64_t chunk = data->len - sent;
        if (chunk > (1 << 30)) chunk = 1 << 30;
        long n = (long)send((al_sock)x->i, data->data + sent, (int)chunk, AL_NOSIG);
        if (n < 0) {
            if (al_net_errno() == EINTR) continue;
            return al_net_fail(err);
        }
        sent += n;
    }
    *out = sent;
    return true;
}
static bool al_sys_tcp_recv(int64_t h, int64_t max, AlStr **out, AlStr **err) {
    AlHandle *x = al_h(h, AL_H_TCP);
    if (!x) return al_h_bad(err);
    if (max < 1) return al_fail(err, "recv: uzunluk pozitif olmalı");
    if (max > (1 << 24)) max = 1 << 24;
    AlStr *s = al_str_alloc(max);
    long n;
    do { n = (long)recv((al_sock)x->i, s->data, (int)max, 0); } while (n < 0 && al_net_errno() == EINTR);
    if (n < 0) { free(s); return al_net_fail(err); }
    s->len = n;
    s->data[n] = 0;
    *out = s;
    return true;
}
static void al_sys_tcp_close(int64_t h) {
    AlHandle *x = al_sock_h(h);
    if (!x) return;
    al_closesock((al_sock)x->i);
    if (x->p) al_drop_s((AlStr *)x->p);
    x->kind = AL_H_FREE;
    x->p = NULL;
}
static int64_t al_sys_tcp_port(int64_t h) {
    AlHandle *x = al_sock_h(h);
    if (!x) al_panic("geçersiz ya da kapatılmış tanıtıcı");
    struct sockaddr_storage ss;
    socklen_t len = sizeof ss;
    if (getsockname((al_sock)x->i, (struct sockaddr *)&ss, &len) != 0) return 0;
    if (ss.ss_family == AF_INET) return ntohs(((struct sockaddr_in *)&ss)->sin_port);
    if (ss.ss_family == AF_INET6) return ntohs(((struct sockaddr_in6 *)&ss)->sin6_port);
    return 0;
}
static AlStr *al_sys_tcp_peer(int64_t h) {
    AlHandle *x = al_sock_h(h);
    if (!x) al_panic("geçersiz ya da kapatılmış tanıtıcı");
    struct sockaddr_storage ss;
    socklen_t len = sizeof ss;
    if (getpeername((al_sock)x->i, (struct sockaddr *)&ss, &len) != 0) return al_str_c("");
    return al_addr_str((struct sockaddr *)&ss, len);
}
static bool al_sys_tcp_timeout(int64_t h, int64_t ms, int64_t *out, AlStr **err) {
    AlHandle *x = al_sock_h(h);
    if (!x) return al_h_bad(err);
    if (ms < 0) return al_fail(err, "zaman aşımı negatif olamaz");
#ifdef _WIN32
    DWORD tv = (DWORD)ms;
#else
    struct timeval tv = { (long)(ms / 1000), (long)(ms % 1000) * 1000 };
#endif
    if (setsockopt((al_sock)x->i, SOL_SOCKET, SO_RCVTIMEO, (const char *)&tv, sizeof tv) != 0 ||
        setsockopt((al_sock)x->i, SOL_SOCKET, SO_SNDTIMEO, (const char *)&tv, sizeof tv) != 0)
        return al_net_fail(err);
    *out = 0;
    return true;
}

/* ---- UDP ---- */
static bool al_sys_udp_bind(AlStr *host, int64_t port, int64_t *out, AlStr **err) {
    if (!al_port_ok(port, true, err)) return false;
    struct addrinfo *res, *ai;
    if (!al_resolve(host->data, port, AF_UNSPEC, SOCK_DGRAM, true, &res, err)) return false;
    int last = 0;
    for (ai = res; ai; ai = ai->ai_next) {
        al_sock s = socket(ai->ai_family, ai->ai_socktype, ai->ai_protocol);
        if (s == AL_BADSOCK) { last = al_net_errno(); continue; }
        if (bind(s, ai->ai_addr, (socklen_t)ai->ai_addrlen) == 0) {
            int fam = ai->ai_family;
            freeaddrinfo(res);
            *out = al_h_new(AL_H_UDP, NULL, (int64_t)s);
            al_h(*out, AL_H_UDP)->fam = fam;
            return true;
        }
        last = al_net_errno();
        al_closesock(s);
    }
    freeaddrinfo(res);
    *err = al_net_msg(last);
    return false;
}
static bool al_sys_udp_send(int64_t h, AlStr *host, int64_t port, AlStr *data, int64_t *out, AlStr **err) {
    AlHandle *x = al_h(h, AL_H_UDP);
    if (!x) return al_h_bad(err);
    if (!al_port_ok(port, false, err)) return false;
    struct addrinfo *res;
    if (!al_resolve(host->data, port, x->fam, SOCK_DGRAM, false, &res, err)) return false;
    long n = (long)sendto((al_sock)x->i, data->data, (int)data->len, AL_NOSIG, res->ai_addr, (socklen_t)res->ai_addrlen);
    freeaddrinfo(res);
    if (n < 0) return al_net_fail(err);
    *out = n;
    return true;
}
static bool al_sys_udp_recv(int64_t h, int64_t max, AlStr **out, AlStr **err) {
    AlHandle *x = al_h(h, AL_H_UDP);
    if (!x) return al_h_bad(err);
    if (max < 1) return al_fail(err, "recv: uzunluk pozitif olmalı");
    if (max > 65536) max = 65536;
    AlStr *s = al_str_alloc(max);
    struct sockaddr_storage ss;
    socklen_t len = sizeof ss;
    long n;
    do { n = (long)recvfrom((al_sock)x->i, s->data, (int)max, 0, (struct sockaddr *)&ss, &len); } while (n < 0 && al_net_errno() == EINTR);
    if (n < 0) { free(s); return al_net_fail(err); }
    s->len = n;
    s->data[n] = 0;
    if (x->p) al_drop_s((AlStr *)x->p);
    x->p = al_addr_str((struct sockaddr *)&ss, len);
    *out = s;
    return true;
}
static AlStr *al_sys_udp_from(int64_t h) {
    AlHandle *x = al_h_must(h, AL_H_UDP);
    return x->p ? al_copy_s((AlStr *)x->p) : al_str_c("");
}

/* ---- DNS ---- */
static bool al_sys_dns_lookup(AlStr *host, AlStr **out, AlStr **err) {
    struct addrinfo *res, *ai;
    if (!al_resolve(host->data, 0, AF_UNSPEC, SOCK_STREAM, false, &res, err)) return false;
    AlBuf b = {0};
    for (ai = res; ai; ai = ai->ai_next) {
        char h[NI_MAXHOST];
        if (getnameinfo(ai->ai_addr, (socklen_t)ai->ai_addrlen, h, sizeof h, NULL, 0, NI_NUMERICHOST) != 0) continue;
        /* aynı adres birden fazla kez gelebilir */
        size_t hl = strlen(h);
        bool dup = false;
        for (int64_t i = 0; i < b.len;) {
            int64_t j = i;
            while (j < b.len && b.p[j] != '\n') j++;
            if ((size_t)(j - i) == hl && memcmp(b.p + i, h, hl) == 0) { dup = true; break; }
            i = j + 1;
        }
        if (dup) continue;
        if (b.len) al_buf_raw(&b, "\n", 1);
        al_buf_raw(&b, h, (int64_t)hl);
    }
    freeaddrinfo(res);
    *out = al_buf_finish(&b);
    return true;
}
