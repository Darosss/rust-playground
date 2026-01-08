use std::{
    fs::File,
    io::{BufRead, BufReader, Write},
};

const MIN_VAL: i32 = 33;
const MAX_VAL: i32 = 126;

fn read_file(path: &str) -> BufReader<File> {
    let file = File::open(path).expect("Unable to open file");
    let reader = BufReader::new(file);
    reader
}

pub fn crypt_logic(path: &str, shift: i32, save_to_path: &str) {
    let reader = read_file(path);
    let mut new_file_text = String::new();
    for (_index, line) in reader.lines().enumerate() {
        let line = line.expect("Unable to read line");
        let mut new_line = String::new();

        for (line_index, letter) in line.chars().enumerate() {
            if !letter.is_whitespace() {
                let modified_shift = shift * (line_index as i32 + 1) * (_index as i32 + 1);
                println!(
                    "im on index: {}, shift is: {}, modified shift is: {}",
                    line_index, shift, modified_shift,
                );
                process_letter(letter, modified_shift, &mut new_line);
            } else {
                new_line.push_str(" ");
            }
        }
        new_file_text.push_str(&new_line);
        new_file_text.push_str("\n");
    }
    save_file(save_to_path, &new_file_text.as_bytes())
}

fn save_file(path: &str, value: &[u8]) {
    let mut new_file = File::create(path).expect("Unable to save file");

    let result = new_file.write_all(value);

    match result {
        Ok(r) => r,
        Err(e) => println!("error saving file: {e:?}, {}", { path }),
    }

    println!("New file! {} //", path)
}

fn get_character_by_char_code(val: i32) -> char {
    if val < 0 {
        println!("Negative lol");
        '?'
    } else {
        let result = char::from_u32(val as u32);
        match result {
            Some(c) => c,
            None => {
                println!("No middle initial provided.");
                '?'
            }
        }
    }
}
fn move_char(val: i32, shift: i32) -> i32 {
    let range = MAX_VAL - MIN_VAL + 1;
    let mut normalized = val - MIN_VAL;

    normalized = (normalized + shift) % range;

    if normalized < 0 {
        normalized += range;
    }

    normalized + MIN_VAL
}
fn process_letter(letter: char, shift: i32, new_line: &mut String) {
    let letter_char_code = get_char_code(letter);
    let new_char_code = move_char(letter_char_code, shift);

    new_line.push(get_character_by_char_code(new_char_code));
}

fn get_char_code(character: char) -> i32 {
    let letter = character;
    let code_point = letter as i32;

    code_point
}
