// std/http: HTTP istemcisi ve sunucusu (HTTP/1.1).
//
//     import "std/http";
//
//     let r = http_get("http://example.com/").unwrap();
//     print(r.status);
//
// https:// adresleri sistemdeki curl programıyla istenir (macOS, Windows 10+ ve
// çoğu Linux dağıtımında hazır gelir).

import "std/net";
import "std/process";

// ---- yardımcılar ----

// parse_url'un sonucu: şema, sunucu, port ve yol.
pub struct Url {
    pub scheme: str,
    pub host: str,
    pub port: int,
    // sorgu dahil: "/ara?q=1"
    pub path: str,
}

// "http://sunucu:port/yol?sorgu" biçimindeki adresi parçalarına ayırır.
pub fn parse_url(url: str) -> Result<Url, str> {
    var rest = url;
    var scheme = "http";
    match url.find("://") {
        Some(i) => {
            scheme = url.substr(0, i).lower();
            rest = url.substr(i + 3, url.len());
        }
        None => {}
    }
    if scheme != "http" && scheme != "https" {
        return Err("desteklenmeyen adres şeması: {scheme}");
    }
    var hostport = rest;
    var path = "/";
    match rest.find("/") {
        Some(i) => {
            hostport = rest.substr(0, i);
            path = rest.substr(i, rest.len());
        }
        None => {
            match rest.find("?") {
                Some(i) => {
                    hostport = rest.substr(0, i);
                    path = "/" + rest.substr(i, rest.len());
                }
                None => {}
            }
        }
    }
    var host = hostport;
    var port = 80;
    if scheme == "https" {
        port = 443;
    }
    if hostport.starts_with("[") {
        // IPv6: [::1]:8080
        match hostport.find("]") {
            Some(i) => {
                host = hostport.substr(1, i);
                let after = hostport.substr(i + 1, hostport.len());
                if after.starts_with(":") {
                    match parse_int(after.substr(1, after.len())) {
                        Some(p) => port = p,
                        None => return Err("geçersiz port: {after}"),
                    }
                }
            }
            None => return Err("geçersiz adres: {url}"),
        }
    } else {
        match hostport.find(":") {
            Some(i) => {
                host = hostport.substr(0, i);
                let ps = hostport.substr(i + 1, hostport.len());
                match parse_int(ps) {
                    Some(p) => port = p,
                    None => return Err("geçersiz port: {ps}"),
                }
            }
            None => {}
        }
    }
    if host.len() == 0 {
        return Err("adreste sunucu adı yok: {url}");
    }
    return Ok(Url { scheme: scheme, host: host, port: port, path: path });
}

// Adreslerde kullanılmak üzere kodlar: "a b&c" → "a%20b%26c"
pub fn url_encode(s: str) -> str {
    let hex = "0123456789ABCDEF";
    var out: [str] = [];
    for i in 0..s.len() {
        let b = s.byte(i);
        if (b >= 48 && b <= 57) || (b >= 65 && b <= 90) || (b >= 97 && b <= 122) || b == 45 || b == 46 || b == 95 || b == 126 {
            out.push(s.substr(i, i + 1));
        } else {
            out.push("%" + hex.substr(b / 16, b / 16 + 1) + hex.substr(b % 16, b % 16 + 1));
        }
    }
    return out.join("");
}

fn __hex_digit(b: int) -> int {
    if b >= 48 && b <= 57 {
        return b - 48;
    }
    if b >= 97 && b <= 102 {
        return b - 87;
    }
    if b >= 65 && b <= 70 {
        return b - 55;
    }
    return -1;
}

// "a%20b+c" → "a b c"
pub fn url_decode(s: str) -> str {
    var out: [str] = [];
    var i = 0;
    var start = 0;
    while i < s.len() {
        let b = s.byte(i);
        if b == 43 {
            out.push(s.substr(start, i));
            out.push(" ");
            i += 1;
            start = i;
        } else if b == 37 && i + 2 < s.len() && __hex_digit(s.byte(i + 1)) >= 0 && __hex_digit(s.byte(i + 2)) >= 0 {
            out.push(s.substr(start, i));
            out.push(from_byte(__hex_digit(s.byte(i + 1)) * 16 + __hex_digit(s.byte(i + 2))));
            i += 3;
            start = i;
        } else {
            i += 1;
        }
    }
    out.push(s.substr(start, s.len()));
    return out.join("");
}

