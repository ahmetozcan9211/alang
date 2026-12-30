trait Kaynak<T> {
    fn al(self) -> [T];
}

trait Sayici<T>: Kaynak<T> {
    fn say(self) -> int {
        return self.al().len();
    }
}

struct Liste {
    xs: [int],
}

impl Kaynak<int> for Liste {
    fn al(self) -> [int] {
        return self.xs;
    }
}

impl Sayici<int> for Liste {}
