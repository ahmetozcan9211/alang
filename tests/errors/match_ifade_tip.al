// beklenen: 'int' bekleniyordu, 'str' bulundu
fn main() {
    let x = match 3 {
        1 => 1,
        _ => "bir",
    };
    print(x);
}
