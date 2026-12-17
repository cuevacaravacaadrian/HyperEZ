fn es_primo(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

fn main() {
    let primos: Vec<i64> = (1..=40).filter(|&n| es_primo(n)).collect();
    println!("{} primos: {:?}", primos.len(), primos);
    println!("suman {}", primos.iter().sum::<i64>());
}
