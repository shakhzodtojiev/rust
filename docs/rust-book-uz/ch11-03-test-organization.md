# 11.3. Testlarni tashkil qilish

Bob boshida aytilganidek, testlash murakkab soha va turli odamlar turli atamalar va tashkil qilish usullaridan foydalanadi. Rust hamjamiyati testlarni ikkita asosiy toifaga ajratadi: unit testlar va integratsion testlar. *Unit testlar* kichik va aniqroq maqsadga qaratilgan bo'ladi, bir vaqtda bitta modulni alohida testlaydi va private interfeyslarni ham testlay oladi. *Integratsion testlar* kutubxonangizdan butunlay tashqarida turadi va kodingizdan boshqa har qanday tashqi kod kabi foydalanadi: faqat public interfeysni ishlatadi va har bir testda bir nechta modulni tekshirishi mumkin.

Kutubxonangizning qismlari alohida va birgalikda siz kutgan ishni bajarishini ta'minlash uchun ikkala turdagi testlarni ham yozish muhim.

## Unit testlar

Unit testlarning maqsadi kod qayerda kutilganidek ishlayotganini va qayerda ishlamayotganini tez topish uchun kodning har bir bo'lagini qolgan koddan alohida testlash. Unit testlarni *src* papkasida, ular testlaydigan kod bilan birga har bir faylga joylaysiz. Kelishuvga ko'ra, har bir faylda test funksiyalari turadigan `tests` nomli modul yaratiladi va modul `cfg(test)` bilan belgilanadi.

### `tests` moduli va `#[cfg(test)]`

`tests` modulidagi `#[cfg(test)]` annotatsiyasi Rustga test kodini `cargo build` ni ishga tushirganingizda emas, faqat `cargo test` ni ishga tushirganingizda kompilyatsiya qilish va ishga tushirishni aytadi. Bu faqat kutubxonani yig'moqchi bo'lganingizda kompilyatsiya vaqtini tejaydi va testlar kiritilmagani uchun kompilyatsiya natijasida joyni tejaydi. Integratsion testlar boshqa papkaga joylangani uchun ularga `#[cfg(test)]` annotatsiyasi kerak emasligini ko'rasiz. Biroq unit testlar kod bilan bir xil fayllarga joylangani uchun, ular kompilyatsiya natijasiga kiritilmasligi kerakligini ko'rsatish uchun `#[cfg(test)]` dan foydalanasiz.

Eslang, bu bobning birinchi bo'limida yangi `adder` loyihasini yaratganimizda, Cargo biz uchun mana bu kodni hosil qilgan edi:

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

Avtomatik hosil qilingan `tests` modulidagi `cfg` atributi *configuration* (konfiguratsiya) so'zini bildiradi va Rustga keyingi element faqat ma'lum konfiguratsiya opsiyasi berilganda kiritilishi kerakligini aytadi. Bu holda konfiguratsiya opsiyasi `test`, uni testlarni kompilyatsiya qilish va ishga tushirish uchun Rust taqdim etadi. `cfg` atributidan foydalangani uchun Cargo test kodimizni faqat testlarni `cargo test` bilan atayin ishga tushirganimizda kompilyatsiya qiladi. Bunga `#[test]` bilan belgilangan funksiyalardan tashqari, shu modul ichida bo'lishi mumkin bo'lgan yordamchi funksiyalar ham kiradi.

### Private funksiyalarni test qilish

Private funksiyalarni to'g'ridan-to'g'ri testlash kerakmi yoki yo'qmi, testlash hamjamiyatida bu haqda bahslar bor va boshqa tillar private funksiyalarni testlashni qiyin yoki imkonsiz qiladi. Qaysi testlash qarashiga amal qilishingizdan qat'i nazar, Rustning maxfiylik qoidalari private funksiyalarni testlash imkonini beradi. Private `internal_adder` funksiyasi bor 11-12-listingdagi kodni ko'ring.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn add_two(a: u64) -> u64 {
    internal_adder(a, 2)
}

