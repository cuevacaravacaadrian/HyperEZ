function esPrimo(n) {
  if (n < 2) return false;
  for (let d = 2; d * d <= n; d++) {
    if (n % d === 0) return false;
  }
  return true;
}

const primos = Array.from({ length: 40 }, (_, i) => i + 1).filter(esPrimo);
console.log(`${primos.length} primos: [${primos.join(", ")}]`);
console.log(`suman ${primos.reduce((a, b) => a + b, 0)}`);
