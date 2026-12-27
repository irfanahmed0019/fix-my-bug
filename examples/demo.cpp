#include <iostream>
int main() {
    int product = 1;
    for (int i = 1; i <= 6; i++) {
        product *= i;
        std::cout << i << "! = " << product << '\n';
    }
}
