// alang standart prelude'u: her programa otomatik olarak eklenir.
// Buradaki her şey alang ile yazılmıştır.

// ---- Option: bir değer olabilir de olmayabilir de ----

enum Option<T> {
    Some(T),
    None,
}

impl<T> Option<T> {
    fn is_some(self) -> bool {
        match self {
            Some(_) => return true,
            None => return false,
        }
    }

    fn is_none(self) -> bool {
        return !self.is_some();
    }

    fn unwrap(self) -> T {
        match self {
            Some(v) => return v,
            None => panic("None değeri üzerinde unwrap() çağrıldı"),
        }
    }

    fn expect(self, msg: str) -> T {
        match self {
            Some(v) => return v,
            None => panic(msg),
        }
    }

    fn unwrap_or(self, default: T) -> T {
        match self {
            Some(v) => return v,
            None => return default,
        }
    }

    // Değer yoksa f() çağrılır.
    fn unwrap_or_else(self, f: fn() -> T) -> T {
        return match self {
            Some(v) => v,
            None => f(),
        };
    }

    // Değer varsa f uygulanır: Some(3).map(fn(x) => x * 2) == Some(6)
    fn map<U>(self, f: fn(T) -> U) -> Option<U> {
        return match self {
            Some(v) => Some(f(v)),
            None => None,
        };
    }

    // Değer varsa f'nin sonucu (f de Option döndürür).
    fn and_then<U>(self, f: fn(T) -> Option<U>) -> Option<U> {
        return match self {
            Some(v) => f(v),
            None => None,
        };
    }

    // Değer varsa ve keep(değer) doğruysa Some.
    fn filter(self, keep: fn(T) -> bool) -> Option<T> {
        return match self {
            Some(v) if keep(v) => Some(v),
            _ => None,
        };
    }

    // Değer yoksa other.
    fn or(self, other: Option<T>) -> Option<T> {
        return match self {
            Some(v) => Some(v),
            None => other,
        };
    }

    // Değer yoksa f()'nin sonucu.
    fn or_else(self, f: fn() -> Option<T>) -> Option<T> {
        return match self {
            Some(v) => Some(v),
            None => f(),
        };
    }

    // Değer varsa ve pred(değer) doğruysa true.
    fn is_some_and(self, pred: fn(T) -> bool) -> bool {
        return match self {
            Some(v) => pred(v),
            None => false,
        };
    }

    // Some(v) => Ok(v), None => Err(err)
    fn ok_or<E>(self, err: E) -> Result<T, E> {
        return match self {
            Some(v) => Ok(v),
            None => Err(err),
        };
    }
}

// ---- Result: başarı (Ok) ya da hata (Err) ----

enum Result<T, E> {
    Ok(T),
    Err(E),
}

impl<T, E> Result<T, E> {
    fn is_ok(self) -> bool {
        match self {
            Ok(_) => return true,
            Err(_) => return false,
        }
    }

    fn is_err(self) -> bool {
        return !self.is_ok();
    }

    fn unwrap(self) -> T {
        match self {
            Ok(v) => return v,
            Err(e) => panic("Err değeri üzerinde unwrap() çağrıldı: {e}"),
        }
    }

    fn unwrap_err(self) -> E {
        match self {
            Ok(_) => panic("Ok değeri üzerinde unwrap_err() çağrıldı"),
            Err(e) => return e,
        }
    }

    fn expect(self, msg: str) -> T {
        match self {
            Ok(v) => return v,
            Err(e) => panic("{msg}: {e}"),
        }
    }

    fn unwrap_or(self, default: T) -> T {
        match self {
            Ok(v) => return v,
            Err(_) => return default,
        }
    }

    fn ok(self) -> Option<T> {
        match self {
            Ok(v) => return Some(v),
            Err(_) => return None,
        }
    }

    // Hata varsa Some(hata).
    fn err(self) -> Option<E> {
        return match self {
            Ok(_) => None,
            Err(e) => Some(e),
        };
    }

    // Hata varsa f(hata) çağrılır.
    fn unwrap_or_else(self, f: fn(E) -> T) -> T {
        return match self {
            Ok(v) => v,
            Err(e) => f(e),
        };
    }

    // Başarı değerine f uygulanır; hata olduğu gibi kalır.
    fn map<U>(self, f: fn(T) -> U) -> Result<U, E> {
        return match self {
            Ok(v) => Ok(f(v)),
            Err(e) => Err(e),
        };
    }

    // Hataya f uygulanır: r.map_err(fn(e) => "okunamadı: {e}")
    fn map_err<F>(self, f: fn(E) -> F) -> Result<T, F> {
        return match self {
            Ok(v) => Ok(v),
            Err(e) => Err(f(e)),
        };
    }

    // Başarılıysa f'nin sonucu (f de Result döndürür).
    fn and_then<U>(self, f: fn(T) -> Result<U, E>) -> Result<U, E> {
        return match self {
            Ok(v) => f(v),
            Err(e) => Err(e),
        };
    }

    // Hatalıysa f(hata)'nın sonucu.
    fn or_else<F>(self, f: fn(E) -> Result<T, F>) -> Result<T, F> {
        return match self {
            Ok(v) => Ok(v),
            Err(e) => f(e),
        };
    }

    // Başarılıysa ve pred(değer) doğruysa true.
    fn is_ok_and(self, pred: fn(T) -> bool) -> bool {
        return match self {
            Ok(v) => pred(v),
            Err(_) => false,
        };
    }
}

// Matematik sabitleri (aynı adlı bir kullanıcı sabiti bunları geçersiz kılar).
const PI: float = 3.141592653589793;
const TAU: float = 6.283185307179586;

// ---- temel trait'ler ----

// Sıralanabilir tipler. cmp: self < other ise negatif, eşitse 0, büyükse pozitif.
// Ord uygulayan tipler <, <=, >, >= ile karşılaştırılabilir ve sort() ile sıralanabilir.
trait Ord {
    fn cmp(self, other: Self) -> int;
}

impl Ord for int {
    fn cmp(self, other: int) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

impl Ord for i8 {
    fn cmp(self, other: i8) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

impl Ord for i16 {
    fn cmp(self, other: i16) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

impl Ord for i32 {
    fn cmp(self, other: i32) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

impl Ord for u8 {
    fn cmp(self, other: u8) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

impl Ord for u16 {
    fn cmp(self, other: u16) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

impl Ord for u32 {
    fn cmp(self, other: u32) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

impl Ord for u64 {
    fn cmp(self, other: u64) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

impl Ord for float {
    fn cmp(self, other: float) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

impl Ord for str {
    fn cmp(self, other: str) -> int {
        if self < other {
            return -1;
        }
        if self > other {
            return 1;
        }
        return 0;
    }
}

// Yineleyiciler: next(inout self) -> Option<T> metodu olan her tip 'for x in it' ile gezilebilir.
// Iterator<T> trait'i bunu generic kodda sınır olarak kullanmayı ve hazır metotları sağlar.
trait Iterator<T> {
    fn next(inout self) -> Option<T>;

