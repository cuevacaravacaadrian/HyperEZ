import random

r = random.Random(1)
xs = []
for _ in range(2000000):
    xs.append(r.randint(0, 1000000000))
xs.sort()
ok = True
i = 1
while i < len(xs):
    if xs[i - 1] > xs[i]:
        ok = False
    i += 1
print(ok, xs[0] <= xs[1000000])
