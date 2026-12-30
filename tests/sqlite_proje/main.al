import "sqlite";

fn kur() -> Db {
    let db = Db::memory().unwrap();
    db.exec("CREATE TABLE kisi (id INTEGER PRIMARY KEY, ad TEXT NOT NULL, yas INTEGER, boy REAL, veri BLOB)").unwrap();
    return db;
}

fn main() {
    let db = kur();
    print(db.execute("INSERT INTO kisi (ad, yas, boy) VALUES (?, ?, ?)", [Text("Ada"), Int(36), Float(1.65)]).unwrap());
    db.execute("INSERT INTO kisi (ad, yas, boy, veri) VALUES (?, ?, ?, ?)", [Text("Alan"), Int(41), Null, Blob("\0\x01")]).unwrap();
    print(db.last_insert_id());
    for r in db.query("SELECT * FROM kisi ORDER BY yas DESC", []).unwrap() {
        print(r);
    }
    let r = db.query_one("SELECT ad, yas FROM kisi WHERE yas > ?", [Int(40)]).unwrap().unwrap();
    print("{r.get_str("ad").unwrap()} {r.get_int("yas").unwrap()} {r.get("yok").is_none()}");
    print(db.query_one("SELECT 1 WHERE 0", []).unwrap().is_none());
    print(db.execute("INSERT INTO kisi (ad) VALUES (NULL)", []).unwrap_err());
    print(db.query("SELEC x", []).unwrap_err());
    print(db.execute("SELECT ?", [Int(1), Int(2)]).unwrap_err());
    print(db.execute("SELECT 1; SELECT 2", []).unwrap_err());
    print(db.exec("UPDATE kisi SET yas = yas + 1; UPDATE kisi SET yas = yas + 1").unwrap());
    let t = db.query("SELECT sum(yas) AS s, avg(boy) AS b, count(veri) AS v FROM kisi", []).unwrap();
    print(t[0]);
    print(Db::open("/yok/boyle/bir/klasor/x.db").unwrap_err());
    db.close();
    print(db.exec("SELECT 1").unwrap_err());
}

fn test_ekleme() {
    let db = kur();
    db.execute("INSERT INTO kisi (ad) VALUES (?)", [Text("x")]).unwrap();
    assert(db.query("SELECT * FROM kisi", []).unwrap().len() == 1);
}
