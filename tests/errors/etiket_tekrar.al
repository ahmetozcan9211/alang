// beklenen: döngü etiketi 'a zaten kullanımda
fn main() {
    'a: for i in 0..3 {
        'a: for j in 0..3 {
            break 'a;
        }
    }
}
