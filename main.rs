use std::collections::HashMap;
use std::fmt;
use std::io::{self, Write};

const MANAGER_USERNAME: &str = "admin";
const MANAGER_PASSWORD: &str = "admin123"; // Demo only; replace with secure password hashing in production.

#[derive(Debug, Clone)]
struct Product {
    id: u32,
    name: String,
    description: String,
    price: f64,
    quantity: u32,
    unit_cost: f64,
}

#[derive(Debug, Clone)]
struct Sale {
    product_id: u32,
    product_name: String,
    quantity: u32,
    unit_sale_price: f64,
    total: f64,
    profit: f64,
}

#[derive(Debug, Clone)]
struct Purchase {
    product_id: u32,
    product_name: String,
    quantity: u32,
    unit_purchase_price: f64,
    total_cost: f64,
}

#[derive(Debug, PartialEq)]
enum StoreError {
    ProductNotFound,
    InvalidInput(String),
    OutOfStock { available: u32, requested: u32 },
    DuplicateProductId,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::ProductNotFound => write!(f, "Product not found."),
            StoreError::InvalidInput(message) => write!(f, "Invalid input: {message}"),
            StoreError::OutOfStock { available, requested } =>
                write!(f, "Not enough stock. Available: {available}, requested: {requested}."),
            StoreError::DuplicateProductId => write!(f, "A product with that ID already exists."),
        }
    }
}

struct Store {
    products: HashMap<u32, Product>,
    sales: Vec<Sale>,
    purchases: Vec<Purchase>,
    next_id: u32,
}

impl Store {
    fn new() -> Self {
        Self {
            products: HashMap::new(),
            sales: Vec::new(),
            purchases: Vec::new(),
            next_id: 1,
        }
    }

    fn add_product(
        &mut self, name: String, description: String, price: f64,
        quantity: u32, unit_cost: f64,
    ) -> Result<u32, StoreError> {
        validate_text(&name, "Product name")?;
        validate_money(price, "Selling price")?;
        validate_money(unit_cost, "Purchase cost")?;
        let id = self.next_id;
        self.next_id += 1;
        self.products.insert(id, Product {
            id, name, description, price, quantity, unit_cost,
        });
        Ok(id)
    }

    fn edit_product(
        &mut self, id: u32, name: String, description: String,
        price: f64, unit_cost: f64,
    ) -> Result<(), StoreError> {
        validate_text(&name, "Product name")?;
        validate_money(price, "Selling price")?;
        validate_money(unit_cost, "Purchase cost")?;
        let product = self.products.get_mut(&id).ok_or(StoreError::ProductNotFound)?;
        product.name = name;
        product.description = description;
        product.price = price;
        product.unit_cost = unit_cost;
        Ok(())
    }

    fn delete_product(&mut self, id: u32) -> Result<(), StoreError> {
        self.products.remove(&id).map(|_| ()).ok_or(StoreError::ProductNotFound)
    }

    fn record_sale(&mut self, id: u32, quantity: u32, sale_price: f64) -> Result<Sale, StoreError> {
        if quantity == 0 {
            return Err(StoreError::InvalidInput("Quantity must be greater than zero.".into()));
        }
        validate_money(sale_price, "Sale price")?;
        let product = self.products.get_mut(&id).ok_or(StoreError::ProductNotFound)?;
        if product.quantity < quantity {
            return Err(StoreError::OutOfStock { available: product.quantity, requested: quantity });
        }
        product.quantity -= quantity;
        let total = sale_price * quantity as f64;
        let profit = (sale_price - product.unit_cost) * quantity as f64;
        let sale = Sale {
            product_id: id,
            product_name: product.name.clone(),
            quantity,
            unit_sale_price: sale_price,
            total,
            profit,
        };
        self.sales.push(sale.clone());
        Ok(sale)
    }

    fn record_purchase(&mut self, id: u32, quantity: u32, purchase_price: f64) -> Result<Purchase, StoreError> {
        if quantity == 0 {
            return Err(StoreError::InvalidInput("Quantity must be greater than zero.".into()));
        }
        validate_money(purchase_price, "Purchase price")?;
        let product = self.products.get_mut(&id).ok_or(StoreError::ProductNotFound)?;
        let old_quantity = product.quantity;
        let new_quantity = old_quantity.checked_add(quantity)
            .ok_or_else(|| StoreError::InvalidInput("Stock quantity overflow.".into()))?;
        // Maintain a weighted-average unit cost for future profit calculations.
        let total_existing_cost = product.unit_cost * old_quantity as f64;
        let total_new_cost = purchase_price * quantity as f64;
        product.unit_cost = (total_existing_cost + total_new_cost) / new_quantity as f64;
        product.quantity = new_quantity;
        let purchase = Purchase {
            product_id: id,
            product_name: product.name.clone(),
            quantity,
            unit_purchase_price: purchase_price,
            total_cost: total_new_cost,
        };
        self.purchases.push(purchase.clone());
        Ok(purchase)
    }

