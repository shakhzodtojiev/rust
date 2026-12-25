# 12.1. Buyruqlar qatori argumentlarini qabul qilish

Har doimgidek, `cargo new` bilan yangi loyiha yaratamiz. Tizimingizda allaqachon bo'lishi mumkin bo'lgan `grep` vositasidan farqlash uchun loyihamizni `minigrep` deb ataymiz:

```console
$ cargo new minigrep
     Created binary (application) `minigrep` project
$ cd minigrep
```

Birinchi vazifa `minigrep` ni ikkita buyruqlar qatori argumentini qabul qiladigan qilish: fayl yo'li va qidiriladigan string. Ya'ni dasturimizni `cargo run`, keyingi argumentlar `cargo` uchun emas, dasturimiz uchun ekanini bildiradigan ikkita defis, qidiriladigan string va qidiriladigan fayl yo'li bilan ishga tushira olishni xohlaymiz, mana bunday:

```console
$ cargo run -- searchstring example-filename.txt
```

Hozircha `cargo new` hosil qilgan dastur biz bergan argumentlarni qayta ishlay olmaydi. [crates.io](https://crates.io/) dagi ba'zi mavjud kutubxonalar buyruqlar qatori argumentlarini qabul qiladigan dastur yozishga yordam berishi mumkin, lekin siz bu tushunchani endi o'rganayotganingiz uchun bu imkoniyatni o'zimiz yozamiz.

## Argument qiymatlarini o'qish

`minigrep` biz bergan buyruqlar qatori argumentlarining qiymatlarini o'qiy olishi uchun bizga Rust standart kutubxonasidagi `std::env::args` funksiyasi kerak bo'ladi. Bu funksiya `minigrep` ga berilgan buyruqlar qatori argumentlarining iteratorini qaytaradi. Iteratorlarni [13-bobda][ch13] to'liq ko'rib chiqamiz. Hozircha iteratorlar haqida faqat ikkita narsani bilishingiz kifoya: iteratorlar qiymatlar ketma-ketligini beradi va iteratorda `collect` metodini chaqirib, uni iterator beradigan hamma elementlarni saqlaydigan to'plamga, masalan, vectorga aylantira olamiz.

12-1-listingdagi kod `minigrep` dasturingizga berilgan istalgan buyruqlar qatori argumentlarini o'qish va keyin qiymatlarni vectorga yig'ish imkonini beradi.

**Fayl nomi: src/main.rs**

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    dbg!(args);
}
```

*12-1-listing: Buyruqlar qatori argumentlarini vectorga yig'ish va ularni chiqarish*

Avval `args` funksiyasidan foydalana olishimiz uchun `use` statementi bilan `std::env` modulini scopega olib kiramiz. E'tibor bering, `std::env::args` funksiyasi ikki daraja modul ichida joylashgan. [7-bobda][ch7-idiomatic-use] muhokama qilganimizdek, kerakli funksiya bittadan ortiq modul ichida joylashgan hollarda, funksiyaning o'zini emas, ota modulni scopega olib kirishni tanlaganmiz. Shunda `std::env` dagi boshqa funksiyalardan ham oson foydalana olamiz. Bu `use std::env::args` ni qo'shib, keyin funksiyani shunchaki `args` deb chaqirishdan ko'ra aniqroq ham, chunki `args` ni joriy modulda aniqlangan funksiya deb oson adashtirish mumkin.

> ## `args` funksiyasi va noto'g'ri Unicode
>
> E'tibor bering, argumentlardan birida yaroqsiz Unicode bo'lsa, `std::env::args` panic qiladi. Dasturingiz yaroqsiz Unicode bor argumentlarni qabul qilishi kerak bo'lsa, buning o'rniga `std::env::args_os` dan foydalaning. Bu funksiya `String` qiymatlari o'rniga `OsString` qiymatlarini beradigan iterator qaytaradi. Bu yerda soddalik uchun `std::env::args` ni tanladik, chunki `OsString` qiymatlari har bir platformada farq qiladi va ular bilan ishlash `String` qiymatlari bilan ishlashdan murakkabroq.

`main` ning birinchi qatorida `env::args` ni chaqiramiz va iteratorni u beradigan hamma qiymatlarni saqlaydigan vectorga aylantirish uchun darhol `collect` dan foydalanamiz. `collect` funksiyasi yordamida ko'p turdagi to'plamlarni yaratish mumkin, shuning uchun bizga stringlar vectori kerakligini ko'rsatish maqsadida `args` ning turini ochiq yozamiz. Rustda turlarni yozish juda kam hollarda kerak bo'lsa ham, `collect` turini ko'pincha yozish kerak bo'ladigan funksiyalardan biri, chunki Rust qanday turdagi to'plamni xohlashingizni aniqlay olmaydi.

Oxirida vectorni debug makrosi yordamida chiqaramiz. Kodni avval argumentsiz, keyin ikkita argument bilan ishga tushirib ko'ramiz:

```console
$ cargo run
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.61s
     Running `target/debug/minigrep`
