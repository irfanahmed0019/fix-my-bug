#include <iostream>
int main() {
    int total = 0;
    int highest = 0;
    int lowest = 101;
    int passed = 0;
    int distinctions = 0;
    int streak = 0;
    int best = 0;

    for (int i = 1; i <= 30; i++) {
        int mark = (i * 17 + 23) % 101;
        total = total + mark;
        if (mark >= 40) {
            passed = passed + 1;
            streak = streak + 1;
        }
        if (mark < 40) {
            streak = 0;
        }
        if (streak > best) {
            best = streak;
        }
        if (mark >= 75) {
            distinctions = distinctions + 1;
        }
        if (mark > highest) {
            highest = mark;
        }
        if (mark < lowest) {
            lowest = mark;
        }
    }

    int average = total / 30;
    int above = 0;
    for (int i = 1; i <= 30; i++) {
        int mark = (i * 17 + 23) % 101;
        if (mark > average) {
            above = above + 1;
        }
    }
    int failed = 30 - passed;
    std::cout << "Total: " << total << "\n";
    std::cout << "Average: " << average << "\n";
    std::cout << "Passed: " << passed << "\n";
    std::cout << "Failed: " << failed << "\n";
    std::cout << "Highest: " << highest << "\n";
    std::cout << "Lowest: " << lowest << "\n";
    std::cout << "Distinctions: " << distinctions << "\n";
    std::cout << "Above average: " << above << "\n";
    std::cout << "Longest streak: " << best << "\n";
    return 0;
}