    fn inventory_report(&self) {
        println!("\n================ INVENTORY ================");
        println!("{:<5} {:<18} {:>8} {:>10} {:>12}", "ID", "PRODUCT", "QTY", "PRICE", "UNIT COST");
        println!("{}", "-".repeat(58));
        if self.products.is_empty() { println!("No products in inventory."); }
        for p in self.products.values() {
            println!("{:<5} {:<18} {:>8} {:>10.2} {:>12.2}",
                p.id, truncate(&p.name, 18), p.quantity, p.price, p.unit_cost);
            if !p.description.is_empty() { println!("      Description: {}", p.description); }
        }
    }

    fn sales_report(&self) {
        println!("\n================ SALES HISTORY ================");
        if self.sales.is_empty() { println!("No sales recorded."); }
        for (i, s) in self.sales.iter().enumerate() {
            println!("{}. {} (ID {}): {} x {:.2} = {:.2} | Profit: {:.2}",
                i + 1, s.product_name, s.product_id, s.quantity,
                s.unit_sale_price, s.total, s.profit);
        }
        let total: f64 = self.sales.iter().map(|s| s.total).sum();
        let profit: f64 = self.sales.iter().map(|s| s.profit).sum();
        println!("TOTAL SALES: {:.2} | TOTAL PROFIT: {:.2}", total, profit);
    }

    fn purchases_report(&self) {
        println!("\n================ PURCHASE HISTORY ================");
        if self.purchases.is_empty() { println!("No purchases recorded."); }
        for (i, p) in self.purchases.iter().enumerate() {
            println!("{}. {} (ID {}): {} x {:.2} = {:.2}",
                i + 1, p.product_name, p.product_id, p.quantity,
                p.unit_purchase_price, p.total_cost);
        }
        let total: f64 = self.purchases.iter().map(|p| p.total_cost).sum();
        println!("TOTAL PURCHASE COST: {:.2}", total);
    }
}

fn validate_text(value: &str, label: &str) -> Result<(), StoreError> {
    if value.trim().is_empty() {
        Err(StoreError::InvalidInput(format!("{label} cannot be empty.")))
    } else {
        Ok(())
    }
}

fn validate_money(value: f64, label: &str) -> Result<(), StoreError> {
    if !value.is_finite() || value < 0.0 {
        Err(StoreError::InvalidInput(format!("{label} must be a valid non-negative number.")))
    } else {
        Ok(())
    }
}

fn truncate(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return String::new();
    }
    input.trim().to_string()
}

fn read_u32(prompt: &str) -> Option<u32> {
    read_line(prompt).parse::<u32>().ok()
}

fn read_f64(prompt: &str) -> Option<f64> {
    read_line(prompt).parse::<f64>().ok()
}

fn authenticate() -> bool {
    println!("========== RUSTY STORE MANAGER LOGIN ==========");
    for attempt in 1..=3 {
        let username = read_line("Username: ");
        let password = read_line("Password: ");
        if username == MANAGER_USERNAME && password == MANAGER_PASSWORD {
            println!("Login successful. Welcome, manager!");
            return true;
        }
        println!("Incorrect username or password. Attempts remaining: {}", 3 - attempt);
    }
    false
}

fn show_menu() {
    println!("\n========== RUSTY STORE INVENTORY ==========");
    println!("1. Add product");
    println!("2. Edit product");
    println!("3. Delete product");
    println!("4. Record sale");
    println!("5. Record purchase / restock");
    println!("6. View inventory report");
    println!("7. View sales report");
    println!("8. View purchase report");
    println!("0. Exit");
}

