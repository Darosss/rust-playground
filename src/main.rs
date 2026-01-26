mod inventory;
mod js_emulate;
mod simple_encryption;
use crate::inventory::Product;

fn main() {
    handle_encryption();
    handle_products();

    handle_js();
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

fn handle_js() {
    let mut some_js_bool = js_emulate::JSVar::var(true);

    println!("That some bool with true: {}", some_js_bool.get_value());

    let mut some_js_string = js_emulate::JSVar::var(String::from("Im some string, heh"));
    println!(
        "That some text with new_strign method: {}",
        some_js_string.get_value()
    );

    println!(
        "That some bool changed from true to false: {}",
        some_js_bool.set(false).get_value()
    );

    println!(
        "That some text with new_strign with changed text to something new : {}",
        some_js_string
            .set(String::from("something new"))
            .get_value()
    );

    println!(
        "hat some text changed to undefined : {}",
        some_js_string.clear().get_value()
    );

    let some_const_number = js_emulate::JSVar::constant(50.0);
    println!(
        "that some number as CONST : {}",
        some_const_number.get_value()
    );
    // some_const_number.set() or some_const_number.clear()  so doesnt exist on CONST
}
