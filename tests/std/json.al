import "std/json";

fn main() {
    let v = json_parse("{{\"ad\": \"Ada\", \"yas\": 36, \"diller\": [\"tr\", \"en\"], \"aktif\": true, \"not\": null, \"oran\": 0.25}}").unwrap();
    print(v.get("ad").unwrap().as_str().unwrap());
    print(v.get("yas").unwrap().as_int().unwrap() + 1);
    print(v.get("diller").unwrap().len());
    print(v.get("diller").unwrap().at(1).unwrap());
    print(v.get("aktif").unwrap().as_bool().unwrap());
    print(v.get("not").unwrap().is_null());
    print(v.get("oran").unwrap().as_float().unwrap());
    print(v.get("yok").is_none());
    print(v.keys());
    print(v);
    let w = json_object().with("a", Num(1.0)).with("b", json_array().push(Str("x\"y\n")).push(Json::Null)).with("a", Num(2.5));
    print(w);
    print(w.pretty());
    print(json_parse("\"\\u00e7\\ud83d\\ude00\\t\"").unwrap().as_str().unwrap());
    print(json_parse("[1, 2,]").unwrap_err());
    print(json_parse("{{\"a\" 1}}").unwrap_err());
    print(json_parse("[1] x").unwrap_err());
    print(json_parse("-1.5e3").unwrap());
    print(json_quote("tab\tve\\"));
}
