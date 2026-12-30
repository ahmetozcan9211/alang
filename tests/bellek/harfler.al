fn main() {
    let s = "ışık, İSTANBUL, Çağrı Öğün, straße, ΑΒΓ αβγ, Привет, ǅ";
    print(s.upper());
    print(s.lower());
    print("".upper());
    print("abc".upper() + to_str(from_byte(255).upper().len()));
}
