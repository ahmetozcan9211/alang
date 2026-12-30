// beklenen: '+' işlemi 'P' ve 'P' tiplerine uygulanamaz ('P' için Add trait'ini uygulayın
struct P {
    x: int,
}

fn main() {
    let a = P { x: 1 };
    print((a + a).x);
}
