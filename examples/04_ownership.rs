//! Ownership: borrowing, slices, cloning and moving (chapter 4 of the Rust book).
//!
//! Think of a paper letter. You can let a friend read it or sign it and get it back.
//! Once you send it, you don't have it any more.
//!
//! Run it: `cargo run --example 04_ownership`

/// Borrows the letter with `&`: can read it, but not change it.
fn count_words(letter: &str) -> usize {
    letter.split_whitespace().count()
}

/// Returns the first word as a slice: a view into `letter`, not a copy.
fn first_word(letter: &str) -> &str {
    letter.split_whitespace().next().unwrap_or("") // "" if there are no words
}

/// Borrows the letter with `&mut`: changes the caller's own `String`.
fn sign(letter: &mut String, name: &str) {
    letter.push_str(" - ");
    letter.push_str(name);
}

/// Takes the letter itself, without `&`: the caller can't use it after this call.
fn send(letter: String) -> String {
    format!("Yuborildi: {letter}")
}

fn main() {
    let mut letter = String::from("Salom do'stim");

    // Borrowing: `letter` is still ours after the call.
    println!("So'zlar soni: {}", count_words(&letter));

    // `word` points into `letter`, so `letter` can't change while `word` is in use.
    let word = first_word(&letter);
    // sign(&mut letter, "Ali"); // error[E0502]: cannot borrow `letter` as mutable
    println!("Birinchi so'z: {word}");

    sign(&mut letter, "Ali");
    println!("Imzolangan xat: {letter}");

    // `clone` makes a second letter with its own text.
    let copy = letter.clone();

    // Moving: the letter now belongs to `send`.
    println!("{}", send(letter));
    // println!("{letter}"); // error[E0382]: borrow of moved value: `letter`
    println!("Menda qolgan nusxa: {copy}");
}

#[cfg(test)]
mod tests {
    use super::{count_words, first_word, send, sign};

    #[test]
    fn counts_words_and_ignores_extra_spaces() {
        assert_eq!(count_words(" Salom  aziz do'stim "), 3);
        assert_eq!(count_words(""), 0);
    }

    #[test]
    fn finds_first_word() {
        assert_eq!(first_word("Salom do'stim"), "Salom");
        assert_eq!(first_word("  Salom"), "Salom");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn signs_the_callers_own_letter() {
        let mut letter = String::from("Salom");
        sign(&mut letter, "Ali");
        assert_eq!(letter, "Salom - Ali");
    }

    #[test]
    fn sends_the_whole_letter() {
        assert_eq!(send(String::from("Salom")), "Yuborildi: Salom");
    }
}
