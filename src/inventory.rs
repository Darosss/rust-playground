#[derive(Clone)]
pub struct Product {
    name: String,
    price: f32,
    quantity: u32,
}

impl Product {
    pub fn new(name: &str, price: f32, quantity: u32) -> Self {
        Self {
            name: String::from(name),
            price,
            quantity,
        }
    }
}

pub struct Products {
    items: Vec<Product>,
}

impl Products {
    pub fn new() -> Self {
        Products { items: Vec::new() }
    }

    pub fn get_total_value(&self) -> f32 {
        self.items
            .iter()
            .map(|item| item.price * (item.quantity as f32))
            .sum()
    }
    pub fn list_products(&self) {
        for product in &self.items {
            println!("{}, {}, {}", product.name, product.price, product.quantity)
        }
    }

    pub fn remove_product(&mut self, product_name: &str) {
        self.items.retain(|item| item.name != product_name);
    }
    pub fn sell_product(&mut self, product_name: &str, quantity: u32) {
        let found_product = self.items.iter_mut().find(|x| x.name == product_name);
        match found_product {
            Some(pr) => {
                if pr.quantity >= quantity {
                    pr.quantity -= quantity;
                    println!("You bought the: {} of {}", quantity, product_name)
                } else {
                    println!(
                        "Not enought item to buy, we have only {} in stack",
                        pr.quantity
                    )
                }
            }
            None => println!("No produt :P"),
        }
    }
    pub fn add_product(&mut self, product: &Product) {
        self.items.push(product.clone());
    }
}
