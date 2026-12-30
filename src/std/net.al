// std/net: TCP, UDP ve DNS.
//
//     import "std/net";
//
// Bağlantılar otomatik kapanmaz; işiniz bitince close() çağırın.

extern include "handles.c";
extern include "net.c";
extern lib "windows:ws2_32";

extern fn al_sys_tcp_connect(host: str, port: int, timeout_ms: int) -> Result<int, str>;
extern fn al_sys_tcp_listen(host: str, port: int) -> Result<int, str>;
extern fn al_sys_tcp_accept(listener: int) -> Result<int, str>;
extern fn al_sys_tcp_send(sock: int, data: str) -> Result<int, str>;
extern fn al_sys_tcp_recv(sock: int, max: int) -> Result<str, str>;
extern fn al_sys_tcp_close(sock: int);
extern fn al_sys_tcp_port(sock: int) -> int;
extern fn al_sys_tcp_peer(sock: int) -> str;
extern fn al_sys_tcp_timeout(sock: int, ms: int) -> Result<int, str>;
extern fn al_sys_udp_bind(host: str, port: int) -> Result<int, str>;
extern fn al_sys_udp_send(sock: int, host: str, port: int, data: str) -> Result<int, str>;
extern fn al_sys_udp_recv(sock: int, max: int) -> Result<str, str>;
extern fn al_sys_udp_from(sock: int) -> str;
extern fn al_sys_dns_lookup(host: str) -> Result<str, str>;

// ---- TCP bağlantısı ----

// TCP bağlantısı. Kopyaları aynı bağlantıyı paylaşır; close() ile kapatılır.
pub struct TcpStream {
    handle: int,
    // read_line ve read_exact'in fazladan okuduğu veri
    buf: str,
}

impl TcpStream {
    // Sunucuya bağlanır.
    pub fn connect(host: str, port: int) -> Result<TcpStream, str> {
        let h = al_sys_tcp_connect(host, port, 0)?;
        return Ok(TcpStream { handle: h, buf: "" });
    }

    // Bağlanmak için en fazla ms milisaniye bekler.
    pub fn connect_timeout(host: str, port: int, ms: int) -> Result<TcpStream, str> {
        let h = al_sys_tcp_connect(host, port, max(ms, 1))?;
        return Ok(TcpStream { handle: h, buf: "" });
    }

    // Verinin tamamını gönderir; gönderilen bayt sayısını döndürür.
    pub fn write(self, data: str) -> Result<int, str> {
        return al_sys_tcp_send(self.handle, data);
    }

    // En fazla max bayt okur. Bağlantı kapandıysa "" döner.
    pub fn read(inout self, max: int) -> Result<str, str> {
        if self.buf.len() > 0 {
            let n = min(max, self.buf.len());
            let r = self.buf.substr(0, n);
            self.buf = self.buf.substr(n, self.buf.len());
            return Ok(r);
        }
        return al_sys_tcp_recv(self.handle, max);
    }

    // Bir satır okur (satır sonu hariç, "\r\n" de kabul edilir). Bağlantı kapandıysa None.
    pub fn read_line(inout self) -> Option<str> {
        while true {
            match self.buf.find("\n") {
                Some(i) => {
                    var line = self.buf.substr(0, i);
                    self.buf = self.buf.substr(i + 1, self.buf.len());
                    if line.ends_with("\r") {
                        line = line.substr(0, line.len() - 1);
                    }
                    return Some(line);
                }
                None => {}
            }
            let chunk = al_sys_tcp_recv(self.handle, 8192).unwrap_or("");
            if chunk.len() == 0 {
                if self.buf.len() == 0 {
                    return None;
                }
                let rest = self.buf;
                self.buf = "";
                return Some(rest);
            }
            self.buf = self.buf + chunk;
        }
        return None;
    }

    // Tam olarak n bayt okur.
    pub fn read_exact(inout self, n: int) -> Result<str, str> {
        var parts: [str] = [self.buf];
        var have = self.buf.len();
        while have < n {
            let chunk = al_sys_tcp_recv(self.handle, max(n - have, 8192))?;
            if chunk.len() == 0 {
                return Err("bağlantı beklenenden önce kapandı");
            }
            have += chunk.len();
            parts.push(chunk);
        }
        let all = parts.join("");
        self.buf = all.substr(n, all.len());
        return Ok(all.substr(0, n));
    }

