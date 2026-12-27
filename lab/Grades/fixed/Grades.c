#include <stdio.h>
int main(void) {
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
    printf("Total: %d\n", total);
    printf("Average: %d\n", average);
    printf("Passed: %d\n", passed);
    printf("Failed: %d\n", failed);
    printf("Highest: %d\n", highest);
    printf("Lowest: %d\n", lowest);
    printf("Distinctions: %d\n", distinctions);
    printf("Above average: %d\n", above);
    printf("Longest streak: %d\n", best);
    return 0;
}
