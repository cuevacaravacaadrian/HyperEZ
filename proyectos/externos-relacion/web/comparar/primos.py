def es_primo(n: int) -> bool:
    if n < 2:
        return False
    d = 2
    while d * d <= n:
        if n % d == 0:
            return False
        d += 1
    return True


primos = [n for n in range(1, 41) if es_primo(n)]
print(f"{len(primos)} primos: {primos}")
print(f"suman {sum(primos)}")
