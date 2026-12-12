//! A simple starter Rust program.

/// Returns a greeting for the given name (in Uzbek).
fn greet(name: &str) -> String {
    if name.trim().is_empty() {
        "Salom, dunyo!".to_string()
    } else {
        format!("Salom, {}!", name.trim())
    }
}

fn main() {
    // The first argument is used as the name: `cargo run -- Shakhzod`
    let name = std::env::args().nth(1).unwrap_or_default();
    println!("{}", greet(&name));
}

#[cfg(test)]
mod tests {
    use super::greet;

    #[test]
    fn greets_world_when_name_is_empty() {
        assert_eq!(greet(""), "Salom, dunyo!");
        assert_eq!(greet("   "), "Salom, dunyo!");
    }

    #[test]
    fn greets_given_name() {
        assert_eq!(greet("Shakhzod"), "Salom, Shakhzod!");
    }
}
