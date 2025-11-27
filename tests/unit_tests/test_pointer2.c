// Test all possible forms of subtraction: ANDrr, ANDrm, ANDri
int main() {
    int x = 3, y = 2;
    int *p = &x;

    *p = x * y;
    p = &y;
    *p = x * 3;
    p = &x;

    return *p;
}
