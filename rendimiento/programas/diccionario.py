m = {}
n = 2000000
for i in range(n):
    m[i * 7919 % n] = i
total = 0
for i in range(n):
    total += m.get(i, 0)
print(len(m), total)
