# rust

A starter project for learning and experimenting with Rust.

## Running

```bash
cargo run                 # Salom, dunyo!
cargo run -- Shakhzod     # Salom, Shakhzod!
cargo test                # run the tests
```

The program prints its greeting in Uzbek ("Salom" means "Hello").

## Examples

Each file in `examples/` goes with one chapter of the [Rust book in Uzbek](docs/rust-book-uz/README.md). The number in the file name is the chapter number.

| File | Topics |
|---|---|
| [`03_variables.rs`](examples/03_variables.rs) | `let`, `mut`, shadowing, constants |
| [`04_ownership.rs`](examples/04_ownership.rs) | borrowing, slices, `clone`, moving |
| [`05_structs.rs`](examples/05_structs.rs) | structs and their methods |
| [`06_enums.rs`](examples/06_enums.rs) | enums, `match`, `Option`, `if let` |
| [`09_error_handling.rs`](examples/09_error_handling.rs) | `Result`, `?`, your own error type |

```bash
cargo run --example 04_ownership     # run one example
cargo test --example 04_ownership    # run only its tests
```

Some lines are commented out because they don't compile, with the error next to them (`error[E0382]`). Uncomment one to see what the compiler says.

To add an example, create a file such as `examples/08_collections.rs` and list it in `Cargo.toml` like the others. Without that entry, `cargo test` doesn't run its tests.

## Requirements

Rust must be installed: https://rustup.rs

## Documentation

- *The Rust Programming Language* in Uzbek, all 21 chapters and the appendices: read it on the [website](https://shakhzodtojiev.github.io/rust/) or in [docs/rust-book-uz](docs/rust-book-uz/README.md)
- Rust learning resources in Uzbek: [docs/rust-uzbek-resources.md](docs/rust-uzbek-resources.md)
- File naming rules and best practices: [docs/file-naming.md](docs/file-naming.md)

## The book as a website

The book is online at https://shakhzodtojiev.github.io/rust/. [mdBook](https://github.com/rust-lang/mdBook) builds the website, with a search box, a dark theme and a button that runs the examples that work on their own. The settings are in [docs/book.toml](docs/book.toml). Every push to `main` that changes `docs/` [builds and publishes it again](.github/workflows/book.yml).

To see the website on your own computer:

```bash
cargo install mdbook
mdbook serve docs --open
```
