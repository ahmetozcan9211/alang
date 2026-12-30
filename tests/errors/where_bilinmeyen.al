// beklenen: 'where' içinde bilinmeyen tip parametresi 'U'
fn f<T>(x: T) -> T where U: Ord {
    return x;
}

fn main() {
    print(f(1));
}
