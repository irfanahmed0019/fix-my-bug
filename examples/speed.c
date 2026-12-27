#include <stdio.h>
int main(void)
{
    int value = 17;
    for (int i = 0; i < 900000; i++)
    {
        value = (value * 31 + i) % 100003;
    }
    printf("%d\n", value);
    return 0;
}
