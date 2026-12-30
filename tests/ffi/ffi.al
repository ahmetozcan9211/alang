extern include "yardim.c";
extern object "hesap.c" "-DFFI_BAYRAK=7";
extern lib "m";

extern fn ffi_kare(x: int) -> int;
extern fn ffi_hipotenus(a: float, b: float) -> float;
extern fn ffi_bayrak() -> int;
extern fn ffi_selam(ad: str) -> str;
extern fn ffi_bol(a: int, b: int) -> Result<int, str>;
extern fn ffi_toplam(xs: [str]) -> int;
extern fn ffi_pozitif(x: float) -> bool;
extern fn ffi_yaz(s: str);
extern fn ffi_ters_bayt(x: u8) -> u8;
extern fn ffi_buyuk(x: i32) -> u64;

fn main() {
    print(ffi_kare(12));
    print(ffi_hipotenus(3.0, 4.0));
    print(ffi_bayrak());
    print(ffi_selam("Ada"));
    print(ffi_bol(7, 2));
    print(ffi_bol(1, 0));
    print(ffi_toplam(["ab", "cde", ""]));
    print(ffi_toplam([]));
    print(ffi_pozitif(-1.0));
    ffi_yaz("C'den yazıldı");
    print(ffi_ters_bayt(15));
    print(ffi_buyuk(5));
}