    // Kalan tüm elemanları bir diziye toplar.
    fn collect(self) -> [T] {
        var it = self;
        var out: [T] = [];
        while let Some(x) = it.next() {
            out.push(x);
        }
        return out;
    }

    // Kalan eleman sayısı.
    fn count(self) -> int {
        var it = self;
        var n = 0;
        while let Some(_) = it.next() {
            n += 1;
        }
        return n;
    }

    // ---- tembel adaptörler: yeni bir yineleyici döndürür, elemanlar istendikçe üretilir ----

    // Her elemana f uygulanmış hali.
    fn map<V>(self, f: fn(T) -> V) -> MapIter<Self, T, V> {
        return MapIter { it: self, f };
    }

    // Yalnızca keep(x) doğru olan elemanlar.
    fn filter(self, keep: fn(T) -> bool) -> FilterIter<Self, T> {
        return FilterIter { it: self, keep };
    }

    // İlk n eleman.
    fn take(self, n: int) -> TakeIter<Self> {
        return TakeIter { it: self, n };
    }

    // İlk n eleman atlanır.
    fn skip(self, n: int) -> SkipIter<Self> {
        return SkipIter { it: self, n };
    }

    // keep(x) doğru olduğu sürece elemanlar; ilk yanlışta durur.
    fn take_while(self, keep: fn(T) -> bool) -> TakeWhileIter<Self, T> {
        return TakeWhileIter { it: self, keep, done: false };
    }

    // (sıra, eleman) çiftleri; sıra 0'dan başlar.
    fn enumerate(self) -> EnumerateIter<Self> {
        return EnumerateIter { it: self, i: 0 };
    }

    // İki yineleyicinin elemanları çift çift; kısa olan bitince durur.
    fn zip<V, J: Iterator<V>>(self, other: J) -> ZipIter<Self, J> {
        return ZipIter { a: self, b: other };
    }

    // Önce bu yineleyicinin, sonra other'ın elemanları.
    fn chain(self, other: Self) -> ChainIter<Self> {
        return ChainIter { a: self, b: other, first: true };
    }

    // ---- tüketiciler ----

    // Soldan sağa biriktirme: fold(0, fn(acc, x) => acc + x)
    fn fold<A>(self, init: A, f: fn(A, T) -> A) -> A {
        var it = self;
        var acc = init;
        while let Some(x) = it.next() {
            acc = f(acc, x);
        }
        return acc;
    }

    // Her elemana f uygular.
    fn each(self, f: fn(T)) {
        var it = self;
        while let Some(x) = it.next() {
            f(x);
        }
    }

    // Bir eleman için pred doğru mu? (bulunca durur)
    fn any(self, pred: fn(T) -> bool) -> bool {
        var it = self;
        while let Some(x) = it.next() {
            if pred(x) {
                return true;
            }
        }
        return false;
    }

    // Tüm elemanlar için pred doğru mu? (yanlış bulunca durur)
    fn all(self, pred: fn(T) -> bool) -> bool {
        var it = self;
        while let Some(x) = it.next() {
            if !pred(x) {
                return false;
            }
        }
        return true;
    }

    // pred'in doğru olduğu ilk eleman.
    fn find(self, pred: fn(T) -> bool) -> Option<T> {
        var it = self;
        while let Some(x) = it.next() {
            if pred(x) {
                return Some(x);
            }
        }
        return None;
    }

    // pred'in doğru olduğu ilk elemanın sırası.
    fn position(self, pred: fn(T) -> bool) -> Option<int> {
        var it = self;
        var i = 0;
        while let Some(x) = it.next() {
            if pred(x) {
                return Some(i);
            }
            i += 1;
        }
        return None;
    }

    // n. eleman (0'dan başlar).
    fn nth(self, n: int) -> Option<T> {
        var it = self;
        var i = 0;
        while let Some(x) = it.next() {
            if i == n {
                return Some(x);
            }
            i += 1;
        }
        return None;
    }

