// std/json: JSON ayrıştırma ve üretme.
//
//     import "std/json";
//
//     let v = json_parse("{\"ad\": \"Ada\", \"yas\": 36}").unwrap();
//     print(v.get("ad").unwrap().as_str().unwrap());   // Ada
//     print(json_object().with("tamam", Bool(true)));  // {"tamam":true}

// JSON değeri.
pub enum Json {
    Null,
    Bool(bool),
    Num(float),
    Str(str),
    Arr([Json]),
    // anahtar sırası korunur
    Obj([JsonField]),
}

pub struct JsonField {
    pub key: str,
    pub value: Json,
}

// Boş JSON nesnesi; with() ile alan eklenir.
pub fn json_object() -> Json {
    return Obj([]);
}

// Boş JSON dizisi; push() ile eleman eklenir.
pub fn json_array() -> Json {
    return Arr([]);
}

impl Json {
    // Nesnede anahtarın değeri.
    pub fn get(self, key: str) -> Option<Json> {
        match self {
            Obj(fields) => {
                for f in fields {
                    if f.key == key {
                        return Some(f.value);
                    }
                }
                return None;
            }
            _ => return None,
        }
    }

    // Dizide i. eleman.
    pub fn at(self, i: int) -> Option<Json> {
        match self {
            Arr(items) => {
                if i >= 0 && i < items.len() {
                    return Some(items[i]);
                }
                return None;
            }
            _ => return None,
        }
    }

    // Dizinin eleman ya da nesnenin anahtar sayısı; diğerleri için 0.
    pub fn len(self) -> int {
        match self {
            Arr(items) => return items.len(),
            Obj(fields) => return fields.len(),
            _ => return 0,
        }
    }

    // Nesnenin anahtarları (sırası korunur); diğerleri için boş.
    pub fn keys(self) -> [str] {
        var out: [str] = [];
        match self {
            Obj(fields) => {
                for f in fields {
                    out.push(f.key);
                }
            }
            _ => {}
        }
        return out;
    }

    // Dizinin elemanları; diğerleri için boş.
    pub fn items(self) -> [Json] {
        match self {
            Arr(items) => return items,
            _ => return [],
        }
    }

    // Değer null mı?
    pub fn is_null(self) -> bool {
        match self {
            Null => return true,
            _ => return false,
        }
    }

    // Metinse içeriği.
    pub fn as_str(self) -> Option<str> {
        match self {
            Str(s) => return Some(s),
            _ => return None,
        }
    }

    // Sayıysa değeri.
    pub fn as_float(self) -> Option<float> {
        match self {
            Num(n) => return Some(n),
            _ => return None,
        }
    }

    // Tam sayı değilse ya da int'e sığmıyorsa None.
    pub fn as_int(self) -> Option<int> {
        match self {
            Num(n) => {
                if n == floor(n) && n >= -9007199254740992.0 && n <= 9007199254740992.0 {
                    return Some(to_int(n));
                }
                return None;
            }
            _ => return None,
        }
    }

    // Bool ise değeri.
    pub fn as_bool(self) -> Option<bool> {
        match self {
            Bool(b) => return Some(b),
            _ => return None,
        }
    }

    // Nesneye anahtar ekler (varsa değiştirir) ve yeni nesneyi döndürür.
    pub fn with(self, key: str, value: Json) -> Json {
        match self {
            Obj(fields) => {
                var fs = fields;
                for i in 0..fs.len() {
                    if fs[i].key == key {
                        fs[i].value = value;
                        return Obj(fs);
                    }
                }
                fs.push(JsonField { key: key, value: value });
                return Obj(fs);
            }
            _ => panic("with() yalnızca JSON nesnelerinde kullanılabilir"),
        }
        return self;
    }

    // Diziye eleman ekler ve yeni diziyi döndürür.
    pub fn push(self, value: Json) -> Json {
        match self {
            Arr(items) => {
                var xs = items;
                xs.push(value);
                return Arr(xs);
            }
            _ => panic("push() yalnızca JSON dizilerinde kullanılabilir"),
        }
        return self;
    }

    // Tek satırlık JSON metni.
    pub fn to_json(self) -> str {
        var out: [str] = [];
        __json_write(self, &out, "", "");
        return out.join("");
    }

    // Girintili JSON metni.
    pub fn pretty(self) -> str {
        var out: [str] = [];
        __json_write(self, &out, "  ", "\n");
        return out.join("");
    }
}

impl Show for Json {
    fn show(self) -> str {
        return self.to_json();
    }
}

impl Show for JsonField {
    fn show(self) -> str {
        return json_quote(self.key) + ":" + self.value.to_json();
    }
}

