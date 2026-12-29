fn asal_mi(n: int) -> bool {
    if n < 2 {
        return false;
    }
    var i = 2;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i = i + 1;
    }
    return true;
}

fn main() {
    var n = 0;
    var sayac = 0;
    while n < 50 {
        if asal_mi(n) {
            print(n);
            sayac = sayac + 1;
        }
        n = n + 1;
    }
    print("toplam:");
    print(sayac);
}