    // Son eleman.
    fn last(self) -> Option<T> {
        var it = self;
        var son: Option<T> = None;
        while let Some(x) = it.next() {
            son = Some(x);
        }
        return son;
    }
}

struct MapIter<I, T, U> {
    it: I,
    f: fn(T) -> U,
}

impl<T, U, I: Iterator<T>> Iterator<U> for MapIter<I, T, U> {
    fn next(inout self) -> Option<U> {
        return match self.it.next() {
            Some(x) => Some((self.f)(x)),
            None => None,
        };
    }
}

struct FilterIter<I, T> {
    it: I,
    keep: fn(T) -> bool,
}

impl<T, I: Iterator<T>> Iterator<T> for FilterIter<I, T> {
    fn next(inout self) -> Option<T> {
        while let Some(x) = self.it.next() {
            if (self.keep)(x) {
                return Some(x);
            }
        }
        return None;
    }
}

struct TakeIter<I> {
    it: I,
    n: int,
}

impl<T, I: Iterator<T>> Iterator<T> for TakeIter<I> {
    fn next(inout self) -> Option<T> {
        if self.n <= 0 {
            return None;
        }
        self.n -= 1;
        return self.it.next();
    }
}

struct SkipIter<I> {
    it: I,
    n: int,
}

impl<T, I: Iterator<T>> Iterator<T> for SkipIter<I> {
    fn next(inout self) -> Option<T> {
        while self.n > 0 {
            self.n -= 1;
            if self.it.next().is_none() {
                return None;
            }
        }
        return self.it.next();
    }
}

struct TakeWhileIter<I, T> {
    it: I,
    keep: fn(T) -> bool,
    done: bool,
}

impl<T, I: Iterator<T>> Iterator<T> for TakeWhileIter<I, T> {
    fn next(inout self) -> Option<T> {
        if self.done {
            return None;
        }
        if let Some(x) = self.it.next() {
            if (self.keep)(x) {
                return Some(x);
            }
        }
        self.done = true;
        return None;
    }
}

struct EnumerateIter<I> {
    it: I,
    i: int,
}

impl<T, I: Iterator<T>> Iterator<(int, T)> for EnumerateIter<I> {
    fn next(inout self) -> Option<(int, T)> {
        return match self.it.next() {
            Some(x) => {
                self.i += 1;
                Some((self.i - 1, x))
            }
            None => None,
        };
    }
}

struct ZipIter<I, J> {
    a: I,
    b: J,
}

impl<T, U, I: Iterator<T>, J: Iterator<U>> Iterator<(T, U)> for ZipIter<I, J> {
    fn next(inout self) -> Option<(T, U)> {
        let Some(x) = self.a.next() else { return None; };
        let Some(y) = self.b.next() else { return None; };
        return Some((x, y));
    }
}

struct ChainIter<I> {
    a: I,
    b: I,
    first: bool,
}

impl<T, I: Iterator<T>> Iterator<T> for ChainIter<I> {
    fn next(inout self) -> Option<T> {
        if self.first {
            if let Some(x) = self.a.next() {
                return Some(x);
            }
            self.first = false;
        }
        return self.b.next();
    }
}

// ---- yineleyici kaynakları ----

// Dizinin elemanları üzerinde tembel yineleyici: xs.iter().filter(...).map(...)
struct ArrayIter<T> {
    xs: [T],
    i: int,
}

impl<T> Iterator<T> for ArrayIter<T> {
    fn next(inout self) -> Option<T> {
        if self.i >= self.xs.len() {
            return None;
        }
        self.i += 1;
        return Some(self.xs[self.i - 1]);
    }
}

// a, a+1, ..., b-1 tamsayıları.
struct RangeIter {
    cur: int,
    end: int,
}

impl Iterator<int> for RangeIter {
    fn next(inout self) -> Option<int> {
        if self.cur >= self.end {
            return None;
        }
        self.cur += 1;
        return Some(self.cur - 1);
    }
}

// a'dan b'ye (b hariç) tamsayılar üzerinde tembel yineleyici.
fn range(a: int, b: int) -> RangeIter {
    return RangeIter { cur: a, end: b };
}

// seed, f(seed), f(f(seed)), ... sonsuz dizisi (take ya da take_while ile sınırlayın).
struct IterateIter<T> {
    cur: T,
    f: fn(T) -> T,
}

impl<T> Iterator<T> for IterateIter<T> {
    fn next(inout self) -> Option<T> {
        let x = self.cur;
        self.cur = (self.f)(x);
        return Some(x);
    }
}

fn iterate<T>(seed: T, f: fn(T) -> T) -> IterateIter<T> {
    return IterateIter { cur: seed, f };
}

// Operatör trait'leri: bunları uygulayan tipler için a + b => a.add(b), a - b => a.sub(b),
// a * b => a.mul(b), a / b => a.div(b), a % b => a.rem(b), -a => a.neg().
trait Add {
    fn add(self, other: Self) -> Self;
}

trait Sub {
    fn sub(self, other: Self) -> Self;
}

trait Mul {
    fn mul(self, other: Self) -> Self;
}

trait Div {
    fn div(self, other: Self) -> Self;
}

trait Rem {
    fn rem(self, other: Self) -> Self;
}

trait Neg {
    fn neg(self) -> Self;
}

impl Add for int {
    fn add(self, other: int) -> int {
        return self + other;
    }
}

impl Add for i8 {
    fn add(self, other: i8) -> i8 {
        return self + other;
    }
}

impl Add for i16 {
    fn add(self, other: i16) -> i16 {
        return self + other;
    }
}

impl Add for i32 {
    fn add(self, other: i32) -> i32 {
        return self + other;
    }
}

impl Add for u8 {
    fn add(self, other: u8) -> u8 {
        return self + other;
    }
}

impl Add for u16 {
    fn add(self, other: u16) -> u16 {
        return self + other;
    }
}

impl Add for u32 {
    fn add(self, other: u32) -> u32 {
        return self + other;
    }
}

impl Add for u64 {
    fn add(self, other: u64) -> u64 {
        return self + other;
    }
}

impl Add for float {
    fn add(self, other: float) -> float {
        return self + other;
    }
}

// ---- metin metotları (alang ile yazılmış olanlar) ----

fn __bosluk_mu(b: int) -> bool {
    return b == 32 || b == 9 || b == 10 || b == 13 || b == 11 || b == 12;
}

impl str {
    // Boş metin mi?
    fn is_empty(self) -> bool {
        return self.len() == 0;
    }

    // Baştaki boşluklar silinmiş hali.
    fn trim_start(self) -> str {
        var i = 0;
        while i < self.len() && __bosluk_mu(self.byte(i)) {
            i += 1;
        }
        return self.substr(i, self.len());
    }

    // Sondaki boşluklar silinmiş hali.
    fn trim_end(self) -> str {
        var j = self.len();
        while j > 0 && __bosluk_mu(self.byte(j - 1)) {
            j -= 1;
        }
        return self.substr(0, j);
    }

    // Satırlar ("\n" ya da "\r\n" ile ayrılmış; sondaki boş satır sayılmaz).
    fn lines(self) -> [str] {
        var out: [str] = [];
        if self.len() == 0 {
            return out;
        }
        for l in self.split("\n") {
            out.push(if l.ends_with("\r") { l.substr(0, l.len() - 1) } else { l });
        }
        if self.ends_with("\n") {
            let _son = out.pop();
        }
        return out;
    }

    // Boşluklarla ayrılmış sözcükler (art arda boşluklar tek ayraç sayılır).
    fn split_whitespace(self) -> [str] {
        var out: [str] = [];
        var bas = -1;
        var i = 0;
        while i <= self.len() {
            let ayrac = i == self.len() || __bosluk_mu(self.byte(i));
            if ayrac && bas >= 0 {
                out.push(self.substr(bas, i));
                bas = -1;
            } else if !ayrac && bas < 0 {
                bas = i;
            }
            i += 1;
        }
        return out;
    }

    // s'nin son geçtiği konum.
    fn rfind(self, s: str) -> Option<int> {
        var i = self.len() - s.len();
        while i >= 0 {
            if self.substr(i, i + s.len()) == s {
                return Some(i);
            }
            i -= 1;
        }
        return None;
    }

    // p ile başlıyorsa geri kalanı.
    fn strip_prefix(self, p: str) -> Option<str> {
        return if self.starts_with(p) { Some(self.substr(p.len(), self.len())) } else { None };
    }

    // p ile bitiyorsa baştaki kısım.
    fn strip_suffix(self, p: str) -> Option<str> {
        return if self.ends_with(p) { Some(self.substr(0, self.len() - p.len())) } else { None };
    }

    // İlk sep'ten öncesi ve sonrası: "ad=Ada".split_once("=") == Some(("ad", "Ada"))
    fn split_once(self, sep: str) -> Option<(str, str)> {
        return match self.find(sep) {
            Some(i) => Some((self.substr(0, i), self.substr(i + sep.len(), self.len()))),
            None => None,
        };
    }

    // s'nin kaç kez geçtiği (çakışmayan).
    fn count(self, s: str) -> int {
        if s.len() == 0 {
            return 0;
        }
        return self.split(s).len() - 1;
    }

    // UTF-8 karakter sayısı (len() bayt sayısıdır).
    fn char_count(self) -> int {
        var n = 0;
        var i = 0;
        while i < self.len() {
            if self.byte(i) & 192 != 128 {
                n += 1;
            }
            i += 1;
        }
        return n;
    }
}

// ---- sıralanabilir elemanlı diziler ----

impl<T: Ord> [T] {
    // En küçük eleman.
    fn min(self) -> Option<T> {
        if self.len() == 0 {
            return None;
        }
        var m = self[0];
        for x in self {
            if x < m {
                m = x;
            }
        }
        return Some(m);
    }

