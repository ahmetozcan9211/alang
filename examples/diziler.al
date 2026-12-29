// Diziler, metinler ve döngüler
fn main() {
    var sayilar = [5, 3, 8, 1];
    sayilar.push(7);
    print(sayilar);                 // [5, 3, 8, 1, 7]
    print(sayilar.len());           // 5

    // değer semantiği: kopya bağımsızdır
    let kopya = sayilar;
    sayilar.sort();
    print(sayilar);                 // [1, 3, 5, 7, 8]
    print(kopya);                   // [5, 3, 8, 1, 7]

    var toplam = 0;
    for x in sayilar {
        toplam += x;
    }
    print("toplam = {toplam}");

    for i in 0..3 {
        sayilar[i] = sayilar[i] * 10;
    }
    print(sayilar);                 // [10, 30, 50, 7, 8]

    let son = sayilar.pop();
    print("son: {son}, kalan: {sayilar}");
    sayilar.insert(0, 99);
    print(sayilar.remove(1));       // 10
    print(sayilar.slice(1, 3));     // [30, 50]
    print(sayilar.contains(99));    // true
    print(sayilar.index_of(50));    // Some(2)
    print(sayilar.index_of(1000));  // None
    sayilar.reverse();
    print(sayilar);

    // metinler
    let ad = "Ayşe";
    let selam = "Merhaba, " + ad + "!";
    print(selam);
    print(selam.len());             // bayt sayısı
    print(ad.chars());              // UTF-8 karakterleri
    print(ad.chars().len());        // 4
    let kelimeler = "elma,armut,kiraz".split(",");
    print(kelimeler);
    print(kelimeler.join(" | "));
    print("  boşluk  ".trim());
    print("alang".upper());
    print("ALANG".lower());
    print("a-b-c".replace("-", "+"));
    print("ab".repeat(3));
    print("merhaba".substr(0, 3));
    print("merhaba".contains("hab"));
    print("merhaba".starts_with("mer"));
    print("merhaba".ends_with("ba"));
    print("merhaba".find("ha"));

    // iç içe diziler
    var matris: [[int]] = [];
    for i in 0..3 {
        var satir: [int] = [];
        for j in 0..3 {
            satir.push(i * 3 + j);
        }
        matris.push(satir);
    }
    matris[1][1] = -1;
    print(matris);

    var metinler = ["c", "a", "b"];
    metinler.sort();
    print(metinler);

    // break ve continue
    var i = 0;
    while true {
        i += 1;
        if i % 2 == 0 {
            continue;
        }
        if i > 7 {
            break;
        }
        write("{i} ");
    }
    print("");
}
