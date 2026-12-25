<a id="how-to-write-tests"></a>

# 11.1. Testlar qanday yoziladi

*Testlar* test bo'lmagan kod kutilgan tarzda ishlayotganini tekshiradigan Rust funksiyalari. Test funksiyalarining tanasi odatda shu uchta ishni bajaradi:

- Kerakli ma'lumot yoki holatni tayyorlash.
- Testlamoqchi bo'lgan kodni ishga tushirish.
- Natijalar kutganingizdek ekanini tasdiqlash.

Rust shu ishlarni bajaradigan testlar yozish uchun maxsus taqdim etadigan imkoniyatlarni ko'rib chiqamiz: bular `test` atributi, bir nechta makro va `should_panic` atributi.

<a id="the-anatomy-of-a-test-function"></a>

## Test funksiyalarining tuzilishi

Eng oddiy ko'rinishda Rustdagi test `test` atributi bilan belgilangan funksiya. Atributlar Rust kodining qismlari haqidagi metama'lumotlar. 5-bobda structlar bilan ishlatgan `derive` atributimiz bunga misol. Funksiyani test funksiyasiga aylantirish uchun `fn` dan oldingi qatorga `#[test]` qo'shing. Testlaringizni `cargo test` buyrug'i bilan ishga tushirganingizda, Rust belgilangan funksiyalarni ishga tushiradigan va har bir test funksiyasi o'tgani yoki yiqilgani haqida xabar beradigan test runner binary faylini yig'adi.

Cargo bilan yangi kutubxona loyihasi yaratganimizda, ichida test funksiyasi bor test moduli biz uchun har safar avtomatik hosil qilinadi. Bu modul sizga testlar yozish uchun shablon beradi, shunda har safar yangi loyiha boshlaganda aniq tuzilma va sintaksisni qidirib o'tirmaysiz. Xohlagancha qo'shimcha test funksiyalari va test modullari qo'shishingiz mumkin!

Biror kodni haqiqatan testlashdan oldin, shablon test bilan tajriba qilib, testlar qanday ishlashining ba'zi jihatlarini o'rganamiz. Keyin o'zimiz yozgan kodni chaqiradigan va uning xatti-harakati to'g'ri ekanini tasdiqlaydigan haqiqiy testlar yozamiz.

Ikkita sonni qo'shadigan `adder` nomli yangi kutubxona loyihasini yaratamiz:

```console
$ cargo new adder --lib
     Created library `adder` project
$ cd adder
```

`adder` kutubxonangizdagi *src/lib.rs* faylining tarkibi 11-1-listingdagidek bo'lishi kerak.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
```

*11-1-listing: `cargo new` avtomatik hosil qilgan kod*

Fayl misol tariqasidagi `add` funksiyasi bilan boshlanadi, shunda testlaydigan narsamiz bo'ladi.

Hozircha faqat `it_works` funksiyasiga e'tibor qaratamiz. `#[test]` annotatsiyasiga e'tibor bering: bu atribut funksiya test funksiyasi ekanini bildiradi, shuning uchun test runner bu funksiyani test deb hisoblash kerakligini biladi. `tests` modulida umumiy holatlarni tayyorlash yoki umumiy amallarni bajarishga yordam beradigan, test bo'lmagan funksiyalarimiz ham bo'lishi mumkin, shuning uchun qaysi funksiyalar test ekanini har doim ko'rsatishimiz kerak.

Misol funksiya tanasida 2 va 2 bilan `add` ni chaqirish natijasini saqlaydigan `result` 4 ga teng ekanini tasdiqlash uchun `assert_eq!` makrosi ishlatilgan. Bu tasdiq odatiy test qanday yozilishiga misol bo'ladi. Uni ishga tushirib, bu test o'tishini ko'ramiz.

11-2-listingda ko'rsatilganidek, `cargo test` buyrug'i loyihamizdagi hamma testlarni ishga tushiradi.