// Metni JSON metin değeri olarak tırnaklar: a"b → "a\"b"
pub fn json_quote(s: str) -> str {
    var out: [str] = ["\""];
    var start = 0;
    let hex = "0123456789abcdef";
    for i in 0..s.len() {
        let b = s.byte(i);
        if b == 34 || b == 92 || b < 32 {
            out.push(s.substr(start, i));
            if b == 34 {
                out.push("\\\"");
            } else if b == 92 {
                out.push("\\\\");
            } else if b == 10 {
                out.push("\\n");
            } else if b == 13 {
                out.push("\\r");
            } else if b == 9 {
                out.push("\\t");
            } else {
                out.push("\\u00" + hex.substr(b / 16, b / 16 + 1) + hex.substr(b % 16, b % 16 + 1));
            }
            start = i + 1;
        }
    }
    out.push(s.substr(start, s.len()));
    out.push("\"");
    return out.join("");
}

fn __json_num(n: float) -> str {
    if n != n || n - n != 0.0 {
        // nan ve sonsuz JSON'da yoktur
        return "null";
    }
    if n == floor(n) && abs(n) < 1000000000000000.0 {
        return to_str(to_int(n));
    }
    return to_str(n);
}

fn __json_write(v: Json, inout out: [str], ind: str, nl: str) {
    __json_write_at(v, &out, ind, nl, "");
}

fn __json_write_at(v: Json, inout out: [str], ind: str, nl: str, cur: str) {
    match v {
        Null => out.push("null"),
        Bool(b) => out.push(to_str(b)),
        Num(n) => out.push(__json_num(n)),
        Str(s) => out.push(json_quote(s)),
        Arr(items) => {
            if items.len() == 0 {
                out.push("[]");
                return;
            }
            out.push("[" + nl);
            let inner = cur + ind;
            for i in 0..items.len() {
                out.push(inner);
                __json_write_at(items[i], &out, ind, nl, inner);
                if i + 1 < items.len() {
                    out.push(",");
                }
                out.push(nl);
            }
            out.push(cur + "]");
        }
        Obj(fields) => {
            if fields.len() == 0 {
                out.push("{{}}");
                return;
            }
            out.push("{{" + nl);
            let inner = cur + ind;
            var sep = ":";
            if nl.len() > 0 {
                sep = ": ";
            }
            for i in 0..fields.len() {
                out.push(inner + json_quote(fields[i].key) + sep);
                __json_write_at(fields[i].value, &out, ind, nl, inner);
                if i + 1 < fields.len() {
                    out.push(",");
                }
                out.push(nl);
            }
            out.push(cur + "}}");
        }
    }
}

// ---- ayrıştırıcı ----

struct __JsonParser {
    s: str,
    i: int,
}

impl __JsonParser {
    fn fail(self, msg: str) -> Result<Json, str> {
        return Err("JSON hatası (konum {self.i}): {msg}");
    }

    fn ws(inout self) {
        while self.i < self.s.len() {
            let b = self.s.byte(self.i);
            if b != 32 && b != 9 && b != 10 && b != 13 {
                return;
            }
            self.i += 1;
        }
    }

    fn lit(inout self, word: str, v: Json) -> Result<Json, str> {
        if self.s.substr(self.i, min(self.i + word.len(), self.s.len())) == word {
            self.i += word.len();
            return Ok(v);
        }
        return self.fail("geçersiz değer");
    }

    fn value(inout self, depth: int) -> Result<Json, str> {
        if depth > 500 {
            return self.fail("çok derin iç içe yapı");
        }
        self.ws();
        if self.i >= self.s.len() {
            return self.fail("beklenmeyen son");
        }
        let b = self.s.byte(self.i);
        if b == 123 {
            return self.object(depth);
        }
        if b == 91 {
            return self.array(depth);
        }
        if b == 34 {
            let s = self.string()?;
            return Ok(Str(s));
        }
        if b == 116 {
            return self.lit("true", Bool(true));
        }
        if b == 102 {
            return self.lit("false", Bool(false));
        }
        if b == 110 {
            return self.lit("null", Null);
        }
        if b == 45 || (b >= 48 && b <= 57) {
            return self.number();
        }
        return self.fail("beklenmeyen karakter");
    }

    fn number(inout self) -> Result<Json, str> {
        let start = self.i;
        while self.i < self.s.len() {
            let b = self.s.byte(self.i);
            // rakamlar, - + . e E
            if (b >= 48 && b <= 57) || b == 45 || b == 43 || b == 46 || b == 101 || b == 69 {
                self.i += 1;
            } else {
                break;
            }
        }
        match parse_float(self.s.substr(start, self.i)) {
            Some(n) => return Ok(Num(n)),
            None => return self.fail("geçersiz sayı"),
        }
    }

