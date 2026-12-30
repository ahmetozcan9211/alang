// kullanıcının kendi min'i prelude'unkini geçersiz kılar; prelude içindeki kullanımlar etkilenmez
fn min(a: int, b: int) -> int {
    return a * 1000 + b;
}

fn main() {
    print(min(1, 2));
    print([1, 2, 3, 4, 5].chunks(2));
    print([3, 1, 2].min());
}