    // Karşı taraf bağlantıyı kapatana kadar okur.
    pub fn read_all(inout self) -> Result<str, str> {
        var parts: [str] = [self.buf];
        self.buf = "";
        while true {
            let chunk = al_sys_tcp_recv(self.handle, 65536)?;
            if chunk.len() == 0 {
                break;
            }
            parts.push(chunk);
        }
        return Ok(parts.join(""));
    }

    // Okuma ve yazma için zaman aşımı (ms; 0 = yok). Süre dolunca işlem Err("zaman aşımı") döner.
    pub fn set_timeout(self, ms: int) -> Result<int, str> {
        return al_sys_tcp_timeout(self.handle, ms);
    }

    // Karşı tarafın adresi ("127.0.0.1:5000").
    pub fn peer(self) -> str {
        return al_sys_tcp_peer(self.handle);
    }

    // Bu ucun yerel port numarası.
    pub fn local_port(self) -> int {
        return al_sys_tcp_port(self.handle);
    }

    // Soketi kapatır; sonraki işlemler hata döndürür.
    pub fn close(self) {
        al_sys_tcp_close(self.handle);
    }
}

// ---- TCP sunucusu ----

// Gelen TCP bağlantılarını bekleyen soket.
pub struct TcpListener {
    handle: int,
}

impl TcpListener {
    // host: "127.0.0.1" yalnızca bu makine, "0.0.0.0" tüm ağ arayüzleri. port 0: boş bir port seçilir.
    pub fn bind(host: str, port: int) -> Result<TcpListener, str> {
        let h = al_sys_tcp_listen(host, port)?;
        return Ok(TcpListener { handle: h });
    }

    // Yeni bir bağlantı gelene kadar bekler.
    pub fn accept(self) -> Result<TcpStream, str> {
        let h = al_sys_tcp_accept(self.handle)?;
        return Ok(TcpStream { handle: h, buf: "" });
    }

    // Dinlenen port (bind'a 0 verildiyse seçilen port).
    pub fn port(self) -> int {
        return al_sys_tcp_port(self.handle);
    }

    // Soketi kapatır; sonraki işlemler hata döndürür.
    pub fn close(self) {
        al_sys_tcp_close(self.handle);
    }
}

// ---- UDP ----

// recv_from ile alınan paket: veri ve gönderenin adresi.
pub struct UdpPacket {
    pub data: str,
    // gönderen ("adres:port")
    pub from: str,
}

// UDP soketi.
pub struct UdpSocket {
    handle: int,
}

impl UdpSocket {
    // Yalnızca göndermek için: UdpSocket::bind("0.0.0.0", 0)
    pub fn bind(host: str, port: int) -> Result<UdpSocket, str> {
        let h = al_sys_udp_bind(host, port)?;
        return Ok(UdpSocket { handle: h });
    }

    // Veriyi verilen adrese tek paket olarak gönderir; gönderilen bayt sayısını döndürür.
    pub fn send_to(self, host: str, port: int, data: str) -> Result<int, str> {
        return al_sys_udp_send(self.handle, host, port, data);
    }

    // En fazla max baytlık bir paket bekler.
    pub fn recv_from(self, max: int) -> Result<UdpPacket, str> {
        let data = al_sys_udp_recv(self.handle, max)?;
        return Ok(UdpPacket { data: data, from: al_sys_udp_from(self.handle) });
    }

    // Okuma ve yazma için zaman aşımı (ms; 0 = yok).
    pub fn set_timeout(self, ms: int) -> Result<int, str> {
        return al_sys_tcp_timeout(self.handle, ms);
    }

    // Dinlenen port (bind'a 0 verildiyse seçilen port).
    pub fn port(self) -> int {
        return al_sys_tcp_port(self.handle);
    }

    // Soketi kapatır; sonraki işlemler hata döndürür.
    pub fn close(self) {
        al_sys_tcp_close(self.handle);
    }
}

// ---- DNS ----

// Ad çözümleme: "localhost" → ["127.0.0.1", "::1"]
pub fn resolve(host: str) -> Result<[str], str> {
    let s = al_sys_dns_lookup(host)?;
    if s.len() == 0 {
        return Ok([]);
    }
    return Ok(s.split("\n"));
}