[src/main.rs:5:5] args = [
    "target/debug/minigrep",
]
```

```console
$ cargo run -- needle haystack
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.57s
     Running `target/debug/minigrep needle haystack`
[src/main.rs:5:5] args = [
    "target/debug/minigrep",
    "needle",
    "haystack",
]
```

E'tibor bering, vectordagi birinchi qiymat `"target/debug/minigrep"`, bu binary faylimizning nomi. Bu C tilidagi argumentlar ro'yxatining xatti-harakatiga mos keladi va dasturlarga ishlash davomida o'zlari qaysi nom bilan chaqirilganidan foydalanish imkonini beradi. Dastur nomini xabarlarda chiqarmoqchi bo'lsangiz yoki dastur qaysi buyruqlar qatori taxallusi bilan chaqirilganiga qarab uning xatti-harakatini o'zgartirmoqchi bo'lsangiz, dastur nomini bilish ko'pincha qulay. Lekin bu bobda uni e'tiborsiz qoldiramiz va faqat bizga kerakli ikkita argumentni saqlaymiz.

## Argument qiymatlarini o'zgaruvchilarda saqlash

Hozir dastur buyruqlar qatori argumentlari sifatida ko'rsatilgan qiymatlarga murojaat qila oladi. Endi qiymatlardan dasturning qolgan qismida foydalana olishimiz uchun ikkala argumentning qiymatlarini o'zgaruvchilarga saqlashimiz kerak. Buni 12-2-listingda qilamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {query}");
    println!("In file {file_path}");
}
```

*12-2-listing: Qidiruv argumenti va fayl yo'li argumentini saqlaydigan o'zgaruvchilar yaratish*

Vectorni chiqarganimizda ko'rganimizdek, dastur nomi vectordagi birinchi qiymatni, `args[0]` ni egallaydi, shuning uchun argumentlarni 1-indeksdan boshlaymiz. `minigrep` oladigan birinchi argument biz qidirayotgan string, shuning uchun birinchi argumentga referenceni `query` o'zgaruvchisiga joylaymiz. Ikkinchi argument fayl yo'li bo'ladi, shuning uchun ikkinchi argumentga referenceni `file_path` o'zgaruvchisiga joylaymiz.

Kod biz mo'ljallagandek ishlayotganini isbotlash uchun bu o'zgaruvchilarning qiymatlarini vaqtincha chiqaramiz. Bu dasturni `test` va `sample.txt` argumentlari bilan yana ishga tushiramiz:

```console
$ cargo run -- test sample.txt
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.0s
     Running `target/debug/minigrep test sample.txt`
Searching for test
In file sample.txt
```

Ajoyib, dastur ishlayapti! Bizga kerakli argumentlarning qiymatlari to'g'ri o'zgaruvchilarga saqlanyapti. Keyinroq foydalanuvchi argument bermagan holat kabi xatoga olib kelishi mumkin bo'lgan ba'zi vaziyatlar uchun xatolarni qayta ishlashni qo'shamiz. Hozircha bunday vaziyatni e'tiborsiz qoldirib, uning o'rniga faylni o'qish imkoniyatini qo'shish ustida ishlaymiz.

[ch13]: ch13-00-functional-features.md
[ch7-idiomatic-use]: ch07-04-bringing-paths-into-scope-with-the-use-keyword.md#creating-idiomatic-use-paths

---

[← 12-bob. I/O loyihasi: buyruqlar qatori dasturini yaratish](ch12-00-an-io-project.md) | [Mundarija](README.md) | [12.2. Faylni o'qish →](ch12-02-reading-a-file.md)