fn __parse_hex(s: str) -> Option<int> {
    if s.len() == 0 {
        return None;
    }
    var v = 0;
    for i in 0..s.len() {
        let d = __hex_digit(s.byte(i));
        if d < 0 {
            return None;
        }
        v = v * 16 + d;
    }
    return Some(v);
}

// Durum kodunun standart açıklaması: 404 → "Not Found".
pub fn http_reason(code: int) -> str {
    if code == 200 { return "OK"; }
    if code == 201 { return "Created"; }
    if code == 204 { return "No Content"; }
    if code == 301 { return "Moved Permanently"; }
    if code == 302 { return "Found"; }
    if code == 303 { return "See Other"; }
    if code == 304 { return "Not Modified"; }
    if code == 307 { return "Temporary Redirect"; }
    if code == 308 { return "Permanent Redirect"; }
    if code == 400 { return "Bad Request"; }
    if code == 401 { return "Unauthorized"; }
    if code == 403 { return "Forbidden"; }
    if code == 404 { return "Not Found"; }
    if code == 405 { return "Method Not Allowed"; }
    if code == 409 { return "Conflict"; }
    if code == 413 { return "Payload Too Large"; }
    if code == 422 { return "Unprocessable Content"; }
    if code == 429 { return "Too Many Requests"; }
    if code == 500 { return "Internal Server Error"; }
    if code == 501 { return "Not Implemented"; }
    if code == 502 { return "Bad Gateway"; }
    if code == 503 { return "Service Unavailable"; }
    return "Status";
}

// "Ad: değer" satırlarını küçük harfli anahtarlarla ayrıştırır.
fn __parse_headers(lines: [str], start: int) -> Map<str, str> {
    var h: Map<str, str> = Map::new();
    for k in start..lines.len() {
        let line = lines[k];
        match line.find(":") {
            Some(i) => {
                let name = line.substr(0, i).trim().lower();
                let value = line.substr(i + 1, line.len()).trim();
                match h.get(name) {
                    Some(old) => h.set(name, old + ", " + value),
                    None => h.set(name, value),
                }
            }
            None => {}
        }
    }
    return h;
}

fn __dechunk(body: str) -> Result<str, str> {
    var out: [str] = [];
    var i = 0;
    while true {
        let rest = body.substr(i, body.len());
        let Some(e) = rest.find("\r\n") else { return Err("bozuk chunked gövde"); };
        var size_s = rest.substr(0, e);
        match size_s.find(";") {
            Some(k) => size_s = size_s.substr(0, k),
            None => {}
        }
        let Some(size) = __parse_hex(size_s.trim()) else { return Err("bozuk chunked gövde"); };
        if size == 0 {
            break;
        }
        let from = i + e + 2;
        if from + size > body.len() {
            return Err("eksik chunked gövde");
        }
        out.push(body.substr(from, from + size));
        i = from + size + 2;
    }
    return Ok(out.join(""));
}

// ---- istemci ----

// HTTP yanıtı: durum kodu, başlıklar ve gövde.
pub struct HttpResponse {
    pub status: int,
    pub reason: str,
    // anahtarlar küçük harflidir: "content-type"
    pub headers: Map<str, str>,
    pub body: str,
}

impl HttpResponse {
    // Başlıksız yanıt.
    pub fn new(status: int, body: str) -> HttpResponse {
        var h: Map<str, str> = Map::new();
        return HttpResponse { status: status, reason: http_reason(status), headers: h, body: body };
    }

    // Düz metin yanıtı (text/plain; charset=utf-8).
    pub fn text(status: int, body: str) -> HttpResponse {
        return HttpResponse::new(status, body).with_header("content-type", "text/plain; charset=utf-8");
    }

