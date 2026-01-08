mod simple_encryption;
fn main() {
    let filename = "example.txt";
    let encrypted_filename = "encrypted.txt";
    let decrypted_filename = "decrypted.txt";

    simple_encryption::crypt_logic(filename, 5, encrypted_filename);
    simple_encryption::crypt_logic(encrypted_filename, -5, decrypted_filename);
}
/*
fn main() {
fn count_words(input: &str) -> HashMap<String, i32> {
    let mut map: HashMap<String, i32> = HashMap::new();

    for word in input.split_whitespace() {
        let upper_case_word = word.to_lowercase();
        let count = map.entry(upper_case_word).or_insert(0);
        *count += 1;
    }

    map
} */
