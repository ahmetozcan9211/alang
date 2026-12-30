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
break continue match true false inout trait
```
`self` ve `Self` anahtar kelime değildir, ancak metotlarda ve trait'lerde özel anlam taşır.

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
| `fn(A, B) -> R`, `fn(A)` | fonksiyon değeri (kapanış ya da adlı fonksiyon; ortam referans sayımlı) | |

Tüm tipler **değer semantiğine** sahiptir: atama, parametre geçirme ve değer döndürme mantıksal olarak kopyalar. Örtük tip dönüşümü yoktur.

**Eşitlik (`==`, `!=`)** her tipte tanımlıdır ve yapısal karşılaştırma yapar. Fonksiyon tipleri karşılaştırılamaz. **Sıralama (`<`, `<=`, `>`, `>=`)** `int`, `float`, `str` ve `Ord` trait'ini uygulayan tipler için tanımlıdır; kullanıcı tiplerinde `a < b` ifadesi `a.cmp(b) < 0` anlamına gelir.

**Metne çevirme:** her değer `print`, `to_str` ve metin yerleştirme ile yazdırılabilir. Struct'lar `Ad { alan: değer }`, enum'lar `Varyant(değer)`, diziler `[a, b]` biçiminde gösterilir; iç içe metinler tırnaklı yazılır. `Show` trait'ini uygulayan tiplerin gösterimi `show()` metodundan gelir (iç içe değerlerde de).

## 3. Bildirimler (üst düzey)

```text
import "yol/dosya.al";
const AD: tip = sabit_değer;
struct Ad<T, ...> { alan: tip, ... }
enum Ad<T, ...> { Varyant, Varyant(tip, ...), ... }
impl<T, ...> Ad<T, ...> { fn ... }
trait Ad { fn metot(self, ...) -> tip; fn varsayilan(self) { ... } ... }
impl<T: Sınır, ...> Trait for Tip { fn ... }
fn ad<T: Sınır + Sınır, ...>(param: tip, inout param: tip, ...) -> dönüş_tipi { ... }
```

- **import:** yol, içeren dosyanın klasörüne göredir. Her dosya bir kez yüklenir; tüm adlar ortak bir alanı paylaşır.
- **const:** tip `int`, `float`, `bool` ya da `str` olmalıdır. Değer doğrudan yazılmış bir sabit olmalıdır (eksi işaretine izin verilir).
- **struct:** alanlar virgülle ayrılır; sondaki virgül isteğe bağlıdır. Bir struct kendini doğrudan ya da dolaylı olarak değer olarak içeremez (sonsuz boyut); bunun yerine `[T]` kullanılır.
- **enum:** varyantlar değer taşıyabilir. Özyinelemeli enum'lar dizi üzerinden kurulur: `enum Agac { Yaprak(int), Dal([Agac]) }`.
- **impl:** metotları bir tipe bağlar. İlk parametre `self` ya da `inout self` olabilir. `self` almayan fonksiyonlar statiktir ve `Tip::ad(...)` biçiminde çağrılır. Prelude tipleri ve yerleşik tipler (`int`, `float`, `bool`, `str`, `[T]`) dahil her tipe `impl` eklenebilir. Bir tipte aynı adda iki metot olamaz; yerleşik bir metotla aynı ada sahip metot tanımlanamaz.
- **trait:** metot imzalarından oluşur. `;` ile biten metotlar zorunludur, gövdesi olanlar varsayılandır. `Self`, uygulayan tipin yerine geçer. `self` almayan trait metotları statiktir ve generic kodda `T::metot()` ile çağrılır.
- **impl Trait for Tip:** tüm zorunlu metotlar sağlanmalı, imzalar trait'tekiyle aynı olmalıdır; trait'te olmayan metot eklenemez. Bir trait, aynı tip başı (`Kutu`, `int`, `[]` ...) için en fazla bir kez uygulanabilir. `impl<T: Show> Show for Kutu<T>` gibi koşullu uygulamalar yazılabilir.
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

- Kapanış: `fn(x: int, y) -> tip { ... }` ya da `fn(x) => ifade`. Parametre tipleri beklenen fonksiyon tipinden çıkarılabiliyorsa yazılmayabilir. Dönüş tipi yazılmazsa ilk `return`'den ya da `=>` ifadesinden çıkarılır. Çevredeki değişkenler **kopyalanarak** yakalanır ve kapanış içinde değiştirilemez.
- Fonksiyon değeri: adlı fonksiyonlar (`f`) ve metotlar (`Tip::m`) parantezsiz yazılınca değer olur. Generic bir fonksiyon, beklenen fonksiyon tipi tam biliniyorsa değer olarak kullanılabilir (`let f: fn(int) -> int = id;`).

**Çağrılar:** `f(a, &b)`: `inout` parametrelerine `&yer` geçirilir. Metot çağrısı `x.m(...)` ile yapılır; `inout self` alan metotlar için alıcının değiştirilebilir bir yer olması gerekir ve `&` yazılmaz. Fonksiyon tipindeki bir değer `f(x)`, `dizi[i](x)`, `g()(x)` ya da alan için `nesne.alan(x)` biçiminde çağrılır.

**Değerlendirme sırası:** argümanlar ve işlenenler soldan sağa değerlendirilir.

**`?` işleci:** `Option<T>` üzerinde `None` ise fonksiyondan `None` ile döner, değilse `T` değerini verir. `Result<T, E>` üzerinde `Err(e)` ise `Err(e)` ile döner. Fonksiyonun dönüş tipi aynı aileden olmalıdır (Result için hata tipi `E` de aynı olmalıdır).

## 7. Generic'ler

- Tip parametreleri `<...>` içinde yazılır: `fn f<T>`, `struct S<T>`, `enum E<T>`, `impl<T> S<T>`.
- Çağrılarda tip argümanları açıkça yazılmaz; argüman tiplerinden ve beklenen tipten (tip notu, parametre tipi, dönüş tipi) **çıkarılır**. Çıkarılamazsa derleyici tip notu ister.
- Tip parametrelerine trait sınırı konabilir: `fn f<T: Ord + Show>`, `impl<T: Show> Show for Kutu<T>`. Struct ve enum parametrelerinde sınır yazılmaz.
- Generic gövdeler iki kez denetlenir: önce **soyut** olarak (tip parametreleri bilinmeyen tipler olarak; yalnızca sınırların sağladığı metotlar ve her tipte geçerli işlemler kullanılabilir: `==`, `!=`, `print`, `to_str`, `hash`, yerleştirme), sonra her somut tip kombinasyonu için. Her kombinasyon için ayrı bir kopya üretilir (monomorfizasyon); çalışma zamanı maliyeti yoktur.
- Çağrı yerinde somut tiplerin sınırları sağlayıp sağlamadığı denetlenir.

## 8. inout ve dışlayıcılık

- `inout p: T` parametresi çağıranın değişkenine çağrı süresince erişir. Çağrıda `&yer` yazılmalıdır.
- `inout` olmayan parametreler değiştirilemez.
- **Dışlayıcılık kuralı:** aynı kök değişken bir çağrıda birden fazla `inout` argümanda kullanılamaz (`f(&a, &a)`, `f(&a.x, &a.y)`, `a.metot(&a.alan)` hatadır).
- Aynı çağrıdaki diğer (inout olmayan) argümanlar, değişiklikten **önceki** değeri görür.

## 9. Bellek modeli

- `str` ve `[T]` yığında (heap) tutulur ve referans sayılır. Kopyalama sayacı artırır; değiştirme, paylaşılan veride önce kopya alır (copy-on-write).
- Her değer, son sahibi kapsamdan çıktığında (blok sonu, `return`, `break`, `continue`) bırakılır. Çöp toplayıcı yoktur.
- Referanslar saklanamaz, bu yüzden sarkan referans ya da kullanım sonrası serbest bırakma (use-after-free) oluşamaz.
- Kapanışlar yakaladıkları değerlerin kopyasını, referans sayımlı bir ortamda saklar; referans tutmazlar.
- Döngüsel referans kurulamadığı için referans sayımı sızıntıya yol açmaz.

## 10. Çalışma zamanı hataları (panik)

Panik, stderr'e `panik: <mesaj>` yazar ve programı **101** çıkış koduyla sonlandırır. Panik nedenleri:

- int taşması (`+ - * /`, tekli `-`, `abs`), sıfıra bölme ya da sıfıra göre mod alma
- dizi indeksi sınır dışı, geçersiz `slice`/`substr` aralığı, boş diziden `pop`
- `unwrap`/`expect` çağrısının `None` ya da `Err` üzerinde yapılması
- `assert` başarısızlığı, `panic(mesaj)` çağrısı
- `to_int` ile int'e sığmayan bir float'ın dönüştürülmesi
- `split` metoduna boş ayraç verilmesi (`s.split("")`; karakterler için `chars()` kullanın)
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
| `min<T: Ord>(a: T, b: T) -> T`, `max<T: Ord>(a: T, b: T) -> T` | prelude |
| `hash(x: herhangi) -> int` | yapısal hash; eşit değerlerin hash'i eşittir |
| `repr(x: herhangi) -> str` | hata ayıklama gösterimi (metinler tırnaklı) |

### str metotları

Metotlar bayt indeksleriyle çalışır; `chars()` UTF-8 karakterlerine böler. Büyük/küçük harf dönüşümü yalnızca ASCII harflere uygulanır.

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

Kapanış alan metotlar prelude'da alang ile yazılmıştır (`impl<T> [T]`).

### Trait'ler: Ord ve Show

| Trait | Metot | Uygulayanlar |
|---|---|---|
| `Ord` | `fn cmp(self, other: Self) -> int` (negatif: küçük, 0: eşit, pozitif: büyük) | `int`, `float`, `str` |
| `Show` | `fn show(self) -> str` | (`int`, `float`, `bool` ve `str` için uygulanamaz) |

### Option&lt;T&gt;

`enum Option<T> { Some(T), None }`

`is_some()`, `is_none()`, `unwrap()`, `expect(mesaj)`, `unwrap_or(varsayılan)`

### Result&lt;T, E&gt;

`enum Result<T, E> { Ok(T), Err(E) }`

`is_ok()`, `is_err()`, `unwrap()`, `unwrap_err()`, `expect(mesaj)`, `unwrap_or(varsayılan)`, `ok() -> Option<T>`

### Map&lt;K, V&gt;

Açık adreslemeli hash tablosu. Anahtar herhangi bir tip olabilir (hash `hash()` ile yapısal olarak hesaplanır). Ekleme, arama ve silme ortalama O(1)'dir. `keys()`/`values()` eklenme sırasını verir; `remove` son girdiyi silinenin yerine taşır.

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

## 12. Komut satırı

```text
alang run <dosya.al> [argümanlar...]   derle ve çalıştır
alang build <dosya.al> [-o çıktı]      çalıştırılabilir dosya üret (Windows'ta uzantısız çıktıya .exe eklenir)
alang check <dosya.al>                 yalnızca denetle
alang emit-c <dosya.al>                üretilen C kodunu yazdır
alang interp <dosya.al> [argümanlar...] C derleyicisi olmadan yorumlayıcıyla çalıştır (çıktı `run` ile aynı)
alang lsp                              dil sunucusu (LSP, stdin/stdout): tanılar, hover, tanıma git, semboller, tamamlama
alang version
```

Ortam değişkenleri: `CC` (C derleyicisi, örn. `clang` ya da `zig cc`; verilmemişse `cc`, `gcc`, `clang` sırayla denenir) ve `ALANG_CFLAGS` (ek C derleyici bayrakları).

Derleyici çıkış kodları: `0` başarı, `1` derleme hatası, `2` kullanım hatası. `run` komutu programın kendi çıkış kodunu döndürür.

## 13. Bilinen kısıtlar (1.0)

- Kapanışlar değerleri kopyalayarak yakalar; yakalanan değerler kapanış içinde değiştirilemez.
- Trait'ler generic parametre almaz; üst trait (supertrait) ve dinamik dağıtım (`dyn`) yoktur. Farklı tipleri tek dizide tutmak için enum kullanılır.
- Bir trait, aynı tip başı için yalnızca bir kez uygulanabilir (`impl Show for Kutu<int>` ve `impl Show for Kutu<str>` birlikte yazılamaz).
- Generic fonksiyonlar yalnızca tip parametreleri beklenen tipten çıkarılabiliyorsa değer olarak kullanılabilir (`xs.map(id)` gibi çağrılarda dönüş tipi bilinmediği için tip notu gerekir).
- `match` ve `if` deyimdir, ifade değildir (değer döndürmez).
- Tek tamsayı tipi vardır (`int`, 64 bit) ve tek ondalıklı tip vardır (`float`, 64 bit).
- Metinler bayt tabanlı indekslenir; `upper`/`lower` yalnızca ASCII harfleri dönüştürür.
- Eşzamanlılık (thread) desteği yoktur.
- Modüllerin ayrı ad alanları yoktur.
