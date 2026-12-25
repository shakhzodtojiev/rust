# 7.1. Paketlar va cratelar

Modul tizimining birinchi ko'rib chiqadigan qismlari paketlar va cratelar.

*Crate* Rust kompilyatori bir vaqtda ko'rib chiqadigan eng kichik kod miqdori. Hatto `cargo` o'rniga `rustc` ni ishga tushirib, bitta manba kod faylini bersangiz ham (buni ancha oldin, 1-bobning [“Rust dasturi asoslari”][basics] bo'limida qilgan edik), kompilyator o'sha faylni crate deb hisoblaydi. Cratelarda modullar bo'lishi mumkin, modullar esa keyingi bo'limlarda ko'radiganimizdek, crate bilan birga kompilyatsiya qilinadigan boshqa fayllarda aniqlangan bo'lishi mumkin.

Crate ikki ko'rinishdan birida bo'ladi: binary crate yoki kutubxona crate. *Binary cratelar* siz ishga tushira oladigan bajariladigan faylga kompilyatsiya qilinadigan dasturlar, masalan, buyruqlar qatori dasturi yoki server. Ularning har birida bajariladigan fayl ishga tushganda nima bo'lishini belgilaydigan `main` funksiyasi bo'lishi shart. Shu paytgacha yaratgan hamma cratelarimiz binary cratelar edi.

*Kutubxona cratelarda* `main` funksiyasi yo'q va ular bajariladigan faylga kompilyatsiya qilinmaydi. Buning o'rniga ular bir nechta loyihada birgalikda ishlatish uchun mo'ljallangan funksionallikni aniqlaydi. Masalan, [2-bobda][rand] ishlatgan `rand` crateimiz tasodifiy sonlar hosil qiladigan funksionallikni taqdim etadi. Rustaceanlar “crate” deganda ko'pincha kutubxona crateni nazarda tutadi va “crate” so'zini dasturlashdagi umumiy “kutubxona” tushunchasi bilan bir xil ma'noda ishlatadi.

*Crate ildizi* (crate root) Rust kompilyatori ishni boshlaydigan manba fayl bo'lib, u crateingizning ildiz modulini tashkil qiladi (modullarni [“Scope va maxfiylikni modullar bilan boshqarish”][modules] bo'limida batafsil tushuntiramiz).

*Paket* (package) ma'lum funksionallikni taqdim etadigan bir yoki bir nechta crate to'plami. Paketda shu cratelarni qanday yig'ishni tasvirlaydigan *Cargo.toml* fayli bo'ladi. Cargo aslida kodingizni yig'ish uchun ishlatib kelayotgan buyruqlar qatori vositasining binary crateini o'z ichiga olgan paket. Cargo paketida binary crate bog'liq bo'lgan kutubxona crate ham bor. Boshqa loyihalar Cargo buyruqlar qatori vositasi ishlatadigan mantiqdan foydalanish uchun Cargo kutubxona crateini bog'liqlik sifatida qo'shishi mumkin.

Paketda xohlagancha binary crate bo'lishi mumkin, lekin kutubxona crate ko'pi bilan bitta bo'ladi. Paketda kamida bitta crate bo'lishi shart, u kutubxona crate bo'ladimi yoki binary crate, farqi yo'q.

Paket yaratganimizda nima sodir bo'lishini ko'rib chiqamiz. Avval `cargo new my-project` buyrug'ini kiritamiz:

```console
$ cargo new my-project
     Created binary (application) `my-project` package
$ ls my-project
Cargo.toml
src
$ ls my-project/src
main.rs
```

`cargo new my-project` ni ishga tushirgandan keyin Cargo nima yaratganini ko'rish uchun `ls` dan foydalanamiz. *my-project* papkasida bizga paket beradigan *Cargo.toml* fayli bor. Ichida *main.rs* bor *src* papkasi ham bor. *Cargo.toml* ni matn muharririda oching va unda *src/main.rs* tilga olinmaganiga e'tibor bering. Cargo *src/main.rs* paket bilan bir xil nomli binary cratening crate ildizi degan kelishuvga amal qiladi. Xuddi shuningdek, paket papkasida *src/lib.rs* bo'lsa, Cargo paketda paket bilan bir xil nomli kutubxona crate borligini va *src/lib.rs* uning crate ildizi ekanini biladi. Cargo kutubxona yoki binary faylni yig'ish uchun crate ildizi fayllarini `rustc` ga beradi.

Bu yerda faqat *src/main.rs* bor paketimiz bor, demak, unda faqat `my-project` nomli binary crate bor. Paketda *src/main.rs* ham, *src/lib.rs* ham bo'lsa, unda ikkita crate bor: binary va kutubxona, ikkalasining nomi ham paket nomi bilan bir xil. Fayllarni *src/bin* papkasiga joylab, paketda bir nechta binary crate qilish mumkin: har bir fayl alohida binary crate bo'ladi.

[basics]: ch01-02-hello-world.md#rust-program-basics
[modules]: ch07-02-defining-modules-to-control-scope-and-privacy.md
[rand]: ch02-00-guessing-game-tutorial.md#generating-a-random-number

---

[← 7-bob. Paketlar, cratelar va modullar](ch07-00-managing-growing-projects-with-packages-crates-and-modules.md) | [Mundarija](README.md) | [7.2. Scope va maxfiylikni modullar bilan boshqarish →](ch07-02-defining-modules-to-control-scope-and-privacy.md)
