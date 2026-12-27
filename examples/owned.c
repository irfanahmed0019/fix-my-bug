#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    int *scores = calloc(3, sizeof(int));
    scores[0] = 60;
    scores[1] = 70;
    scores[2] = 80;
    int sum = 0;
    for (int i = 0; i < 3; i++) {
        sum = sum + scores[i];
    }
    printf("Average: %d\n", sum / 3);
    // FMB releases scores here, including on early return.
    return 0;
}
