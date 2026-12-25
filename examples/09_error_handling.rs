//! Error handling: `Result`, `?` and our own error type (chapter 9 of the Rust book).
//!
//! Run it: `cargo run --example 09_error_handling`

/// Everything that can go wrong with a payment.
#[derive(Debug, PartialEq)]
enum PaymentError {
    InvalidAmount,
    NotEnoughMoney { missing: u32 },
}

/// Reads an amount of money from text.
fn parse_amount(text: &str) -> Result<u32, PaymentError> {
    // `parse` returns a `Result` with a standard error. We turn that into our own.
    match text.trim().parse() {
        Ok(amount) => Ok(amount),
        Err(_) => Err(PaymentError::InvalidAmount),
    }
}

/// Pays `amount` from `balance` and returns the money that is left.
fn pay(balance: u32, amount: &str) -> Result<u32, PaymentError> {
    // `?` takes the value out of `Ok`. On `Err` it returns that error from `pay` at once.
    let amount = parse_amount(amount)?;

    if amount > balance {
        return Err(PaymentError::NotEnoughMoney {
            missing: amount - balance,
        });
    }
    Ok(balance - amount)
}

fn main() {
    let mut balance = 50_000;
    println!("Hisobda {balance} so'm bor");

    for amount in ["20000", "70000", "yigirma ming"] {
        // The program doesn't crash on an error: we decide what each one means.
        match pay(balance, amount) {
            Ok(left) => {
                balance = left;
                println!("{amount}: to'landi, {balance} so'm qoldi");
            }
            Err(PaymentError::InvalidAmount) => {
                println!("{amount}: summa noto'g'ri yozilgan");
            }
            Err(PaymentError::NotEnoughMoney { missing }) => {
                println!("{amount}: {missing} so'm yetmaydi");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PaymentError, pay};

    #[test]
    fn paying_lowers_the_balance() {
        assert_eq!(pay(50_000, "20000"), Ok(30_000));
    }

    #[test]
    fn whole_balance_can_be_paid() {
        assert_eq!(pay(50_000, "50000"), Ok(0));
    }

    #[test]
    fn ignores_spaces_around_the_amount() {
        assert_eq!(pay(50_000, " 20000 "), Ok(30_000));
    }

    #[test]
    fn reports_how_much_money_is_missing() {
        let error = PaymentError::NotEnoughMoney { missing: 20_000 };
        assert_eq!(pay(50_000, "70000"), Err(error));
    }

    #[test]
    fn rejects_text_that_is_not_an_amount() {
        assert_eq!(pay(50_000, "ming"), Err(PaymentError::InvalidAmount));
        assert_eq!(pay(50_000, "-5"), Err(PaymentError::InvalidAmount));
        assert_eq!(pay(50_000, ""), Err(PaymentError::InvalidAmount));
    }
}
