fn main() {
    let c: Chan<int> = Chan::new();
    c.send(1);
    c.close();
    c.send(2);
}
