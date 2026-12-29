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
fn let var const struct enum impl import return if else while for in
break continue match true false inout
```
`self` bir anahtar kelime değildir, ancak metotlarda özel anlam taşır.

### Sabit değerler (literal)
| Tür | Örnekler |
|---|---|
| Tamsayı | `0`, `42`, `1_000_000` |
| Ondalıklı | `3.14`, `0.5`, `1e9`, `2.5E-3` |
| Mantıksal | `true`, `false` |
| Metin | `"merhaba"`, `"satır\n"`, `"değer: {x}"` |

Metin kaçış dizileri: `\n` `\t` `\r` `\0` `\\` `\"`. Metin içindeki `{ifade}` değeri metne yerleştirir; düz `{` ve `}` için `{{` ve `}}` yazılır. Yerleştirilen ifade tırnak işareti içeremez.

## 2. Tipler

| Tip | Açıklama | C karşılığı |
|---|---|---|
| `int` | 64 bit işaretli tamsayı | `int64_t` |
| `float` | IEEE-754 64 bit | `double` |
| `bool` | `true` / `false` | `bool` |
| `str` | değiştirilemez UTF-8 metin (referans sayımlı) | |
| `[T]` | dinamik dizi (referans sayımlı, copy-on-write) | |
| `Ad`, `Ad<T, ...>` | kullanıcı tanımlı struct ya da enum | |

Tüm tipler **değer semantiğine** sahiptir: atama, parametre geçirme ve değer döndürme mantıksal olarak kopyalar. Örtük tip dönüşümü yoktur.

**Eşitlik (`==`, `!=`)** her tipte tanımlıdır ve yapısal karşılaştırma yapar. **Sıralama (`<`, `<=`, `>`, `>=`)** yalnızca `int`, `float` ve `str` için tanımlıdır.

**Metne çevirme:** her değer `print`, `to_str` ve metin yerleştirme ile yazdırılabilir. Struct'lar `Ad { alan: değer }`, enum'lar `Varyant(değer)`, diziler `[a, b]` biçiminde gösterilir; iç içe metinler tırnaklı yazılır.

## 3. Bildirimler (üst düzey)

```text
import "yol/dosya.al";
const AD: tip = sabit_değer;
struct Ad<T, ...> { alan: tip, ... }
enum Ad<T, ...> { Varyant, Varyant(tip, ...), ... }
impl<T, ...> Ad<T, ...> { fn ... }
fn ad<T, ...>(param: tip, inout param: tip, ...) -> dönüş_tipi { ... }
```

- **import:** yol, içeren dosyanın klasörüne göredir. Her dosya bir kez yüklenir; tüm adlar ortak bir alanı paylaşır.
- **const:** tip `int`, `float`, `bool` ya da `str` olmalıdır. Değer doğrudan yazılmış bir sabit olmalıdır (eksi işaretine izin verilir).
- **struct:** alanlar virgülle ayrılır; sondaki virgül isteğe bağlıdır. Bir struct kendini doğrudan ya da dolaylı olarak değer olarak içeremez (sonsuz boyut); bunun yerine `[T]` kullanılır.
- **enum:** varyantlar değer taşıyabilir. Özyinelemeli enum'lar dizi üzerinden kurulur: `enum Agac { Yaprak(int), Dal([Agac]) }`.
- **impl:** metotları bir tipe bağlar. İlk parametre `self` ya da `inout self` olabilir. `self` almayan fonksiyonlar statiktir ve `Tip::ad(...)` biçiminde çağrılır. Prelude tipleri de dahil olmak üzere her tipe `impl` eklenebilir.
- **fn:** dönüş tipi yazılmazsa fonksiyon değer döndürmez. Değer döndüren fonksiyonlar her yolda `return` etmelidir. Ancak `panic(...)`, `exit(...)` ve içinde `break` olmayan bir `while true` döngüsü de yolu sonlandırmış sayılır.
- **main:** parametre almaz, dönüş tipi yoktur ya da `int`'tir (çıkış kodu olarak kullanılır).

