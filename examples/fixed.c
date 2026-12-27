#include <stdio.h>
int main(void)
{
    int total = 0;
    int passed = 0;
    int highest = 0;
    int lowest = 101;

    for (int i = 1; i <= 5; i++)
    {
        int mark = 20 + i * 10;
        total = total + mark;
        if (mark >= 40)
            passed++;
        if (mark > highest)
            highest = mark;
        if (mark < lowest)
            lowest = mark;
    }

    printf("Total: %d\n", total);
    printf("Average: %d\n", total / 5);
    printf("Passed: %d\n", passed);
    printf("Failed: %d\n", 5 - passed);
    printf("Highest: %d\n", highest);
    printf("Lowest: %d\n", lowest);
    return 0;
}
