# File naming rules and best practices

This document explains how to name files and folders in this repo: Markdown documents, special files and Rust code.

## Summary

| What | Style | Example |
|---|---|---|
| Markdown documents (`docs/`) | kebab-case (hyphens) | `rust-uzbek-resources.md` |
| Folders | kebab-case, lowercase | `docs/`, `getting-started/` |
| Special files (repo root) | UPPERCASE | `README.md`, `LICENSE` |
| Rust source files | snake_case (underscores) | `src/file_reader.rs` |
| Cargo package (crate) name | kebab-case or snake_case (no fixed rule) | `rust-starter` |
| Images and other files | kebab-case | `ownership-diagram.png` |

## 1. Markdown files: why hyphens (-)?

**Rule:** document files are lowercase, with words separated by hyphens.

```
docs/rust-uzbek-resources.md     ✅
docs/file-naming.md              ✅
docs/rust_uzbek_resources.md     ❌ underscores
docs/RustUzbekResources.md       ❌ CamelCase
docs/rust uzbek resources.md     ❌ spaces
```

Reasons:

1. **Easy to read in a URL.** On GitHub the file opens at `.../docs/rust-uzbek-resources.md`. Hyphens separate the words clearly.
2. **They don't disappear in links.** When a link is underlined, an underscore (`_`) hides inside the underline, while a hyphen stays visible.
3. **Search engines understand them.** According to Google's developer documentation style guide, search engines read hyphens as spaces between words, but usually don't recognize underscores.
4. **No clash with Markdown.** In Markdown, `_text_` means italics. When a file name is written in running text, underscores can sometimes break the formatting.
5. **It's what most projects do.** For example, Google's docs and the Rust book (`ch03-02-data-types.html`) use kebab-case file names.

## 2. General rules

- **Lowercase only.** macOS and Windows treat `Readme.md` and `readme.md` as the same file by default, while Linux treats them as two different files. Lowercase avoids these mistakes.
- **Only ASCII letters, digits, `-` and `.`.** Avoid spaces, accented letters and the apostrophes used in Uzbek (`o'`, `g'`): they turn into `%20`, `%27` and similar codes in URLs.
  - `o'rganish-rejasi.md` ❌ → `learning-plan.md` ✅
- **Short and meaningful.** The name should say what the file is about: `ownership-notes.md`, not `notes.md`.
- **Always use the `.md` extension.** `.markdown` also works, but `.md` is the common choice.
- **Prefix with numbers when order matters.** Use two digits so the order stays correct:

```
docs/
├── 01-installation.md
├── 02-first-program.md
├── 03-variables.md
└── 10-ownership.md
```

- **Use ISO dates for dated entries:** `2026-12-13-started-rust.md` (year-month-day). Names like this sort themselves in the right order.
- **One style per repo.** Whatever style you choose, use it everywhere.

## 3. Special files: UPPERCASE

Standard files in the repo root are written in capital letters. GitHub recognizes them automatically and shows them separately.

| File | Purpose |
|---|---|
| `README.md` | Main information about the project, the first page people see |
| `LICENSE` | The license (with no extension, or `LICENSE.md`) |
| `CHANGELOG.md` | List of changes in each version |
| `CONTRIBUTING.md` | How to contribute to the project |
| `CODE_OF_CONDUCT.md` | Community rules of behavior |
| `SECURITY.md` | How to report a security problem |

Underscores in these files (`CODE_OF_CONDUCT.md`) are normal, because these are the established names.

## 4. Rust files: snake_case

Rust has a different rule. Source files are named with **underscores**, because a file name becomes a module name, and Rust module names can't contain hyphens.

```
src/
├── main.rs
├── lib.rs
├── file_reader.rs     ✅  mod file_reader;
└── file-reader.rs     ❌  can't be declared as a module
```

Files in `examples/` are separate programs, not modules, so their names can start with a number: `04_ownership.rs` goes with chapter 4 of the Rust book.

Rust's other naming conventions (RFC 430):

| What | Style | Example |
|---|---|---|
| Modules, functions, variables | snake_case | `read_file`, `user_name` |
| Structs, enums, traits | UpperCamelCase | `FileReader`, `Color` |
| Constants, statics | SCREAMING_SNAKE_CASE | `MAX_SIZE` |
| Crate name (`Cargo.toml`) | kebab-case or snake_case | `rust-starter` |

The Rust API Guidelines set no fixed rule for crate names, and both styles are used. A hyphen in a crate name becomes an underscore in code automatically: `rust-starter` → `use rust_starter;`.

Don't add `-rs` or `-rust` to a crate name: as the guidelines put it, every crate is already Rust.

`cargo fmt` checks code formatting, and `cargo clippy` also catches naming mistakes.

## 5. Markdown writing best practices

- **One `#` heading.** Each file has one main heading; the rest are `##`, `###`.
- **Heading order.** Don't jump from `##` straight to `####`.
- **Language names on code blocks.** Write ` ```rust `, ` ```bash ` so the code is syntax-highlighted.
- **Relative links.** Link to files inside the repo like `[Resources](rust-uzbek-resources.md)`, not with a full URL. That way the link also works on other branches and forks.
- **Blank lines.** Leave one blank line before and after headings, lists and code blocks.
- **Long lines.** Starting each sentence on a new line makes `git diff` easier to read.
- **Images in their own folder.** `docs/images/` or `docs/assets/`, with kebab-case names.
- **A linter.** Tools such as `markdownlint` find mistakes in Markdown.

## 6. Layout of this repo

```
rust/
├── README.md                     # about the project
├── Cargo.toml                    # package settings
├── Cargo.lock
├── .gitignore
├── .github/
│   └── workflows/
│       └── book.yml              # publishes the book as a website
├── src/
│   └── main.rs                   # Rust code (snake_case)
├── examples/
│   ├── 03_variables.rs           # one example per book chapter (number + snake_case)
│   └── ...
└── docs/
    ├── book.toml                 # settings of the book's website (mdBook)
    ├── file-naming.md            # this document (kebab-case)
    ├── rust-book-uz/             # The Rust Programming Language in Uzbek (same file names as the original)
    ├── rust-uzbek-resources.md   # Rust learning resources in Uzbek
    └── theme/
        └── uz.js                 # Uzbek labels and search for the website
```

## Sources

- Google developer documentation style guide, file names: https://developers.google.com/style/filenames
- Rust naming conventions (API Guidelines): https://rust-lang.github.io/api-guidelines/naming.html
