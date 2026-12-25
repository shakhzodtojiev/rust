# 19.2. Refutability: pattern mos kelmay qolishi mumkinmi

Patternlar ikki xil bo'ladi: refutable va irrefutable. Berilishi mumkin bo'lgan har qanday qiymatga mos keladigan patternlar *irrefutable* deb ataladi. Bunga `let x = 5;` statementidagi `x` misol bo'ladi, chunki `x` har qanday narsaga mos keladi va shuning uchun mos kelmay qolishi mumkin emas. Biror qiymatga mos kelmay qolishi mumkin bo'lgan patternlar *refutable* deb ataladi. Bunga `if let Some(x) = a_value` ifodasidagi `Some(x)` misol bo'ladi, chunki `a_value` o'zgaruvchisidagi qiymat `Some` emas, `None` bo'lsa, `Some(x)` patterni mos kelmaydi.

Funksiya parametrlari, `let` statementlari va `for` sikllari faqat irrefutable patternlarni qabul qila oladi, chunki qiymatlar mos kelmasa, dastur hech qanday ma'noli ish qila olmaydi. `if let` va `while let` ifodalari va `let...else` statementi refutable va irrefutable patternlarni qabul qiladi, lekin kompilyator irrefutable patternlar haqida ogohlantiradi, chunki ta'rifiga ko'ra ular bo'lishi mumkin bo'lgan muvaffaqiyatsizlikni qayta ishlash uchun mo'ljallangan: shartli konstruksiyaning vazifasi muvaffaqiyat yoki muvaffaqiyatsizlikka qarab har xil ish bajarishdan iborat.

Umuman olganda, refutable va irrefutable patternlar orasidagi farq haqida qayg'urishingiz shart emas; biroq uni xato xabarida ko'rganingizda nima qilishni bilishingiz uchun refutability tushunchasi bilan tanish bo'lishingiz kerak. Bunday hollarda kodning mo'ljallangan xatti-harakatiga qarab, yo patternni, yoki pattern ishlatilayotgan konstruksiyani o'zgartirishingiz kerak bo'ladi.

Rust irrefutable pattern talab qiladigan joyda refutable patterndan foydalanishga harakat qilsak va aksincha, nima bo'lishiga misol ko'ramiz. 19-8-listingda `let` statementi ko'rsatilgan, lekin pattern sifatida `Some(x)` ni, ya'ni refutable patternni yozdik. Kutganingizdek, bu kod kompilyatsiya bo'lmaydi.

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let Some(x) = some_option_value;
```

*19-8-listing: `let` bilan refutable patterndan foydalanishga urinish*

`some_option_value` ning qiymati `None` bo'lsa, u `Some(x)` patterniga mos kelmasdi, demak, pattern refutable. Biroq `let` statementi faqat irrefutable patternni qabul qila oladi, chunki `None` qiymati bilan kod qila oladigan hech qanday to'g'ri ish yo'q. Kompilyatsiya vaqtida Rust irrefutable pattern kerak bo'lgan joyda refutable patterndan foydalanishga harakat qilganimizdan shikoyat qiladi:

```console
$ cargo run
   Compiling patterns v0.1.0 (file:///projects/patterns)
error[E0005]: refutable pattern in local binding
 --> src/main.rs:3:9
  |
3 |     let Some(x) = some_option_value;
  |         ^^^^^^^ pattern `None` not covered
  |
  = note: `let` bindings require an "irrefutable pattern", like a `struct` or an `enum` with only one variant
  = note: for more information, visit https://doc.rust-lang.org/book/ch19-02-refutability.html
  = note: the matched value is of type `Option<i32>`
help: you might want to use `let...else` to handle the variant that isn't matched
  |
3 |     let Some(x) = some_option_value else { todo!() };
  |                                     ++++++++++++++++

For more information about this error, try `rustc --explain E0005`.
error: could not compile `patterns` (bin "patterns") due to 1 previous error
```

`Some(x)` patterni bilan har bir yaroqli qiymatni qamrab olmaganimiz (va qamrab ola olmasligimiz!) uchun, Rust haqli ravishda kompilyator xatosini beradi.

Irrefutable pattern kerak bo'lgan joyda refutable patternimiz bo'lsa, buni patterndan foydalanadigan kodni o'zgartirib tuzata olamiz: `let` o'rniga `let...else` dan foydalanishimiz mumkin. Shunda pattern mos kelmasa, qiymatni jingalak qavslardagi kod qayta ishlaydi. 19-9-listingda 19-8-listingdagi kodni qanday tuzatish ko'rsatilgan.

```rust,ignore
    let Some(x) = some_option_value else {
        return;
    };
```

*19-9-listing: `let` o'rniga refutable patternlar bilan `let...else` va blokdan foydalanish*

Kodga chiqish yo'lini berdik! Bu kod mutlaqo yaroqli, lekin endi bu yerda irrefutable patterndan foydalansak, ogohlantirish olamiz. 19-10-listingda ko'rsatilganidek, `let...else` ga `x` kabi har doim mos keladigan pattern bersak, kompilyator ogohlantirish beradi.

```rust
    let x = 5 else {
        return;
    };
```

*19-10-listing: `let...else` bilan irrefutable patterndan foydalanishga urinish*

Rust `let...else` dan irrefutable pattern bilan foydalanish ma'nosizligidan shikoyat qiladi, chunki `else` ga hech qachon yetib borilmaydi:

```console
$ cargo run
   Compiling patterns v0.1.0 (file:///projects/patterns)
warning: unreachable `else` clause
 --> src/main.rs:2:15
  |
2 |     let x = 5 else {
  |     --------- ^^^^
  |     |
  |     assigning to binding pattern will always succeed
  |
  = note: this pattern always matches, so the else clause is unreachable
  = note: `#[warn(irrefutable_let_patterns)]` on by default

warning: `patterns` (bin "patterns") generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.39s
     Running `target/debug/patterns`
```

Shu sababli match tarmoqlari refutable patternlardan foydalanishi shart, faqat oxirgi tarmoq bundan mustasno, u qolgan hamma qiymatlarga irrefutable pattern bilan mos kelishi kerak. Rust bitta tarmoqli `match` da irrefutable patterndan foydalanishga ruxsat beradi, lekin bu sintaksis unchalik foydali emas va uni soddaroq `let` statementi bilan almashtirish mumkin.

Endi patternlardan qayerda foydalanishni va refutable va irrefutable patternlar orasidagi farqni bilasiz, shuning uchun patternlar yaratish uchun foydalana oladigan hamma sintaksisni ko'rib chiqamiz.

---

[← 19.1. Pattern ishlatish mumkin bo'lgan barcha joylar](ch19-01-all-the-places-for-patterns.md) | [Mundarija](README.md) | [19.3. Pattern sintaksisi →](ch19-03-pattern-syntax.md)
