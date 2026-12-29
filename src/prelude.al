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

// ---- genel yardımcılar ----

fn min<T>(a: T, b: T) -> T {
    if a < b {
        return a;
    }
    return b;
}

fn max<T>(a: T, b: T) -> T {
    if a > b {
        return a;
    }
    return b;
}

// ---- Map: anahtar -> değer sözlüğü ----
// Basit, sıralı bir uygulamadır (anahtarlar eklenme sırasını korur).

struct Map<K, V> {
    keys: [K],
    values: [V],
}

impl<K, V> Map<K, V> {
    fn new() -> Map<K, V> {
        return Map { keys: [], values: [] };
    }

    fn len(self) -> int {
        return self.keys.len();
    }

    fn has(self, key: K) -> bool {
        return self.keys.contains(key);
    }

    fn get(self, key: K) -> Option<V> {
        match self.keys.index_of(key) {
            Some(i) => return Some(self.values[i]),
            None => return None,
        }
    }

    fn get_or(self, key: K, default: V) -> V {
        match self.keys.index_of(key) {
            Some(i) => return self.values[i],
            None => return default,
        }
    }

    fn set(inout self, key: K, value: V) {
        match self.keys.index_of(key) {
            Some(i) => {
                self.values[i] = value;
            }
            None => {
                self.keys.push(key);
                self.values.push(value);
            }
        }
    }

    fn remove(inout self, key: K) -> Option<V> {
        match self.keys.index_of(key) {
            Some(i) => {
                self.keys.remove(i);
                return Some(self.values.remove(i));
            }
            None => return None,
        }
    }

    fn keys(self) -> [K] {
        return self.keys;
    }

    fn values(self) -> [V] {
        return self.values;
    }
}
