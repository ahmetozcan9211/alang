// beklenen: '<' işlemi için 'Nokta' tipi Ord trait'ini uygulamalı
struct Nokta { x: int }
fn main() {
    print(Nokta { x: 1 } < Nokta { x: 2 });
}
