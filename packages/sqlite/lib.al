// sqlite: alang için SQLite veritabanı paketi.
//
//     alang add sqlite --git https://github.com/ahmetozcan9211/alang --dir packages/sqlite
//
//     import "sqlite";
//
//     let db = Db::open("veri.db").unwrap();
//     db.exec("CREATE TABLE IF NOT EXISTS kisi (ad TEXT, yas INTEGER)").unwrap();
//     db.execute("INSERT INTO kisi VALUES (?, ?)", [Text("Ada"), Int(36)]).unwrap();
//     for r in db.query("SELECT ad, yas FROM kisi", []).unwrap() {
//         print("{r.get_str("ad").unwrap()} {r.get_int("yas").unwrap()}");
//     }
//
// SQLite (https://sqlite.org, kamu malı) paketle birlikte gelir; ilk kullanımda
// bir kez derlenip önbelleğe alınır.

extern include "std/handles.c";
extern include "glue.c";
extern object "sqlite3.c" "-DSQLITE_THREADSAFE=2 -DSQLITE_OMIT_LOAD_EXTENSION -DSQLITE_DQS=0 -DSQLITE_DEFAULT_FOREIGN_KEYS=1";
extern lib "unix:pthread";

extern fn al_sqlite_open(path: str) -> Result<int, str>;
extern fn al_sqlite_close(db: int);
extern fn al_sqlite_exec(db: int, sql: str) -> Result<int, str>;
extern fn al_sqlite_prepare(db: int, sql: str) -> Result<int, str>;
extern fn al_sqlite_bind_null(st: int, i: int) -> Result<int, str>;
extern fn al_sqlite_bind_int(st: int, i: int, v: int) -> Result<int, str>;
extern fn al_sqlite_bind_float(st: int, i: int, v: float) -> Result<int, str>;
extern fn al_sqlite_bind_text(st: int, i: int, v: str) -> Result<int, str>;
extern fn al_sqlite_bind_blob(st: int, i: int, v: str) -> Result<int, str>;
extern fn al_sqlite_step(st: int) -> Result<bool, str>;
extern fn al_sqlite_columns(st: int) -> int;
extern fn al_sqlite_column_name(st: int, i: int) -> str;
extern fn al_sqlite_column_type(st: int, i: int) -> int;
extern fn al_sqlite_column_int(st: int, i: int) -> int;
extern fn al_sqlite_column_float(st: int, i: int) -> float;
extern fn al_sqlite_column_text(st: int, i: int) -> str;
extern fn al_sqlite_finalize(st: int);
extern fn al_sqlite_changes(db: int) -> int;
extern fn al_sqlite_last_id(db: int) -> int;

// Bir hücrenin değeri.
pub enum SqlValue {
    Null,
    Int(int),
    Float(float),
    Text(str),
    Blob(str),
}

impl SqlValue {
    pub fn is_null(self) -> bool {
        match self {
            Null => return true,
            _ => return false,
        }
    }

    pub fn as_int(self) -> Option<int> {
        match self {
            Int(n) => return Some(n),
            _ => return None,
        }
    }

    // INTEGER sütunlar da float olarak okunabilir.
    pub fn as_float(self) -> Option<float> {
        match self {
            Float(f) => return Some(f),
            Int(n) => return Some(to_float(n)),
            _ => return None,
        }
    }

    pub fn as_str(self) -> Option<str> {
        match self {
            Text(s) => return Some(s),
            Blob(s) => return Some(s),
            _ => return None,
        }
    }
}

impl Show for SqlValue {
    fn show(self) -> str {
        match self {
            Null => return "NULL",
            Int(n) => return to_str(n),
            Float(f) => return to_str(f),
            Text(s) => return s,
            Blob(s) => return "<{s.len()} bayt>",
        }
    }
}

// Sorgu sonucundaki bir satır.
pub struct Row {
    columns: [str],
    values: [SqlValue],
}

impl Row {
    // Sütunun değeri; böyle bir sütun yoksa None.
    pub fn get(self, column: str) -> Option<SqlValue> {
        match self.columns.index_of(column) {
            Some(i) => return Some(self.values[i]),
            None => return None,
        }
    }

    pub fn get_int(self, column: str) -> Option<int> {
        match self.get(column) {
            Some(v) => return v.as_int(),
            None => return None,
        }
    }

    pub fn get_float(self, column: str) -> Option<float> {
        match self.get(column) {
            Some(v) => return v.as_float(),
            None => return None,
        }
    }

