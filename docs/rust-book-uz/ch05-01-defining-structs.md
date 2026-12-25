# 5.1. Structlarni aniqlash va ulardan instance yaratish

Structlar [“Tuple turi”][tuples] bo'limida muhokama qilingan tuplelarga o'xshaydi: ikkalasi ham bir nechta bog'liq qiymatni saqlaydi. Tuplelardagi kabi, structning qismlari har xil turda bo'lishi mumkin. Tuplelardan farqli ravishda, structda har bir ma'lumot bo'lagiga nom berasiz, shunda qiymatlar nimani anglatishi aniq bo'ladi. Bu nomlar tufayli structlar tuplelardan moslashuvchanroq: instance qiymatlarini ko'rsatish yoki ularga murojaat qilishda ma'lumotning tartibiga tayanishingiz shart emas.

Struct aniqlash uchun `struct` kalit so'zini va butun structning nomini yozamiz. Struct nomi birga guruhlanayotgan ma'lumotlarning ma'nosini tasvirlashi kerak. Keyin jingalak qavslar ichida *maydonlar* (fields) deb ataladigan ma'lumot bo'laklarining nomlari va turlarini aniqlaymiz. Masalan, 5-1-listing foydalanuvchi akkaunti haqidagi ma'lumotni saqlaydigan structni ko'rsatadi.

**Fayl nomi: src/main.rs**

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
```

*5-1-listing: `User` structining ta'rifi*

Aniqlangan structdan foydalanish uchun har bir maydonga aniq qiymat ko'rsatib, o'sha structning *instanceini* (namunasini) yaratamiz. Instance yaratish uchun struct nomini yozamiz va *`key: value`* juftliklari turgan jingalak qavslarni qo'shamiz. Bu yerda kalitlar maydon nomlari, qiymatlar esa shu maydonlarda saqlamoqchi bo'lgan ma'lumot. Maydonlarni structda e'lon qilingan tartibda yozish shart emas. Boshqacha aytganda, struct ta'rifi tur uchun umumiy shablonga o'xshaydi, instancelar esa shu turdagi qiymatlarni yaratish uchun shablonni aniq ma'lumot bilan to'ldiradi. Masalan, aniq bir foydalanuvchini 5-2-listingdagidek e'lon qilishimiz mumkin.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };
}
```

*5-2-listing: `User` structining instanceini yaratish*

Structdan ma'lum qiymatni olish uchun nuqta yozuvidan foydalanamiz. Masalan, bu foydalanuvchining email manziliga murojaat qilish uchun `user1.email` deb yozamiz. Instance o'zgaruvchan bo'lsa, nuqta yozuvi yordamida ma'lum maydonga yangi qiymat berib, uni o'zgartirishimiz mumkin. 5-3-listing o'zgaruvchan `User` instanceining `email` maydonidagi qiymatni qanday o'zgartirishni ko'rsatadi.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let mut user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    user1.email = String::from("anotheremail@example.com");
}
```

*5-3-listing: `User` instanceining `email` maydonidagi qiymatni o'zgartirish*

E'tibor bering, butun instance o'zgaruvchan bo'lishi kerak: Rust faqat ba'zi maydonlarni o'zgaruvchan deb belgilashga ruxsat bermaydi. Har qanday ifodadagi kabi, structning yangi instanceini funksiya tanasidagi oxirgi ifoda sifatida yaratib, o'sha yangi instanceni o'z-o'zidan qaytarishimiz mumkin.

5-4-listingda berilgan email va foydalanuvchi nomi bilan `User` instanceini qaytaradigan `build_user` funksiyasi ko'rsatilgan. `active` maydoni `true` qiymatini, `sign_in_count` esa `1` qiymatini oladi.

**Fayl nomi: src/main.rs**

```rust,ignore
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username: username,
        email: email,
        sign_in_count: 1,
    }
}
```

*5-4-listing: Email va foydalanuvchi nomini olib, `User` instanceini qaytaradigan `build_user` funksiyasi*

Funksiya parametrlarini struct maydonlari bilan bir xil nomlash mantiqan to'g'ri, lekin `email` va `username` maydon nomlari hamda o'zgaruvchilarini takrorlash biroz zerikarli. Structda maydonlar ko'proq bo'lsa, har bir nomni takrorlash yanada asabga tegadi. Yaxshiyamki, qulay qisqa yozuv bor!

## Maydonlarni qisqa yozuv bilan to'ldirish

5-4-listingda parametr nomlari va struct maydonlarining nomlari aynan bir xil bo'lgani uchun, `build_user` ni xuddi shunday ishlaydigan, lekin `username` va `email` takrorlanmaydigan qilib qayta yozishda *maydonlarni to'ldirishning qisqa yozuvi* (field init shorthand) sintaksisidan foydalanishimiz mumkin. Bu 5-5-listingda ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
```

