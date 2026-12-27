public class Demo {
    public static void main(String[] args) {
        int product = 1;
        for (int i = 1; i <= 6; i++) {
            product *= i;
            System.out.println(i + "! = " + product);
        }
    }
}
