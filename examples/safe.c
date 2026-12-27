#include <stdio.h>
#include <stdlib.h>
int main(void)
{
    int *scores = calloc(2, sizeof(int));
    scores[0] = 35;
    scores[1] = 45;
    int *marks = scores;
    {
        const int *first = marks;
        const int *second = marks;
        printf("Before: %d\n", first[0] + second[1]);
    }
    {
        int *edit = &*marks;
        edit[0] = edit[0] + 10;
    }
    printf("After: %d\n", marks[0] + marks[1]);
    return 0;
}
