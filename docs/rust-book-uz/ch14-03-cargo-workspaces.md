# 14.3. Cargo workspacelari

12-bobda binary crate va kutubxona crate bor paket yaratdik. Loyihangiz rivojlangani sari kutubxona crate kattalashib boraverishi va siz paketingizni bir nechta kutubxona cratega yana bo'lishni xohlashingiz mumkin. Cargo birga ishlab chiqiladigan bir nechta bog'liq paketni boshqarishga yordam beradigan *workspacelar* deb ataladigan imkoniyatni taklif qiladi.

## Workspace yaratish

*Workspace* bitta *Cargo.lock* va natija papkasidan birgalikda foydalanadigan paketlar to'plami. Workspacedan foydalanib loyiha yaratamiz: workspace tuzilmasiga e'tibor qaratishimiz uchun juda oddiy koddan foydalanamiz. Workspaceni tuzishning bir nechta usuli bor, shuning uchun faqat bitta keng tarqalgan usulni ko'rsatamiz. Bitta binary va ikkita kutubxona bor workspace yaratamiz. Asosiy funksionallikni beradigan binary ikkala kutubxonaga bog'liq bo'ladi. Bir kutubxona `add_one` funksiyasini, ikkinchisi `add_two` funksiyasini beradi. Bu uchta crate bitta workspacening qismi bo'ladi. Workspace uchun yangi papka yaratishdan boshlaymiz:

```console
$ mkdir add
$ cd add
```

Keyin *add* papkasida butun workspaceni sozlaydigan *Cargo.toml* faylini yaratamiz. Bu faylda `[package]` bo'limi bo'lmaydi. Buning o'rniga u workspacega a'zolar qo'shish imkonini beradigan `[workspace]` bo'limi bilan boshlanadi. `resolver` qiymatini `"3"` ga o'rnatib, workspacemizda Cargo resolver algoritmining eng yangi va eng yaxshi versiyasidan foydalanishni ham ta'minlaymiz:

**Fayl nomi: Cargo.toml**

```toml
[workspace]
resolver = "3"
```

Keyin *add* papkasi ichida `cargo new` ni ishga tushirib, `adder` binary crateini yaratamiz:

```console
$ cargo new adder
     Created binary (application) `adder` package
      Adding `adder` as member of workspace at `file:///projects/add`
```

Workspace ichida `cargo new` ni ishga tushirish yangi yaratilgan paketni workspace *Cargo.toml* faylidagi `[workspace]` ta'rifining `members` kalitiga ham avtomatik qo'shadi, mana bunday:

```toml
[workspace]
resolver = "3"
members = ["adder"]
```

Shu paytda `cargo build` ni ishga tushirib, workspaceni yig'ishimiz mumkin. *add* papkangizdagi fayllar quyidagicha ko'rinishi kerak:

```text
├── Cargo.lock
├── Cargo.toml
├── adder
│   ├── Cargo.toml
│   └── src
│       └── main.rs
└── target
```

Workspacening yuqori darajasida kompilyatsiya natijalari joylanadigan bitta *target* papkasi bor, `adder` paketining o'z *target* papkasi yo'q. `cargo build` ni *adder* papkasi ichidan ishga tushirsak ham, kompilyatsiya natijalari baribir *add/adder/target* ga emas, *add/target* ga tushadi. Cargo workspacedagi *target* papkasini shunday tuzadi, chunki workspacedagi cratelar bir-biriga bog'liq bo'lishi uchun mo'ljallangan. Har bir cratening o'z *target* papkasi bo'lganida, har bir crate natijalarni o'z *target* papkasiga joylash uchun workspacedagi boshqa cratelarning har birini qayta kompilyatsiya qilishi kerak bo'lardi. Bitta *target* papkasidan birgalikda foydalanib, cratelar keraksiz qayta yig'ishdan qochadi.

## Workspaceda ikkinchi paketni yaratish

Keyin workspaceda yana bitta a'zo paket yaratamiz va uni `add_one` deb ataymiz. `add_one` nomli yangi kutubxona crate hosil qiling:

```console
$ cargo new add_one --lib
     Created library `add_one` package
      Adding `add_one` as member of workspace at `file:///projects/add`
