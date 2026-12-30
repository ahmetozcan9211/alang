# alang Dil Başvuru Kılavuzu (1.0)

Bu belge alang'ın tüm sözdizimini, tiplerini ve standart kütüphanesini tanımlar. Dili adım adım öğrenmek için [Öğrenme Rehberi](rehber.md)'ni okuyun.

## 1. Sözcük yapısı

### Kaynak dosyalar
Kaynak dosyalar UTF-8 kodludur ve `.al` uzantısını taşır.

### Yorumlar
- `// ...` satır sonuna kadar
- `/* ... */` blok yorumu (iç içe olamaz)

### Tanımlayıcılar
Bir harf ya da `_` ile başlar; harf, rakam ve `_` içerir. Unicode harfleri (`ç`, `ğ`, `ı`, `ö`, `ş`, `ü` gibi) geçerlidir. `_` tek başına "yok say" anlamına gelir.

### Anahtar kelimeler
```text
fn let var const struct enum impl import return if else while loop for in pub
break continue match true false inout trait extern
```
`self` ve `Self` anahtar kelime değildir, ancak metotlarda ve trait'lerde özel anlam taşır. `dyn` de yalnızca tip konumunda (`dyn Trait`) özel anlam taşır.

### Sabit değerler (literal)
| Tür | Örnekler |
|---|---|
| Tamsayı | `0`, `42`, `1_000_000`, `0xff` (onaltılık), `0o17` (sekizlik), `0b1010` (ikilik) |
| Ondalıklı | `3.14`, `0.5`, `1e9`, `2.5E-3` |
| Mantıksal | `true`, `false` |
| Metin | `"merhaba"`, `"satır\n"`, `"değer: {x}"` |

Metin kaçış dizileri: `\n` `\t` `\r` `\0` `\\` `\"`, `\xHH` (en fazla `7F` olan bir bayt) ve `\u{H...}` (UTF-8 olarak yazılan bir Unicode kod noktası). Metin içindeki `{ifade}` değeri metne yerleştirir; düz `{` ve `}` için `{{` ve `}}` yazılır. Yerleştirilen ifade metin sabitleri içerebilir: `"{ad.replace("a", "b")}"`. İfadeden sonra `:` ile biçim belirteci gelebilir: `[[dolgu]hiza][+][0][genişlik][.hassasiyet][tür]`; hiza `<` `>` `^`, tür `x` `X` `b` `o` (yalnızca tamsayılar), hassasiyet yalnızca `float` için (en fazla 17). Örnekler: `{x:.2}`, `{n:5}`, `{s:<10}`, `{n:08}`, `{n:x}`, `{s:*^9}`. Hiza yazılmazsa sayılar sağa, diğerleri sola yaslanır; `0` işaretten sonra sıfırla doldurur.

## 2. Tipler

| Tip | Açıklama | C karşılığı |
|---|---|---|
| `int` (`i64`) | 64 bit işaretli tamsayı | `int64_t` |
| `i8`, `i16`, `i32` | 8/16/32 bit işaretli tamsayı | `int8_t` ... |
| `u8`, `u16`, `u32`, `u64` | 8/16/32/64 bit işaretsiz tamsayı | `uint8_t` ... |
| `float` | IEEE-754 64 bit | `double` |
| `bool` | `true` / `false` | `bool` |
| `str` | değiştirilemez UTF-8 metin (referans sayımlı) | |
| `[T]` | dinamik dizi (referans sayımlı, copy-on-write) | |
| `(A, B, ...)` | tuple (2–8 eleman); elemanlar `t.0`, `t.1`, ... | |
| `Ad`, `Ad<T, ...>` | kullanıcı tanımlı struct ya da enum | |
| `fn(A, B) -> R`, `fn(A)` | fonksiyon değeri (kapanış ya da adlı fonksiyon; ortam referans sayımlı) | |
| `dyn Trait` | trait nesnesi: `Trait`'i uygulayan herhangi bir tipin değeri (kutulanmış, referans sayımlı; metotlar sanal tablodan çağrılır) | |

Tüm tipler **değer semantiğine** sahiptir: atama, parametre geçirme ve değer döndürme mantıksal olarak kopyalar. Örtük tip dönüşümü yoktur.

**Eşitlik (`==`, `!=`)** her tipte tanımlıdır ve yapısal karşılaştırma yapar; tek istisna `Map` ve `Set`tir: bunlar aynı anahtarlara (elemanlara) ve eşit değerlere sahipse ekleme sırasından bağımsız olarak eşittir (iç içe olduklarında da). Fonksiyon tipleri karşılaştırılamaz. **Sıralama (`<`, `<=`, `>`, `>=`)** `int`, `float`, `str` ve `Ord` trait'ini uygulayan tipler için tanımlıdır; kullanıcı tiplerinde `a < b` ifadesi `a.cmp(b) < 0` anlamına gelir. **Aritmetik işleçler** kullanıcı tipleri için `Add`, `Sub`, `Mul`, `Div`, `Rem` ve `Neg` trait'leriyle tanımlanabilir (`a + b` → `a.add(b)`).

**Metne çevirme:** her değer `print`, `to_str` ve metin yerleştirme ile yazdırılabilir. Struct'lar `Ad { alan: değer }`, enum'lar `Varyant(değer)`, diziler `[a, b]` biçiminde gösterilir; iç içe metinler tırnaklı yazılır. `Show` trait'ini uygulayan tiplerin gösterimi `show()` metodundan gelir (iç içe değerlerde de).

## 3. Bildirimler (üst düzey)

```text
import "yol/dosya.al";   import "std/net";   import "paket";   import "paket/dosya.al";   import "yol" as ad;
[pub] const AD: tip = sabit_değer;     (fn, struct, enum, trait ve impl metotlarının başına da pub yazılabilir)
struct Ad<T, ...> { [pub] alan: tip, ... }
enum Ad<T, ...> { Varyant, Varyant(tip, ...), ... }
impl<T, ...> Ad<T, ...> { fn ... }
trait Ad<T, ...>: ÜstTrait + ... { fn metot(self, ...) -> tip; fn varsayilan(self) { ... } ... }
impl<T: Sınır, ...> Trait for Tip { fn ... }
fn ad<T: Sınır + Sınır, ...>(param: tip, inout param: tip, ...) -> dönüş_tipi [where T: Sınır, ...] { ... }
extern fn ad(param: tip, ...) -> dönüş_tipi;
extern include "dosya.c";   extern object "dosya.c" "bayraklar";   extern lib "ad";
```

