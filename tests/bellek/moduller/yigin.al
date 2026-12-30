struct Yigin<T> {
    xs: [T],
}

impl<T> Yigin<T> {
    fn bos() -> Yigin<T> {
        return Yigin { xs: [] };
    }
    fn it(self, x: T) -> Yigin<T> {
        var ys = self.xs;
        ys.push(x);
        return Yigin { xs: ys };
    }
}

impl<T: Show> Show for Yigin<T> {
    fn show(self) -> str {
        return "Yigin" + to_str(self.xs.map(fn(x: T) => x.show()));
    }
}

fn ilk<T>(y: Yigin<T>) -> Option<T> {
    if y.xs.len() == 0 {
        return None;
    }
    return Some(y.xs[0]);
}

trait Adli {
    fn ad(self) -> str;
}