```console
$ cargo test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.57s
     Running unittests src/lib.rs (target/debug/deps/adder-01ad14159ff659ab)

running 1 test
test tests::it_works ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

*11-2-listing: Avtomatik hosil qilingan testni ishga tushirish natijasi*

Cargo testni kompilyatsiya qildi va ishga tushirdi. `running 1 test` qatorini ko'ramiz. Keyingi qatorda `tests::it_works` deb nomlangan hosil qilingan test funksiyasining nomi va shu testni ishga tushirish natijasi `ok` ekani ko'rsatilgan. Umumiy `test result: ok.` xulosasi hamma testlar o'tganini bildiradi, `1 passed; 0 failed` qismi esa o'tgan yoki yiqilgan testlar sonini ko'rsatadi.

Testni o'tkazib yuboriladigan (ignored) deb belgilash mumkin, shunda u ma'lum holatda ishga tushmaydi. Buni shu bobning keyinroqdagi [“Alohida so'ralmaguncha testlarni o'tkazib yuborish”][ignoring] bo'limida ko'rib chiqamiz. Bu yerda bunday qilmaganimiz uchun xulosada `0 ignored` ko'rsatilgan. Faqat nomi biror stringga mos keladigan testlarni ishga tushirish uchun `cargo test` buyrug'iga argument ham berishimiz mumkin. Bu *filtrlash* (filtering) deb ataladi va uni [“Testlarning bir qismini nomi bo'yicha ishga tushirish”][subset] bo'limida ko'rib chiqamiz. Bu yerda ishga tushiriladigan testlarni filtrlamadik, shuning uchun xulosa oxirida `0 filtered out` ko'rsatilgan.

`0 measured` statistikasi tezlikni o'lchaydigan benchmark testlar uchun. Bu matn yozilayotgan paytda benchmark testlar faqat nightly Rustda mavjud. Ko'proq bilish uchun [benchmark testlar hujjatlariga][bench] qarang.

Test natijasining `Doc-tests adder` bilan boshlanadigan keyingi qismi hujjat testlari natijalari uchun. Bizda hali hujjat testlari yo'q, lekin Rust API hujjatlarimizda uchraydigan istalgan kod misolini kompilyatsiya qila oladi. Bu imkoniyat hujjatlaringiz bilan kodingizni bir-biriga mos holda saqlashga yordam beradi! Hujjat testlarini qanday yozishni 14-bobning [“Hujjat izohlari test sifatida”][doc-comments] bo'limida muhokama qilamiz. Hozircha `Doc-tests` natijasiga e'tibor bermaymiz.

Testni o'z ehtiyojlarimizga moslashtirishni boshlaymiz. Avval `it_works` funksiyasining nomini boshqa nomga, masalan, `exploration` ga o'zgartiring, mana bunday:

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exploration() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
```

Keyin `cargo test` ni yana ishga tushiring. Endi natijada `it_works` o'rniga `exploration` ko'rsatiladi:

```console
$ cargo test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.59s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 1 test
test tests::exploration ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Endi yana bitta test qo'shamiz, lekin bu safar yiqiladigan test yozamiz! Test funksiyasidagi biror narsa panic qilsa, test yiqiladi. Har bir test yangi threadda ishga tushiriladi va asosiy thread test threadi o'lganini ko'rsa, test yiqilgan deb belgilanadi. 9-bobda panic qilishning eng oddiy usuli `panic!` makrosini chaqirish ekani haqida gaplashgan edik. Yangi testni `another` nomli funksiya sifatida yozing, shunda *src/lib.rs* faylingiz 11-3-listingdagidek ko'rinadi.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/panics.svg" width="50" alt="Ferris"> *Bu kod panic qiladi!*

```rust,ignore
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exploration() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn another() {
        panic!("Make this test fail");
    }
}
```

*11-3-listing: `panic!` makrosini chaqirganimiz uchun yiqiladigan ikkinchi testni qo'shish*

Testlarni `cargo test` bilan yana ishga tushiring. Natija 11-4-listingdagidek bo'lishi kerak, unda `exploration` testimiz o'tgani va `another` yiqilgani ko'rsatilgan.

```console
$ cargo test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.72s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 2 tests
test tests::another ... FAILED
test tests::exploration ... ok

failures:

---- tests::another stdout ----

thread 'tests::another' (6019162) panicked at src/lib.rs:17:9:
Make this test fail
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::another

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

*11-4-listing: Bitta test o'tib, bitta test yiqilgandagi test natijalari*

