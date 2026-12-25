# D ilova: foydali dasturlash vositalari

Bu ilovada Rust loyihasi taqdim etadigan ba'zi foydali dasturlash vositalari haqida gaplashamiz. Avtomatik formatlash, ogohlantirishlarni tuzatishning tez usullari, linter va IDElar bilan integratsiyani ko'rib chiqamiz.

## `rustfmt` bilan avtomatik formatlash

`rustfmt` vositasi kodingizni hamjamiyat qabul qilgan kod uslubida qayta formatlaydi. Rustda yozganda qaysi uslubdan foydalanish haqidagi bahslarning oldini olish uchun ko'plab hamkorlikdagi loyihalar `rustfmt` dan foydalanadi: hamma o'z kodini shu vosita bilan formatlaydi.

Rust o'rnatilganda `rustfmt` standart holatda birga keladi, shuning uchun tizimingizda `rustfmt` va `cargo-fmt` dasturlari allaqachon bo'lishi kerak. Bu ikki buyruq `rustc` va `cargo` ga o'xshash: `rustfmt` nozikroq boshqarish imkonini beradi, `cargo-fmt` esa Cargodan foydalanadigan loyihaning kelishuvlarini tushunadi. Istalgan Cargo loyihasini formatlash uchun mana buni kiriting:

```console
$ cargo fmt
```

Bu buyruqni ishga tushirish joriy cratedagi hamma Rust kodini qayta formatlaydi. Bu kodning ma'nosini emas, faqat uslubini o'zgartirishi kerak. `rustfmt` haqida ko'proq ma'lumot uchun [uning hujjatlariga][rustfmt] qarang.

## Kodingizni `rustfix` bilan tuzating

`rustfix` vositasi Rust bilan birga o'rnatiladi va muammoni tuzatishning aniq, ehtimol aynan siz xohlagan yo'li bor kompilyator ogohlantirishlarini avtomatik tuzata oladi. Kompilyator ogohlantirishlarini avval ko'rgan bo'lsangiz kerak. Masalan, mana bu kodni ko'rib chiqing:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let mut x = 42;
    println!("{x}");
}
```

Bu yerda `x` o'zgaruvchisini o'zgaruvchan qilib aniqlayapmiz, lekin uni aslida hech qachon o'zgartirmaymiz. Rust bizni bu haqda ogohlantiradi:

```console
$ cargo build
   Compiling myprogram v0.1.0 (file:///projects/myprogram)
warning: variable does not need to be mutable
 --> src/main.rs:2:9
  |
2 |     let mut x = 0;
  |         ----^
  |         |
  |         help: remove this `mut`
  |
  = note: `#[warn(unused_mut)]` on by default
```

Ogohlantirish `mut` kalit so'zini olib tashlashni taklif qiladi. `cargo fix` buyrug'ini ishga tushirib, bu taklifni `rustfix` vositasi yordamida avtomatik qo'llashimiz mumkin:

```console
$ cargo fix
    Checking myprogram v0.1.0 (file:///projects/myprogram)
      Fixing src/main.rs (1 fix)
    Finished dev [unoptimized + debuginfo] target(s) in 0.59s
```

*src/main.rs* ga yana qarasak, `cargo fix` kodni o'zgartirganini ko'ramiz:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x = 42;
    println!("{x}");
}
```

`x` o'zgaruvchisi endi o'zgarmas va ogohlantirish boshqa paydo bo'lmaydi.

`cargo fix` buyrug'idan kodingizni bir Rust editionidan boshqasiga o'tkazish uchun ham foydalanishingiz mumkin. Editionlar [E ilovada][editions] ko'rib chiqilgan.

## Clippy bilan ko'proq lintlar

Clippy vositasi kodingizni tahlil qiladigan lintlar to'plami, u keng tarqalgan xatolarni topish va Rust kodingizni yaxshilashga yordam beradi. Clippy Rustning standart o'rnatmasi bilan birga keladi.

Istalgan Cargo loyihasida Clippy lintlarini ishga tushirish uchun mana buni kiriting:

```console
$ cargo clippy
```

Masalan, mana bu dastur kabi pi singari matematik konstantaning taqribiy qiymatidan foydalanadigan dastur yozdingiz deylik:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x = 3.1415;
    let r = 8.0;
    println!("the area of the circle is {}", x * r * r);
}
```

Bu loyihada `cargo clippy` ni ishga tushirish mana bu xatoga olib keladi:

```text
error: approximate value of `f{32, 64}::consts::PI` found
 --> src/main.rs:2:13
  |
2 |     let x = 3.1415;
  |             ^^^^^^
  |
  = note: `#[deny(clippy::approx_constant)]` on by default
  = help: consider using the constant directly
  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#approx_constant
```

Bu xato Rustda aniqroq `PI` konstantasi allaqachon aniqlanganini va o'rniga shu konstantadan foydalansangiz, dasturingiz to'g'riroq bo'lishini bildiradi. Keyin kodingizni `PI` konstantasidan foydalanadigan qilib o'zgartirasiz.

Mana bu kodga Clippy hech qanday xato yoki ogohlantirish bermaydi:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x = std::f64::consts::PI;
    let r = 8.0;
    println!("the area of the circle is {}", x * r * r);
}
```

Clippy haqida ko'proq ma'lumot uchun [uning hujjatlariga][clippy] qarang.

## `rust-analyzer` bilan IDE integratsiyasi

IDE integratsiyasi uchun Rust hamjamiyati [`rust-analyzer`][rust-analyzer] dan foydalanishni tavsiya qiladi. Bu vosita [Language Server Protocol][lsp] orqali ishlaydigan, kompilyatorga asoslangan utilitlar to'plami; bu protokol IDElar va dasturlash tillari bir-biri bilan muloqot qilishi uchun spetsifikatsiya. `rust-analyzer` dan har xil klientlar, masalan, [Visual Studio Code uchun Rust analyzer plagini][vscode] foydalanishi mumkin.

O'rnatish ko'rsatmalari uchun `rust-analyzer` loyihasining [bosh sahifasiga][rust-analyzer] kiring, keyin o'z IDEingizda til serveri (language server) qo'llab-quvvatlashini o'rnating. IDEingiz avtomatik to'ldirish, ta'rifga o'tish va xatolarni kod ichida ko'rsatish kabi imkoniyatlarga ega bo'ladi.

[rustfmt]: https://github.com/rust-lang/rustfmt
[editions]: appendix-05-editions.md
[clippy]: https://github.com/rust-lang/rust-clippy
[rust-analyzer]: https://rust-analyzer.github.io
[lsp]: http://langserver.org/
[vscode]: https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer

---

[← C ilova: derive qilinadigan traitlar](appendix-03-derivable-traits.md) | [Mundarija](README.md) | [E ilova: editionlar →](appendix-05-editions.md)
