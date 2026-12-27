#include <stdio.h>
int main(void) {
    int product = 1;
    for (int i = 1; i <= 6; i++) {
        product = product * i;
        printf("%d! = %d\n", i, product);
    }
    return 0;
}
