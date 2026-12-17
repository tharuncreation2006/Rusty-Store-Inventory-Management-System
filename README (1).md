# Rusty Store Inventory Management System

A menu-driven, text-based inventory application written in Rust using only the standard library.

## Features

- Manager login before accessing store data.
- Add, edit, and delete products.
- Record sales, reduce stock, and calculate transaction total and profit.
- Record purchases/restocking, increase stock, and calculate purchase cost.
- Inventory, sales, and purchase-history reports.
- Input validation and errors for missing products, invalid values, and insufficient stock.
- Seven unit tests covering core operations and error cases.

## Requirements

- Rust toolchain (install from [rustup.rs](https://rustup.rs/)).
- No third-party crates are required.

## Build and run

From the project directory:

```bash
cargo build
cargo run
```

Run the tests:

```bash
cargo test
```

## Demo manager login

- Username: `admin`
- Password: `admin123`

Change these demo credentials before using the application outside a classroom exercise.

## How to use

1. Log in with the demo manager credentials.
2. Choose a menu option by entering its number.
3. Add a product first. The application assigns its product ID automatically.
4. Use that ID to edit/delete the product, record a sale, or record a purchase.
5. Open the reports to review current inventory and transaction history.
6. Choose `0` to exit.

### Profit calculation

For each sale:

`Profit = (sale price per unit - current average unit purchase cost) × quantity sold`

When a purchase is recorded, the product's unit cost is updated using a weighted average. This gives a simple cost basis for later profit calculations.

## Security note

This is an educational, single-user console example. The demo username and password are hard-coded and compared as plain text, and data is kept in memory only (it is lost when the program exits). A real store system should use securely hashed passwords (for example Argon2 or bcrypt), persistent storage, role-based access control, audit logs, and appropriate backup and input-handling practices. Do not use the demo credentials for a real deployment.

## Project structure

```text
rusty_store_inventory/
├── Cargo.toml
├── README.md
└── src/
    └── main.rs
```

## Suggested GitHub steps

Create an empty GitHub repository, then run:

```bash
git init
git add .
git commit -m "Create Rusty Store inventory management system"
git branch -M main
git remote add origin https://github.com/YOUR_USERNAME/YOUR_REPOSITORY.git
git push -u origin main
```

Replace the remote URL with your own repository URL.
