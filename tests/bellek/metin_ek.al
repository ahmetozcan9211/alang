// Ek metin metotları.

fn main() {
    print("".is_empty());
    print("[{"  \t ab c  ".trim_start()}]");
    print("[{"  ab c \n ".trim_end()}]");
    print("a\nb\r\nc\n".lines());
    print("tek".lines());
    print("".lines());
    print("  bir  iki\tüç\n dört ".split_whitespace());
    print("a/b/c".rfind("/"));
    print("abc".rfind("x"));
    print("v1.2".strip_prefix("v"));
    print("v1.2".strip_prefix("x"));
    print("dosya.al".strip_suffix(".al"));
    print("ad=Ada=x".split_once("="));
    print("ad".split_once("="));
    print("banana".count("an"));
    print("aaa".count("aa"));
    print("ğüş".char_count());
    print("ğüş".len());
    if let Some((k, v)) = "renk: mavi".split_once(": ") {
        print("{k} -> {v}");
    }
}
