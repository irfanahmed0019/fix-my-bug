public class Checkout {
    public static void main(String[] args) {
        int units = 0;
        int gross = 0;
        int discounts = 0;
        int taxes = 0;
        int freight = 0;
        int revenue = 0;
        int offers = 0;
        int biggest = 0;

        for (int i = 1; i <= 40; i++) {
            int quantity = 1 + i % 6;
            int price = 80 + 15 * (i % 9);
            int subtotal = quantity * price;
            units = units + quantity;
            gross = gross + subtotal;
            int discount = 0;
            if (subtotal >= 500) {
                discount = subtotal * 10 / 100;
                offers = offers + 1;
            }
            int net = subtotal - discount;
            int tax = net * 5 / 100;
            int shipping = 0;
            if (net < 400) {
                shipping = 40;
            }
            int bill = net + tax + shipping;
            if (bill > biggest) {
                biggest = bill;
            }
            discounts = discounts + discount;
            taxes = taxes + tax;
            freight = freight + shipping;
            revenue = revenue + bill;
        }

        System.out.println("Units: " + (units));
        System.out.println("Gross: " + (gross));
        System.out.println("Discount: " + (discounts));
        System.out.println("Offers: " + (offers));
        System.out.println("Tax: " + (taxes));
        System.out.println("Shipping: " + (freight));
        System.out.println("Revenue: " + (revenue));
        System.out.println("Largest bill: " + (biggest));
    }
}
