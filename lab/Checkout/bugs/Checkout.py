units = 0
gross = 0
discounts = 0
taxes = 0
freight = 0
revenue = 0
offers = 0
biggest = 0

for i in range(1, 40):
    quantity = i % 6
    price = 80 + 15 * (i % 9)
    subtotal = quantity * price
    units = units + quantity
    gross = gross + subtotal
    discount = 0
    if subtotal >= 600:
        discount = subtotal // 100 * 10
        offers = offers + 1
    net = subtotal - discount
    tax = subtotal * 5 // 100
    shipping = 0
    if net > 400:
        shipping = 40
    bill = net + tax
    if bill > biggest:
        biggest = bill
    discounts = discounts + discount
    taxes = tax
    freight = freight + shipping
    revenue = revenue + bill

print("Units:", units)
print("Gross:", gross)
print("Discount:", discounts)
print("Offers:", offers)
print("Tax:", taxes)
print("Shipping:", freight)
print("Revenue:", revenue)
print("Largest bill:", biggest)