*5-5-listing: `username` va `email` parametrlarining nomi struct maydonlari bilan bir xil bo'lgani uchun qisqa yozuvdan foydalanadigan `build_user` funksiyasi*

Bu yerda `email` nomli maydoni bor `User` structining yangi instanceini yaratyapmiz. `email` maydoniga `build_user` funksiyasining `email` parametridagi qiymatni bermoqchimiz. `email` maydoni va `email` parametrining nomi bir xil bo'lgani uchun `email: email` emas, faqat `email` deb yozish kifoya.

<a id="creating-instances-from-other-instances-with-struct-update-syntax"></a>

## Struct yangilash sintaksisi bilan instance yaratish

Ko'pincha structning xuddi shu turdagi boshqa instanceidan aksariyat qiymatlarni olib, faqat ba'zilarini o'zgartirgan yangi instance yaratish foydali bo'ladi. Buni struct yangilash sintaksisi (struct update syntax) bilan qilish mumkin.

Avval 5-6-listingda `user2` da yangi `User` instanceini yangilash sintaksisisiz, oddiy usulda qanday yaratishni ko'rsatamiz. `email` ga yangi qiymat beramiz, qolganlari uchun 5-2-listingda yaratgan `user1` dagi qiymatlardan foydalanamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    // --snip--

    let user2 = User {
        active: user1.active,
        username: user1.username,
        email: String::from("another@example.com"),
        sign_in_count: user1.sign_in_count,
    };
}
```

*5-6-listing: `user1` dagi qiymatlarning bittasidan boshqa hammasini ishlatib, yangi `User` instanceini yaratish*

Struct yangilash sintaksisi yordamida 5-7-listingda ko'rsatilganidek, xuddi shu natijaga kamroq kod bilan erishamiz. `..` sintaksisi ochiq ko'rsatilmagan qolgan maydonlar berilgan instancedagi maydonlar bilan bir xil qiymatga ega bo'lishi kerakligini bildiradi.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    // --snip--

    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    };
}
```

*5-7-listing: `User` instanceining `email` maydoniga yangi qiymat berib, qolgan qiymatlarni `user1` dan olish uchun struct yangilash sintaksisidan foydalanish*

5-7-listingdagi kod ham `user2` da `email` qiymati boshqacha, lekin `username`, `active` va `sign_in_count` maydonlarining qiymati `user1` dagi bilan bir xil bo'lgan instance yaratadi. Qolgan maydonlar qiymatni `user1` dagi mos maydonlardan olishi kerakligini bildirish uchun `..user1` oxirida kelishi shart. Lekin xohlagancha maydonga, istalgan tartibda, struct ta'rifidagi maydonlar tartibidan qat'i nazar qiymat berishimiz mumkin.

