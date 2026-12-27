int main(void)
{
    const int *view;
    {
        int age = 20;
        view = &age;
    }
    return *view;
}
