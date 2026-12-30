# sqlite

alang için SQLite veritabanı paketi. / SQLite database package for alang.

SQLite 3.55.0 (public domain) pakete gömülüdür; ilk kullanımda bir kez derlenir (birkaç saniye), sonra önbellekten gelir.
*SQLite 3.55.0 (public domain) is bundled; it is compiled once on first use (a few seconds) and cached afterwards.*

## Kurulum / Installation

```sh
alang new uygulama && cd uygulama
alang add sqlite --git https://github.com/ahmetozcan9211/alang --dir packages/sqlite
```

## Kullanım / Usage

```text
import "sqlite";

fn main() {
    let db = Db::open("notlar.db").unwrap();     // ya da / or Db::memory()
    db.exec("CREATE TABLE IF NOT EXISTS kisi (ad TEXT NOT NULL, yas INTEGER)").unwrap();
    db.execute("INSERT INTO kisi VALUES (?, ?)", [Text("Ada"), Int(36)]).unwrap();
    print(db.last_insert_id());
    for r in db.query("SELECT ad, yas FROM kisi WHERE yas > ?", [Int(30)]).unwrap() {
        print("{r.get_str("ad").unwrap()}: {r.get_int("yas").unwrap()}");
    }
    db.close();
}
```

| API | |
|---|---|
| `Db::open(yol) -> Result<Db, str>`, `Db::memory()` | veritabanı aç / open a database |
| `exec(sql) -> Result<int, str>` | parametresiz SQL (birden fazla deyim olabilir) / SQL without parameters (may contain several statements) |
| `execute(sql, params: [SqlValue]) -> Result<int, str>` | `?` parametreli tek deyim; değişen satır sayısı / one statement with `?` parameters; number of changed rows |
| `query(sql, params) -> Result<[Row], str>` | satırlar / rows |
| `query_one(sql, params) -> Result<Option<Row>, str>` | ilk satır / the first row |
| `last_insert_id() -> int`, `close()` | |
| `enum SqlValue { Null, Int(int), Float(float), Text(str), Blob(str) }` | |
| `Row`: `get(sütun) -> Option<SqlValue>`, `get_int`, `get_float`, `get_str`, `at(i)`, `len()` | |

Değerleri her zaman `?` parametresi olarak verin; SQL metnine yapıştırmayın.
*Always pass values as `?` parameters; never paste them into the SQL text.*

Yabancı anahtarlar varsayılan olarak açıktır / Foreign keys are enabled by default. Derleme bayrakları / build flags: `SQLITE_THREADSAFE=2` (bir bağlantı aynı anda tek görevde kullanılmalı / use a connection from one task at a time), `SQLITE_OMIT_LOAD_EXTENSION`, `SQLITE_DQS=0`, `SQLITE_DEFAULT_FOREIGN_KEYS=1`.
