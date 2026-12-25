//! Structs: related data in one type, with its own methods (chapter 5 of the Rust book).
//!
//! Run it: `cargo run --example 05_structs`

/// A book and how far we have read in it.
#[derive(Debug)] // lets `{:?}` print the whole struct
struct Book {
    title: String,
    chapters: u32,
    finished: u32,
}

impl Book {
    /// Creates a book we haven't started yet. There is no `self`: call it as `Book::new(...)`.
    fn new(title: &str, chapters: u32) -> Self {
        Self {
            title: title.to_string(),
            chapters, // short for `chapters: chapters`
            finished: 0,
        }
    }

    /// Marks the next chapter as read. `&mut self`: this method changes the book.
    fn finish_chapter(&mut self) {
        // Without this check `finished` could grow past `chapters`.
        if self.finished < self.chapters {
            self.finished += 1;
        }
    }

    /// Returns how many chapters are still unread. `&self`: this method only reads the book.
    fn chapters_left(&self) -> u32 {
        self.chapters - self.finished
    }
}

fn main() {
    let mut book = Book::new("Rust dasturlash tili", 20);
    println!("Yangi kitob: {book:?}");

    for _ in 0..3 {
        book.finish_chapter();
    }
    println!(
        "{}: {} bobdan {} tasi o'qildi, {} tasi qoldi",
        book.title,
        book.chapters,
        book.finished,
        book.chapters_left()
    );
}

#[cfg(test)]
mod tests {
    use super::Book;

    #[test]
    fn new_book_has_every_chapter_left() {
        assert_eq!(Book::new("Rust", 20).chapters_left(), 20);
    }

    #[test]
    fn finishing_a_chapter_leaves_one_fewer() {
        let mut book = Book::new("Rust", 20);
        book.finish_chapter();
        assert_eq!(book.chapters_left(), 19);
    }

    #[test]
    fn finished_book_stays_finished() {
        let mut book = Book::new("Rust", 1);
        book.finish_chapter();
        book.finish_chapter();
        assert_eq!(book.chapters_left(), 0);
    }
}
