fn main() {
    let mut waiting = 35;
    let mut arrivals = 0;
    let mut shipped = 0;
    let mut peak = 0;
    let mut busy = 0;
    let mut queueDays = 0;
    let mut closed = 0;
    let mut unused = 0;

    for day in 1..=28 {
        let incoming = 11 + (7 * day) % 20;
        arrivals = arrivals + incoming;
        waiting = waiting + incoming;
        let mut capacity = 18;
        if day % 4 == 0 {
            capacity = capacity + 6;
        }
        if day % 7 == 0 {
            capacity = 0;
            closed = closed + 1;
        }
        let mut moved = capacity;
        if waiting < capacity {
            moved = waiting;
        }
        shipped = shipped + moved;
        waiting = waiting - moved;
        unused = unused + capacity - moved;
        if waiting > peak {
            peak = waiting;
        }
        if waiting > 50 {
            busy = busy + 1;
        }
        queueDays = queueDays + waiting;
    }

    println!("Arrivals: {}", arrivals);
    println!("Shipped: {}", shipped);
    println!("Closing queue: {}", waiting);
    println!("Peak queue: {}", peak);
    println!("Busy days: {}", busy);
    println!("Closed days: {}", closed);
    println!("Unused slots: {}", unused);
    println!("Container days: {}", queueDays);
}
