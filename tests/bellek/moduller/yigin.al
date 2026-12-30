pub struct Yigin<T> {
    pub xs: [T],
}

impl<T> Yigin<T> {
    pub fn bos() -> Yigin<T> {
        return Yigin { xs: [] };
    }
    pub fn it(self, x: T) -> Yigin<T> {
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

pub fn ilk<T>(y: Yigin<T>) -> Option<T> {
    if y.xs.len() == 0 {
        return None;
    }
    return Some(y.xs[0]);
}

pub trait Adli {
    fn ad(self) -> str;
}
