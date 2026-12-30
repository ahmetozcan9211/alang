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
}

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