E'tibor bering, struct yangilash sintaksisi qiymat berish kabi `=` dan foydalanadi. Buning sababi, u [“O'zgaruvchi va ma'lumotlar: ko'chirish (move)”][move] bo'limida ko'rganimizdek, ma'lumotni ko'chiradi. Bu misolda `user2` ni yaratgandan keyin `user1` dan foydalana olmaymiz, chunki `user1` ning `username` maydonidagi `String` `user2` ga ko'chirildi. Agar `user2` ga `email` uchun ham, `username` uchun ham yangi `String` qiymatlarini bergan va `user1` dan faqat `active` va `sign_in_count` qiymatlarini olgan bo'lsak, `user2` yaratilgandan keyin ham `user1` yaroqli bo'lib qolardi. `active` ham, `sign_in_count` ham `Copy` traitini implement qiladigan turlar, shuning uchun [“Faqat stackdagi ma'lumotlar: nusxalash (copy)”][copy] bo'limida muhokama qilgan xatti-harakat qo'llanardi. Bu misolda `user1.email` dan ham hali foydalansak bo'ladi, chunki uning qiymati `user1` dan ko'chirilmagan.

<a id="creating-different-types-with-tuple-structs"></a>

## Tuple structlar bilan har xil turlar yaratish

Rustda tuplelarga o'xshash structlar ham bor, ular *tuple structlar* deb ataladi. Tuple structlarda struct nomi beradigan qo'shimcha ma'no bor, lekin maydonlariga bog'langan nomlar yo'q, faqat maydonlarining turlari bor. Tuple structlar butun tuplega nom bermoqchi va uni boshqa tuplelardan farqli tur qilmoqchi bo'lganda, shuningdek oddiy structdagidek har bir maydonga nom berish ortiqcha yoki uzun bo'ladigan holatlarda foydali.

Tuple struct aniqlash uchun `struct` kalit so'zi va struct nomidan boshlab, undan keyin tupledagi turlarni yozing. Masalan, bu yerda `Color` va `Point` nomli ikkita tuple structni aniqlab, ulardan foydalanamiz:

**Fayl nomi: src/main.rs**

```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
}
```

E'tibor bering, `black` va `origin` qiymatlari har xil turda, chunki ular turli tuple structlarning instancelari. Struct ichidagi maydonlarning turlari bir xil bo'lsa ham, siz aniqlagan har bir struct alohida tur. Masalan, ikkala tur ham uchta `i32` qiymatidan iborat bo'lsa ham, `Color` turidagi parametr oladigan funksiya argument sifatida `Point` ni ola olmaydi. Boshqa jihatdan tuple struct instancelari tuplelarga o'xshaydi: ularni alohida qismlarga ajratish va alohida qiymatga murojaat qilish uchun `.` va undan keyin indeksni ishlatish mumkin. Tuplelardan farqli ravishda, tuple structlarni qismlarga ajratishda struct turining nomini yozish kerak. Masalan, `origin` nuqtasidagi qiymatlarni `x`, `y` va `z` nomli o'zgaruvchilarga ajratish uchun `let Point(x, y, z) = origin;` deb yozamiz.

## Unitga o'xshash structlarni aniqlash

Hech qanday maydoni yo'q structlarni ham aniqlash mumkin! Ular *unitga o'xshash structlar* (unit-like structs) deb ataladi, chunki ular [“Tuple turi”][tuples] bo'limida tilga olingan unit turi `()` ga o'xshab ishlaydi. Unitga o'xshash structlar biror tur uchun trait implement qilish kerak bo'lsa-yu, turning o'zida saqlaydigan ma'lumot bo'lmasa, foydali. Traitlarni 10-bobda muhokama qilamiz. `AlwaysEqual` nomli unit structni e'lon qilish va undan instance yaratishga misol:

**Fayl nomi: src/main.rs**

```rust
struct AlwaysEqual;

fn main() {
    let subject = AlwaysEqual;
}
```

