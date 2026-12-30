// beklenen: trait metotlarına 'pub' yazılmaz; trait'in kendisi kadar görünürler
trait T {
    fn a(self) -> int;
}

struct A {
}

impl T for A {
    pub fn a(self) -> int {
        return 1;
    }
}

fn main() {
}
