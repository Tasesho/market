//this only contain the structure of data

pub struct Product {
    name: String, 
    price: f64,
}
/*
the name and price var, are pretty simple, string only contain the name of the product, and price contain the code for the codebar so strange codes may appear.
Due to Rustlang every struct is private, so we must declare it as public using 'pub' at the very start of the struct.
*/

impl Product {
    pub fn new(name: String, price: f64) -> Product {
        Product { 
            name,
            price,
        }
    }

    pub fn view_price(&self) -> f64 {
        self.price
    }
    pub fn set_price(&mut self, new_price: f64) {
        self.price = new_price;
    }
}
