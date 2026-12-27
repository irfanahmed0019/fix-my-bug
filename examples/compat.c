#include <stdio.h>
#include <math.h>

double length(double *v)
{
    return sqrt(v[0]*v[0] + v[1]*v[1]);
}

int main(void)
{
    double vector[] = {3, 4};
    printf("%.1f\n", length(vector));
    return 0;
}
