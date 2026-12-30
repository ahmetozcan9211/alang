fn main() {
    let c: Chan<str> = Chan::new();
    c.close();
    c.close();
}
