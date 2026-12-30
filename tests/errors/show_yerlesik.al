// beklenen: yerleşik tipler için 'impl Show' yazılamaz; 'goster' tanımındaki 'T: Show' sınırını kaldırıp
fn goster<T: Show>(x: T) -> str {
    return x.show();
}

fn main() {
    print(goster(5));
}
