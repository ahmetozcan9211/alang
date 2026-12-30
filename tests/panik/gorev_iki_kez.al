fn main() {
    let t = spawn(fn() => 1);
    print(t.join());
    let u = t;
    print(u.join());
}
