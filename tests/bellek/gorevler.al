struct Parca {
    ad: str,
    sayilar: [int],
}

enum Is {
    Topla([int]),
    Yaz(str),
}

fn fib(n: int) -> int {
    return if n < 2 { n } else { fib(n - 1) + fib(n - 2) };
}

fn calistir(i: Is) -> str {
    return match i {
        Topla(xs) => "toplam {xs.fold(0, fn(a, b) => a + b)}",
        Yaz(s) => s.upper(),
    };
}

fn main() {
    // basit görev
    let t = spawn(fn() => fib(25));
    print(t.join());

    // yakalanan değerler kopyalanır; ana thread kendi kopyasını değiştirmeye devam eder
    var veri = [1, 2, 3];
    let p = Parca { ad: "ilk", sayilar: veri };
    let t2 = spawn(fn() => {
        var q = p;
        q.sayilar.push(99);
        q
    });
    veri.push(4);
    let sonuc = t2.join();
    print(sonuc);
    print(veri);
    print(p);

    // birçok görev, enum ve metin sonuçları
    var gorevler: [Task<str>] = [];
    let isler = [Topla([1, 2, 3]), Yaz("merhaba"), Topla([10, 20])];
    for i in isler {
        gorevler.push(spawn(fn() => calistir(i)));
    }
    for g in gorevler {
        print(g.join());
    }

    // sonuç döndürmeyen görev
    let t3 = spawn(fn() {
        let x = fib(10);
        assert(x == 55);
    });
    t3.join();

    // paralel map
    let kareler = par_map([1, 2, 3, 4, 5, 6, 7, 8, 9, 10], fn(x) => x * x);
    print(kareler);
    let fibs = par_map([20, 21, 22, 23], fib);
    print(fibs);
    let bos: [int] = [];
    print(par_map(bos, fn(x) => to_str(x)));
    print(cpu_count() > 0);

    // kapanış içinde kapanış
    let carp = fn(a: int) => a * 3;
    let t5 = spawn(fn() => [1, 2, 3].map(carp));
    print(t5.join());
}
