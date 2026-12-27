#include <stdlib.h>
int main(void)
{
    int *items = calloc(3, sizeof(int));
    items[2] = 20;
    return items[3];
}
