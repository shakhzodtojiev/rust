//! Enums: a value that is one of several variants (chapter 6 of the Rust book).
//!
//! Run it: `cargo run --example 06_enums`

/// A chat message. Each variant can hold its own kind of data, or none.
enum Message {
    Text(String),
    Photo { width: u32, height: u32 },
    Deleted,
}

impl Message {
    /// Describes the message in one line.
    fn describe(&self) -> String {
        // `match` must cover every variant. If one is missing: error[E0004].
        match self {
            Message::Text(text) => format!("Matn: {text}"),
            Message::Photo { width, height } => format!("Rasm: {width}x{height}"),
            Message::Deleted => String::from("O'chirilgan xabar"),
        }
    }

    /// Returns the text, if this is a text message.
    ///
    /// `Option` is an enum too: `Some(value)` or `None`. Rust uses it instead of `null`.
    fn text(&self) -> Option<&str> {
        match self {
            Message::Text(text) => Some(text),
            _ => None, // `_` matches everything else
        }
    }
}

fn main() {
    let messages = [
        Message::Text(String::from("Salom!")),
        Message::Photo {
            width: 800,
            height: 600,
        },
        Message::Deleted,
    ];

    for message in &messages {
        println!("{}", message.describe());

        // `if let` runs only when the pattern matches, so photos are skipped here.
        if let Some(text) = message.text() {
            println!("  {} ta belgi", text.chars().count());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Message;

    #[test]
    fn describes_every_kind_of_message() {
        let text = Message::Text(String::from("Salom!"));
        let photo = Message::Photo {
            width: 800,
            height: 600,
        };
        assert_eq!(text.describe(), "Matn: Salom!");
        assert_eq!(photo.describe(), "Rasm: 800x600");
        assert_eq!(Message::Deleted.describe(), "O'chirilgan xabar");
    }

    #[test]
    fn only_text_messages_have_text() {
        let text = Message::Text(String::from("Salom!"));
        assert_eq!(text.text(), Some("Salom!"));
        assert_eq!(Message::Deleted.text(), None);
    }
}
