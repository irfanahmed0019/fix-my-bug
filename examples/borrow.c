int main(void)
{
    int score = 10;
    const int *view = &score;
    score = 20;
    return *view;
}
