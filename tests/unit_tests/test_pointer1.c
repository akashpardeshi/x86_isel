// Testing ADDrr
int main() {
    int x = 1, y = 2, z = 0;
    int *px = &x;
    int *py = &y;
    int *pz = &z;

    *pz = *px + *py;

    return *pz;
}