    fn hex4(inout self) -> Result<int, str> {
        if self.i + 4 > self.s.len() {
            return Err("JSON hatası (konum {self.i}): eksik \\u kaçışı");
        }
        var v = 0;
        for k in 0..4 {
            let b = self.s.byte(self.i + k);
            var d = -1;
            if b >= 48 && b <= 57 {
                d = b - 48;
            } else if b >= 97 && b <= 102 {
                d = b - 87;
            } else if b >= 65 && b <= 70 {
                d = b - 55;
            }
            if d < 0 {
                return Err("JSON hatası (konum {self.i}): geçersiz \\u kaçışı");
            }
            v = v * 16 + d;
        }
        self.i += 4;
        return Ok(v);
    }

    fn string(inout self) -> Result<str, str> {
        // açılış tırnağı
        self.i += 1;
        var out: [str] = [];
        var start = self.i;
        while self.i < self.s.len() {
            let b = self.s.byte(self.i);
            if b == 34 {
                out.push(self.s.substr(start, self.i));
                self.i += 1;
                return Ok(out.join(""));
            }
            if b < 32 {
                return Err("JSON hatası (konum {self.i}): metinde kontrol karakteri");
            }
            if b == 92 {
                out.push(self.s.substr(start, self.i));
                self.i += 1;
                if self.i >= self.s.len() {
                    break;
                }
                let e = self.s.byte(self.i);
                self.i += 1;
                if e == 34 {
                    out.push("\"");
                } else if e == 92 {
                    out.push("\\");
                } else if e == 47 {
                    out.push("/");
                } else if e == 98 {
                    out.push(chr(8));
                } else if e == 102 {
                    out.push(chr(12));
                } else if e == 110 {
                    out.push("\n");
                } else if e == 114 {
                    out.push("\r");
                } else if e == 116 {
                    out.push("\t");
                } else if e == 117 {
                    var c = self.hex4()?;
                    if c >= 55296 && c <= 56319 {
                        // UTF-16 vekil çifti
                        if self.s.substr(self.i, min(self.i + 2, self.s.len())) != "\\u" {
                            return Err("JSON hatası (konum {self.i}): eksik vekil çifti");
                        }
                        self.i += 2;
                        let lo = self.hex4()?;
                        if lo < 56320 || lo > 57343 {
                            return Err("JSON hatası (konum {self.i}): geçersiz vekil çifti");
                        }
                        c = 65536 + (c - 55296) * 1024 + (lo - 56320);
                    } else if c >= 56320 && c <= 57343 {
                        return Err("JSON hatası (konum {self.i}): geçersiz vekil çifti");
                    }
                    out.push(chr(c));
                } else {
                    return Err("JSON hatası (konum {self.i}): geçersiz kaçış dizisi");
                }
                start = self.i;
            } else {
                self.i += 1;
            }
        }
        return Err("JSON hatası: kapanmamış metin");
    }

    fn array(inout self, depth: int) -> Result<Json, str> {
        self.i += 1;
        var items: [Json] = [];
        self.ws();
        if self.i < self.s.len() && self.s.byte(self.i) == 93 {
            self.i += 1;
            return Ok(Arr(items));
        }
        while true {
            let v = self.value(depth + 1)?;
            items.push(v);
            self.ws();
            if self.i >= self.s.len() {
                return self.fail("']' eksik");
            }
            let b = self.s.byte(self.i);
            self.i += 1;
            if b == 93 {
                return Ok(Arr(items));
            }
            if b != 44 {
                self.i -= 1;
                return self.fail("',' ya da ']' bekleniyordu");
            }
        }
        return Ok(Arr(items));
    }

    fn object(inout self, depth: int) -> Result<Json, str> {
        self.i += 1;
        var fields: [JsonField] = [];
        self.ws();
        if self.i < self.s.len() && self.s.byte(self.i) == 125 {
            self.i += 1;
            return Ok(Obj(fields));
        }
        while true {
            self.ws();
            if self.i >= self.s.len() || self.s.byte(self.i) != 34 {
                return self.fail("anahtar (metin) bekleniyordu");
            }
            let key = self.string()?;
            self.ws();
            if self.i >= self.s.len() || self.s.byte(self.i) != 58 {
                return self.fail("':' bekleniyordu");
            }
            self.i += 1;
            let v = self.value(depth + 1)?;
            fields.push(JsonField { key: key, value: v });
            self.ws();
            if self.i >= self.s.len() {
                return self.fail("'}}' eksik");
            }
            let b = self.s.byte(self.i);
            self.i += 1;
            if b == 125 {
                return Ok(Obj(fields));
            }
            if b != 44 {
                self.i -= 1;
                return self.fail("',' ya da '}}' bekleniyordu");
            }
        }
        return Ok(Obj(fields));
    }
}

// JSON metnini ayrıştırır.
pub fn json_parse(text: str) -> Result<Json, str> {
    var p = __JsonParser { s: text, i: 0 };
    let v = p.value(0)?;
    p.ws();
    if p.i != text.len() {
        return Err("JSON hatası (konum {p.i}): değerden sonra fazla karakter");
    }
    return Ok(v);
}