    // En büyük eleman.
    fn max(self) -> Option<T> {
        if self.len() == 0 {
            return None;
        }
        var m = self[0];
        for x in self {
            if x > m {
                m = x;
            }
        }
        return Some(m);
    }

    // Sıralı kopya (sort() diziyi yerinde sıralar).
    fn sorted(self) -> [T] {
        var out = self;
        out.sort_by(fn(a: T, b: T) => a.cmp(b));
        return out;
    }

    // Sıralı dizide x'in konumu (ikili arama); yoksa None.
    fn binary_search(self, x: T) -> Option<int> {
        var lo = 0;
        var hi = self.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            let c = self[mid].cmp(x);
            if c == 0 {
                return Some(mid);
            } else if c < 0 {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        return None;
    }
}

// Toplamanın etkisiz elemanı: sayı tiplerinde 0. Add ile birlikte uygulayan tipler
// dizilerde sum() kazanır.
trait Zero {
    fn zero() -> Self;
}

impl Zero for int {
    fn zero() -> int {
        return 0;
    }
}

impl Zero for i8 {
    fn zero() -> i8 {
        return i8(0);
    }
}

impl Zero for i16 {
    fn zero() -> i16 {
        return i16(0);
    }
}

impl Zero for i32 {
    fn zero() -> i32 {
        return i32(0);
    }
}

impl Zero for u8 {
    fn zero() -> u8 {
        return u8(0);
    }
}

impl Zero for u16 {
    fn zero() -> u16 {
        return u16(0);
    }
}

impl Zero for u32 {
    fn zero() -> u32 {
        return u32(0);
    }
}

impl Zero for u64 {
    fn zero() -> u64 {
        return u64(0);
    }
}

impl Zero for float {
    fn zero() -> float {
        return 0.0;
    }
}

impl<T> [[T]] {
    // İç dizileri art arda ekler.
    fn flatten(self) -> [T] {
        var out: [T] = [];
        for xs in self {
            out.extend(xs);
        }
        return out;
    }
}

impl<T: Add + Zero> [T] {
    // Elemanların toplamı (boş dizide T::zero()).
    fn sum(self) -> T {
        var t = T::zero();
        for x in self {
            t = t + x;
        }
        return t;
    }
}

impl Add for str {
    fn add(self, other: str) -> str {
        return self + other;
    }
}

impl Sub for int {
    fn sub(self, other: int) -> int {
        return self - other;
    }
}

impl Sub for i8 {
    fn sub(self, other: i8) -> i8 {
        return self - other;
    }
}

impl Sub for i16 {
    fn sub(self, other: i16) -> i16 {
        return self - other;
    }
}

impl Sub for i32 {
    fn sub(self, other: i32) -> i32 {
        return self - other;
    }
}

impl Sub for u8 {
    fn sub(self, other: u8) -> u8 {
        return self - other;
    }
}

impl Sub for u16 {
    fn sub(self, other: u16) -> u16 {
        return self - other;
    }
}

impl Sub for u32 {
    fn sub(self, other: u32) -> u32 {
        return self - other;
    }
}

impl Sub for u64 {
    fn sub(self, other: u64) -> u64 {
        return self - other;
    }
}

impl Sub for float {
    fn sub(self, other: float) -> float {
        return self - other;
    }
}

impl Mul for int {
    fn mul(self, other: int) -> int {
        return self * other;
    }
}

impl Mul for i8 {
    fn mul(self, other: i8) -> i8 {
        return self * other;
    }
}

impl Mul for i16 {
    fn mul(self, other: i16) -> i16 {
        return self * other;
    }
}

impl Mul for i32 {
    fn mul(self, other: i32) -> i32 {
        return self * other;
    }
}

impl Mul for u8 {
    fn mul(self, other: u8) -> u8 {
        return self * other;
    }
}

impl Mul for u16 {
    fn mul(self, other: u16) -> u16 {
        return self * other;
    }
}

impl Mul for u32 {
    fn mul(self, other: u32) -> u32 {
        return self * other;
    }
}

impl Mul for u64 {
    fn mul(self, other: u64) -> u64 {
        return self * other;
    }
}

impl Mul for float {
    fn mul(self, other: float) -> float {
        return self * other;
    }
}

impl Div for int {
    fn div(self, other: int) -> int {
        return self / other;
    }
}

impl Div for i8 {
    fn div(self, other: i8) -> i8 {
        return self / other;
    }
}

impl Div for i16 {
    fn div(self, other: i16) -> i16 {
        return self / other;
    }
}

impl Div for i32 {
    fn div(self, other: i32) -> i32 {
        return self / other;
    }
}

impl Div for u8 {
    fn div(self, other: u8) -> u8 {
        return self / other;
    }
}

impl Div for u16 {
    fn div(self, other: u16) -> u16 {
        return self / other;
    }
}

impl Div for u32 {
    fn div(self, other: u32) -> u32 {
        return self / other;
    }
}

impl Div for u64 {
    fn div(self, other: u64) -> u64 {
        return self / other;
    }
}

impl Div for float {
    fn div(self, other: float) -> float {
        return self / other;
    }
}

impl Rem for int {
    fn rem(self, other: int) -> int {
        return self % other;
    }
}

impl Rem for i8 {
    fn rem(self, other: i8) -> i8 {
        return self % other;
    }
}

impl Rem for i16 {
    fn rem(self, other: i16) -> i16 {
        return self % other;
    }
}

impl Rem for i32 {
    fn rem(self, other: i32) -> i32 {
        return self % other;
    }
}

impl Rem for u8 {
    fn rem(self, other: u8) -> u8 {
        return self % other;
    }
}

impl Rem for u16 {
    fn rem(self, other: u16) -> u16 {
        return self % other;
    }
}

impl Rem for u32 {
    fn rem(self, other: u32) -> u32 {
        return self % other;
    }
}

impl Rem for u64 {
    fn rem(self, other: u64) -> u64 {
        return self % other;
    }
}

impl Rem for float {
    fn rem(self, other: float) -> float {
        return self % other;
    }
}

impl Neg for int {
    fn neg(self) -> int {
        return -self;
    }
}

impl Neg for i8 {
    fn neg(self) -> i8 {
        return -self;
    }
}

impl Neg for i16 {
    fn neg(self) -> i16 {
        return -self;
    }
}

impl Neg for i32 {
    fn neg(self) -> i32 {
        return -self;
    }
}

impl Neg for float {
    fn neg(self) -> float {
        return -self;
    }
}

// Metin gösterimi. Show uygulayan bir tip print, to_str ve "{x}" ile kendi gösterimiyle yazılır.
trait Show {
    fn show(self) -> str;
}

// ---- genel yardımcılar ----

fn min<T: Ord>(a: T, b: T) -> T {
    if a < b {
        return a;
    }
    return b;
}

fn max<T: Ord>(a: T, b: T) -> T {
    if a > b {
        return a;
    }
    return b;
}

// Ord uygulayan kullanıcı tiplerinin dizileri için sort() bunu kullanır.
fn __sort_ord<T: Ord>(inout xs: [T]) {
    xs.sort_by(fn(a: T, b: T) => a.cmp(b));
}

// ---- dizi metotları (kapanışlarla) ----

impl<T> [T] {
    // Elemanlar üzerinde tembel yineleyici (map, filter, take ... zincirleri için).
    fn iter(self) -> ArrayIter<T> {
        return ArrayIter { xs: self, i: 0 };
    }

