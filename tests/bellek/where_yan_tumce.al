struct Kutu<T> {
    v: T,
}

impl<T> Show for Kutu<T> where T: Show {
    fn show(self) -> str {
        return "Kutu({self.v.show()})";
    }
}

struct N {
    n: int,
}

impl Show for N {
    fn show(self) -> str {
        return "N{self.n}";
    }
}

fn en_buyuk<T>(xs: [T]) -> Option<T>
where
    T: Ord,
{
    return xs.max();
}

fn ikisi<A, B>(a: A, b: B) -> str where A: Show, B: Show {
    return a.show() + " " + b.show();
}

fn main() {
    let where = 3;
    print(where);
    print(en_buyuk([3, 8, 1]));
    print(Kutu { v: N { n: 1 } }.show());
    print(ikisi(N { n: 2 }, Kutu { v: N { n: 3 } }));
}