    // HTML yanıtı (text/html; charset=utf-8).
    pub fn html(status: int, body: str) -> HttpResponse {
        return HttpResponse::new(status, body).with_header("content-type", "text/html; charset=utf-8");
    }

    // JSON yanıtı (application/json).
    pub fn json(status: int, body: str) -> HttpResponse {
        return HttpResponse::new(status, body).with_header("content-type", "application/json");
    }

    // Başlık eklenmiş bir kopya.
    pub fn with_header(self, name: str, value: str) -> HttpResponse {
        var r = self;
        r.headers.set(name.lower(), value);
        return r;
    }

    // Başlığın değeri (ad büyük/küçük harf duyarsız).
    pub fn header(self, name: str) -> Option<str> {
        return self.headers.get(name.lower());
    }

    // Durum kodu 200..299 arasında mı?
    pub fn ok(self) -> bool {
        return self.status >= 200 && self.status < 300;
    }
}

// Ham HTTP yanıtını ayrıştırır (1xx ara yanıtları atlanır).
fn __parse_response(raw: str, head_only: bool, decoded: bool) -> Result<HttpResponse, str> {
    var data = raw;
    while true {
        let Some(sep) = data.find("\r\n\r\n") else { return Err("geçersiz HTTP yanıtı"); };
        let head = data.substr(0, sep);
        let body = data.substr(sep + 4, data.len());
        let lines = head.split("\r\n");
        let parts = lines[0].split(" ");
        if parts.len() < 2 || !parts[0].starts_with("HTTP/") {
            return Err("geçersiz HTTP durum satırı: {lines[0]}");
        }
        let Some(status) = parse_int(parts[1]) else { return Err("geçersiz HTTP durum kodu: {parts[1]}"); };
        if status >= 100 && status < 200 {
            data = body;
            continue;
        }
        var reason = "";
        if parts.len() > 2 {
            reason = parts.slice(2, parts.len()).join(" ");
        }
        let headers = __parse_headers(lines, 1);
        var b = body;
        if head_only {
            b = "";
        } else if decoded {
            // curl gövdeyi zaten çözmüştür
        } else if headers.get_or("transfer-encoding", "").lower().contains("chunked") {
            b = __dechunk(body)?;
        } else {
            match headers.get("content-length") {
                Some(n) => {
                    match parse_int(n.trim()) {
                        Some(len) => {
                            if len < b.len() {
                                b = b.substr(0, len);
                            }
                        }
                        None => {}
                    }
                }
                None => {}
            }
        }
        return Ok(HttpResponse { status: status, reason: reason, headers: headers, body: b });
    }
    return Err("geçersiz HTTP yanıtı");
}

fn __curl(method: str, url: str, headers: Map<str, str>, body: str) -> Result<HttpResponse, str> {
    var args: [str] = ["-sS", "-i", "--http1.1", "-X", method];
    for k in headers.keys() {
        args.push("-H");
        args.push(k + ": " + headers.get_or(k, ""));
    }
    if body.len() > 0 {
        args.push("--data-binary");
        args.push("@-");
    }
    args.push(url);
    let out = run_process_input("curl", args, body);
    match out {
        Ok(o) => {
            if o.code != 0 {
                return Err("https isteği başarısız: " + o.stderr.trim());
            }
            return __parse_response(o.stdout, method == "HEAD", true);
        }
        Err(e) => return Err("https için curl programı gerekli ({e})"),
    }
}

