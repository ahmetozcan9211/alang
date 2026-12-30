// std/net ve std/http: yalnızca bu makinede (127.0.0.1) çalışan ağ testleri.
import "std/http";

fn yanitla(r: HttpRequest) -> HttpResponse {
    if r.path == "/yok" {
        return HttpResponse::text(404, "bulunamadı");
    }
    let ad = r.param("ad").unwrap_or("?");
    return HttpResponse::text(200, "{r.method} {r.path} ad={ad} govde={r.body}").with_header("X-Deneme", "1");
}

fn istek(srv: HttpServer, metin: str) -> str {
    var c = TcpStream::connect("127.0.0.1", srv.port()).unwrap();
    c.write(metin).unwrap();
    srv.handle_one(yanitla).unwrap();
    let r = c.read_all().unwrap();
    c.close();
    return r;
}

fn main() {
    // TCP: satır satır okuma, tam okuma
    let l = TcpListener::bind("127.0.0.1", 0).unwrap();
    var c = TcpStream::connect("127.0.0.1", l.port()).unwrap();
    var s = l.accept().unwrap();
    c.write("bir\r\niki\n12345kalan").unwrap();
    c.close();
    print(s.read_line().unwrap());
    print(s.read_line().unwrap());
    print(s.read_exact(5).unwrap());
    print(s.read_all().unwrap());
    print(s.read_line().is_none());
    s.close();
    l.close();
    print(s.write("x").unwrap_err());
    print(TcpStream::connect("127.0.0.1", 0).unwrap_err());

    // UDP
    let a = UdpSocket::bind("127.0.0.1", 0).unwrap();
    let b = UdpSocket::bind("127.0.0.1", 0).unwrap();
    b.send_to("127.0.0.1", a.port(), "paket").unwrap();
    let p = a.recv_from(64).unwrap();
    print("{p.data} {p.from == "127.0.0.1:{b.port()}"}");
    a.set_timeout(50).unwrap();
    print(a.recv_from(64).unwrap_err());
    a.close();
    b.close();
    print(resolve("127.0.0.1").unwrap());

    // HTTP sunucusu
    let srv = HttpServer::bind("127.0.0.1", 0).unwrap();
    let r1 = istek(srv, "GET /selam?ad=Ada%20L HTTP/1.1\r\nHost: x\r\n\r\n");
    print(r1.split("\r\n")[0]);
    print(r1.contains("x-deneme: 1"));
    print(r1.split("\r\n\r\n")[1]);
    let r2 = istek(srv, "POST /kayit HTTP/1.1\r\nContent-Length: 5\r\n\r\nmerha");
    print(r2.split("\r\n\r\n")[1]);
    let r3 = istek(srv, "GET /yok HTTP/1.1\r\n\r\n");
    print(r3.split("\r\n")[0]);
    let r4 = istek(srv, "bozuk istek\r\n\r\n");
    print(r4.split("\r\n")[0]);
    srv.close();

    // URL yardımcıları
    let u = parse_url("http://ornek.com:8080/a/b?x=1").unwrap();
    print("{u.scheme} {u.host} {u.port} {u.path}");
    print(parse_url("https://[::1]/").unwrap().port);
    print(parse_url("ftp://x").unwrap_err());
    print(url_encode("a b&ç"));
    print(url_decode("a%20b+c%C3%A7"));
}
