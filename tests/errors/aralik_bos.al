// beklenen: aralık deseni boş; alt sınır üst sınırdan büyük olamaz
fn main() {
    match 5 {
        9..=1 => print(1),
        _ => print(0),
    }
}