`test tests::another` qatorida `ok` o'rniga `FAILED` ko'rsatilgan. Alohida natijalar bilan xulosa orasida ikkita yangi bo'lim paydo bo'ladi: birinchisi har bir test yiqilishining batafsil sababini ko'rsatadi. Bu holda `tests::another` *src/lib.rs* faylining 17-qatorida `Make this test fail` xabari bilan panic qilgani uchun yiqilgani haqidagi tafsilotlarni olamiz. Keyingi bo'limda faqat yiqilgan hamma testlarning nomlari ro'yxat qilinadi, bu testlar ko'p va yiqilgan testlar haqidagi batafsil natija ko'p bo'lganda foydali. Uni osonroq debug qilish uchun yiqilgan testning nomidan foydalanib, faqat shu testni ishga tushirishimiz mumkin. Testlarni ishga tushirish usullari haqida [“Testlarning ishga tushishini boshqarish”][controlling-how-tests-are-run] bo'limida batafsilroq gaplashamiz.

Oxirida xulosa qatori chiqariladi: umumiy test natijamiz `FAILED`. Bitta testimiz o'tdi va bitta testimiz yiqildi.

Turli holatlarda test natijalari qanday ko'rinishini ko'rganingizdan keyin, testlarda foydali bo'lgan, `panic!` dan boshqa ba'zi makrolarni ko'rib chiqamiz.

## Natijani `assert!` bilan tekshirish

Standart kutubxona taqdim etadigan `assert!` makrosi testdagi biror shart `true` ga teng ekanini ta'minlamoqchi bo'lganingizda foydali. `assert!` makrosiga mantiqiy qiymatga hisoblanadigan argument beramiz. Qiymat `true` bo'lsa, hech narsa bo'lmaydi va test o'tadi. Qiymat `false` bo'lsa, `assert!` makrosi testni yiqitish uchun `panic!` ni chaqiradi. `assert!` makrosidan foydalanish kodimiz biz mo'ljallagan tarzda ishlayotganini tekshirishga yordam beradi.

5-bobdagi 5-15-listingda `Rectangle` structi va `can_hold` metodidan foydalangan edik, ular bu yerda 11-5-listingda takrorlangan. Bu kodni *src/lib.rs* fayliga joylaymiz, keyin `assert!` makrosi yordamida uning uchun bir nechta test yozamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}
```

*11-5-listing: 5-bobdagi `Rectangle` structi va uning `can_hold` metodi*

`can_hold` metodi mantiqiy qiymat qaytaradi, demak, u `assert!` makrosi uchun juda mos keladi. 11-6-listingda kengligi 8 va balandligi 7 bo'lgan `Rectangle` instanceini yaratib, u kengligi 5 va balandligi 1 bo'lgan boshqa `Rectangle` instanceini sig'dira olishini tasdiqlab, `can_hold` metodini tekshiradigan test yozamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn larger_can_hold_smaller() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };

        assert!(larger.can_hold(&smaller));
    }
}
```

*11-6-listing: Kattaroq to'rtburchak haqiqatan ham kichikrog'ini sig'dira olishini tekshiradigan `can_hold` testi*

`tests` moduli ichidagi `use super::*;` qatoriga e'tibor bering. `tests` moduli 7-bobning [“Modul daraxtidagi elementga murojaat qilish yo'llari”][paths-for-referring-to-an-item-in-the-module-tree] bo'limida ko'rib chiqqan odatiy ko'rinish qoidalariga amal qiladigan oddiy modul. `tests` moduli ichki modul bo'lgani uchun, tashqi moduldagi testlanayotgan kodni ichki modul scopeiga olib kirishimiz kerak. Bu yerda globdan foydalanamiz, shuning uchun tashqi modulda aniqlagan hamma narsamiz shu `tests` modulida mavjud bo'ladi.

Testimizni `larger_can_hold_smaller` deb nomladik va bizga kerakli ikkita `Rectangle` instanceini yaratdik. Keyin `assert!` makrosini chaqirib, unga `larger.can_hold(&smaller)` chaqiruvining natijasini berdik. Bu ifoda `true` qaytarishi kerak, demak, testimiz o'tishi kerak. Tekshirib ko'ramiz!

