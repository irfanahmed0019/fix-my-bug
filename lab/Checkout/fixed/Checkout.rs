fn main() {
    let mut units = 0;
    let mut gross = 0;
    let mut discounts = 0;
    let mut taxes = 0;
    let mut freight = 0;
    let mut revenue = 0;
    let mut offers = 0;
    let mut biggest = 0;

    for i in 1..=40 {
        let quantity = 1 + i % 6;
        let price = 80 + 15 * (i % 9);
        let subtotal = quantity * price;
        units = units + quantity;
        gross = gross + subtotal;
        let mut discount = 0;
        if subtotal >= 500 {
            discount = subtotal * 10 / 100;
            offers = offers + 1;
        }
        let net = subtotal - discount;
        let tax = net * 5 / 100;
        let mut shipping = 0;
        if net < 400 {
            shipping = 40;
        }
        let bill = net + tax + shipping;
        if bill > biggest {
            biggest = bill;
        }
        discounts = discounts + discount;
        taxes = taxes + tax;
        freight = freight + shipping;
        revenue = revenue + bill;
    }

    println!("Units: {}", units);
    println!("Gross: {}", gross);
    println!("Discount: {}", discounts);
    println!("Offers: {}", offers);
    println!("Tax: {}", taxes);
    println!("Shipping: {}", freight);
    println!("Revenue: {}", revenue);
    println!("Largest bill: {}", biggest);
}