Prelude'daki fonksiyonlar (örneğin `min`, `max`) kullanıcı tanımlarıyla geçersiz kılınabilir.

## 4. Deyimler

```text
let ad = ifade;               let ad: tip = ifade;
var ad = ifade;               var ad: tip = ifade;
yer = ifade;                  yer += ifade;   (-= *= /= %=)
ifade;
return;                       return ifade;
if koşul { ... } else if koşul { ... } else { ... }
while koşul { ... }
for ad in başlangıç..bitiş { ... }      (bitiş hariç)
for ad in dizi { ... }
break;                        continue;
match ifade { desen => gövde, ... }
```

- **Gölgeleme yoktur:** görünür bir adla aynı adda yeni bir değişken tanımlanamaz (kardeş bloklarda aynı ad kullanılabilir).
- **Yer (place):** değişken, alan erişimi ya da dizi elemanı zinciri olabilir; örneğin `a`, `p.x`, `izgara[i][j]`, `k.liste[0].ad`. Kökteki değişken `var` ile tanımlanmış ya da bir `inout` parametresi olmalıdır.
- **for … in dizi:** döngü değişkeni elemanın değiştirilemez kopyasıdır. Döngü boyunca diziyi değiştirmek güvenlidir, çünkü döngü başlangıçtaki diziyi gezer.
- **Koşullar** `bool` olmalıdır.
- **match kolları:** `desen => { blok }` ya da `desen => tek_deyim,`. Kollar yukarıdan aşağıya denenir ve eşleşen ilk kol çalışır.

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
| `d1 \| d2 \| ...` | herhangi biri | (bağlayamaz) |

**Kapsayıcılık:** bir `match` ifadesi ya her şeyi yakalayan bir kol (`_` ya da `ad`) içermeli ya da (enum için) her varyantı, (bool için) iki değeri de kapsamalıdır. Alt deseni her şeyi yakalamayan bir kol (`Some(0)` gibi) o varyantı tam kapsamış sayılmaz.

## 6. İfadeler ve öncelik

Öncelik yüksekten düşüğe sıralanmıştır. İkili işleçlerin hepsi sola bağlıdır.

| Öncelik | İşleçler |
|---|---|
| 1 | `ifade.alan`, `ifade.metot(...)`, `ifade[i]`, `ifade?`, `f(...)` |
| 2 | `-x`, `!x` |
| 3 | `*` `/` `%` |
| 4 | `+` `-` |
| 5 | `<` `<=` `>` `>=` |
| 6 | `==` `!=` |
| 7 | `&&` (kısa devre) |
| 8 | `\|\|` (kısa devre) |

İşleç tipleri:

| İşleç | Tipler | Sonuç |
|---|---|---|
| `+` | int, float, str (birleştirme), `[T]` (birleştirme) | aynı tip |
| `- * /` | int, float | aynı tip |
| `%` | int, float | aynı tip |
| `< <= > >=` | int, float, str | bool |
| `== !=` | aynı tipte iki değer | bool |
| `&& \|\| !` | bool | bool |

int işlemlerinde taşma, sıfıra bölme ve `-INT_MIN` panik üretir. float işlemleri IEEE kurallarına uyar (`1.0 / 0.0` sonucu `inf`).

**Değer oluşturma:**
- Struct: `Ad { alan: ifade, ... }`. Her alan tam olarak bir kez verilmelidir. `if`, `while`, `for` ve `match` başlıklarında struct değeri parantez içinde yazılmalıdır.
- Dizi: `[a, b, c]`. Boş dizi `[]` için tip, bağlamdan (tip notu, parametre tipi vb.) çıkarılabilmelidir.
- Varyant: `E::V`, `E::V(x)` ya da ad tek bir enum'a aitse kısaca `V`, `V(x)`.