```console
$ cargo test
   Compiling rectangle v0.1.0 (file:///projects/rectangle)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.66s
     Running unittests src/lib.rs (target/debug/deps/rectangle-6584c4561e48942e)

running 1 test
test tests::larger_can_hold_smaller ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests rectangle

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

U o'tdi! Yana bitta test qo'shamiz, bu safar kichikroq to'rtburchak kattaroq to'rtburchakni sig'dira olmasligini tasdiqlaymiz:

**Fayl nomi: src/lib.rs**

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn larger_can_hold_smaller() {
        // --snip--
    }

    #[test]
    fn smaller_cannot_hold_larger() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };

        assert!(!smaller.can_hold(&larger));
    }
}
```

Bu holda `can_hold` funksiyasining to'g'ri natijasi `false` bo'lgani uchun, uni `assert!` makrosiga berishdan oldin bu natijani inkor qilishimiz kerak. Natijada `can_hold` `false` qaytarsa, testimiz o'tadi:

```console
$ cargo test
   Compiling rectangle v0.1.0 (file:///projects/rectangle)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.66s
     Running unittests src/lib.rs (target/debug/deps/rectangle-6584c4561e48942e)

running 2 tests
test tests::larger_can_hold_smaller ... ok
test tests::smaller_cannot_hold_larger ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests rectangle

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Ikkita test o'tdi! Endi kodimizga bug kiritsak, test natijalarimiz qanday bo'lishini ko'ramiz. `can_hold` metodining implementatsiyasini o'zgartirib, kengliklarni solishtirishdagi katta belgisini (`>`) kichik belgisiga (`<`) almashtiramiz:

<img src="img/ferris/not-desired-behavior.svg" width="50" alt="Ferris"> *Bu kod kutilgan natijani bermaydi.*

```rust,ignore
// --snip--
impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width < other.width && self.height > other.height
    }
}
```

Endi testlarni ishga tushirsak, quyidagi natija chiqadi:

```console
$ cargo test
   Compiling rectangle v0.1.0 (file:///projects/rectangle)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.66s
     Running unittests src/lib.rs (target/debug/deps/rectangle-6584c4561e48942e)

running 2 tests
test tests::larger_can_hold_smaller ... FAILED
test tests::smaller_cannot_hold_larger ... ok

failures:

---- tests::larger_can_hold_smaller stdout ----

thread 'tests::larger_can_hold_smaller' (6020788) panicked at src/lib.rs:28:9:
assertion failed: larger.can_hold(&smaller)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::larger_can_hold_smaller

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

Testlarimiz bugni ushladi! `larger.width` `8` va `smaller.width` `5` bo'lgani uchun, `can_hold` dagi kengliklarni solishtirish endi `false` qaytaradi: 8 soni 5 dan kichik emas.

## Tenglikni `assert_eq!` va `assert_ne!` bilan tekshirish

Funksionallikni tekshirishning keng tarqalgan usuli testlanayotgan kod natijasi kod qaytarishi kerak deb kutgan qiymatingizga tengligini tekshirish. Buni `assert!` makrosidan foydalanib va unga `==` operatori ishlatilgan ifodani berib qilishingiz mumkin. Biroq bu shunchalik keng tarqalgan testki, standart kutubxona uni qulayroq bajarish uchun ikkita makro taqdim etadi: `assert_eq!` va `assert_ne!`. Bu makrolar ikkita argumentni mos ravishda tenglikka yoki tengsizlikka solishtiradi. Tasdiq bajarilmasa, ular ikkala qiymatni ham chiqaradi, bu esa test *nega* yiqilganini ko'rishni osonlashtiradi. `assert!` makrosi esa, aksincha, `==` ifodasi uchun `false` qiymatini olganini ko'rsatadi xolos va `false` qiymatiga olib kelgan qiymatlarni chiqarmaydi.

11-7-listingda parametriga `2` qo'shadigan `add_two` nomli funksiya yozamiz va keyin bu funksiyani `assert_eq!` makrosi yordamida testlaymiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn add_two(a: u64) -> u64 {
    a + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_adds_two() {
        let result = add_two(2);
        assert_eq!(result, 4);
    }
}
```

*11-7-listing: `add_two` funksiyasini `assert_eq!` makrosi yordamida testlash*

U o'tishini tekshiramiz!

```console
$ cargo test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.58s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 1 test
test tests::it_adds_two ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`add_two(2)` chaqiruvi natijasini saqlaydigan `result` nomli o'zgaruvchi yaratamiz. Keyin `assert_eq!` makrosiga argument sifatida `result` va `4` ni beramiz. Bu test uchun natija qatori `test tests::it_adds_two ... ok`, `ok` matni esa testimiz o'tganini bildiradi!

