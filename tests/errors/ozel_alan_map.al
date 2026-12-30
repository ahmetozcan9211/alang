// beklenen: 'Map' tipinin 'keys' alanı iç bir alandır; tipin metotlarını kullanın
fn main() {
    var m: Map<str, int> = Map::new();
    m.set("a", 1);
    print(m.keys);
}