fn internal_adder(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal() {
        let result = internal_adder(2, 2);
        assert_eq!(result, 4);
    }
}
```

*11-12-listing: Private funksiyani testlash*

E'tibor bering, `internal_adder` funksiyasi `pub` deb belgilanmagan. Testlar shunchaki Rust kodi, `tests` moduli esa shunchaki yana bir modul. [“Modul daraxtidagi elementga murojaat qilish yo'llari”][paths] bo'limida muhokama qilganimizdek, bola modullardagi elementlar o'z ajdod modullaridagi elementlardan foydalana oladi. Bu testda `use super::*` bilan `tests` modulining ota moduliga tegishli hamma elementlarni scopega olib kiramiz va keyin test `internal_adder` ni chaqira oladi. Private funksiyalarni testlash kerak emas deb hisoblasangiz, Rustda sizni bunga majburlaydigan hech narsa yo'q.

## Integratsion testlar

Rustda integratsion testlar kutubxonangizdan butunlay tashqarida turadi. Ular kutubxonangizdan boshqa har qanday kod kabi foydalanadi, demak, faqat kutubxonangizning public API qismi bo'lgan funksiyalarni chaqira oladi. Ularning maqsadi kutubxonangizning ko'p qismlari birgalikda to'g'ri ishlashini testlash. O'zicha to'g'ri ishlaydigan kod bo'laklari birlashtirilganda muammoga uchrashi mumkin, shuning uchun birlashtirilgan kodni testlar bilan qamrab olish ham muhim. Integratsion testlar yaratish uchun avval sizga *tests* papkasi kerak.

### *tests* papkasi

Loyiha papkamizning yuqori darajasida, *src* yonida *tests* papkasini yaratamiz. Cargo integratsion test fayllarini shu papkadan qidirishni biladi. Keyin xohlagancha test fayllari yaratishimiz mumkin va Cargo har bir faylni alohida crate sifatida kompilyatsiya qiladi.

Integratsion test yaratamiz. 11-12-listingdagi kod hali *src/lib.rs* faylida turgan holda, *tests* papkasini yarating va *tests/integration_test.rs* nomli yangi fayl yarating. Papkangiz tuzilmasi quyidagicha ko'rinishi kerak:

```text
adder
├── Cargo.lock
├── Cargo.toml
├── src
│   └── lib.rs
└── tests
    └── integration_test.rs
```

*tests/integration_test.rs* fayliga 11-13-listingdagi kodni kiriting.

**Fayl nomi: tests/integration_test.rs**

```rust,ignore
use adder::add_two;

#[test]
fn it_adds_two() {
    let result = add_two(2);
    assert_eq!(result, 4);
}
```

*11-13-listing: `adder` cratedagi funksiyaning integratsion testi*

*tests* papkasidagi har bir fayl alohida crate, shuning uchun kutubxonamizni har bir test cratening scopeiga olib kirishimiz kerak. Shu sababli kodning boshiga `use adder::add_two;` ni qo'shamiz, unit testlarda bunga ehtiyoj yo'q edi.

*tests/integration_test.rs* dagi hech bir kodni `#[cfg(test)]` bilan belgilashimiz shart emas. Cargo *tests* papkasiga alohida munosabatda bo'ladi va bu papkadagi fayllarni faqat `cargo test` ni ishga tushirganimizda kompilyatsiya qiladi. Endi `cargo test` ni ishga tushiring:

```console
$ cargo test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.31s
     Running unittests src/lib.rs (target/debug/deps/adder-1082c4b063a8fbe6)

running 1 test
test tests::internal ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/integration_test.rs (target/debug/deps/integration_test-1082c4b063a8fbe6)

running 1 test
test it_adds_two ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Natijaning uchta bo'limi unit testlar, integratsion test va hujjat testlaridan iborat. E'tibor bering, bo'limdagi biror test yiqilsa, keyingi bo'limlar ishga tushirilmaydi. Masalan, unit test yiqilsa, integratsion va hujjat testlari uchun natija bo'lmaydi, chunki bu testlar faqat hamma unit testlar o'tsagina ishga tushiriladi.

Unit testlar uchun birinchi bo'lim shu paytgacha ko'rib kelganimiz bilan bir xil: har bir unit test uchun bitta qator (biri 11-12-listingda qo'shgan `internal` nomli testimiz) va keyin unit testlar uchun xulosa qatori.

Integratsion testlar bo'limi `Running tests/integration_test.rs` qatori bilan boshlanadi. Keyin shu integratsion testdagi har bir test funksiyasi uchun bitta qator va `Doc-tests adder` bo'limi boshlanishidan oldin integratsion test natijalarining xulosa qatori turadi.

Har bir integratsion test faylining o'z bo'limi bor, shuning uchun *tests* papkasiga yana fayllar qo'shsak, integratsion test bo'limlari ham ko'payadi.

Test funksiyasining nomini `cargo test` ga argument sifatida ko'rsatib, ma'lum integratsion test funksiyasini baribir ishga tushira olamiz. Ma'lum integratsion test faylidagi hamma testlarni ishga tushirish uchun `cargo test` ning `--test` argumentidan va undan keyin fayl nomidan foydalaning:

```console
$ cargo test --test integration_test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.64s
     Running tests/integration_test.rs (target/debug/deps/integration_test-82e7799c1bc62298)

running 1 test
test it_adds_two ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Bu buyruq faqat *tests/integration_test.rs* faylidagi testlarni ishga tushiradi.

### Integratsion testlarda ichki modullar

Integratsion testlar ko'paygani sari ularni tartibga solish uchun *tests* papkasida ko'proq fayl yaratishni xohlashingiz mumkin. Masalan, test funksiyalarini ular testlaydigan funksionallik bo'yicha guruhlashingiz mumkin. Avval aytilganidek, *tests* papkasidagi har bir fayl o'zining alohida crate sifatida kompilyatsiya qilinadi. Bu oxirgi foydalanuvchilar crateingizdan foydalanadigan usulga yaqinroq bo'lgan alohida scopelar yaratish uchun foydali. Biroq bu *tests* papkasidagi fayllarning xatti-harakati, 7-bobda kodni modullar va fayllarga ajratish haqida o'rganganingizdek, *src* dagi fayllarnikidan farq qilishini bildiradi.

*tests* papkasidagi fayllarning boshqacha xatti-harakati bir nechta integratsion test faylida ishlatiladigan yordamchi funksiyalar to'plamingiz bo'lganda va ularni umumiy modulga ajratib olish uchun 7-bobning [“Modullarni alohida fayllarga ajratish”][separating-modules-into-files] bo'limidagi qadamlarga amal qilmoqchi bo'lganingizda ayniqsa seziladi. Masalan, *tests/common.rs* faylini yaratib, unga `setup` nomli funksiyani joylasak, `setup` ga bir nechta test faylidagi bir nechta test funksiyasidan chaqirmoqchi bo'lgan kodimizni qo'shishimiz mumkin:

**Fayl nomi: tests/common.rs**

```rust,ignore
pub fn setup() {
    // kutubxonangiz testlariga xos tayyorlov kodi shu yerda bo'ladi
}
```

Testlarni yana ishga tushirsak, *common.rs* faylida hech qanday test funksiyasi bo'lmasa va `setup` funksiyasini hech qayerdan chaqirmagan bo'lsak ham, test natijasida shu fayl uchun yangi bo'limni ko'ramiz:

```console
$ cargo test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.89s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 1 test
test tests::internal ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/common.rs (target/debug/deps/common-92948b65e88960b4)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/integration_test.rs (target/debug/deps/integration_test-92948b65e88960b4)

running 1 test
test it_adds_two ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`common` ning test natijalarida `running 0 tests` bilan ko'rinishi biz xohlagan narsa emas. Biz faqat boshqa integratsion test fayllari bilan umumiy koddan foydalanmoqchi edik. `common` test natijasida ko'rinmasligi uchun *tests/common.rs* ni yaratish o'rniga *tests/common/mod.rs* ni yaratamiz. Endi loyiha papkasi quyidagicha ko'rinadi:

```text
├── Cargo.lock
├── Cargo.toml
├── src
│   └── lib.rs
└── tests
    ├── common
    │   └── mod.rs
    └── integration_test.rs