    pub fn get_str(self, column: str) -> Option<str> {
        match self.get(column) {
            Some(v) => return v.as_str(),
            None => return None,
        }
    }

    // i. sütunun değeri.
    pub fn at(self, i: int) -> SqlValue {
        return self.values[i];
    }

    pub fn len(self) -> int {
        return self.values.len();
    }
}

impl Show for Row {
    fn show(self) -> str {
        var parts: [str] = [];
        for i in 0..self.columns.len() {
            parts.push("{self.columns[i]}: {self.values[i]}");
        }
        return "{{" + parts.join(", ") + "}}";
    }
}

pub struct Db {
    handle: int,
}

fn __sqlite_bind(st: int, params: [SqlValue]) -> Result<int, str> {
    for i in 0..params.len() {
        let k = i + 1;
        match params[i] {
            Null => al_sqlite_bind_null(st, k)?,
            Int(n) => al_sqlite_bind_int(st, k, n)?,
            Float(f) => al_sqlite_bind_float(st, k, f)?,
            Text(s) => al_sqlite_bind_text(st, k, s)?,
            Blob(s) => al_sqlite_bind_blob(st, k, s)?,
        }
    }
    return Ok(0);
}

fn __sqlite_rows(st: int) -> Result<[Row], str> {
    var cols: [str] = [];
    let n = al_sqlite_columns(st);
    for i in 0..n {
        cols.push(al_sqlite_column_name(st, i));
    }
    var rows: [Row] = [];
    while al_sqlite_step(st)? {
        var vals: [SqlValue] = [];
        for i in 0..n {
            let t = al_sqlite_column_type(st, i);
            if t == 1 {
                vals.push(Int(al_sqlite_column_int(st, i)));
            } else if t == 2 {
                vals.push(Float(al_sqlite_column_float(st, i)));
            } else if t == 3 {
                vals.push(Text(al_sqlite_column_text(st, i)));
            } else if t == 4 {
                vals.push(Blob(al_sqlite_column_text(st, i)));
            } else {
                vals.push(SqlValue::Null);
            }
        }
        rows.push(Row { columns: cols, values: vals });
    }
    return Ok(rows);
}

impl Db {
    // Veritabanı dosyasını açar (yoksa oluşturur).
    pub fn open(path: str) -> Result<Db, str> {
        let h = al_sqlite_open(path)?;
        return Ok(Db { handle: h });
    }

    // Bellekte, program bitince kaybolan bir veritabanı.
    pub fn memory() -> Result<Db, str> {
        return Db::open(":memory:");
    }

    // Parametresiz SQL çalıştırır (';' ile ayrılmış birden fazla deyim olabilir);
    // değişen satır sayısını döndürür.
    pub fn exec(self, sql: str) -> Result<int, str> {
        return al_sqlite_exec(self.handle, sql);
    }

    // Tek bir deyimi '?' parametreleriyle çalıştırır; değişen satır sayısını döndürür.
    pub fn execute(self, sql: str, params: [SqlValue]) -> Result<int, str> {
        let st = al_sqlite_prepare(self.handle, sql)?;
        let r = __sqlite_bind(st, params);
        match r {
            Ok(_) => {}
            Err(e) => {
                al_sqlite_finalize(st);
                return Err(e);
            }
        }
        while true {
            match al_sqlite_step(st) {
                Ok(more) => {
                    if !more {
                        break;
                    }
                }
                Err(e) => {
                    al_sqlite_finalize(st);
                    return Err(e);
                }
            }
        }
        al_sqlite_finalize(st);
        return Ok(al_sqlite_changes(self.handle));
    }

    // Sorgunun tüm satırları.
    pub fn query(self, sql: str, params: [SqlValue]) -> Result<[Row], str> {
        let st = al_sqlite_prepare(self.handle, sql)?;
        let b = __sqlite_bind(st, params);
        match b {
            Ok(_) => {}
            Err(e) => {
                al_sqlite_finalize(st);
                return Err(e);
            }
        }
        let rows = __sqlite_rows(st);
        al_sqlite_finalize(st);
        return rows;
    }

    // İlk satır (yoksa None).
    pub fn query_one(self, sql: str, params: [SqlValue]) -> Result<Option<Row>, str> {
        let rows = self.query(sql, params)?;
        if rows.len() == 0 {
            return Ok(None);
        }
        return Ok(Some(rows[0]));
    }

    // Son INSERT'in rowid'si.
    pub fn last_insert_id(self) -> int {
        return al_sqlite_last_id(self.handle);
    }

    pub fn close(self) {
        al_sqlite_close(self.handle);
    }
}
