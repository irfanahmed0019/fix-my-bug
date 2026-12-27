total = 0
highest = 0
lowest = 101
passed = 0
distinctions = 0
streak = 0
best = 0

for i in range(1, 30 + 1):
    mark = (i * 17 + 23) % 101
    total = total + mark
    if mark >= 40:
        passed = passed + 1
        streak = streak + 1
    if mark < 40:
        streak = 0
    if streak > best:
        best = streak
    if mark >= 75:
        distinctions = distinctions + 1
    if mark > highest:
        highest = mark
    if mark < lowest:
        lowest = mark

average = total // 30
above = 0
for i in range(1, 30 + 1):
    mark = (i * 17 + 23) % 101
    if mark > average:
        above = above + 1
failed = 30 - passed
print("Total:", total)
print("Average:", average)
print("Passed:", passed)
print("Failed:", failed)
print("Highest:", highest)
print("Lowest:", lowest)
print("Distinctions:", distinctions)
print("Above average:", above)
print("Longest streak:", best)