- **import:** `.al` ile biten yol, içeren dosyanın klasörüne göredir. `std/ad` bir standart kütüphane modülünü yükler (bölüm 11). Yalın bir ad projenin bir bağımlılığının `lib.al` dosyasını, `paket/dosya.al` ise paketin başka bir dosyasını yükler (bölüm 13). Her dosya bir kez yüklenir. `as` olmadan içe aktarılan dosyaların adları ortak bir alanı paylaşır. `import "..." as ad;` ise modülü kendi ad alanında tutar: adlarına `ad::f()`, `ad::Tip`, `ad::Tip::metot()`, `ad::Varyant`, `ad::Enum::Varyant`, `ad::Trait`, `ad::SABIT` ile (tiplerde, ifadelerde ve desenlerde) ulaşılır ve öneksiz görünmezler. Modül adı küçük harfle başlar ve bir dosyada bir kez kullanılabilir. Yazdırılan değerlerde modül öneki gösterilmez.
- **pub:** `fn`, `struct`, `enum`, `trait`, `const` ve inherent `impl` metotları varsayılan olarak özeldir; yalnızca tanımlandıkları dosyada kullanılabilirler. Başına `pub` yazılanlar her dosyadan kullanılabilir. `pub` enum'ların varyantları da görünürdür; struct alanları ayrıca `pub` ister (`pub struct A { pub x: int, y: int }`). Özel alanlar başka dosyada okunamaz, atanamaz ve struct orada değişmez biçimiyle (`A { ... }`) kurulamaz. Prelude tiplerinin (`Map`, `Set`, `Task`, `Chan`) alanları iç alanlardır. `impl Trait for Tip` metotlarına ve `impl` bloklarının kendisine `pub` yazılmaz; trait metotları trait kadar görünürdür. Prelude'un tanımları her yerde görünür. `extern fn` bildirimleri her yerden çağrılabilir.
- **extern:** bir C fonksiyonunu ve geldiği C kodunu bildirir (bölüm 14).
- **const:** tip bir tamsayı tipi, `float`, `bool` ya da `str` olmalıdır. Değer doğrudan yazılmış bir sabit olmalıdır (eksi işaretine izin verilir).
- **struct:** alanlar virgülle ayrılır; sondaki virgül isteğe bağlıdır. Bir tip kendini değer olarak içerebilir, yeter ki bu döngü bir enum'dan geçsin (`struct Dugum { sonraki: Option<Dugum> }`); yalnızca struct'lardan oluşan döngüler sonsuz boyut demektir ve hatadır.
- **enum:** varyantlar değer taşıyabilir. Enum'lar özyinelemeli olabilir: `enum Agac { Yaprak, Dugum(Agac, int, Agac) }`, `enum Liste<T> { Bos, Hucre(T, Liste<T>) }`.
- **impl:** metotları bir tipe bağlar. İlk parametre `self` ya da `inout self` olabilir. `self` almayan fonksiyonlar statiktir ve `Tip::ad(...)` biçiminde çağrılır. Prelude tipleri ve yerleşik tipler (`int`, `float`, `bool`, `str`, `[T]`) dahil her tipe `impl` eklenebilir. Bir tipte aynı adda iki metot olamaz; yerleşik bir metotla aynı ada sahip metot tanımlanamaz.
- **trait:** metot imzalarından oluşur. `;` ile biten metotlar zorunludur, gövdesi olanlar varsayılandır. `Self`, uygulayan tipin yerine geçer. `self` almayan trait metotları statiktir ve generic kodda `T::metot()` ile çağrılır. `trait A: B + C` yazımı üst trait bildirir: `A`'yı uygulayan her tip `B` ve `C`'yi de uygulamalıdır; `T: A` sınırı `B` ve `C`'nin metotlarını da kullandırır. Üst trait zinciri döngü oluşturamaz.
- **Generic trait:** `trait Ad<T>` her somut argüman listesi için ayrı bir trait gibidir (`Ad<int>`, `Ad<str>`); bir tip aynı generic trait'i farklı argümanlarla birden çok kez uygulayabilir. Aynı adlı metotlardan hangisinin çağrılacağı argüman tiplerine, sonra beklenen sonuç tipine göre seçilir; belirlenemezse hata verilir. Sınırlarda, `dyn`'da, `impl` başlığında ve üst trait'lerde argümanlar yazılmalıdır. `impl` başlığında argümanlar impl'in tip parametrelerini içerebilir (`impl<T> Ad<T> for Kutu<T>`); böyle bir uygulama uyan her tip için geçerlidir. Sınırlarda argümanlar fonksiyonun (ya da impl'in) tip parametrelerini içerebilir (`fn f<T, K: Ad<T>>`); çağrıda bu parametreler, tipin uyguladığı trait'ten çıkarılır ve uygulama tek olmalıdır (değilse beklenen sonuç tipi belirler). `dyn`'da argümanlar somut tipler olmalıdır.
- **dyn Trait:** beklenen tip `dyn T` olduğunda `T`'yi uygulayan bir değer kendiliğinden `dyn T`'ye çevrilir. `dyn T` üzerinden `T`'nin ve üst trait'lerinin, `self` (inout olmayan) alan ve imzasında başka yerde `Self` geçmeyen metotları çağrılabilir. `==` gerçek tipler ve değerler aynıysa doğrudur; yazdırma ve `hash` gerçek tipe devredilir. `dyn T`, generic bir `U: T` sınırını karşılar.
- **impl Trait for Tip:** tüm zorunlu metotlar sağlanmalı, imzalar trait'tekiyle aynı olmalıdır; trait'te olmayan metot eklenemez. Bir trait, aynı tip başı (`Kutu`, `int`, `[]` ...) için en fazla bir kez uygulanabilir. `impl<T: Show> Show for Kutu<T>` gibi koşullu uygulamalar yazılabilir.
- **fn:** dönüş tipi yazılmazsa fonksiyon değer döndürmez. Değer döndüren fonksiyonlar her yolda `return` etmelidir. Ancak `panic(...)`, `exit(...)` ve içinde `break` olmayan bir `while true` döngüsü de yolu sonlandırmış sayılır.
- **main:** parametre almaz, dönüş tipi yoktur ya da `int`'tir (çıkış kodu olarak kullanılır).

Prelude'daki fonksiyonlar (örneğin `min`, `max`) kullanıcı tanımlarıyla geçersiz kılınabilir; bu yalnızca kullanıcı kodunu etkiler, prelude'un kendi metotları (örn. `chunks`) kendi tanımlarını kullanmaya devam eder. Prelude tipleri ve trait'leriyle aynı adlı tip ya da trait tanımlanamaz.

## 4. Deyimler

```text
let ad = ifade;               let ad: tip = ifade;
var ad = ifade;               var ad: tip = ifade;
yer = ifade;                  yer += ifade;   (-= *= /= %=)
ifade;
return;                       return ifade;
if koşul { ... } else if koşul { ... } else { ... }
if let DESEN = ifade { ... } else { ... }     while let DESEN = ifade { ... }
while koşul { ... }
loop { ... }                  (while true ile aynı)
for ad in başlangıç..bitiş { ... }      (bitiş hariç)
for ad in başlangıç..=bitiş { ... }     (bitiş dahil)
for ad in dizi { ... }                  (Map ve Set için .items() üzerinde)
for ad in yineleyici { ... }           (next(inout self) -> Option<T> metodu olan tip)
break;                        continue;
'etiket: for ... { break 'etiket; continue 'etiket; }
match ifade { desen => gövde, desen if koşul => gövde, ... }
let Desen(adlar) = ifade else { ... };
```

- **Gölgeleme yoktur:** görünür bir adla aynı adda yeni bir değişken tanımlanamaz (kardeş bloklarda aynı ad kullanılabilir).
- **Yer (place):** değişken, alan erişimi ya da dizi elemanı zinciri olabilir; örneğin `a`, `p.x`, `izgara[i][j]`, `k.liste[0].ad`. Kökteki değişken `var` ile tanımlanmış ya da bir `inout` parametresi olmalıdır.
- **for … in dizi:** döngü değişkeni elemanın değiştirilemez kopyasıdır. Döngü boyunca diziyi değiştirmek güvenlidir, çünkü döngü başlangıçtaki diziyi gezer.
- **for … in yineleyici:** `for x in e`, `e` dizi değilse `{ var it = e; while let Some(x) = it.next() { ... } }` anlamına gelir; `e` bir tip parametresiyse `Iterator<T>` sınırı gerekir.
- **Koşullar** `bool` olmalıdır.
- **Etiketli döngüler:** `'ad:` yalnızca `while`, `loop` ve `for` önüne yazılır. `break 'ad` ve `continue 'ad` içinde bulundukları o adlı döngüye uygulanır; iç içe döngüler aynı etiketi alamaz, kapanışlar dıştaki etiketleri göremez.
- **match kolları:** `desen => { blok }` ya da `desen => tek_deyim,`. Kollar yukarıdan aşağıya denenir ve eşleşen ilk kol çalışır.
- **Noktalı virgül:** basit deyimler `;` ile biter; bloğun son deyiminden sonra yazılmayabilir (`if tamam { print(1) }`).
- **let-else:** `let Some(x) = ifade else { ... };` değer varyant desenine uyarsa desenin adlarını bloğun geri kalanı için bağlar; uymazsa `else` bloğu çalışır. Bu blok `return`, `break`, `continue`, `panic(...)` ya da `exit(...)` ile bitmelidir.

## 5. Desenler

| Desen | Eşleşir | Bağlar |
|---|---|---|
| `_` | her şey | – |
| `ad` | her şey (ad, eşleşen enum'un bir varyantı değilse) | `ad` |
| `42`, `-3` | eşit tamsayı | – |
| `"metin"` | eşit metin | – |
| `true`, `false` | eşit bool | – |
| `V`, `E::V` | değer taşımayan varyant | – |
| `V(d1, ..., dn)` | varyant ve tüm alt desenler | alt desenlerdekiler |
| `(d1, ..., dn)` | tuple ve tüm alt desenler | alt desenlerdekiler |
| `d1 \| d2 \| ...` | herhangi biri | (bağlayamaz) |
| `a..=b`, `a..b` | `a ≤ x ≤ b` / `a ≤ x < b` olan tamsayı (`int`, `i8`…`u64`); sınırlar sabit sayılardır | – |
| `[d1, ..., dn]` | tam `n` elemanlı dizi ve tüm alt desenler | alt desenlerdekiler |
| `[d1, .., dk]`, `[d1, ..ad]`, `[..ad, dk]` | en az o kadar elemanlı dizi; `..` aradaki elemanları atlar (en fazla bir kez) | alt desenlerdekiler; `..ad` aradaki elemanları yeni bir `[T]` dizisine |

**Kapsayıcılık:** bir `match` olası her değeri kapsamalıdır. Derleyici desenleri iç içe inceler: `(true, _)` ve `(false, _)` bir `(bool, bool)` değerini, `Some(Daire(_))`, `Some(Kare(_))`, `Some(Bos)` ve `None` bir `Option<Sekil>` değerini tam kapsar. Tamsayı ve metin desenleri sonlu bir küme oluşturmaz; onlar için her şeyi yakalayan bir kol (`_` ya da `ad`) gerekir. Dizi desenleri uzunluğa göre incelenir: `[]` ve `[ilk, ..geri]` bir diziyi tam kapsar; `[]` ve `[x]` kapsamaz (`eksik: [_, _, ..]`). Kapsanmayan bir durum varsa hata mesajı bir örnek gösterir: `eksik: Some(None)`. Her değeri yakalayan bir koldan (`_` ya da koşulsuz bir ad) sonra kol yazmak hatadır (`bu kol hiçbir zaman seçilmez`). Büyük harfle başlayan bir desen adı, eşleşen enum'un bir varyantına çok benziyorsa yazım hatası sayılır (`'Kirmzi', 'Renk' tipinin bir varyantı değil; bunu mu demek istediniz: 'Kirmizi'?`).

**Koşullu kollar:** `desen if koşul => gövde` kolu, desen eşleşip koşul (`bool`) doğruysa seçilir; koşul desenin bağladığı adları kullanabilir. Koşul yanlışsa sonraki kollar denenir. Koşullu kollar kapsayıcılık hesabına katılmaz. Boş aralık (`5..=1`) derleme hatasıdır.

## 6. İfadeler ve öncelik

Öncelik yüksekten düşüğe sıralanmıştır. İkili işleçlerin hepsi sola bağlıdır.

| Öncelik | İşleçler |
|---|---|
| 1 | `ifade.alan`, `ifade.metot(...)`, `ifade[i]`, `ifade?`, `f(...)` |
| 2 | `-x`, `!x` |
| 3 | `*` `/` `%` |
| 4 | `+` `-` |
| 5 | `<<` `>>` |
| 6 | `&` |
| 7 | `^` |
| 8 | `\|` |
| 9 | `<` `<=` `>` `>=` |
| 10 | `==` `!=` |
| 11 | `&&` (kısa devre) |
| 12 | `\|\|` (kısa devre) |

İşleç tipleri:

| İşleç | Tipler | Sonuç |
|---|---|---|
| `+` | int, float, str (birleştirme), `[T]` (birleştirme) | aynı tip |
| `- * /` | int, float | aynı tip |
| `%` | int, float | aynı tip |
| `< <= > >=` | int, float, str | bool |
| `== !=` | aynı tipte iki değer | bool |
| `&& \|\| !` | bool | bool |
| `& \| ^` | tamsayılar (bit düzeyinde), bool (kısa devresiz) | aynı tip |
| `<< >>` | tamsayılar (sağ taraf `int` ya da aynı tip) | sol tarafın tipi |
| `!x` | tamsayılar (bitlerin tersi) | aynı tip |

`>>` işaretini korur (aritmetik kaydırma); `<<` taşmayı denetlemez (dışarı kayan bitler atılır). Kaydırma miktarı 0–63 dışındaysa panik oluşur. Bileşik atamalar: `+= -= *= /= %= &= |= ^=`.

Tamsayı işlemlerinde taşma, sıfıra bölme ve `-INT_MIN` panik üretir; işaretsiz tiplerde sıfırın altına inmek de taşmadır, `-x` ise derleme hatasıdır. Farklı tamsayı tipleri aynı işlemde karışmaz. Tipsiz bir tamsayı sabiti, beklenen tipe ya da işlemin diğer tarafının tipine uyar (`let b: u8 = 200;`, `b + 1`); sığmıyorsa derleme hatası verilir. Kaydırmada sınır, tipin bit sayısıdır. float işlemleri IEEE kurallarına uyar (`1.0 / 0.0` sonucu `inf`).

**Değer oluşturma:**
- Struct: `Ad { alan: ifade, ... }`. Her alan tam olarak bir kez verilmelidir. `alan` tek başına `alan: alan` demektir. Sonda yazılan `..taban` (aynı tipte bir ifade, bir kez değerlendirilir) verilmeyen alanları tabandan kopyalar: `Ad { x: 1, ..eski }`. `if`, `while`, `for` ve `match` başlıklarında struct değeri parantez içinde yazılmalıdır.
- Dizi: `[a, b, c]`. Boş dizi `[]` için tip, bağlamdan (tip notu, parametre tipi vb.) çıkarılabilmelidir.
- Varyant: `E::V`, `E::V(x)` ya da ad tek bir enum'a aitse kısaca `V`, `V(x)`.

- `if` / `match` / blok ifadeleri: `if k { a } else { b }`, `match x { d => a, ... }`, `{ deyimler; değer }`. Her dalın son deyimi, sonunda `;` olmayan bir ifade, dalın değeridir. Değer üreten dalların tipi aynı olmalıdır; bir dal bunun yerine `return`, `break`, `continue`, `panic(...)` ya da `exit(...)` ile çıkabilir. Değer olarak kullanılan `if`'in `else` dalı olmalıdır. Deyim başında `if` ve `match` deyimdir.
- Kapanış: `fn(x: int, y) -> tip { ... }` ya da `fn(x) => ifade`. Parametre tipleri beklenen fonksiyon tipinden çıkarılabiliyorsa yazılmayabilir. Blok gövdesinin son satırı noktalı virgülsüz bir ifadeyse kapanışın değeridir. Dönüş tipi yazılmazsa ilk `return`'den, bu son ifadeden ya da `=>` ifadesinden çıkarılır. Çevredeki değişkenler **kopyalanarak** yakalanır ve kapanış içinde değiştirilemez.
- Fonksiyon değeri: adlı fonksiyonlar (`f`) ve metotlar (`Tip::m`) parantezsiz yazılınca değer olur. Generic bir fonksiyon, beklenen fonksiyon tipi tam biliniyorsa değer olarak kullanılabilir (`let f: fn(int) -> int = id;`).

**Çağrılar:** `f(a, &b)`: `inout` parametrelerine `&yer` geçirilir. Metot çağrısı `x.m(...)` ile yapılır; `inout self` alan metotlar için alıcının değiştirilebilir bir yer olması gerekir ve `&` yazılmaz. Fonksiyon tipindeki bir değer `f(x)`, `dizi[i](x)`, `g()(x)` ya da alan için `nesne.alan(x)` biçiminde çağrılır.

**Değerlendirme sırası:** argümanlar ve işlenenler soldan sağa değerlendirilir.

**`?` işleci:** `Option<T>` üzerinde `None` ise fonksiyondan `None` ile döner, değilse `T` değerini verir. `Result<T, E>` üzerinde `Err(e)` ise `Err(e)` ile döner. Fonksiyonun dönüş tipi aynı aileden olmalıdır (Result için hata tipi `E` de aynı olmalıdır).

## 7. Generic'ler

- Tip parametreleri `<...>` içinde yazılır: `fn f<T>`, `struct S<T>`, `enum E<T>`, `impl<T> S<T>`.
- Çağrılarda tip argümanları açıkça yazılmaz; argüman tiplerinden ve beklenen tipten (tip notu, parametre tipi, dönüş tipi) **çıkarılır**. Çıkarılamazsa derleyici tip notu ister.
- Tip parametrelerine trait sınırı konabilir: `fn f<T: Ord + Show>`, `impl<T: Show> Show for Kutu<T>`. Sınırlar ayrıca dönüş tipinden (impl'de başlıktan) sonra, gövdeden önce bir `where` yan tümcesiyle yazılabilir: `fn f<T>(x: T) -> T where T: Ord + Show { ... }`; `<...>` içindekilerle birleşir, sonda virgül olabilir. `where` bağlamsal bir kelimedir, ayrılmış değildir. Parametre tipi olarak `impl A + B` yazmak adsız bir `T: A + B` tip parametresi ekler; her `impl` ayrı bir parametredir ve yalnızca parametre tipinin en dışında yazılabilir. Struct ve enum parametrelerinde sınır yazılmaz.
- Generic gövdeler iki kez denetlenir: önce **soyut** olarak (tip parametreleri bilinmeyen tipler olarak; yalnızca sınırların sağladığı metotlar ve her tipte geçerli işlemler kullanılabilir: `==`, `!=`, `print`, `to_str`, `hash`, yerleştirme), sonra her somut tip kombinasyonu için. Her kombinasyon için ayrı bir kopya üretilir (monomorfizasyon); çalışma zamanı maliyeti yoktur.
- Çağrı yerinde somut tiplerin sınırları sağlayıp sağlamadığı denetlenir.

## 8. inout ve dışlayıcılık

- `inout p: T` parametresi çağıranın değişkenine çağrı süresince erişir. Çağrıda `&yer` yazılmalıdır.
- `inout` olmayan parametreler değiştirilemez.
- **Dışlayıcılık kuralı:** aynı kök değişken bir çağrıda birden fazla `inout` argümanda kullanılamaz (`f(&a, &a)`, `f(&a.x, &a.y)`, `a.metot(&a.alan)` hatadır).
- Aynı çağrıdaki diğer (inout olmayan) argümanlar, değişiklikten **önceki** değeri görür.

## 9. Bellek modeli

- `str` ve `[T]` yığında (heap) tutulur ve referans sayılır. Kopyalama sayacı artırır; değiştirme, paylaşılan veride önce kopya alır (copy-on-write).
- Kendini (bir döngü üzerinden) içeren enum'lar da yığında, referans sayılan düğümler olarak tutulur; enum yükleri yerinde değiştirilemediği için düğümler kopyalanmadan paylaşılır. Uzun zincirlerin bırakılması özyinelemesizdir.
- Her değer, son sahibi kapsamdan çıktığında (blok sonu, `return`, `break`, `continue`) bırakılır. Çöp toplayıcı yoktur.
- Referanslar saklanamaz, bu yüzden sarkan referans ya da kullanım sonrası serbest bırakma (use-after-free) oluşamaz.
- Kapanışlar yakaladıkları değerlerin kopyasını, referans sayımlı bir ortamda saklar; referans tutmazlar.
- Döngüsel referans kurulamadığı için referans sayımı sızıntıya yol açmaz.

## 10. Çalışma zamanı hataları (panik)

Panik, stderr'e `panik: <mesaj>` yazar ve programı **101** çıkış koduyla sonlandırır. Panik nedenleri:

- int taşması (`+ - * /`, tekli `-`, `abs`; taşmasız işlemler için `wrapping_*` ve `checked_*` metotları), sıfıra bölme ya da sıfıra göre mod alma
- dizi indeksi sınır dışı, geçersiz `slice`/`substr` aralığı, boş diziden `pop`
- `unwrap`/`expect` çağrısının `None` ya da `Err` üzerinde yapılması
- `assert` başarısızlığı, `panic(mesaj)` çağrısı
- `to_int` ile int'e sığmayan bir float'ın (ya da `i64` aralığını aşan bir `u64`'ün) dönüştürülmesi; `u8(x)` gibi dönüşümlerde değerin hedef aralığa sığmaması
- `split` metoduna boş ayraç verilmesi (`s.split("")`; karakterler için `chars()` kullanın)
- 0–63 dışında bir kaydırma miktarı (`<<`, `>>`)
- sınır dışı `byte(i)`, geçersiz kod noktasıyla `chr`, 0–255 dışında `from_byte`
- aynı görev için `join`/`detach` çağrısının iki kez yapılması
- kapalı bir kanala `send`, bir kanalın iki kez `close` edilmesi
- yorumlayıcıda kilitlenme: boş bir kanaldan `recv` beklenirken ona yazabilecek görev kalmaması
- bellek yetersizliği

## 11. Standart kütüphane

### Yerleşik fonksiyonlar

| İmza | Açıklama |
|---|---|
| `print(x: herhangi)` | değeri yazar ve satır sonuna geçer |
| `write(x: herhangi)` | satır sonu eklemeden yazar |
| `to_str(x: herhangi) -> str` | değeri metne çevirir |
| `to_int(x) -> int` | her tamsayı tipini ve float'ı kabul eder; float'ın kesirli kısmını atar |
| `to_float(x) -> float` | her tamsayı tipini ve float'ı kabul eder |
| `i8(x)`, `i16(x)`, `i32(x)`, `u8(x)`, `u16(x)`, `u32(x)`, `u64(x)` | herhangi bir tamsayı tipinden dönüşüm; sığmıyorsa panik |
| `parse_int(s: str) -> Option<int>` | `"42"` → `Some(42)`; geçersizse `None` |
| `parse_float(s: str) -> Option<float>` | |
| `read_line() -> Option<str>` | stdin'den bir satır okur (satır sonu hariç); giriş bittiyse `None` |
| `args() -> [str]` | komut satırı argümanları (program adı hariç) |
| `read_file(yol: str) -> Result<str, str>` | |
| `write_file(yol: str, içerik: str) -> Result<int, str>` | yazılan bayt sayısını döndürür |
| `panic(mesaj: str)` | programı panikle sonlandırır |
| `assert(koşul: bool)`, `assert(koşul: bool, mesaj: str)` | |
| `exit(kod: int)` | programı sonlandırır |
| `abs(x: int\|float)` | mutlak değer |
| `sqrt`, `floor`, `ceil`, `round` `(x: float) -> float` | |
| `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `exp`, `ln`, `log10`, `log2`, `cbrt`, `trunc` `(x: float) -> float` | açılar radyan; `ln` doğal logaritma; tanım dışı değerler `NaN`/`inf` verir |
| `atan2(y: float, x: float)`, `hypot(x: float, y: float)` `-> float` | |
| `PI`, `TAU` | prelude sabitleri (`float`); aynı adlı bir kullanıcı sabiti bunları geçersiz kılar |
| `pow(taban: float, üs: float) -> float` | |
| `rand(a: int, b: int) -> int` | a ile b arasında (ikisi dahil) rastgele sayı |
| `clock_ms() -> int` | Unix zamanı (milisaniye) |
| `min<T: Ord>(a: T, b: T) -> T`, `max<T: Ord>(a: T, b: T) -> T` | prelude |
| `hash(x: herhangi) -> int` | yapısal hash; eşit değerlerin hash'i eşittir |
| `repr(x: herhangi) -> str` | hata ayıklama gösterimi (metinler tırnaklı) |
| `chr(kn: int) -> str` | Unicode kod noktası `kn` olan karakter (UTF-8) |
| `spawn<T>(f: fn() -> T) -> Task<T>` | `f`'yi yeni bir thread'de çalıştırır (bölüm 11, Task) |
| `cpu_count() -> int` | işlemci sayısı |
| `par_map<T, U>(xs: [T], f: fn(T) -> U) -> [U]` | prelude; `cpu_count()` kadar göreve bölünmüş `map`, sıra korunur |
| `from_byte(b: int) -> str` | tek baytlık metin (0–255; sonradan birleştirilecek UTF-8 olmayan baytlar kurulabilir) |

### Tamsayı metotları

`int` ve tüm sabit genişlikli tamsayı tipleri için (`T` alıcının tipidir):

| Metot | Sonuç |
|---|---|
| `wrapping_add(x: T)`, `wrapping_sub(x: T)`, `wrapping_mul(x: T)` | `T`: sonuç tipin bit genişliğinde sarılır (ikiye tümleyen); panik yok |
| `checked_add(x: T)`, `checked_sub(x: T)`, `checked_mul(x: T)` | `Option<T>`: taşmada `None` |

### str metotları

Metotlar bayt indeksleriyle çalışır; `chars()` UTF-8 karakterlerine böler. Büyük/küçük harf dönüşümü Unicode'un basit (birebir) eşlemelerini kullanır, dile bağlı değildir; geçersiz UTF-8 baytları değişmez.

| Metot | Sonuç |
|---|---|
| `len()` | `int` (bayt sayısı) |
| `substr(i, j)` | `str`: [i, j) aralığı |
| `contains(s)`, `starts_with(s)`, `ends_with(s)` | `bool` |
| `find(s)` | `Option<int>`: ilk geçtiği yer |
| `split(ayraç)` | `[str]` (ayraç boşsa panik) |
| `chars()` | `[str]`: UTF-8 karakterleri |
| `trim()` | `str`: baştaki ve sondaki boşluklar atılır |
| `upper()`, `lower()` | `str` |
| `replace(eski, yeni)` | `str`: tüm geçişler değiştirilir |
| `repeat(n)` | `str` |
| `byte(i)` | `int`: i konumundaki bayt (0–255) |
| `is_empty()` | `bool` |
| `trim_start()`, `trim_end()` | `str`: yalnızca baştaki / sondaki boşluklar silinir |
| `lines()` | `[str]`: `\n` ya da `\r\n` ile ayrılmış satırlar (sondaki satır sonu boş satır eklemez) |
| `split_whitespace()` | `[str]`: art arda boşluklarla ayrılmış sözcükler |
| `rfind(s)` | `Option<int>`: son geçtiği yer |
| `strip_prefix(p)`, `strip_suffix(p)` | `Option<str>`: metin `p` ile başlıyor / bitiyorsa geri kalanı |
| `split_once(sep)` | `Option<(str, str)>`: ilk `sep`'ten öncesi ve sonrası |
| `count(s)` | `int`: çakışmadan kaç kez geçtiği |
| `char_count()` | `int`: UTF-8 karakter sayısı (`len()` bayt sayar) |

### [T] metotları

`*` ile işaretli metotlar diziyi değiştirir; bu yüzden alıcı `var` ile tanımlanmış bir değişken (ya da `inout`) olmalıdır.

| Metot | Sonuç |
|---|---|
| `len()` | `int` |
| `push(x)`* | sona ekler |
| `pop()`* | `T`: son elemanı çıkarır |
| `insert(i, x)`* | i konumuna ekler |
| `remove(i)`* | `T`: i konumundaki elemanı çıkarır |
| `clear()`* | tüm elemanları siler |
| `reverse()`* | sırayı tersine çevirir |
| `sort()`* | küçükten büyüğe sıralar (`T: Ord`) |
| `sort_by(cmp)`* | kararlı sıralama; `cmp(a, b) < 0` ise `a` önce |
| `slice(i, j)` | `[T]`: [i, j) aralığının kopyası |
| `contains(x)` | `bool` |
| `index_of(x)` | `Option<int>` |
| `join(ayraç)` | `str` (yalnızca `[str]`) |
| `map(f: fn(T) -> U)` | `[U]` |
| `filter(f: fn(T) -> bool)` | `[T]` |
| `fold(baş: A, f: fn(A, T) -> A)` | `A` |
| `each(f: fn(T))` | her eleman için `f` |
| `any(f)`, `all(f)` | `bool` |
| `count(f)` | `int` |
| `find(f)` | `Option<T>` |
| `position(f)` | `Option<int>` |
| `enumerate()` | `[(int, T)]` |
| `zip(d)` | `[(T, U)]` (kısa olanın uzunluğu) |
| `is_empty()` | `bool` |
| `first()`, `last()` | `Option<T>` |
| `extend(d)`* | `d`'nin elemanlarını sona ekler |
| `concat(d)` | `[T]`: art arda eklenmiş yeni dizi |
| `rev()` | `[T]`: ters sıralı kopya |
| `chunks(n)`, `windows(n)` | `[[T]]`: `n`'er elemanlı parçalar / kayan pencereler |
| `dedup()` | `[T]`: art arda tekrarlar tek elemana inmiş kopya |
| `unique()` | `[T]`: tekrarsız elemanlar, ilk görülme sırasıyla |
| `take(n)`, `skip(n)` | `[T]`: ilk `n` eleman / ilk `n` dışındakiler (sınırlar kırpılır) |
| `flat_map(f: fn(T) -> [U])` | `[U]` |
| `flatten()` | `[T]` (yalnızca `[[T]]`) |
| `partition(f)` | `([T], [T])`: `f`'nin `true` / `false` dedikleri |
| `group_by(f: fn(T) -> K)` | `Map<K, [T]>` |
| `sort_by_key(f: fn(T) -> K)`* | anahtara göre kararlı sıralama (`K: Ord`) |
| `min_by_key(f)`, `max_by_key(f)` | `Option<T>`: anahtarı en küçük / en büyük ilk eleman (`K: Ord`) |
| `min()`, `max()` | `Option<T>` (`T: Ord`) |
| `sorted()` | `[T]`: sıralı kopya (`T: Ord`) |
| `binary_search(x)` | `Option<int>`: sıralı dizide ikili arama (`T: Ord`) |
| `sum()` | `T`: toplam; boş dizide `T::zero()` (`T: Add + Zero`; tüm sayı tipleri) |

Kapanış alan metotlar prelude'da alang ile yazılmıştır (`impl<T> [T]`).

### Trait'ler: Ord, Show ve işleç trait'leri

| Trait | Metot | Uygulayanlar |
|---|---|---|
| `Ord` | `fn cmp(self, other: Self) -> int` (negatif: küçük, 0: eşit, pozitif: büyük) | `int`, `float`, `str` |
| `Show` | `fn show(self) -> str` | (`int`, `float`, `bool` ve `str` için uygulanamaz) |
| `Add`, `Sub`, `Mul`, `Div`, `Rem` | `fn add(self, other: Self) -> Self` (`sub`, `mul`, `div`, `rem`) | sayı tipleri; `Add`: ayrıca `str` |
| `Neg` | `fn neg(self) -> Self` | `int`, `i8`, `i16`, `i32`, `float` |
| `Zero` | `fn zero() -> Self` (toplamanın etkisiz elemanı; `Add` ile birlikte dizilere `sum()` kazandırır) | tüm sayı tipleri |
| `Iterator<T>` | `fn next(inout self) -> Option<T>`; hazır tüketiciler: `collect() -> [T]`, `count() -> int`, `fold(init, f)`, `each(f)`, `any(f)`, `all(f)`, `find(f) -> Option<T>`, `position(f) -> Option<int>`, `nth(n)`, `last()`; tembel adaptörler: `map(f)`, `filter(f)`, `take(n)`, `skip(n)`, `take_while(f)`, `enumerate()` (`(int, T)`), `zip(it)` (`(T, U)`), `chain(it)`. Kaynaklar: `xs.iter()`, `range(a, b)`, `iterate(seed, f)` | – |

Kullanıcı tiplerinde `a + b`, `a - b`, `a * b`, `a / b`, `a % b` ve `-a` bu metotlara çevrilir; `a += b` gibi bileşik atamalar `a = a + b` olarak işlenir.

### Option&lt;T&gt;

`enum Option<T> { Some(T), None }`

`is_some()`, `is_none()`, `unwrap()`, `expect(mesaj)`, `unwrap_or(varsayılan)`, `unwrap_or_else(f)`, `map(f)`, `and_then(f)`, `filter(f)`, `or(o)`, `or_else(f)`, `is_some_and(f)`, `ok_or(hata) -> Result<T, E>`

### Result&lt;T, E&gt;

`enum Result<T, E> { Ok(T), Err(E) }`

`is_ok()`, `is_err()`, `unwrap()`, `unwrap_err()`, `expect(mesaj)`, `unwrap_or(varsayılan)`, `unwrap_or_else(f)`, `ok() -> Option<T>`, `err() -> Option<E>`, `map(f)`, `map_err(f)`, `and_then(f)`, `or_else(f)`, `is_ok_and(f)`

### Map&lt;K, V&gt;

Açık adreslemeli hash tablosu. Anahtar herhangi bir tip olabilir (hash `hash()` ile yapısal olarak hesaplanır). Ekleme, arama ve silme ortalama O(1)'dir. `keys()`/`values()` eklenme sırasını verir; `remove` son girdiyi silinenin yerine taşır. `==` ve `hash` sıradan bağımsızdır: aynı girdileri farklı sırayla eklenmiş iki map eşittir ve hash'leri aynıdır; bu yüzden `Set<Set<int>>` gibi iç içe kullanım doğru çalışır.

| Metot | Sonuç |
|---|---|
| `Map::new()` | boş map (tip notu gerekir) |
| `len()`, `is_empty()` | `int`, `bool` |
| `has(k)` | `bool` |
| `get(k)` | `Option<V>` |
| `get_or(k, varsayılan)` | `V` |
| `set(k, v)`* | ekler ya da günceller |
| `remove(k)`* | `Option<V>`: silinen değer |
| `clear()`* | tümünü siler |
| `keys()` | `[K]` |
| `values()` | `[V]` |
| `items()` | `[(K, V)]` (ekleme sırasıyla) |
| `Map::from(çiftler: [(K, V)])` | çiftlerden map (tekrar eden anahtarda son değer) |
| `update(k, varsayılan, f)`* | değeri `f(eski)` yapar; anahtar yoksa `f(varsayılan)` ekler |
| `retain(f: fn(K, V) -> bool)`* | yalnızca `f`'nin `true` dediği girdileri bırakır |
| `extend(diğer)`* | diğer map'in girdilerini ekler |
| `map_values(f: fn(V) -> W)` | `Map<K, W>` |

Yazdırıldığında `{"a": 1, "b": 2}` biçiminde gösterilir.

### Set&lt;T&gt;

Tekrarsız elemanlar kümesi (`Map<T, bool>` üzerine kuruludur). Yazdırıldığında `{1, 2}` biçiminde gösterilir.

| Metot | Sonuç |
|---|---|
| `Set::new()` | boş küme (tip notu gerekir) |
| `Set::from(xs: [T])` | diziden küme |
| `len()` | `int` |
| `has(x)` | `bool` |
| `add(x)`* | ekler |
| `remove(x)`* | `bool`: eleman var mıydı |
| `items()` | `[T]` |
| `is_empty()` | `bool` |
| `clear()`* | tümünü siler |
| `union(diğer)`, `intersection(diğer)`, `difference(diğer)` | `Set<T>`: birleşim, kesişim, fark |
| `is_subset(diğer)` | `bool` |

### Task&lt;T&gt;

`spawn` tarafından döndürülür. `spawn`'a verilen kapanış önce **derin kopyalanır** (thread'ler arasında referans sayacı paylaşılmaz); bu yüzden görevler hiçbir değeri paylaşmaz ve veri yarışı oluşamaz.

| Metot | Sonuç |
|---|---|
| `join()` | `T`: görevi bekler ve sonucunu döndürür |
| `detach()` | görevi beklemeden bırakır; sonucu atılır |

`join` ya da `detach` her görev için bir kez çağrılabilir (`Task` değerinin kopyaları üzerinden de); ikinci çağrı panik verir. Herhangi bir görevdeki panik programı sonlandırır. `main` bittiğinde bitmemiş görevler de durur. Değer döndürmeyen görevlerin tipi `Task<void>`'dir. Yorumlayıcıda görevler tek thread'de, sonuçları gerektiğinde (`join`, `detach` ya da boş bir kanaldan okuma) çalışır.

### Chan&lt;T&gt;

`Chan::new()` ile oluşturulan, görevler arasında değer taşıyan sınırsız FIFO kuyruğu. Kanal bir tanıtıcıdır (kopyaları aynı kanalı gösterir); gönderilen değerler derin kopyalanır.

| Metot | Sonuç |
|---|---|
| `send(v: T)` | değeri kuyruğun sonuna ekler; kanal kapalıysa panik |
| `recv()` | `Option<T>`: bir değer gelene dek bekler; kanal kapalı ve boşsa `None` |
| `try_recv()` | `Option<T>`: beklemez; hazır değer yoksa `None` |
| `close()` | kanalı kapatır (bekleyen `recv`'ler uyanır); ikinci çağrı panik verir |

### Shared&lt;T&gt;

`Shared::new(v)` ile oluşturulan, paylaşılan değiştirilebilir hücre. Bir tanıtıcıdır: kopyaları (kapanışların ve görevlerin yakaladıkları dahil) aynı değeri gösterir. Değer içeri ve dışarı derin kopyalanarak geçer; her işlem kilit altında yapılır.

| Metot | Sonuç |
|---|---|
| `get()` | `T`: değerin kopyası |
| `set(v: T)` | değeri değiştirir |
| `update(f: fn(T) -> T)` | `T`: değeri `f(değer)` ile bölünmeden değiştirir ve yeni değeri döndürür; `f` aynı hücreye erişmemelidir (kilitlenir) |

### Standart modüller

`import "std/ad";` ile yüklenir. Başarısız olabilen fonksiyonlar `Result<_, str>` döndürür. Yorumlayıcıda doğrudan Rust ile gerçeklenmişlerdir; playground'da yalnızca `std/json` çalışır.

| Modül | API |
|---|---|
| `std/net` | `TcpStream::connect(host, port)`, `connect_timeout(host, port, ms)`; metotlar `write(veri) -> Result<int, str>`, `read(en_fazla)`*, `read_line()`* `-> Option<str>`, `read_exact(n)`*, `read_all()`*, `set_timeout(ms)`, `peer() -> str`, `local_port() -> int`, `close()`. `TcpListener::bind(host, port)`, `accept() -> Result<TcpStream, str>`, `port()`, `close()`. `UdpSocket::bind(host, port)`, `send_to(host, port, veri)`, `recv_from(en_fazla) -> Result<UdpPacket, str>` (`UdpPacket { data, from }`), `set_timeout(ms)`, `port()`, `close()`. `resolve(host) -> Result<[str], str>` |
| `std/http` | `http_get(url)` (en fazla 5 yönlendirmeyi izler), `http_post(url, içerik_tipi, gövde)`, `http_request(metot, url, başlıklar: Map<str, str>, gövde)`; hepsi `-> Result<HttpResponse, str>`. `HttpResponse { status, reason, headers, body }`: `HttpResponse::new/text/html/json(durum, gövde)`, `with_header(ad, değer)`, `header(ad) -> Option<str>`, `ok() -> bool`. `HttpServer::bind(host, port)`, `port()`, `handle_one(işleyici)`, `serve(işleyici)`, `serve_parallel(işleyici)` (her bağlantı ayrı bir görevde), `close()`; `işleyici: fn(HttpRequest) -> HttpResponse`. `HttpRequest { method, path, query, headers, body, peer }`: `header(ad)`, `param(ad)`, `form(ad)`. Alt düzey: `read_request(&bağlantı)`, `write_response(bağlantı, yanıt)`. URL: `parse_url(url) -> Result<Url, str>` (`Url { scheme, host, port, path }`), `url_encode(s)`, `url_decode(s)`, `http_reason(kod)`. `https://` için sistemdeki `curl` kullanılır |
| `std/json` | `json_parse(metin) -> Result<Json, str>`; `enum Json { Null, Bool(bool), Num(float), Str(str), Arr([Json]), Obj([JsonField]) }`, `JsonField { key, value }`; `json_object()`, `json_array()`, `json_quote(s)`; metotlar `get(anahtar)`, `at(i)` `-> Option<Json>`, `len()`, `keys()`, `items()`, `is_null()`, `as_str()`, `as_float()`, `as_int()`, `as_bool()` (Option döndürür), `with(anahtar, değer)`, `push(değer)` (yeni değer döndürür), `to_json()`, `pretty()`. `Json` yazdırılınca sıkışık JSON çıkar |
| `std/process` | `run_process(program, argümanlar: [str])`, `run_process_input(program, argümanlar, girdi)` `-> Result<ProcessOutput, str>` (`ProcessOutput { code, stdout, stderr }`, `success() -> bool`); `env_var(ad) -> Option<str>`; `sleep_ms(ms)` |
| `std/fs` | `path_exists(yol)`, `is_dir(yol)` `-> bool`; `create_dir(yol)` (üst dizinlerle), `remove_path(yol)` (dosya ya da boş dizin), `append_file(yol, içerik)` `-> Result<int, str>`; `list_dir(yol) -> Result<[str], str>` (sıralı adlar); `join_path(a, b) -> str` |

`*` ile işaretli metotlar `var` alıcı ister (okuma tamponu tutarlar).

## 12. Komut satırı

```text
alang run [dosya.al] [argümanlar...]   derle ve çalıştır
alang build [dosya.al] [-o çıktı]      çalıştırılabilir dosya üret (Windows'ta uzantısız çıktıya .exe eklenir)
alang check [dosya.al]                 yalnızca denetle
alang emit-c <dosya.al>                üretilen C kodunu yazdır
alang interp [dosya.al] [argümanlar...] C derleyicisi olmadan yorumlayıcıyla çalıştır (çıktı `run` ile aynı)
alang test [dosya.al]                  test_* fonksiyonlarını her biri ayrı süreçte çalıştır
alang fmt [dosyalar...] [--check]      kodu biçimlendir (projede dosya verilmezse tüm .al dosyaları); --check yalnızca bildirir
alang doc [dosya.al | std/mod] [-o çıktı.md|.html] [--all]   yorumlardan API belgesi (yalnızca pub öğeler; --all hepsi)
alang new <ad>                         proje dizini oluştur
alang init                             bulunulan dizini projeye çevir
alang add <ad> --git <url> [--tag t | --branch b | --rev r] [--dir d]
alang add <ad> --path <dizin>          bağımlılık ekle
alang remove <ad>                      bağımlılığı kaldır
alang fetch                            alang.lock'taki sürümleri indir
alang update [ad...]                   bağımlılıkları güncelle
alang lsp                              dil sunucusu (LSP, stdin/stdout): tanılar, hover, tanıma git, semboller, tamamlama
alang version
```

Bir projenin içinde (`alang.toml` bulunan dizinde ya da altında) dosya argümanı yazılmayabilir; projenin `main` dosyası kullanılır.

Ortam değişkenleri: `CC` (C derleyicisi, örn. `clang` ya da `zig cc`; verilmemişse `cc`, `gcc`, `clang` sırayla denenir), `ALANG_CFLAGS` (ek C derleyici bayrakları), `ALANG_CACHE` (paketlerin ve derlenmiş C nesnelerinin önbellek dizini) ve `ALANG_LANG` (mesaj dili: `tr` varsayılan, `en` İngilizce; her komutta `--lang en|tr` bayrağı da kullanılabilir).

Derleyici çıkış kodları: `0` başarı, `1` derleme hatası, `2` kullanım hatası. `run` komutu programın kendi çıkış kodunu döndürür.

## 13. Paketler

Bir projenin `alang.toml` dosyası:

```toml
[package]
name = "uygulama"     # harf, rakam, _ ve -
version = "0.1.0"
main = "main.al"      # isteğe bağlı, varsayılan main.al

[dependencies]
sqlite = { git = "https://github.com/ahmetozcan9211/alang", tag = "v1.0.0", dir = "packages/sqlite" }
yardimci = { path = "../yardimci" }
```

- Git bağımlılığı `git` ve en fazla birer `tag`, `branch`, `rev` alır (hiçbiri yoksa varsayılan dal); `dir`, paketin depo içindeki dizinidir. Yol bağımlılığı `alang.toml` dosyasına göredir.
- `alang.lock` her git bağımlılığının tam commit'ini kaydeder; `alang fetch` bunu yeniden kurar, `alang update` ilerletir. `run`, `build`, `check`, `test` ve `interp` önce eksik paketleri indirir.
- Paket, içinde `lib.al` bulunan bir dizindir; kendi `alang.toml` bağımlılıkları da çözülür. Bağımlılık grafiği düzdür: bir ad bir paket demektir; aynı ada iki farklı kaynak hatadır.
- Paketler `ALANG_CACHE` dizininde ya da `~/Library/Caches/alang` (macOS), `$XDG_CACHE_HOME/alang` / `~/.cache/alang` (Linux), `%LOCALAPPDATA%\alang` (Windows) altında saklanır.

## 14. C arayüzü (FFI)

```text
extern include "yapistir.c";        // üretilen C koduna çalışma zamanından sonra eklenir
extern object "buyuk.c" "-DBAYRAK=1"; // ayrı derlenir, önbelleğe alınır; bayraklar isteğe bağlı
extern lib "z";                     // -lz; önekler: windows:, unix:, linux:, macos:
extern fn ad(a: int, s: str) -> Result<int, str>;
```

Yollar, bulundukları dosyaya göredir; `"std/handles.c"` standart tutamaç tablosudur (`al_h_new`, `al_h`, ...). İzin verilen tipler ve C karşılıkları:

| alang | C |
|---|---|
| `int`, `float`, `bool` | `int64_t`, `double`, `bool` |
| `i8` ... `u64` | `int8_t` ... `uint64_t` |
| `str` parametre | `AlStr *`, ödünç (`data` NUL ile biter, `len` bayt) |
| `[str]` parametre | `T_As *`, ödünç, boşsa `NULL` olabilir |
| `str` dönüş | `AlStr *`, sahipliği çağırana geçer (`al_str_new`, `al_str_c` ya da `al_buf_finish` ile oluşturulur) |
| dönüş tipi yok | `void` |
| `Result<T, str>`, `T` = `int`, `float`, `bool`, `str` | `bool ad(..., T *out, AlStr **err)` |

`inout` parametreler ve diğer tipler reddedilir. Yorumlayıcı ve playground kullanıcı C fonksiyonlarını çağıramaz.

## 15. Bilinen kısıtlar (1.0)

- Kapanışlar değerleri kopyalayarak yakalar; yakalanan değerler kapanış içinde değiştirilemez (paylaşılan, değiştirilebilir durum için `Shared<T>`).
- `dyn` tiplerinde generic trait argümanları somut olmalıdır (`dyn Donustur<T>` yazılamaz; yerine trait sınırı kullanılır).
- Bir trait (ya da generic bir trait'in bir örneği), aynı tip başı için yalnızca bir kez uygulanabilir (`impl Show for Kutu<int>` ve `impl Show for Kutu<str>` birlikte yazılamaz).
- Generic fonksiyonlar yalnızca tip parametreleri beklenen tipten çıkarılabiliyorsa değer olarak kullanılabilir (`xs.map(id)` gibi çağrılarda dönüş tipi bilinmediği için tip notu gerekir).
- Tek ondalıklı tip vardır (`float`, 64 bit).
- Metinler bayt tabanlı indekslenir (karakterler için `chars()`); harf dönüşümü dile özgü değildir (Türkçe `i`/`İ` Unicode varsayılanını izler).
- Görevler arasında paylaşılan değişebilir değişken yoktur; iletişim kanallar, kilitli `Shared<T>` hücreleri, `spawn` yakalamaları ve `join` sonuçları üzerindendir. Yorumlayıcıda (ve playground'da) görevler tek thread'de sırayla çalışır.
- `as` olmadan içe aktarılan modüller ortak ad alanını paylaşır; böyle iki modülde aynı adlı iki tanım bulunamaz.
