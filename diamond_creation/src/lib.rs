pub fn get_diamond(c: char) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();

    let n = (c as u8 - b'A') as usize;

    for i in 0..=n * 2 {
        let letter_index = if i <= n {
            i
        } else {
            n * 2 - i
        };

        let letter = (b'A' + letter_index as u8) as char;

        let spaces = n - letter_index;

        let mut line = String::new();

        for _ in 0..spaces {
            line.push(' ');
        }

        line.push(letter);

        if letter != 'A' {
            let inner_spaces = letter_index * 2 - 1;

            for _ in 0..inner_spaces {
                line.push(' ');
            }

            line.push(letter);
        }

        for _ in 0..spaces {
            line.push(' ');
        }

        result.push(line);
    }

    result
}