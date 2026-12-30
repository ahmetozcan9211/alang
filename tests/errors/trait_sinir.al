// beklenen: 'Nokta' tipi 'Show' trait'ini uygulamıyor
struct Nokta { x: int }
fn yaz<T: Show>(x: T) {
    print(x.show());
}
fn main() {
    yaz(Nokta { x: 1 });
}
