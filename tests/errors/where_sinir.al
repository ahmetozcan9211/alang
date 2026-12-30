// beklenen: 'Ord' trait'ini uygulamıyor
struct P {
    x: int,
}

fn en<T>(xs: [T]) -> Option<T> where T: Ord {
    return xs.max();
}

fn main() {
    print(en([P { x: 1 }]).is_some());
}
