# Rust in Uzbek: learning resources

Resources for learning the Rust programming language in Uzbek, as of December 2026.

## Where to start

The easiest starting point is *The Rust Programming Language* in Uzbek, which is part of this repo: read it on the [website](https://shakhzodtojiev.github.io/rust/) or in [rust-book-uz](rust-book-uz/README.md). It has all 21 chapters plus the appendices, written in Uzbek Latin script and translated from the English version of December 2026. Some technical terms (ownership, struct, trait, lifetime) are kept in English, and the front page of the book explains them.

There is also an older translation by the Uzbek Rust community. It has 20 chapters plus the appendices:

- Book: https://doc.rust-lang.uz/book/
- Table of contents: https://doc.rust-lang.uz/book/toc.html

## Community

- **Rust O'zbekiston** is the Uzbek community focused on Rust: https://rust-lang.uz
- The community is part of **Floss O'zbekiston**: https://floss.uz/work/rust-uzbekistan
- Floss O'zbekiston on Telegram: https://t.me/flossuzc
- Floss O'zbekiston on GitHub: https://github.com/floss-uz

## Projects on GitHub

- `rust-lang-uz/book`: source of the book translation. https://github.com/rust-lang-uz/book
- `rust-lang-uz/telegram`: a Telegram bot written in Rust for the community. https://github.com/rust-lang-uz/telegram
- `mirrrjr/rust-book-uz`: another, unofficial translation of the book. https://github.com/mirrrjr/rust-book-uz

## Articles (in Uzbek)

- **Rust — UzbekDevs Wiki** (for beginners): the language's history, ownership and the borrow checker, and where Rust is used. https://uzbekdevs.uz/wiki/rust
- **Rust bilan tizim dasturlash** ("Systems programming with Rust", more advanced): memory safety, ownership, unsafe code. Assumes you know C++ pointers. https://hamirturush.uz/2024-12-29-rust-tizim-dasturlash/

## Not found

- No Rust video course in Uzbek turned up.
- No separate Telegram group for the Rust community could be confirmed, only its bot.

## Suggested learning plan

1. Chapters 1–3 of the book: installation, your first program, common concepts.
2. Chapter 4 (ownership) is the most important part of Rust. Take your time with it.
3. Chapters 5–9: structs, enums, modules, collections, error handling.
4. After each chapter, write a small example in `examples/` and check it with `cargo test`. The [README](../README.md#examples) shows how to add one.