**Çağrılar:** `f(a, &b)`: `inout` parametrelerine `&yer` geçirilir. Metot çağrısı `x.m(...)` ile yapılır; `inout self` alan metotlar için alıcının değiştirilebilir bir yer olması gerekir ve `&` yazılmaz.

**Değerlendirme sırası:** argümanlar ve işlenenler soldan sağa değerlendirilir.

**`?` işleci:** `Option<T>` üzerinde `None` ise fonksiyondan `None` ile döner, değilse `T` değerini verir. `Result<T, E>` üzerinde `Err(e)` ise `Err(e)` ile döner. Fonksiyonun dönüş tipi aynı aileden olmalıdır (Result için hata tipi `E` de aynı olmalıdır).

## 7. Generic'ler

- Tip parametreleri `<...>` içinde yazılır: `fn f<T>`, `struct S<T>`, `enum E<T>`, `impl<T> S<T>`.
- Çağrılarda tip argümanları açıkça yazılmaz; argüman tiplerinden ve beklenen tipten (tip notu, parametre tipi, dönüş tipi) **çıkarılır**. Çıkarılamazsa derleyici tip notu ister.
- Generic gövdeler **örnekleme anında** denetlenir. Her somut tip kombinasyonu için ayrı bir kopya üretilir ve o tiplerle denetlenir. Hiç kullanılmayan bir generic fonksiyon denetlenmez.
- Kısıt (trait) sistemi yoktur. Bir işlemin geçerli olup olmadığı örnekleme anında belli olur.

## 8. inout ve dışlayıcılık

- `inout p: T` parametresi çağıranın değişkenine çağrı süresince erişir. Çağrıda `&yer` yazılmalıdır.
- `inout` olmayan parametreler değiştirilemez.
- **Dışlayıcılık kuralı:** aynı kök değişken bir çağrıda birden fazla `inout` argümanda kullanılamaz (`f(&a, &a)`, `f(&a.x, &a.y)`, `a.metot(&a.alan)` hatadır).
- Aynı çağrıdaki diğer (inout olmayan) argümanlar, değişiklikten **önceki** değeri görür.

## 9. Bellek modeli

- `str` ve `[T]` yığında (heap) tutulur ve referans sayılır. Kopyalama sayacı artırır; değiştirme, paylaşılan veride önce kopya alır (copy-on-write).
- Her değer, son sahibi kapsamdan çıktığında (blok sonu, `return`, `break`, `continue`) bırakılır. Çöp toplayıcı yoktur.
- Referanslar saklanamaz, bu yüzden sarkan referans ya da kullanım sonrası serbest bırakma (use-after-free) oluşamaz.
- Döngüsel referans kurulamadığı için referans sayımı sızıntıya yol açmaz.

## 10. Çalışma zamanı hataları (panik)

Panik, stderr'e `panik: <mesaj>` yazar ve programı **101** çıkış koduyla sonlandırır. Panik nedenleri:

- int taşması (`+ - * /`, tekli `-`, `abs`), sıfıra bölme ya da sıfıra göre mod alma
- dizi indeksi sınır dışı, geçersiz `slice`/`substr` aralığı, boş diziden `pop`
- `unwrap`/`expect` çağrısının `None` ya da `Err` üzerinde yapılması
- `assert` başarısızlığı, `panic(mesaj)` çağrısı
- `to_int` ile int'e sığmayan bir float'ın dönüştürülmesi
- bellek yetersizliği

## 11. Standart kütüphane

### Yerleşik fonksiyonlar

| İmza | Açıklama |
|---|---|
| `print(x: herhangi)` | değeri yazar ve satır sonuna geçer |
| `write(x: herhangi)` | satır sonu eklemeden yazar |
| `to_str(x: herhangi) -> str` | değeri metne çevirir |
| `to_int(x: int\|float) -> int` | float'ın kesirli kısmını atar |
| `to_float(x: int\|float) -> float` | |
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
| `pow(taban: float, üs: float) -> float` | |
| `rand(a: int, b: int) -> int` | a ile b arasında (ikisi dahil) rastgele sayı |
| `clock_ms() -> int` | Unix zamanı (milisaniye) |
| `min<T>(a: T, b: T) -> T`, `max<T>(a: T, b: T) -> T` | prelude |