`assert_eq!` yiqilganda qanday ko'rinishini ko'rish uchun kodimizga bug kiritamiz. `add_two` funksiyasining implementatsiyasini `3` qo'shadigan qilib o'zgartiring:

<img src="img/ferris/not-desired-behavior.svg" width="50" alt="Ferris"> *Bu kod kutilgan natijani bermaydi.*

```rust,ignore
pub fn add_two(a: u64) -> u64 {
    a + 3
}
```

Testlarni yana ishga tushiring:

```console
$ cargo test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.61s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 1 test
test tests::it_adds_two ... FAILED

failures:

---- tests::it_adds_two stdout ----

thread 'tests::it_adds_two' (6020955) panicked at src/lib.rs:12:9:
assertion `left == right` failed
  left: 5
 right: 4
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::it_adds_two

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

Testimiz bugni ushladi! `tests::it_adds_two` testi yiqildi va xabar bizga bajarilmagan tasdiq `left == right` ekanini hamda `left` va `right` qiymatlari qandayligini aytadi. Bu xabar debug qilishni boshlashga yordam beradi: `add_two(2)` chaqiruvi natijasi turgan `left` argumenti `5`, `right` argumenti esa `4` edi. Testlar ko'p bo'lganda bu ayniqsa foydali bo'lishini tasavvur qilishingiz mumkin.

E'tibor bering, ba'zi tillar va test freymvorklarida tenglikni tasdiqlash funksiyalarining parametrlari `expected` va `actual` deb ataladi va argumentlarni qanday tartibda berishimiz muhim. Rustda esa ular `left` va `right` deb ataladi va biz kutgan qiymat bilan kod bergan qiymatni qaysi tartibda ko'rsatishimiz muhim emas. Bu testdagi tasdiqni `assert_eq!(4, result)` deb ham yozishimiz mumkin edi, natijada `` assertion `left == right` failed `` ko'rsatilgan xuddi shu xabar chiqardi.

`assert_ne!` makrosi biz bergan ikkita qiymat teng bo'lmasa o'tadi, teng bo'lsa yiqiladi. Bu makro qiymat qanday *bo'lishini* aniq bilmasak-u, lekin u aniq qanday *bo'lmasligi* kerakligini bilsak, eng foydali. Masalan, kirish qiymatini albatta qandaydir o'zgartiradigan funksiyani testlayotgan bo'lsak-u, lekin kirish qiymati qanday o'zgarishi testlarni haftaning qaysi kunida ishga tushirishimizga bog'liq bo'lsa, tasdiqlashning eng yaxshi usuli funksiya natijasi kirish qiymatiga teng emasligi bo'lishi mumkin.

Ichkarida `assert_eq!` va `assert_ne!` makrolari mos ravishda `==` va `!=` operatorlaridan foydalanadi. Tasdiqlar bajarilmasa, bu makrolar argumentlarini debug formatlash yordamida chiqaradi, demak, solishtirilayotgan qiymatlar `PartialEq` va `Debug` traitlarini implement qilishi shart. Hamma primitiv turlar va standart kutubxona turlarining aksariyati bu traitlarni implement qiladi. O'zingiz aniqlagan structlar va enumlarning tengligini tasdiqlash uchun `PartialEq` ni implement qilishingiz kerak bo'ladi. Tasdiq bajarilmaganda qiymatlarni chiqarish uchun `Debug` ni ham implement qilishingiz kerak. 5-bobdagi 5-12-listingda aytilganidek, ikkala trait ham derive qilinadigan bo'lgani uchun, bu odatda struct yoki enum ta'rifingizga `#[derive(PartialEq, Debug)]` annotatsiyasini qo'shishdek oson. Bu va boshqa derive qilinadigan traitlar haqida batafsilroq ma'lumot uchun C ilovadagi [“Derive qilinadigan traitlar”][derivable-traits] ga qarang.

## O'z xato xabaringizni qo'shish