fn main() {
    if !authenticate() {
        println!("Access denied. Exiting.");
        return;
    }

    let mut store = Store::new();
    loop {
        show_menu();
        match read_line("Choose an option: ").as_str() {
            "1" => {
                let name = read_line("Product name: ");
                let description = read_line("Description: ");
                let price = match read_f64("Selling price: ") { Some(v) => v, None => { println!("Enter a valid number."); continue; } };
                let cost = match read_f64("Purchase/unit cost: ") { Some(v) => v, None => { println!("Enter a valid number."); continue; } };
                let quantity = match read_u32("Opening quantity: ") { Some(v) => v, None => { println!("Enter a whole number."); continue; } };
                match store.add_product(name, description, price, quantity, cost) {
                    Ok(id) => println!("Product added successfully. Product ID: {id}"),
                    Err(e) => println!("{e}"),
                }
            }
            "2" => {
                let id = match read_u32("Product ID: ") { Some(v) => v, None => { println!("Invalid ID."); continue; } };
                let name = read_line("New name: ");
                let description = read_line("New description: ");
                let price = match read_f64("New selling price: ") { Some(v) => v, None => { println!("Invalid price."); continue; } };
                let cost = match read_f64("New purchase/unit cost: ") { Some(v) => v, None => { println!("Invalid cost."); continue; } };
                match store.edit_product(id, name, description, price, cost) {
                    Ok(()) => println!("Product updated."),
                    Err(e) => println!("{e}"),
                }
            }
            "3" => {
                let id = match read_u32("Product ID to delete: ") { Some(v) => v, None => { println!("Invalid ID."); continue; } };
                match store.delete_product(id) { Ok(()) => println!("Product deleted."), Err(e) => println!("{e}") }
            }
            "4" => {
                let id = match read_u32("Product ID: ") { Some(v) => v, None => { println!("Invalid ID."); continue; } };
                let qty = match read_u32("Quantity sold: ") { Some(v) => v, None => { println!("Invalid quantity."); continue; } };
                let price = match read_f64("Sale price per unit: ") { Some(v) => v, None => { println!("Invalid price."); continue; } };
                match store.record_sale(id, qty, price) {
                    Ok(s) => println!("Sale recorded. Total: {:.2}; Profit: {:.2}", s.total, s.profit),
                    Err(e) => println!("Sale failed: {e}"),
                }
            }
            "5" => {
                let id = match read_u32("Product ID: ") { Some(v) => v, None => { println!("Invalid ID."); continue; } };
                let qty = match read_u32("Quantity purchased: ") { Some(v) => v, None => { println!("Invalid quantity."); continue; } };
                let price = match read_f64("Purchase price per unit: ") { Some(v) => v, None => { println!("Invalid price."); continue; } };
                match store.record_purchase(id, qty, price) {
                    Ok(p) => println!("Purchase recorded. Total cost: {:.2}", p.total_cost),
                    Err(e) => println!("Purchase failed: {e}"),
                }
            }
            "6" => store.inventory_report(),
            "7" => store.sales_report(),
            "8" => store.purchases_report(),
            "0" => { println!("Thank you for using Rusty Store. Goodbye!"); break; }
            _ => println!("Invalid menu option. Please choose again."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_store() -> Store {
        let mut store = Store::new();
        store.add_product("Notebook".into(), "A5 ruled notebook".into(), 50.0, 10, 30.0).unwrap();
        store
    }

    #[test]
    fn add_edit_and_delete_product() {
        let mut store = sample_store();
        assert_eq!(store.products.len(), 1);
        store.edit_product(1, "Large Notebook".into(), "A4".into(), 70.0, 40.0).unwrap();
        assert_eq!(store.products[&1].name, "Large Notebook");
        store.delete_product(1).unwrap();
        assert!(store.products.is_empty());
    }

    #[test]
    fn sale_updates_stock_and_calculates_profit() {
        let mut store = sample_store();
        let sale = store.record_sale(1, 2, 50.0).unwrap();
        assert_eq!(store.products[&1].quantity, 8);
        assert!((sale.total - 100.0).abs() < 0.001);
        assert!((sale.profit - 40.0).abs() < 0.001);
    }

    #[test]
    fn sale_rejects_out_of_stock_without_changing_inventory() {
        let mut store = sample_store();
        let result = store.record_sale(1, 11, 50.0);
        assert!(matches!(result, Err(StoreError::OutOfStock { .. })));
        assert_eq!(store.products[&1].quantity, 10);
    }

    #[test]
    fn purchase_increases_stock_and_records_cost() {
        let mut store = sample_store();
        let purchase = store.record_purchase(1, 5, 40.0).unwrap();
        assert_eq!(store.products[&1].quantity, 15);
        assert!((purchase.total_cost - 200.0).abs() < 0.001);
        assert!((store.products[&1].unit_cost - (100.0 + 200.0) / 15.0).abs() < 0.001);
    }

    #[test]
    fn rejects_invalid_prices_and_empty_names() {
        let mut store = Store::new();
        assert!(store.add_product(" ".into(), "desc".into(), 10.0, 1, 5.0).is_err());
        assert!(store.add_product("Pen".into(), "desc".into(), -1.0, 1, 0.5).is_err());
    }

    #[test]
    fn missing_product_returns_error() {
        let mut store = sample_store();
        assert_eq!(store.delete_product(999), Err(StoreError::ProductNotFound));
    }

    #[test]
    fn zero_quantity_sale_is_rejected() {
        let mut store = sample_store();
        assert!(store.record_sale(1, 0, 50.0).is_err());
    }
}