### str metotları

Metotlar bayt indeksleriyle çalışır; `chars()` UTF-8 karakterlerine böler. Büyük/küçük harf dönüşümü yalnızca ASCII harflere uygulanır.

| Metot | Sonuç |
|---|---|
| `len()` | `int` (bayt sayısı) |
| `substr(i, j)` | `str`: [i, j) aralığı |
| `contains(s)`, `starts_with(s)`, `ends_with(s)` | `bool` |
| `find(s)` | `Option<int>`: ilk geçtiği yer |
| `split(ayraç)` | `[str]` |
| `chars()` | `[str]`: UTF-8 karakterleri |
| `trim()` | `str`: baştaki ve sondaki boşluklar atılır |
| `upper()`, `lower()` | `str` |
| `replace(eski, yeni)` | `str`: tüm geçişler değiştirilir |
| `repeat(n)` | `str` |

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
| `sort()`* | küçükten büyüğe sıralar (yalnızca `[int]`, `[float]`, `[str]`) |
| `slice(i, j)` | `[T]`: [i, j) aralığının kopyası |
| `contains(x)` | `bool` |
| `index_of(x)` | `Option<int>` |
| `join(ayraç)` | `str` (yalnızca `[str]`) |

### Option&lt;T&gt;

`enum Option<T> { Some(T), None }`

`is_some()`, `is_none()`, `unwrap()`, `expect(mesaj)`, `unwrap_or(varsayılan)`

### Result&lt;T, E&gt;

`enum Result<T, E> { Ok(T), Err(E) }`

`is_ok()`, `is_err()`, `unwrap()`, `unwrap_err()`, `expect(mesaj)`, `unwrap_or(varsayılan)`, `ok() -> Option<T>`

### Map&lt;K, V&gt;

Eklenme sırasını koruyan anahtar-değer sözlüğüdür. İşlemler O(n) karmaşıklıktadır.

| Metot | Sonuç |
|---|---|
| `Map::new()` | boş map (tip notu gerekir) |
| `len()` | `int` |
| `has(k)` | `bool` |
| `get(k)` | `Option<V>` |
| `get_or(k, varsayılan)` | `V` |
| `set(k, v)`* | ekler ya da günceller |
| `remove(k)`* | `Option<V>` |
| `keys()` | `[K]` |
| `values()` | `[V]` |

## 12. Komut satırı

```text
alang run <dosya.al> [argümanlar...]   derle ve çalıştır
alang build <dosya.al> [-o çıktı]      çalıştırılabilir dosya üret
alang check <dosya.al>                 yalnızca denetle
alang emit-c <dosya.al>                üretilen C kodunu yazdır
alang version
```

Ortam değişkenleri: `CC` (C derleyicisi, varsayılan `cc`) ve `ALANG_CFLAGS` (ek C derleyici bayrakları).

Derleyici çıkış kodları: `0` başarı, `1` derleme hatası, `2` kullanım hatası. `run` komutu programın kendi çıkış kodunu döndürür.

## 13. Bilinen kısıtlar (1.0)

- Fonksiyonlar değer değildir (closure ya da lambda yoktur).
- Trait/arayüz sistemi yoktur; generic kısıtlar örnekleme anında denetlenir.
- `match` ve `if` deyimdir, ifade değildir (değer döndürmez).
- Tek tamsayı tipi vardır (`int`, 64 bit) ve tek ondalıklı tip vardır (`float`, 64 bit).
- Metinler bayt tabanlı indekslenir; `upper`/`lower` yalnızca ASCII harfleri dönüştürür.
- `Map` doğrusal aramalıdır.
- Eşzamanlılık (thread) desteği yoktur.
- Modüllerin ayrı ad alanları yoktur.