`assert!`, `assert_eq!` va `assert_ne!` makrolariga ixtiyoriy argumentlar sifatida yiqilish xabari bilan birga chiqariladigan maxsus xabarni ham qo'shishingiz mumkin. Majburiy argumentlardan keyin ko'rsatilgan hamma argumentlar `format!` makrosiga uzatiladi (u 8-bobning [“`+` yoki `format!` bilan birlashtirish”][concatenating] bo'limida muhokama qilingan), shuning uchun `{}` o'rinbosarlari bor format stringini va shu o'rinbosarlarga qo'yiladigan qiymatlarni berishingiz mumkin. Maxsus xabarlar tasdiq nimani bildirishini hujjatlashtirish uchun foydali: test yiqilganda, kodda qanday muammo borligini yaxshiroq tushunasiz.

Masalan, odamlarga ismi bilan salom beradigan funksiyamiz bor va funksiyaga bergan ismimiz natijada ko'rinishini testlamoqchimiz deylik:

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn greeting(name: &str) -> String {
    format!("Hello {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_contains_name() {
        let result = greeting("Carol");
        assert!(result.contains("Carol"));
    }
}
```

Bu dasturga qo'yiladigan talablar hali kelishilmagan va biz salomlashish boshidagi `Hello` matni o'zgarishiga deyarli aminmiz. Talablar o'zgarganda testni yangilashga majbur bo'lmaslikka qaror qildik, shuning uchun `greeting` funksiyasi qaytargan qiymatga aniq tenglikni tekshirish o'rniga, natijada kirish parametrining matni borligini tasdiqlaymiz.

Endi standart test yiqilishi qanday ko'rinishini ko'rish uchun `greeting` ni `name` ni qo'shmaydigan qilib o'zgartirib, bu kodga bug kiritamiz:

<img src="img/ferris/not-desired-behavior.svg" width="50" alt="Ferris"> *Bu kod kutilgan natijani bermaydi.*

```rust,ignore
pub fn greeting(name: &str) -> String {
    String::from("Hello!")
}
```

Bu testni ishga tushirish quyidagi natijani beradi:

```console
$ cargo test
   Compiling greeter v0.1.0 (file:///projects/greeter)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.91s
     Running unittests src/lib.rs (target/debug/deps/greeter-170b942eb5bf5e3a)

running 1 test
test tests::greeting_contains_name ... FAILED

failures:

---- tests::greeting_contains_name stdout ----

thread 'tests::greeting_contains_name' (6021143) panicked at src/lib.rs:12:9:
assertion failed: result.contains("Carol")
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::greeting_contains_name

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

Bu natija faqat tasdiq bajarilmaganini va u qaysi qatorda ekanini ko'rsatadi. Foydaliroq yiqilish xabari `greeting` funksiyasidan kelgan qiymatni chiqargan bo'lardi. `greeting` funksiyasidan olgan haqiqiy qiymatimiz qo'yilgan o'rinbosari bor format stringidan iborat maxsus yiqilish xabarini qo'shamiz:

```rust,ignore
    #[test]
    fn greeting_contains_name() {
        let result = greeting("Carol");
        assert!(
            result.contains("Carol"),
            "Greeting did not contain name, value was `{result}`"
        );
    }
```

Endi testni ishga tushirsak, ma'lumotga boyroq xato xabarini olamiz:

```console
$ cargo test
   Compiling greeter v0.1.0 (file:///projects/greeter)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.93s
     Running unittests src/lib.rs (target/debug/deps/greeter-170b942eb5bf5e3a)

running 1 test
test tests::greeting_contains_name ... FAILED

failures:

---- tests::greeting_contains_name stdout ----

thread 'tests::greeting_contains_name' (6021333) panicked at src/lib.rs:12:9:
Greeting did not contain name, value was `Hello!`
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::greeting_contains_name

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

Test natijasida haqiqatda olgan qiymatimizni ko'ramiz, bu esa biz kutgan narsa o'rniga nima bo'lganini debug qilishga yordam beradi.

## Panicni `should_panic` bilan tekshirish

Qaytariladigan qiymatlarni tekshirishdan tashqari, kodimiz xato vaziyatlarini biz kutganimizdek qayta ishlashini tekshirish ham muhim. Masalan, 9-bobdagi 9-13-listingda yaratgan `Guess` turimizni ko'ring. `Guess` dan foydalanadigan boshqa kod `Guess` instancelarida faqat 1 dan 100 gacha bo'lgan qiymatlar bo'lishi kafolatiga tayanadi. Bu oraliqdan tashqaridagi qiymat bilan `Guess` instanceini yaratishga urinish panic qilishini tekshiradigan test yozishimiz mumkin.

Buning uchun test funksiyamizga `should_panic` atributini qo'shamiz. Funksiya ichidagi kod panic qilsa, test o'tadi, funksiya ichidagi kod panic qilmasa, test yiqiladi.

11-8-listingda `Guess::new` ning xato vaziyatlari biz kutganda yuz berishini tekshiradigan test ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100, got {value}.");
        }

        Guess { value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn greater_than_100() {
        Guess::new(200);
    }
}
```

*11-8-listing: Shart `panic!` ga olib kelishini testlash*

`#[should_panic]` atributini `#[test]` atributidan keyin va u tegishli test funksiyasidan oldin qo'yamiz. Bu test o'tgandagi natijani ko'ramiz:

```console
$ cargo test
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.58s
     Running unittests src/lib.rs (target/debug/deps/guessing_game-57d70c3acb738f4d)

running 1 test
test tests::greater_than_100 - should panic ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests guessing_game

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Yaxshi! Endi `new` funksiyasi qiymat 100 dan katta bo'lsa panic qiladigan shartni olib tashlab, kodimizga bug kiritamiz:

<img src="img/ferris/not-desired-behavior.svg" width="50" alt="Ferris"> *Bu kod kutilgan natijani bermaydi.*

```rust,ignore
// --snip--
impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 {
            panic!("Guess value must be between 1 and 100, got {value}.");
        }

        Guess { value }
    }
}
```

11-8-listingdagi testni ishga tushirsak, u yiqiladi:

```console
$ cargo test
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.62s
     Running unittests src/lib.rs (target/debug/deps/guessing_game-57d70c3acb738f4d)

