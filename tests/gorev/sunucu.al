import "std/http";

fn handle(r: HttpRequest) -> HttpResponse {
    if r.path == "/yavas" {
        let t0 = clock_ms();
        while clock_ms() - t0 < 300 {}
        return HttpResponse::text(200, "yavaş");
    }
    return HttpResponse::text(200, "merhaba {r.param("ad").unwrap_or("?")}");
}

fn main() {
    let srv = HttpServer::bind("127.0.0.1", 0).unwrap();
    let port = srv.port();
    let s = spawn(fn() => srv.serve_parallel(handle));
    s.detach();
    let t0 = clock_ms();
    var ts: [Task<str>] = [];
    for i in 0..8 {
        ts.push(spawn(fn() => {
            let path = if i == 0 { "/yavas" } else { "/?ad=g{i}" };
            match http_get("http://127.0.0.1:{port}{path}") {
                Ok(r) => r.body,
                Err(e) => "hata {e}",
            }
        }));
    }
    for t in ts {
        print(t.join());
    }
    print(clock_ms() - t0 < 2000);
}
