//! Variables: `let`, `mut`, shadowing and constants (chapter 3 of the Rust book).
//!
//! Run it: `cargo run --example 03_variables`

/// A constant never changes, and its type is always written out.
const MINUTES_PER_HOUR: u32 = 60;

/// Adds up the minutes of three lessons.
///
/// An array's length is part of its type: `[u32; 3]` holds exactly three numbers.
fn total_minutes(lessons: [u32; 3]) -> u32 {
    let mut total = 0; // `mut`: this value changes in the loop
    for minutes in lessons {
        total += minutes;
    }
    total // no semicolon: the last expression is the return value
}

/// Splits minutes into full hours and the minutes left over.
fn split_minutes(total: u32) -> (u32, u32) {
    let hours = total / MINUTES_PER_HOUR;
    let minutes = total % MINUTES_PER_HOUR;
    (hours, minutes)
}

fn main() {
    let lessons = [45, 45, 40];
    println!("Darslar: {lessons:?} daqiqa");

    let total = total_minutes(lessons);
    println!("Jami: {total} daqiqa");
    // total = 0; // error[E0384]: cannot assign twice to immutable variable `total`

    // Shadowing: a second `let` creates a new variable with the same name.
    // It can even have another type: here a number becomes a tuple.
    let total = split_minutes(total);
    println!("Bu {} soat {} daqiqa", total.0, total.1);
}

#[cfg(test)]
mod tests {
    use super::{split_minutes, total_minutes};

    #[test]
    fn adds_up_every_lesson() {
        assert_eq!(total_minutes([45, 45, 40]), 130);
    }

    #[test]
    fn splits_minutes_into_hours_and_minutes() {
        assert_eq!(split_minutes(130), (2, 10));
        assert_eq!(split_minutes(45), (0, 45));
        assert_eq!(split_minutes(60), (1, 0));
    }
}