```

Yuqori darajadagi *Cargo.toml* faylining `members` ro'yxatida endi *add_one* yo'li ham bo'ladi:

**Fayl nomi: Cargo.toml**

```toml
[workspace]
resolver = "3"
members = ["adder", "add_one"]
```

*add* papkangizda endi mana bu papkalar va fayllar bo'lishi kerak:

```text
├── Cargo.lock
├── Cargo.toml
├── add_one
│   ├── Cargo.toml
│   └── src
│       └── lib.rs
├── adder
│   ├── Cargo.toml
│   └── src
│       └── main.rs
└── target
```

*add_one/src/lib.rs* fayliga `add_one` funksiyasini qo'shamiz:

**Fayl nomi: add_one/src/lib.rs**

```rust,ignore
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

Endi binary faylimiz bor `adder` paketini kutubxonamiz bor `add_one` paketiga bog'liq qilishimiz mumkin. Avval *adder/Cargo.toml* ga `add_one` uchun yo'l (path) bog'liqligini qo'shishimiz kerak.

**Fayl nomi: adder/Cargo.toml**

```toml
[dependencies]
add_one = { path = "../add_one" }
```

Cargo workspacedagi cratelar bir-biriga bog'liq bo'ladi deb hisoblamaydi, shuning uchun bog'liqlik munosabatlarini ochiq ko'rsatishimiz kerak.

Keyin `adder` crateida (`add_one` cratedagi) `add_one` funksiyasidan foydalanamiz. *adder/src/main.rs* faylini oching va 14-7-listingdagidek, `main` funksiyasini `add_one` funksiyasini chaqiradigan qilib o'zgartiring.

**Fayl nomi: adder/src/main.rs**

```rust,ignore
fn main() {
    let num = 10;
    println!("Hello, world! {num} plus one is {}!", add_one::add_one(num));
}
```

*14-7-listing: `adder` crateidan `add_one` kutubxona crateidan foydalanish*

Yuqori darajadagi *add* papkasida `cargo build` ni ishga tushirib, workspaceni yig'amiz!

```console
$ cargo build
   Compiling add_one v0.1.0 (file:///projects/add/add_one)
   Compiling adder v0.1.0 (file:///projects/add/adder)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.22s
```

Binary crateni *add* papkasidan ishga tushirish uchun, `cargo run` bilan `-p` argumenti va paket nomidan foydalanib, workspacedagi qaysi paketni ishga tushirmoqchi ekanimizni ko'rsatishimiz mumkin:

```console
$ cargo run -p adder
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running `target/debug/adder`
Hello, world! 10 plus one is 11!
```

Bu `add_one` cratega bog'liq *adder/src/main.rs* dagi kodni ishga tushiradi.

## Tashqi paketga bog'lanish

E'tibor bering, workspaceda har bir cratening papkasida *Cargo.lock* bo'lish o'rniga, yuqori darajada faqat bitta *Cargo.lock* fayli bor. Bu hamma cratelar hamma bog'liqliklarning bir xil versiyasidan foydalanishini ta'minlaydi. `rand` paketini *adder/Cargo.toml* va *add_one/Cargo.toml* fayllariga qo'shsak, Cargo ularning ikkalasini ham `rand` ning bitta versiyasiga keltiradi va buni bitta *Cargo.lock* ga yozadi. Workspacedagi hamma cratelarni bir xil bog'liqliklardan foydalanadigan qilish cratelar har doim bir-biriga mos bo'lishini bildiradi. `add_one` crateida `rand` crateidan foydalana olishimiz uchun *add_one/Cargo.toml* faylining `[dependencies]` bo'limiga `rand` crateini qo'shamiz:

**Fayl nomi: add_one/Cargo.toml**

```toml
[dependencies]
rand = "0.10.1"
```

Endi *add_one/src/lib.rs* fayliga `use rand;` ni qo'shishimiz mumkin va *add* papkasida `cargo build` ni ishga tushirib butun workspaceni yig'ish `rand` crateini olib keladi va kompilyatsiya qiladi. Scopega olib kirgan `rand` ga murojaat qilmayotganimiz uchun bitta ogohlantirish olamiz:

```console
$ cargo build
    Updating crates.io index
  Downloaded rand v0.10.1
   --snip--
   Compiling rand v0.10.1
   Compiling add_one v0.1.0 (file:///projects/add/add_one)
warning: unused import: `rand`
 --> add_one/src/lib.rs:1:5
  |
1 | use rand;
  |     ^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `add_one` (lib) generated 1 warning (run `cargo fix --lib -p add_one` to apply 1 suggestion)
   Compiling adder v0.1.0 (file:///projects/add/adder)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
```

