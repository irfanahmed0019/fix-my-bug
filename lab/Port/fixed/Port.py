waiting = 35
arrivals = 0
shipped = 0
peak = 0
busy = 0
queueDays = 0
closed = 0
unused = 0

for day in range(1, 28 + 1):
    incoming = 11 + (7 * day) % 20
    arrivals = arrivals + incoming
    waiting = waiting + incoming
    capacity = 18
    if day % 4 == 0:
        capacity = capacity + 6
    if day % 7 == 0:
        capacity = 0
        closed = closed + 1
    moved = capacity
    if waiting < capacity:
        moved = waiting
    shipped = shipped + moved
    waiting = waiting - moved
    unused = unused + capacity - moved
    if waiting > peak:
        peak = waiting
    if waiting > 50:
        busy = busy + 1
    queueDays = queueDays + waiting

print("Arrivals:", arrivals)
print("Shipped:", shipped)
print("Closing queue:", waiting)
print("Peak queue:", peak)
print("Busy days:", busy)
print("Closed days:", closed)
print("Unused slots:", unused)
print("Container days:", queueDays)
