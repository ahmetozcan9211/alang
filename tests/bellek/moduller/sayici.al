pub trait Kaynak<T> {
    fn al(self) -> [T];
}

pub trait Sayici<T>: Kaynak<T> {
    fn say(self) -> int {
        return self.al().len();
    }
}

pub struct Liste {
    pub xs: [int],
}

impl Kaynak<int> for Liste {
    fn al(self) -> [int] {
        return self.xs;
    }
}

impl Sayici<int> for Liste {}