// Genel HTTP isteği. Yönlendirmeler izlenmez (http_get izler).
pub fn http_request(method: str, url: str, headers: Map<str, str>, body: str) -> Result<HttpResponse, str> {
    let u = parse_url(url)?;
    let m = method.upper();
    if u.scheme == "https" {
        return __curl(m, url, headers, body);
    }
    var host_header = u.host;
    if u.host.contains(":") {
        host_header = "[" + u.host + "]";
    }
    if u.port != 80 {
        host_header = host_header + ":" + to_str(u.port);
    }
    var req: [str] = [m + " " + u.path + " HTTP/1.1\r\n"];
    var has_host = false;
    var has_ua = false;
    for k in headers.keys() {
        let lk = k.lower();
        if lk == "host" {
            has_host = true;
        }
        if lk == "user-agent" {
            has_ua = true;
        }
        if lk != "connection" && lk != "content-length" {
            req.push(k + ": " + headers.get_or(k, "") + "\r\n");
        }
    }
    if !has_host {
        req.push("Host: " + host_header + "\r\n");
    }
    if !has_ua {
        req.push("User-Agent: alang\r\n");
    }
    if body.len() > 0 || m == "POST" || m == "PUT" || m == "PATCH" {
        req.push("Content-Length: " + to_str(body.len()) + "\r\n");
    }
    req.push("Connection: close\r\n\r\n");
    req.push(body);
    var conn = TcpStream::connect_timeout(u.host, u.port, 30000)?;
    let sent = conn.write(req.join(""));
    match sent {
        Ok(_) => {}
        Err(e) => {
            conn.close();
            return Err(e);
        }
    }
    let raw = conn.read_all();
    conn.close();
    return __parse_response(raw?, m == "HEAD", false);
}

// GET isteği; en fazla 5 yönlendirme izlenir.
pub fn http_get(url: str) -> Result<HttpResponse, str> {
    var h: Map<str, str> = Map::new();
    var cur = url;
    for _ in 0..6 {
        let r = http_request("GET", cur, h, "")?;
        if r.status == 301 || r.status == 302 || r.status == 303 || r.status == 307 || r.status == 308 {
            match r.header("location") {
                Some(loc) => {
                    if loc.starts_with("/") {
                        let u = parse_url(cur)?;
                        var base = u.scheme + "://" + u.host;
                        if (u.scheme == "http" && u.port != 80) || (u.scheme == "https" && u.port != 443) {
                            base = base + ":" + to_str(u.port);
                        }
                        cur = base + loc;
                    } else {
                        cur = loc;
                    }
                    continue;
                }
                None => return Ok(r),
            }
        }
        return Ok(r);
    }
    return Err("çok fazla yönlendirme");
}

// POST isteği gönderir.
pub fn http_post(url: str, content_type: str, body: str) -> Result<HttpResponse, str> {
    var h: Map<str, str> = Map::new();
    h.set("Content-Type", content_type);
    return http_request("POST", url, h, body);
}

// ---- sunucu ----

// Sunucuya gelen istek: yöntem, yol, sorgu, başlıklar ve gövde.
pub struct HttpRequest {
    pub method: str,
    // sorgu hariç: "/ara"
    pub path: str,
    // "q=alang&s=2"
    pub query: str,
    // anahtarlar küçük harflidir
    pub headers: Map<str, str>,
    pub body: str,
    // istemcinin adresi
    pub peer: str,
}

impl HttpRequest {
    // Başlığın değeri (ad büyük/küçük harf duyarsız).
    pub fn header(self, name: str) -> Option<str> {
        return self.headers.get(name.lower());
    }

    // Sorgu parametresi: /ara?q=alang → param("q") = Some("alang")
    pub fn param(self, name: str) -> Option<str> {
        if self.query.len() == 0 {
            return None;
        }
        for pair in self.query.split("&") {
            match pair.find("=") {
                Some(i) => {
                    if url_decode(pair.substr(0, i)) == name {
                        return Some(url_decode(pair.substr(i + 1, pair.len())));
                    }
                }
                None => {
                    if url_decode(pair) == name {
                        return Some("");
                    }
                }
            }
        }
        return None;
    }

    // application/x-www-form-urlencoded gövdedeki alan.
    pub fn form(self, name: str) -> Option<str> {
        let q = HttpRequest { method: self.method, path: self.path, query: self.body, headers: self.headers, body: "", peer: self.peer };
        return q.param(name);
    }
}

