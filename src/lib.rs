fn is_prime(n: u8) -> bool {
    if n < 2 {
        return false;
    }
    for i in 2..=((n as f64).sqrt() as u8) {
        if n % i == 0 {
            return false;
        }
    }
    true
}

pub fn encrypt(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
                let mut pos = c as u8 - base; 
                pos = (pos + 3) % 26;

                if is_prime(pos) {
                    pos = (pos + 26 - 2) % 26;
                    println!("Shit a prime");
                }

                (base + pos) as char
            } else {
                println!("Shit a composite");
                c
            }
        })
        .collect()
}

pub fn decrypt(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
                let mut pos = c as u8 - base; 
                for candidate in 0..26 {
                    let trial = (base + candidate) as char;
                    if encrypt(&trial.to_string()).chars().next().unwrap() == c {
                        return trial;
                    }
                }

                c // fallback
            } else {
                c
            }
        })
        .collect()
}
