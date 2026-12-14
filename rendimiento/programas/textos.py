partes = []
for i in range(1000000):
    partes.append(f"n{i}")
s = ",".join(partes)
trozos = s.split(",")
largo = 0
for t in trozos:
    largo += len(t)
print(len(s), len(trozos), largo, "n999999" in s)
