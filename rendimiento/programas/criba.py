n = 20000000
es_primo = [True] * (n + 1)
es_primo[0] = False
es_primo[1] = False
i = 2
while i * i <= n:
    if es_primo[i]:
        j = i * i
        while j <= n:
            es_primo[j] = False
            j += i
    i += 1
cuenta = 0
for p in es_primo:
    if p:
        cuenta += 1
print(cuenta)
