fn spell_under_20(n: u64) -> String {
    match n {
        0 => String::new(),
        1 => "one".to_string(),
        2 => "two".to_string(),
        3 => "three".to_string(),
        4 => "four".to_string(),
        5 => "five".to_string(),
        6 => "six".to_string(),
        7 => "seven".to_string(),
        8 => "eight".to_string(),
        9 => "nine".to_string(),
        10 => "ten".to_string(),
        11 => "eleven".to_string(),
        12 => "twelve".to_string(),
        13 => "thirteen".to_string(),
        14 => "fourteen".to_string(),
        15 => "fifteen".to_string(),
        16 => "sixteen".to_string(),
        17 => "seventeen".to_string(),
        18 => "eighteen".to_string(),
        19 => "nineteen".to_string(),
        _ => String::new(),
    }
}

fn spell_under_100(n: u64) -> String {
    match n {
        0..=19 => spell_under_20(n),
        20..=29 => format!("twenty{}", if n % 10 != 0 { format!("-{}", spell_under_20(n % 10)) } else { String::new() }),
        30..=39 => format!("thirty{}", if n % 10 != 0 { format!("-{}", spell_under_20(n % 10)) } else { String::new() }),
        40..=49 => format!("forty{}", if n % 10 != 0 { format!("-{}", spell_under_20(n % 10)) } else { String::new() }),
        50..=59 => format!("fifty{}", if n % 10 != 0 { format!("-{}", spell_under_20(n % 10)) } else { String::new() }),
        60..=69 => format!("sixty{}", if n % 10 != 0 { format!("-{}", spell_under_20(n % 10)) } else { String::new() }),
        70..=79 => format!("seventy{}", if n % 10 != 0 { format!("-{}", spell_under_20(n % 10)) } else { String::new() }),
        80..=89 => format!("eighty{}", if n % 10 != 0 { format!("-{}", spell_under_20(n % 10)) } else { String::new() }),
        90..=99 => format!("ninety{}", if n % 10 != 0 { format!("-{}", spell_under_20(n % 10)) } else { String::new() }),
        _ => String::new(),
    }
}

fn spell_under_1000(n: u64) -> String {
    if n < 100 {
        return spell_under_100(n);
    }

    let hundreds = n / 100;
    let remainder = n % 100;

    if remainder == 0 {
        format!("{} hundred", spell_under_20(hundreds))
    } else {
        format!("{} hundred {}", spell_under_20(hundreds), spell_under_100(remainder))
    }
}

pub fn spell(n: u64) -> String {
    match n {
        0 => "zero".to_string(),
        1..=999 => spell_under_1000(n),
        1_000..=999_999 => {
            let thousands = n / 1000;
            let remainder = n % 1000;

            if remainder == 0 {
                format!("{} thousand", spell_under_1000(thousands))
            } else {
                format!("{} thousand {}", spell_under_1000(thousands), spell_under_1000(remainder))
            }
        }
        1_000_000 => "one million".to_string(),
        _ => String::new(),
    }
}