    // Her elemana f uygulanmış yeni bir dizi.
    fn map<U>(self, f: fn(T) -> U) -> [U] {
        var out: [U] = [];
        for x in self {
            out.push(f(x));
        }
        return out;
    }

    // Yalnızca keep(x) doğru olan elemanlar.
    fn filter(self, keep: fn(T) -> bool) -> [T] {
        var out: [T] = [];
        for x in self {
            if keep(x) {
                out.push(x);
            }
        }
        return out;
    }

    // Soldan sağa biriktirme: fold(0, fn(acc, x) => acc + x)
    fn fold<A>(self, init: A, f: fn(A, T) -> A) -> A {
        var acc = init;
        for x in self {
            acc = f(acc, x);
        }
        return acc;
    }

    fn each(self, f: fn(T)) {
        for x in self {
            f(x);
        }
    }

    fn any(self, test: fn(T) -> bool) -> bool {
        for x in self {
            if test(x) {
                return true;
            }
        }
        return false;
    }

    fn all(self, test: fn(T) -> bool) -> bool {
        for x in self {
            if !test(x) {
                return false;
            }
        }
        return true;
    }

    fn count(self, test: fn(T) -> bool) -> int {
        var n = 0;
        for x in self {
            if test(x) {
                n += 1;
            }
        }
        return n;
    }

    // test(x) doğru olan ilk eleman.
    fn find(self, test: fn(T) -> bool) -> Option<T> {
        for x in self {
            if test(x) {
                return Some(x);
            }
        }
        return None;
    }

    // test(x) doğru olan ilk elemanın indeksi.
    fn position(self, test: fn(T) -> bool) -> Option<int> {
        for i in 0..self.len() {
            if test(self[i]) {
                return Some(i);
            }
        }
        return None;
    }

    // (indeks, eleman) çiftleri: for (i, x) in xs.enumerate() { ... }
    fn enumerate(self) -> [(int, T)] {
        var out: [(int, T)] = [];
        for i in 0..self.len() {
            out.push((i, self[i]));
        }
        return out;
    }

    // Boş dizi mi?
    fn is_empty(self) -> bool {
        return self.len() == 0;
    }

    // İlk eleman.
    fn first(self) -> Option<T> {
        return if self.len() == 0 { None } else { Some(self[0]) };
    }

    // Son eleman.
    fn last(self) -> Option<T> {
        return if self.len() == 0 { None } else { Some(self[self.len() - 1]) };
    }

    // other'ın elemanlarını sona ekler.
    fn extend(inout self, other: [T]) {
        for x in other {
            self.push(x);
        }
    }

    // İki dizinin art arda eklenmiş hali (yeni dizi).
    fn concat(self, other: [T]) -> [T] {
        var out = self;
        out.extend(other);
        return out;
    }

    // Ters sıralı kopya (reverse() diziyi yerinde çevirir).
    fn rev(self) -> [T] {
        var out = self;
        out.reverse();
        return out;
    }

    // n'er elemanlı parçalar (sonuncusu kısa olabilir): [1,2,3].chunks(2) == [[1,2],[3]]
    fn chunks(self, n: int) -> [[T]] {
        if n <= 0 {
            panic("chunks: parça boyu pozitif olmalı");
        }
        var out: [[T]] = [];
        var i = 0;
        while i < self.len() {
            out.push(self.slice(i, min(i + n, self.len())));
            i += n;
        }
        return out;
    }

    // n uzunluğunda kayan pencereler: [1,2,3].windows(2) == [[1,2],[2,3]]
    fn windows(self, n: int) -> [[T]] {
        if n <= 0 {
            panic("windows: pencere boyu pozitif olmalı");
        }
        var out: [[T]] = [];
        var i = 0;
        while i + n <= self.len() {
            out.push(self.slice(i, i + n));
            i += 1;
        }
        return out;
    }

    // Art arda tekrar eden elemanlardan yalnızca biri kalmış kopya.
    fn dedup(self) -> [T] {
        var out: [T] = [];
        for x in self {
            if out.len() == 0 || out[out.len() - 1] != x {
                out.push(x);
            }
        }
        return out;
    }

    // Tekrarsız elemanlar, ilk görülme sırasıyla.
    fn unique(self) -> [T] {
        var seen: Set<T> = Set::new();
        var out: [T] = [];
        for x in self {
            if !seen.has(x) {
                seen.add(x);
                out.push(x);
            }
        }
        return out;
    }

    // İlk n eleman (dizi kısaysa tamamı).
    fn take(self, n: int) -> [T] {
        return self.slice(0, max(0, min(n, self.len())));
    }

    // İlk n eleman dışındakiler.
    fn skip(self, n: int) -> [T] {
        return self.slice(max(0, min(n, self.len())), self.len());
    }

    // Her eleman için f'nin döndürdüğü dizilerin art arda eklenmişi.
    fn flat_map<U>(self, f: fn(T) -> [U]) -> [U] {
        var out: [U] = [];
        for x in self {
            out.extend(f(x));
        }
        return out;
    }

    // (f'nin true dedikleri, false dedikleri)
    fn partition(self, f: fn(T) -> bool) -> ([T], [T]) {
        var yes: [T] = [];
        var no: [T] = [];
        for x in self {
            if f(x) {
                yes.push(x);
            } else {
                no.push(x);
            }
        }
        return (yes, no);
    }

    // f'nin verdiği anahtara göre gruplar (gruplar ve içleri ilk görülme sırasıyla).
    fn group_by<K>(self, f: fn(T) -> K) -> Map<K, [T]> {
        var m: Map<K, [T]> = Map::new();
        for x in self {
            m.update(f(x), [], fn(g) {
                var h = g;
                h.push(x);
                h
            });
        }
        return m;
    }

    // Anahtara göre kararlı sıralama.
    fn sort_by_key<K: Ord>(inout self, f: fn(T) -> K) {
        self.sort_by(fn(a, b) => f(a).cmp(f(b)));
    }