```

Bu Rust ham tushunadigan eskiroq nomlash kelishuvi, uni 7-bobning [“Muqobil fayl yo'llari”][alt-paths] bo'limida aytib o'tgan edik. Faylni shunday nomlash Rustga `common` modulini integratsion test fayli deb hisoblamaslikni aytadi. `setup` funksiyasining kodini *tests/common/mod.rs* ga ko'chirib, *tests/common.rs* faylini o'chirsak, test natijasida bu bo'lim endi ko'rinmaydi. *tests* papkasining ichki papkalaridagi fayllar alohida crate sifatida kompilyatsiya qilinmaydi va ularning test natijasida bo'limlari bo'lmaydi.

*tests/common/mod.rs* ni yaratganimizdan keyin uni istalgan integratsion test faylidan modul sifatida ishlata olamiz. *tests/integration_test.rs* dagi `it_adds_two` testidan `setup` funksiyasini chaqirishga misol:

**Fayl nomi: tests/integration_test.rs**

```rust,ignore
use adder::add_two;

mod common;

#[test]
fn it_adds_two() {
    common::setup();

    let result = add_two(2);
    assert_eq!(result, 4);
}
```

E'tibor bering, `mod common;` e'loni 7-21-listingda ko'rsatgan modul e'lonimiz bilan bir xil. Keyin test funksiyasida `common::setup()` funksiyasini chaqira olamiz.

### Binary cratelar uchun integratsion testlar

Loyihamiz faqat *src/main.rs* fayli bor va *src/lib.rs* fayli yo'q binary crate bo'lsa, *tests* papkasida integratsion testlar yaratib, *src/main.rs* faylida aniqlangan funksiyalarni `use` statementi bilan scopega olib kira olmaymiz. Boshqa cratelar ishlatishi mumkin bo'lgan funksiyalarni faqat kutubxona cratelar taqdim etadi, binary cratelar esa o'zi mustaqil ishga tushirish uchun mo'ljallangan.

Bu binary fayl beradigan Rust loyihalarida *src/lib.rs* faylidagi mantiqni chaqiradigan oddiy *src/main.rs* fayli bo'lishining sabablaridan biri. Shu tuzilma bilan integratsion testlar muhim funksionallikni `use` yordamida olib, kutubxona crateini testlay *oladi*. Muhim funksionallik ishlasa, *src/main.rs* faylidagi oz miqdordagi kod ham ishlaydi va bu oz miqdordagi kodni testlash shart emas.

## Xulosa

Rustning testlash imkoniyatlari kod qanday ishlashi kerakligini ko'rsatish usulini beradi, shunda o'zgartirishlar kiritsangiz ham, u siz kutgandek ishlashda davom etishini ta'minlaysiz. Unit testlar kutubxonaning turli qismlarini alohida tekshiradi va private implementatsiya tafsilotlarini testlay oladi. Integratsion testlar kutubxonaning ko'p qismlari birgalikda to'g'ri ishlashini tekshiradi va kodni tashqi kod ishlatadigandek testlash uchun kutubxonaning public APIsidan foydalanadi. Rustning turlar tizimi va ownership qoidalari ba'zi turdagi buglarning oldini olishga yordam bersa ham, kodingiz qanday ishlashi kerakligiga bog'liq mantiqiy buglarni kamaytirish uchun testlar baribir muhim.

Bu bobda va oldingi boblarda olgan bilimlaringizni birlashtirib, loyiha ustida ishlaymiz!

[paths]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.md
[separating-modules-into-files]: ch07-05-separating-modules-into-different-files.md
[alt-paths]: ch07-05-separating-modules-into-different-files.md#alternate-file-paths

---

[← 11.2. Testlarning ishga tushishini boshqarish](ch11-02-running-tests.md) | [Mundarija](README.md) | [12-bob. I/O loyihasi: buyruqlar qatori dasturini yaratish →](ch12-00-an-io-project.md)