`AlwaysEqual` ni aniqlash uchun `struct` kalit so'zini, kerakli nomni va keyin nuqtali vergulni yozamiz. Jingalak qavslar ham, oddiy qavslar ham kerak emas! Keyin `subject` o'zgaruvchisida `AlwaysEqual` instanceini ham xuddi shunday olamiz: aniqlagan nomimizni hech qanday jingalak yoki oddiy qavslarsiz yozamiz. Keyinroq bu tur uchun shunday xatti-harakat implement qilamiz deb tasavvur qiling: `AlwaysEqual` ning har bir instancei boshqa istalgan turning har bir instanceiga har doim teng bo'ladi, masalan, test uchun natija oldindan ma'lum bo'lishi kerakdir. Bunday xatti-harakatni implement qilish uchun hech qanday ma'lumot kerak bo'lmaydi! Traitlarni qanday aniqlash va ularni istalgan tur, jumladan unitga o'xshash structlar uchun qanday implement qilishni 10-bobda ko'rasiz.

> ## Struct ma'lumotlarining ownershipi
>
> 5-1-listingdagi `User` structi ta'rifida `&str` string slice turidan emas, o'z ma'lumotiga egalik qiladigan `String` turidan foydalandik. Bu ataylab qilingan tanlov, chunki biz bu structning har bir instancei o'zining hamma ma'lumotiga egalik qilishini va butun struct yaroqli ekan, bu ma'lumot ham yaroqli bo'lishini xohlaymiz.
>
> Structlar boshqa narsa egalik qiladigan ma'lumotga referencelarni ham saqlashi mumkin, lekin buning uchun *lifetimelar* kerak. Bu Rustning 10-bobda muhokama qiladigan imkoniyati. Lifetimelar struct ishora qilayotgan ma'lumot struct yaroqli bo'lgan butun vaqt davomida yaroqli bo'lishini ta'minlaydi. Masalan, *src/main.rs* da quyidagicha lifetime ko'rsatmasdan structda reference saqlamoqchi bo'ldingiz deylik, bu ishlamaydi:
>
> **Fayl nomi: src/main.rs**
>
> <img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*
>
> ```rust,ignore
> struct User {
>     active: bool,
>     username: &str,
>     email: &str,
>     sign_in_count: u64,
> }
>
> fn main() {
>     let user1 = User {
>         active: true,
>         username: "someusername123",
>         email: "someone@example.com",
>         sign_in_count: 1,
>     };
> }
> ```
>
> Kompilyator unga lifetime ko'rsatkichlari kerakligidan shikoyat qiladi:
>
> ```console
> $ cargo run
>    Compiling structs v0.1.0 (file:///projects/structs)
> error[E0106]: missing lifetime specifier
>  --> src/main.rs:3:15
>   |
> 3 |     username: &str,
>   |               ^ expected named lifetime parameter
>   |
> help: consider introducing a named lifetime parameter
>   |
> 1 ~ struct User<'a> {
> 2 |     active: bool,
> 3 ~     username: &'a str,
>   |
>
> error[E0106]: missing lifetime specifier
>  --> src/main.rs:4:12
>   |
> 4 |     email: &str,
>   |            ^ expected named lifetime parameter
>   |
> help: consider introducing a named lifetime parameter
>   |
> 1 ~ struct User<'a> {
> 2 |     active: bool,
> 3 |     username: &str,
> 4 ~     email: &'a str,
>   |
>
> For more information about this error, try `rustc --explain E0106`.
> error: could not compile `structs` (bin "structs") due to 2 previous errors
> ```
>
> 10-bobda structlarda reference saqlay olishingiz uchun bu xatolarni qanday tuzatishni muhokama qilamiz. Hozircha esa bunday xatolarni `&str` kabi referencelar o'rniga `String` kabi o'z ma'lumotiga egalik qiladigan turlarni ishlatib tuzatamiz.

[tuples]: ch03-02-data-types.md#the-tuple-type
[move]: ch04-01-what-is-ownership.md#variables-and-data-interacting-with-move
[copy]: ch04-01-what-is-ownership.md#stack-only-data-copy

---

[← 5-bob. Bog'liq ma'lumotlarni structlarga birlashtirish](ch05-00-structs.md) | [Mundarija](README.md) | [5.2. Structlardan foydalanadigan namuna dastur →](ch05-02-example-structs.md)
