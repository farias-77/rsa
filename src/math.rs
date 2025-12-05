pub type Int = i128;

pub fn gcd(mut a: Int, mut b: Int) -> Int {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }

    a.abs()
}

pub fn egcd(a: Int, b: Int) -> (Int, Int, Int) {
    if b == 0 {
        return (a, 1, 0);
    }

    let (g, x1, y1) = egcd(b, a % b);

    let x = y1;
    let y = x1 - (a / b) * y1;

    (g, x, y)
}

pub fn mod_inv(a: Int, m: Int) -> Option<Int> {
    let (g, x, _y) = egcd(a, m);

    if g != 1 {
        return None;
    }

    let mut x_mod = x % m;
    if x_mod < 0 {
        x_mod += m;
    }

    Some(x_mod)
}

pub fn mod_pow(mut base: Int, mut exp: Int, modulus: Int) -> Int {
    assert!(modulus > 0, "modulus must be positive");
    assert!(exp >= 0, "exponent must be non-negative");

    base = base % modulus;
    if base < 0 {
        base += modulus;
    }

    let mut result: Int = 1 % modulus;

    while exp > 0 {
        if exp & 1 == 1 {
            result = (result * base) % modulus;
        }

        base = (base * base) % modulus;
        exp >>= 1;
    }

    result
}

pub fn is_prime(n: Int) -> bool {
    if n <= 1 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }

    let mut d: Int = 3;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 2;
    }

    true
}