running 1 test
test tests::greater_than_100 - should panic ... FAILED

failures:

---- tests::greater_than_100 stdout ----
note: test did not panic as expected at src/lib.rs:21:8

failures:
    tests::greater_than_100

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

Bu holda unchalik foydali xabar olmaymiz, lekin test funksiyasiga qarasak, u `#[should_panic]` bilan belgilanganini ko'ramiz. Test yiqilgani test funksiyasidagi kod panicga olib kelmaganini bildiradi.

`should_panic` dan foydalanadigan testlar noaniq bo'lishi mumkin. `should_panic` testi biz kutgandan boshqa sabab bilan panic qilsa ham o'tib ketadi. `should_panic` testlarini aniqroq qilish uchun `should_panic` atributiga ixtiyoriy `expected` parametrini qo'shishimiz mumkin. Test harness yiqilish xabarida berilgan matn borligiga ishonch hosil qiladi. Masalan, 11-9-listingdagi `Guess` ning o'zgartirilgan kodini ko'ring, unda `new` funksiyasi qiymat juda kichik yoki juda katta ekaniga qarab turli xabarlar bilan panic qiladi.

**Fayl nomi: src/lib.rs**

```rust,ignore
// --snip--

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 {
            panic!(
                "Guess value must be greater than or equal to 1, got {value}."
            );
        } else if value > 100 {
            panic!(
                "Guess value must be less than or equal to 100, got {value}."
            );
        }

        Guess { value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "less than or equal to 100")]
    fn greater_than_100() {
        Guess::new(200);
    }
}
```

*11-9-listing: Panic xabarida ko'rsatilgan qism string bor `panic!` ni testlash*

Bu test o'tadi, chunki `should_panic` atributining `expected` parametriga qo'ygan qiymatimiz `Guess::new` funksiyasi panic qiladigan xabarning qism stringi. Kutilayotgan panic xabarini butunligicha ko'rsatishimiz ham mumkin edi, bu holda u `Guess value must be less than or equal to 100, got 200` bo'lardi. Nimani ko'rsatishingiz panic xabarining qancha qismi noyob yoki dinamik ekaniga va testingiz qanchalik aniq bo'lishini xohlashingizga bog'liq. Bu holda test funksiyasidagi kod `else if value > 100` holatini bajarishini ta'minlash uchun panic xabarining qism stringi yetarli.

