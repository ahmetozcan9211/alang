// beklenen: 'P' tipi 'Show' trait'ini uygulamıyor
struct P {
    x: int,
}

fn goster(x: impl Show) -> str {
    return x.show();
}

fn main() {
    print(goster(P { x: 1 }));
}
