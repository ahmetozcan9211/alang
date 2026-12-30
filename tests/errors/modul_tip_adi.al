// beklenen: tip uyuşmazlığı: 'int' bekleniyordu, 'geo::Nokta' bulundu
import "moduller/geo.al" as geo;

fn main() {
    let x: int = geo::Nokta { x: geo::yardim() };
}
