fn main() {
    let mut total = 0;
    let mut highest = 0;
    let mut lowest = 101;
    let mut passed = 0;
    let mut distinctions = 0;
    let mut streak = 0;
    let mut best = 0;

    for i in 1..=30 {
        let mark = (i * 17 + 23) % 101;
        total = total + mark;
        if mark >= 40 {
            passed = passed + 1;
            streak = streak + 1;
        }
        if mark < 40 {
            streak = 0;
        }
        if streak > best {
            best = streak;
        }
        if mark >= 75 {
            distinctions = distinctions + 1;
        }
        if mark > highest {
            highest = mark;
        }
        if mark < lowest {
            lowest = mark;
        }
    }

    let average = total / 30;
    let mut above = 0;
    for i in 1..=30 {
        let mark = (i * 17 + 23) % 101;
        if mark > average {
            above = above + 1;
        }
    }
    let failed = 30 - passed;
    println!("Total: {}", total);
    println!("Average: {}", average);
    println!("Passed: {}", passed);
    println!("Failed: {}", failed);
    println!("Highest: {}", highest);
    println!("Lowest: {}", lowest);
    println!("Distinctions: {}", distinctions);
    println!("Above average: {}", above);
    println!("Longest streak: {}", best);
}
