#include <iostream>
int main() {
    int waiting = 35;
    int arrivals = 0;
    int shipped = 0;
    int peak = 0;
    int busy = 0;
    int queueDays = 0;
    int closed = 0;
    int unused = 0;

    for (int day = 1; day <= 28; day++) {
        int incoming = 11 + (7 * day) % 20;
        arrivals = arrivals + incoming;
        waiting = waiting + incoming;
        int capacity = 18;
        if (day % 4 == 0) {
            capacity = capacity + 6;
        }
        if (day % 7 == 0) {
            capacity = 0;
            closed = closed + 1;
        }
        int moved = capacity;
        if (waiting < capacity) {
            moved = waiting;
        }
        shipped = shipped + moved;
        waiting = waiting - moved;
        unused = unused + capacity - moved;
        if (waiting > peak) {
            peak = waiting;
        }
        if (waiting > 50) {
            busy = busy + 1;
        }
        queueDays = queueDays + waiting;
    }

    std::cout << "Arrivals: " << arrivals << "\n";
    std::cout << "Shipped: " << shipped << "\n";
    std::cout << "Closing queue: " << waiting << "\n";
    std::cout << "Peak queue: " << peak << "\n";
    std::cout << "Busy days: " << busy << "\n";
    std::cout << "Closed days: " << closed << "\n";
    std::cout << "Unused slots: " << unused << "\n";
    std::cout << "Container days: " << queueDays << "\n";
    return 0;
}
