#include <stdlib.h>
int main(void)
{
    int *age = malloc(sizeof(int));
    *age = 20;
    int *current = age;
    return *age;
}