`expected` xabari bor `should_panic` testi yiqilganda nima bo'lishini ko'rish uchun `if value < 1` va `else if value > 100` bloklarining tanalarini almashtirib, kodimizga yana bug kiritamiz:

<img src="img/ferris/not-desired-behavior.svg" width="50" alt="Ferris"> *Bu kod kutilgan natijani bermaydi.*

```rust,ignore
        if value < 1 {
            panic!(
                "Guess value must be less than or equal to 100, got {value}."
            );
        } else if value > 100 {
            panic!(
                "Guess value must be greater than or equal to 1, got {value}."
            );
        }
```

Bu safar `should_panic` testini ishga tushirsak, u yiqiladi:

```console
$ cargo test
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.66s
     Running unittests src/lib.rs (target/debug/deps/guessing_game-57d70c3acb738f4d)

running 1 test
test tests::greater_than_100 - should panic ... FAILED

failures:

---- tests::greater_than_100 stdout ----

thread 'tests::greater_than_100' (6021675) panicked at src/lib.rs:12:13:
Guess value must be greater than or equal to 1, got 200.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
note: panic did not contain expected string
      panic message: "Guess value must be greater than or equal to 1, got 200."
 expected substring: "less than or equal to 100"

failures:
    tests::greater_than_100

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

Yiqilish xabari bu test haqiqatan ham biz kutganimizdek panic qilganini, lekin panic xabarida kutilgan `less than or equal to 100` stringi bo'lmaganini ko'rsatadi. Bu holda olgan panic xabarimiz `Guess value must be greater than or equal to 1, got 200` edi. Endi bugimiz qayerda ekanini aniqlashni boshlashimiz mumkin!

## Testlarda `Result<T, E>` dan foydalanish

Shu paytgacha hamma testlarimiz yiqilganda panic qiladi. `Result<T, E>` dan foydalanadigan testlar ham yozishimiz mumkin! 11-1-listingdagi test `Result<T, E>` dan foydalanadigan va panic qilish o'rniga `Err` qaytaradigan qilib qayta yozildi:

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() -> Result<(), String> {
        let result = add(2, 2);

        if result == 4 {
            Ok(())
        } else {
            Err(String::from("two plus two does not equal four"))
        }
    }
}
```

`it_works` funksiyasining qaytarish turi endi `Result<(), String>`. Funksiya tanasida `assert_eq!` makrosini chaqirish o'rniga, test o'tganda `Ok(())`, yiqilganda esa ichida `String` bor `Err` qaytaramiz.

Testlarni `Result<T, E>` qaytaradigan qilib yozish testlar tanasida so'roq belgisi operatoridan foydalanish imkonini beradi, bu esa ichidagi biror amal `Err` variantini qaytarsa yiqilishi kerak bo'lgan testlarni yozishning qulay usuli bo'lishi mumkin.

`Result<T, E>` dan foydalanadigan testlarda `#[should_panic]` annotatsiyasini ishlatib bo'lmaydi. Amal `Err` variantini qaytarishini tasdiqlash uchun `Result<T, E>` qiymatida so'roq belgisi operatoridan *foydalanmang*. Buning o'rniga `assert!(value.is_err())` dan foydalaning.

Testlar yozishning bir nechta usulini bilganingizdan keyin, testlarimizni ishga tushirganimizda nima bo'layotganini ko'rib chiqamiz va `cargo test` bilan ishlatishimiz mumkin bo'lgan turli opsiyalarni o'rganamiz.

[concatenating]: ch08-02-strings.md#concatenating-with--or-format
[bench]: https://doc.rust-lang.org/unstable-book/library-features/test.html
[ignoring]: ch11-02-running-tests.md#ignoring-tests-unless-specifically-requested
[subset]: ch11-02-running-tests.md#running-a-subset-of-tests-by-name
[controlling-how-tests-are-run]: ch11-02-running-tests.md#controlling-how-tests-are-run
[derivable-traits]: appendix-03-derivable-traits.md
[doc-comments]: ch14-02-publishing-to-crates-io.md#documentation-comments-as-tests
[paths-for-referring-to-an-item-in-the-module-tree]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.md

---

[← 11-bob. Avtomatik testlar yozish](ch11-00-testing.md) | [Mundarija](README.md) | [11.2. Testlarning ishga tushishini boshqarish →](ch11-02-running-tests.md)