    // f'nin en küçük (ilk) değeri verdiği eleman.
    fn min_by_key<K: Ord>(self, f: fn(T) -> K) -> Option<T> {
        if self.len() == 0 {
            return None;
        }
        var best = self[0];
        var bk = f(best);
        for i in 1..self.len() {
            let k = f(self[i]);
            if k < bk {
                best = self[i];
                bk = k;
            }
        }
        return Some(best);
    }

    // f'nin en büyük (ilk) değeri verdiği eleman.
    fn max_by_key<K: Ord>(self, f: fn(T) -> K) -> Option<T> {
        if self.len() == 0 {
            return None;
        }
        var best = self[0];
        var bk = f(best);
        for i in 1..self.len() {
            let k = f(self[i]);
            if k > bk {
                best = self[i];
                bk = k;
            }
        }
        return Some(best);
    }

    // İki diziyi eşleştirir; kısa olanın uzunluğunda biter.
    fn zip<U>(self, other: [U]) -> [(T, U)] {
        var out: [(T, U)] = [];
        for i in 0..min(self.len(), other.len()) {
            out.push((self[i], other[i]));
        }
        return out;
    }

    // Kararlı birleştirmeli sıralama (merge sort). cmp(a, b) < 0 ise a önce gelir.
    fn sort_by(inout self, cmp: fn(T, T) -> int) {
        let n = self.len();
        if n < 2 {
            return;
        }
        var src = self;
        var buf = self;
        var width = 1;
        while width < n {
            var i = 0;
            while i < n {
                let mid = min(i + width, n);
                let end = min(i + 2 * width, n);
                var a = i;
                var b = mid;
                var k = i;
                while k < end {
                    if a < mid && (b >= end || cmp(src[b], src[a]) >= 0) {
                        buf[k] = src[a];
                        a += 1;
                    } else {
                        buf[k] = src[b];
                        b += 1;
                    }
                    k += 1;
                }
                i += 2 * width;
            }
            let t = src;
            src = buf;
            buf = t;
            width *= 2;
        }
        self = src;
    }
}

// ---- Map: anahtar -> değer sözlüğü ----
// Açık adresli hash tablosu. Anahtarlar hash() ile (her tip için otomatik) dağıtılır.
// keys() ve values() eklenme sırasını korur; remove() son elemanı silinenin yerine taşır.

struct Map<K, V> {
    keys: [K],
    values: [V],
    // 0 = boş, -1 = silinmiş, i + 1 = keys[i]
    slots: [int],
    used: int,
}

impl<K, V> Map<K, V> {
    fn new() -> Map<K, V> {
        return Map { keys: [], values: [], slots: [], used: 0 };
    }

    fn len(self) -> int {
        return self.keys.len();
    }

    fn is_empty(self) -> bool {
        return self.keys.len() == 0;
    }

    // Anahtarın bulunduğu yuva; yoksa -1.
    fn slot_of(self, key: K) -> int {
        let n = self.slots.len();
        if n == 0 {
            return -1;
        }
        var i = hash(key) % n;
        while true {
            let s = self.slots[i];
            if s == 0 {
                return -1;
            }
            if s > 0 && self.keys[s - 1] == key {
                return i;
            }
            i = (i + 1) % n;
        }
        return -1;
    }

    fn index_of(self, key: K) -> int {
        let s = self.slot_of(key);
        if s < 0 {
            return -1;
        }
        return self.slots[s] - 1;
    }

    fn has(self, key: K) -> bool {
        return self.slot_of(key) >= 0;
    }

    fn get(self, key: K) -> Option<V> {
        let i = self.index_of(key);
        if i < 0 {
            return None;
        }
        return Some(self.values[i]);
    }

    fn get_or(self, key: K, default: V) -> V {
        let i = self.index_of(key);
        if i < 0 {
            return default;
        }
        return self.values[i];
    }

    fn rebuild(inout self, size: int) {
        var slots: [int] = [];
        for _ in 0..size {
            slots.push(0);
        }
        for j in 0..self.keys.len() {
            var i = hash(self.keys[j]) % size;
            while slots[i] != 0 {
                i = (i + 1) % size;
            }
            slots[i] = j + 1;
        }
        self.slots = slots;
        self.used = self.keys.len();
    }

    fn set(inout self, key: K, value: V) {
        let i = self.index_of(key);
        if i >= 0 {
            self.values[i] = value;
            return;
        }
        if (self.used + 1) * 4 >= self.slots.len() * 3 {
            var size = 8;
            while size < (self.keys.len() + 1) * 2 {
                size *= 2;
            }
            self.rebuild(size);
        }
        self.keys.push(key);
        self.values.push(value);
        let n = self.slots.len();
        var p = hash(key) % n;
        while self.slots[p] > 0 {
            p = (p + 1) % n;
        }
        if self.slots[p] == 0 {
            self.used += 1;
        }
        self.slots[p] = self.keys.len();
    }

    fn remove(inout self, key: K) -> Option<V> {
        let s = self.slot_of(key);
        if s < 0 {
            return None;
        }
        let i = self.slots[s] - 1;
        let removed = self.values[i];
        self.slots[s] = -1;
        let last = self.keys.len() - 1;
        if i != last {
            // son elemanı i'ye taşı ve onu gösteren yuvayı güncelle
            let ls = self.slot_of(self.keys[last]);
            self.keys[i] = self.keys[last];
            self.values[i] = self.values[last];
            self.slots[ls] = i + 1;
        }
        self.keys.pop();
        self.values.pop();
        return Some(removed);
    }

    fn clear(inout self) {
        self.keys = [];
        self.values = [];
        self.slots = [];
        self.used = 0;
    }

    fn keys(self) -> [K] {
        return self.keys;
    }

    fn values(self) -> [V] {
        return self.values;
    }

    // (anahtar, değer) çiftleri, ekleme sırasıyla: for (k, v) in m.items() { ... }
    fn items(self) -> [(K, V)] {
        return self.keys.zip(self.values);
    }

    // Çiftlerden map; aynı anahtar tekrar gelirse son değer kalır.
    fn from(items: [(K, V)]) -> Map<K, V> {
        var m: Map<K, V> = Map::new();
        for (k, v) in items {
            m.set(k, v);
        }
        return m;
    }

    // Değeri f ile günceller; anahtar yoksa f varsayılana uygulanır: m.update(w, 0, fn(n) => n + 1)
    fn update(inout self, key: K, default: V, f: fn(V) -> V) {
        let i = self.index_of(key);
        if i >= 0 {
            self.values[i] = f(self.values[i]);
        } else {
            self.set(key, f(default));
        }
    }

    // Yalnızca f'nin true döndürdüğü girdileri bırakır (kalanların sırası korunur).
    fn retain(inout self, f: fn(K, V) -> bool) {
        var keys: [K] = [];
        var values: [V] = [];
        for i in 0..self.keys.len() {
            if f(self.keys[i], self.values[i]) {
                keys.push(self.keys[i]);
                values.push(self.values[i]);
            }
        }
        if keys.len() != self.keys.len() {
            self.keys = keys;
            self.values = values;
            self.rebuild(self.slots.len());
        }
    }

