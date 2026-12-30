pub trait Kaynak<T> {
    fn al(self) -> T;
    fn iki(self) -> [T] {
        return [self.al(), self.al()];
    }
}

pub struct Kutu<T> {
    pub v: T,
}

impl<T> Kaynak<T> for Kutu<T> {
    fn al(self) -> T {
        return self.v;
    }
}