Yuqori darajadagi *Cargo.lock* da endi `add_one` ning `rand` ga bog'liqligi haqidagi ma'lumot bor. Biroq `rand` workspacening biror joyida ishlatilsa ham, uni *Cargo.toml* fayllariga qo'shmagunimizcha, workspacedagi boshqa cratelarda `rand` dan foydalana olmaymiz. Masalan, `adder` paketi uchun *adder/src/main.rs* fayliga `use rand;` ni qo'shsak, xato olamiz:

```console
$ cargo build
  --snip--
   Compiling adder v0.1.0 (file:///projects/add/adder)
error[E0432]: unresolved import `rand`
 --> adder/src/main.rs:2:5
  |
2 | use rand;
  |     ^^^^ no external crate `rand`
```

Buni tuzatish uchun `adder` paketining *Cargo.toml* faylini tahrirlang va `rand` uning ham bog'liqligi ekanini ko'rsating. `adder` paketini yig'ish *Cargo.lock* dagi `adder` ning bog'liqliklari ro'yxatiga `rand` ni qo'shadi, lekin `rand` ning qo'shimcha nusxalari yuklab olinmaydi. `rand` paketidan foydalanadigan workspacedagi har bir paketning har bir cratei `rand` ning mos versiyalarini ko'rsatsa, Cargo ularning bir xil versiyadan foydalanishini ta'minlaydi, bu joyni tejaydi va workspacedagi cratelar bir-biriga mos bo'lishini ta'minlaydi.

Workspacedagi cratelar bir bog'liqlikning bir-biriga mos kelmaydigan versiyalarini ko'rsatsa, Cargo ularning har birini alohida hal qiladi, lekin baribir imkon qadar kam versiya ishlatishga harakat qiladi.

## Workspacega test qo'shish

Yana bir yaxshilanish sifatida `add_one` cratei ichida `add_one::add_one` funksiyasining testini qo'shamiz:

**Fayl nomi: add_one/src/lib.rs**

```rust,ignore
pub fn add_one(x: i32) -> i32 {
    x + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(3, add_one(2));
    }
}
```

Endi yuqori darajadagi *add* papkasida `cargo test` ni ishga tushiring. Shunday tuzilgan workspaceda `cargo test` ni ishga tushirish workspacedagi hamma cratelarning testlarini ishga tushiradi:

```console
$ cargo test
   Compiling add_one v0.1.0 (file:///projects/add/add_one)
   Compiling adder v0.1.0 (file:///projects/add/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.20s
     Running unittests src/lib.rs (target/debug/deps/add_one-93c49ee75dc46543)

running 1 test
test tests::it_works ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/adder-3a47283c568d2b6a)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests add_one

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Natijaning birinchi bo'limi `add_one` crateidagi `it_works` testi o'tganini ko'rsatadi. Keyingi bo'lim `adder` crateida nolta test topilganini, oxirgi bo'lim esa `add_one` crateida nolta hujjat testi topilganini ko'rsatadi.

`-p` flagidan foydalanib va testlamoqchi bo'lgan cratemizning nomini ko'rsatib, yuqori darajadagi papkadan workspacedagi bitta ma'lum cratening testlarini ham ishga tushirishimiz mumkin:

```console
$ cargo test -p add_one
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/add_one-93c49ee75dc46543)

running 1 test
test tests::it_works ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests add_one

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Bu natija `cargo test` faqat `add_one` crateining testlarini ishga tushirganini va `adder` crateining testlarini ishga tushirmaganini ko'rsatadi.

Workspacedagi cratelarni [crates.io](https://crates.io/) da nashr qilsangiz, workspacedagi har bir crateni alohida nashr qilish kerak bo'ladi. `cargo test` dagi kabi, `-p` flagidan foydalanib va nashr qilmoqchi bo'lgan cratemizning nomini ko'rsatib, workspacemizdagi ma'lum crateni nashr qila olamiz.

Qo'shimcha mashq uchun bu workspacega `add_one` cratei kabi `add_two` crateini qo'shing!

Loyihangiz o'sgani sari workspacedan foydalanishni ko'rib chiqing: u bitta katta kod o'rniga kichikroq, tushunish osonroq bo'lgan komponentlar bilan ishlash imkonini beradi. Bundan tashqari, cratelar ko'pincha bir vaqtda o'zgartirilsa, ularni workspaceda saqlash cratelar orasidagi muvofiqlashtirishni osonlashtirishi mumkin.

---

[← 14.2. Crateni Crates.io saytida nashr qilish](ch14-02-publishing-to-crates-io.md) | [Mundarija](README.md) | [14.4. Binary fayllarni `cargo install` bilan o'rnatish →](ch14-04-installing-binaries.md)