// Bağlantıdan bir HTTP isteği okur.
pub fn read_request(inout conn: TcpStream) -> Result<HttpRequest, str> {
    let Some(first) = conn.read_line() else { return Err("bağlantı kapandı"); };
    let parts = first.split(" ");
    if parts.len() != 3 || !parts[2].starts_with("HTTP/") {
        return Err("geçersiz istek satırı: {first}");
    }
    var lines: [str] = [];
    while true {
        let Some(line) = conn.read_line() else { return Err("bağlantı kapandı"); };
        if line.len() == 0 {
            break;
        }
        lines.push(line);
        if lines.len() > 200 {
            return Err("çok fazla başlık");
        }
    }
    let headers = __parse_headers(lines, 0);
    var body = "";
    match headers.get("content-length") {
        Some(n) => {
            let Some(len) = parse_int(n.trim()) else { return Err("geçersiz content-length"); };
            if len < 0 || len > 64 * 1024 * 1024 {
                return Err("geçersiz content-length");
            }
            body = conn.read_exact(len)?;
        }
        None => {
            if headers.get_or("transfer-encoding", "").lower().contains("chunked") {
                return Err("chunked istek gövdesi desteklenmiyor");
            }
        }
    }
    var path = parts[1];
    var query = "";
    match path.find("?") {
        Some(i) => {
            query = path.substr(i + 1, path.len());
            path = path.substr(0, i);
        }
        None => {}
    }
    return Ok(HttpRequest { method: parts[0].upper(), path: url_decode(path), query: query, headers: headers, body: body, peer: conn.peer() });
}

// Yanıtı bağlantıya yazar.
pub fn write_response(conn: TcpStream, resp: HttpResponse) -> Result<int, str> {
    var reason = resp.reason;
    if reason.len() == 0 {
        reason = http_reason(resp.status);
    }
    var out: [str] = ["HTTP/1.1 " + to_str(resp.status) + " " + reason + "\r\n"];
    for k in resp.headers.keys() {
        if k != "content-length" && k != "connection" {
            out.push(k + ": " + resp.headers.get_or(k, "") + "\r\n");
        }
    }
    out.push("content-length: " + to_str(resp.body.len()) + "\r\n");
    out.push("connection: close\r\n\r\n");
    out.push(resp.body);
    return conn.write(out.join(""));
}

// Basit HTTP sunucusu.
pub struct HttpServer {
    listener: TcpListener,
}

impl HttpServer {
    // host: "127.0.0.1" yalnızca bu makine, "0.0.0.0" tüm ağ. port 0: boş bir port.
    pub fn bind(host: str, port: int) -> Result<HttpServer, str> {
        let l = TcpListener::bind(host, port)?;
        return Ok(HttpServer { listener: l });
    }

    // Dinlenen port.
    pub fn port(self) -> int {
        return self.listener.port();
    }

    // Tek bir isteği karşılar.
    pub fn handle_one(self, handler: fn(HttpRequest) -> HttpResponse) -> Result<int, str> {
        let conn = self.listener.accept()?;
        return __http_handle(conn, handler);
    }

    // İstekleri sonsuza kadar sırayla karşılar.
    pub fn serve(self, handler: fn(HttpRequest) -> HttpResponse) {
        while true {
            let _ = self.handle_one(handler);
        }
    }

    // İstekleri sonsuza kadar karşılar; her bağlantı ayrı bir görevde (thread) işlenir,
    // böylece yavaş bir istemci diğerlerini bekletmez.
    pub fn serve_parallel(self, handler: fn(HttpRequest) -> HttpResponse) {
        while true {
            match self.listener.accept() {
                Ok(conn) => spawn(fn() => __http_handle(conn, handler)).detach(),
                Err(_) => {}
            }
        }
    }

    pub fn close(self) {
        self.listener.close();
    }
}

fn __http_handle(conn: TcpStream, handler: fn(HttpRequest) -> HttpResponse) -> Result<int, str> {
    var c = conn;
    let _ = c.set_timeout(30000);
    let resp = match read_request(&c) {
        Ok(r) => handler(r),
        Err(_) => HttpResponse::text(400, "Bad Request"),
    };
    let w = write_response(c, resp);
    c.close();
    let _ = w?;
    return Ok(0);
}