    // Diğer map'in girdilerini ekler (aynı anahtarlarda onun değeri kalır).
    fn extend(inout self, other: Map<K, V>) {
        for i in 0..other.keys.len() {
            self.set(other.keys[i], other.values[i]);
        }
    }

    // Aynı anahtarlar, f'den geçmiş değerler.
    fn map_values<W>(self, f: fn(V) -> W) -> Map<K, W> {
        var values: [W] = [];
        for v in self.values {
            values.push(f(v));
        }
        return Map { keys: self.keys, values, slots: self.slots, used: self.used };
    }
}

impl<K, V> Show for Map<K, V> {
    fn show(self) -> str {
        var parts: [str] = [];
        for i in 0..self.keys.len() {
            parts.push("{repr(self.keys[i])}: {repr(self.values[i])}");
        }
        return "{{" + parts.join(", ") + "}}";
    }
}

// ---- Set: tekrarsız elemanlar kümesi ----

struct Set<T> {
    map: Map<T, bool>,
}

impl<T> Set<T> {
    fn new() -> Set<T> {
        return Set { map: Map::new() };
    }

    fn from(items: [T]) -> Set<T> {
        var s: Set<T> = Set::new();
        for x in items {
            s.add(x);
        }
        return s;
    }

    fn len(self) -> int {
        return self.map.len();
    }

    fn has(self, x: T) -> bool {
        return self.map.has(x);
    }

    fn add(inout self, x: T) {
        self.map.set(x, true);
    }

    fn remove(inout self, x: T) -> bool {
        return self.map.remove(x).is_some();
    }

    fn items(self) -> [T] {
        return self.map.keys();
    }

    fn is_empty(self) -> bool {
        return self.map.is_empty();
    }

    fn clear(inout self) {
        self.map.clear();
    }

    // İki kümeden birinde olanlar.
    fn union(self, other: Set<T>) -> Set<T> {
        var s = self;
        for x in other.items() {
            s.add(x);
        }
        return s;
    }

    // İki kümede de olanlar.
    fn intersection(self, other: Set<T>) -> Set<T> {
        var s: Set<T> = Set::new();
        for x in self.items() {
            if other.has(x) {
                s.add(x);
            }
        }
        return s;
    }

    // Bu kümede olup diğerinde olmayanlar.
    fn difference(self, other: Set<T>) -> Set<T> {
        var s: Set<T> = Set::new();
        for x in self.items() {
            if !other.has(x) {
                s.add(x);
            }
        }
        return s;
    }

    // Her eleman diğer kümede de var mı?
    fn is_subset(self, other: Set<T>) -> bool {
        for x in self.items() {
            if !other.has(x) {
                return false;
            }
        }
        return true;
    }
}

impl<T> Show for Set<T> {
    fn show(self) -> str {
        return "{{" + self.items().map(fn(x) => repr(x)).join(", ") + "}}";
    }
}

// ---- Görevler (thread'ler) ----

// spawn(f) ile başlatılan, ayrı bir thread'de çalışan görev. Sonucu join() ile alınır;
// sonucu gerekmeyen görevler detach() ile bırakılabilir. Göreve geçen değerler kopyalanır,
// bu yüzden görevler hiçbir değeri paylaşmaz.
struct Task<T> {
    id: int,
}

// Görevler arasında değer taşıyan kanal: send ile gönderilen değerler gönderildikleri sırayla
// recv ile alınır. recv bir değer gelene dek bekler; kanal kapatılıp boşaldığında None döner.
// Kanal bir tanıtıcıdır: kopyaları aynı kanalı gösterir. Gönderilen değer kopyalanır.
struct Chan<T> {
    id: int,
}

impl<T> Chan<T> {
    fn new() -> Chan<T> {
        return Chan { id: __chan_new() };
    }
}

// Paylaşılan değiştirilebilir hücre: kopyaları (kapanışların ve görevlerin yakaladıkları dahil)
// aynı değeri gösterir. Değer içeri ve dışarı kopyalanarak geçer; her işlem kilit altında
// yapılır, bu yüzden görevler arasında da veri yarışı olmaz. update'e verilen fonksiyon
// aynı hücreye erişmemelidir (kilitlenir).
struct Shared<T> {
    c: Chan<T>,
}

impl<T> Shared<T> {
    fn new(value: T) -> Shared<T> {
        let c: Chan<T> = Chan::new();
        c.send(value);
        return Shared { c };
    }

    // Değerin bir kopyası.
    fn get(self) -> T {
        let v = self.c.recv().unwrap();
        self.c.send(v);
        return v;
    }

    // Değeri değiştirir.
    fn set(self, value: T) {
        let _eski = self.c.recv().unwrap();
        self.c.send(value);
    }

