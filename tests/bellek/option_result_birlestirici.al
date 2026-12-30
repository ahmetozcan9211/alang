// Option ve Result birleştiricileri.

fn yarim(n: int) -> Option<int> {
    return if n % 2 == 0 { Some(n / 2) } else { None };
}

fn sayi(s: str) -> Result<int, str> {
    return parse_int(s).ok_or("'{s}' bir sayı değil");
}

fn main() {
    let a: Option<int> = Some(8);
    let b: Option<int> = None;
    print(a.map(fn(x) => x + 1));
    print(b.map(fn(x) => x + 1));
    print(a.and_then(yarim).and_then(yarim).and_then(yarim));
    print(Some(6).and_then(yarim).and_then(yarim));
    print(a.filter(fn(x) => x > 10));
    print(b.or(Some(1)));
    print(b.or_else(fn() => Some(2)));
    print(b.unwrap_or_else(fn() => 99));
    print(a.is_some_and(fn(x) => x == 8));
    print(a.map(fn(x) => "<{x}>").unwrap_or("yok"));

    print(sayi("42").map(fn(x) => x * 2));
    print(sayi("kırk"));
    print(sayi("kırk").map_err(fn(e) => "hata: {e}"));
    print(sayi("10").and_then(fn(x) => if x > 5 { Ok(x) } else { Err("küçük") }));
    print(sayi("x").or_else(fn(_e) => sayi("7")));
    print(sayi("x").unwrap_or_else(fn(e) => e.len()));
    print(sayi("3").err());
    print(sayi("y").err());
    print(sayi("12").is_ok_and(fn(x) => x > 10));
}
