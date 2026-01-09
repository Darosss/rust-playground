use crate::inventory::Product;

mod inventory;
mod simple_encryption;

fn main() {
    handle_encryption();
    handle_products();
}

fn handle_products() {
    let mut products: inventory::Products = inventory::Products::new();
    let new_product: inventory::Product = Product::new("Snack", 5.4, 32);
    products.add_product(&new_product);

    products.list_products();
    let total_value = products.get_total_value();
    println!("Total value: {}", total_value);
    products.sell_product("Snack", 3432);

    products.list_products();
    products.sell_product("Snack", 1);

    products.remove_product("Snack");
    products.list_products();
    let total_value = products.get_total_value();
    println!("Total value: {}", total_value);
}

fn handle_encryption() {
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