    // Değeri f(değer) ile bölünmeden değiştirir ve yeni değeri döndürür.
    fn update(self, f: fn(T) -> T) -> T {
        let yeni = f(self.c.recv().unwrap());
        self.c.send(yeni);
        return yeni;
    }
}

// f'yi dizinin her elemanına paralel uygular (işlemci sayısı kadar görevle); sıra korunur.
fn par_map<T, U>(xs: [T], f: fn(T) -> U) -> [U] {
    let n = xs.len();
    var out: [U] = [];
    if n == 0 {
        return out;
    }
    let k = min(cpu_count(), n);
    let size = (n + k - 1) / k;
    var tasks: [Task<[U]>] = [];
    var i = 0;
    while i < n {
        let part = xs.slice(i, min(i + size, n));
        tasks.push(spawn(fn() => part.map(f)));
        i += size;
    }
    for t in tasks {
        for y in t.join() {
            out.push(y);
        }
    }
    return out;
}

// ---- tuple'lar: (A, B) yazımı derleyicide __T2<A, B> olur; alanları _0, _1, ... ----

struct __T2<A, B> {
    _0: A,
    _1: B,
}

impl<A: Ord, B: Ord> Ord for __T2<A, B> {
    fn cmp(self, other: Self) -> int {
        let c0 = self._0.cmp(other._0);
        if c0 != 0 {
            return c0;
        }
        return self._1.cmp(other._1);
    }
}

struct __T3<A, B, C> {
    _0: A,
    _1: B,
    _2: C,
}

impl<A: Ord, B: Ord, C: Ord> Ord for __T3<A, B, C> {
    fn cmp(self, other: Self) -> int {
        let c0 = self._0.cmp(other._0);
        if c0 != 0 {
            return c0;
        }
        let c1 = self._1.cmp(other._1);
        if c1 != 0 {
            return c1;
        }
        return self._2.cmp(other._2);
    }
}

struct __T4<A, B, C, D> {
    _0: A,
    _1: B,
    _2: C,
    _3: D,
}

impl<A: Ord, B: Ord, C: Ord, D: Ord> Ord for __T4<A, B, C, D> {
    fn cmp(self, other: Self) -> int {
        let c0 = self._0.cmp(other._0);
        if c0 != 0 {
            return c0;
        }
        let c1 = self._1.cmp(other._1);
        if c1 != 0 {
            return c1;
        }
        let c2 = self._2.cmp(other._2);
        if c2 != 0 {
            return c2;
        }
        return self._3.cmp(other._3);
    }
}

struct __T5<A, B, C, D, E> {
    _0: A,
    _1: B,
    _2: C,
    _3: D,
    _4: E,
}

impl<A: Ord, B: Ord, C: Ord, D: Ord, E: Ord> Ord for __T5<A, B, C, D, E> {
    fn cmp(self, other: Self) -> int {
        let c0 = self._0.cmp(other._0);
        if c0 != 0 {
            return c0;
        }
        let c1 = self._1.cmp(other._1);
        if c1 != 0 {
            return c1;
        }
        let c2 = self._2.cmp(other._2);
        if c2 != 0 {
            return c2;
        }
        let c3 = self._3.cmp(other._3);
        if c3 != 0 {
            return c3;
        }
        return self._4.cmp(other._4);
    }
}

struct __T6<A, B, C, D, E, F> {
    _0: A,
    _1: B,
    _2: C,
    _3: D,
    _4: E,
    _5: F,
}

impl<A: Ord, B: Ord, C: Ord, D: Ord, E: Ord, F: Ord> Ord for __T6<A, B, C, D, E, F> {
    fn cmp(self, other: Self) -> int {
        let c0 = self._0.cmp(other._0);
        if c0 != 0 {
            return c0;
        }
        let c1 = self._1.cmp(other._1);
        if c1 != 0 {
            return c1;
        }
        let c2 = self._2.cmp(other._2);
        if c2 != 0 {
            return c2;
        }
        let c3 = self._3.cmp(other._3);
        if c3 != 0 {
            return c3;
        }
        let c4 = self._4.cmp(other._4);
        if c4 != 0 {
            return c4;
        }
        return self._5.cmp(other._5);
    }
}

struct __T7<A, B, C, D, E, F, G> {
    _0: A,
    _1: B,
    _2: C,
    _3: D,
    _4: E,
    _5: F,
    _6: G,
}

impl<A: Ord, B: Ord, C: Ord, D: Ord, E: Ord, F: Ord, G: Ord> Ord for __T7<A, B, C, D, E, F, G> {
    fn cmp(self, other: Self) -> int {
        let c0 = self._0.cmp(other._0);
        if c0 != 0 {
            return c0;
        }
        let c1 = self._1.cmp(other._1);
        if c1 != 0 {
            return c1;
        }
        let c2 = self._2.cmp(other._2);
        if c2 != 0 {
            return c2;
        }
        let c3 = self._3.cmp(other._3);
        if c3 != 0 {
            return c3;
        }
        let c4 = self._4.cmp(other._4);
        if c4 != 0 {
            return c4;
        }
        let c5 = self._5.cmp(other._5);
        if c5 != 0 {
            return c5;
        }
        return self._6.cmp(other._6);
    }
}

struct __T8<A, B, C, D, E, F, G, H> {
    _0: A,
    _1: B,
    _2: C,
    _3: D,
    _4: E,
    _5: F,
    _6: G,
    _7: H,
}

impl<A: Ord, B: Ord, C: Ord, D: Ord, E: Ord, F: Ord, G: Ord, H: Ord> Ord for __T8<A, B, C, D, E, F, G, H> {
    fn cmp(self, other: Self) -> int {
        let c0 = self._0.cmp(other._0);
        if c0 != 0 {
            return c0;
        }
        let c1 = self._1.cmp(other._1);
        if c1 != 0 {
            return c1;
        }
        let c2 = self._2.cmp(other._2);
        if c2 != 0 {
            return c2;
        }
        let c3 = self._3.cmp(other._3);
        if c3 != 0 {
            return c3;
        }
        let c4 = self._4.cmp(other._4);
        if c4 != 0 {
            return c4;
        }
        let c5 = self._5.cmp(other._5);
        if c5 != 0 {
            return c5;
        }
        let c6 = self._6.cmp(other._6);
        if c6 != 0 {
            return c6;
        }
        return self._7.cmp(other._7);
    }
}

// ---- metin biçimlendirme ("{x:.2}", "{n:>5}", "{n:x}") ----

fn __bicim_ondalik(x: float, p: int) -> str {
    if x != x {
        return "NaN";
    }
    var k = 1;
    for _ in 0..p {
        k *= 10;
    }
    let olc = round(abs(x) * to_float(k));
    if olc >= 9000000000000000000.0 {
        return to_str(x);
    }
    let n = to_int(olc);
    var s = to_str(n / k);
    if p > 0 {
        let ks = to_str(n % k);
        s = s + "." + "0".repeat(p - ks.len()) + ks;
    }
    if x < 0.0 {
        return "-" + s;
    }
    return s;
}

fn __bicim_rakam(d: int, buyuk: bool) -> str {
    if d < 10 {
        return chr(48 + d);
    }
    if buyuk {
        return chr(55 + d);
    }
    return chr(87 + d);
}

fn __bicim_taban(n: int, taban: int, buyuk: bool) -> str {
    if n < 0 {
        if n == -9223372036854775807 - 1 {
            return "-" + __bicim_taban_u(u64(9223372036854775807) + u64(1), taban, buyuk);
        }
        return "-" + __bicim_taban(-n, taban, buyuk);
    }
    return __bicim_taban_u(u64(n), taban, buyuk);
}

fn __bicim_taban_u(n: u64, taban: int, buyuk: bool) -> str {
    if n == u64(0) {
        return "0";
    }
    var ds: [str] = [];
    var m = n;
    let b = u64(taban);
    while m > u64(0) {
        ds.push(__bicim_rakam(to_int(m % b), buyuk));
        m = m / b;
    }
    ds.reverse();
    return ds.join("");
}

fn __bicim_arti(s: str) -> str {
    if s.starts_with("-") || s == "NaN" {
        return s;
    }
    return "+" + s;
}

fn __bicim_sifir(s: str, w: int) -> str {
    let n = s.chars().len();
    if n >= w {
        return s;
    }
    if s.starts_with("-") || s.starts_with("+") {
        return s.substr(0, 1) + "0".repeat(w - n) + s.substr(1, s.len());
    }
    return "0".repeat(w - n) + s;
}

fn __bicim_hizala(s: str, w: int, hiza: str, dolgu: str) -> str {
    let n = s.chars().len();
    if n >= w {
        return s;
    }
    let bos = w - n;
    if hiza == "<" {
        return s + dolgu.repeat(bos);
    }
    if hiza == ">" {
        return dolgu.repeat(bos) + s;
    }
    return dolgu.repeat(bos / 2) + s + dolgu.repeat(bos - bos / 2);
}
