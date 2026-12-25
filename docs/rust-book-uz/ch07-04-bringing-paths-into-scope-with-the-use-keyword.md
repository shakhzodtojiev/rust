# 7.4. Yo'llarni `use` kalit so'zi bilan scopega olib kirish

Funksiyalarni chaqirish uchun yo'llarni to'liq yozish noqulay va takroriy tuyulishi mumkin. 7-7-listingda `add_to_waitlist` funksiyasiga mutlaq yo'lni tanlasak ham, nisbiy yo'lni tanlasak ham, `add_to_waitlist` ni har safar chaqirmoqchi bo'lganimizda `front_of_house` va `hosting` ni ham ko'rsatishimiz kerak edi. Yaxshiyamki, bu jarayonni soddalashtirish usuli bor: `use` kalit so'zi bilan yo'lga bir marta qisqa nom yaratib, keyin scopening qolgan hamma joyida shu qisqaroq nomdan foydalanishimiz mumkin.

7-11-listingda `crate::front_of_house::hosting` modulini `eat_at_restaurant` funksiyasining scopeiga olib kiramiz, shunda `eat_at_restaurant` da `add_to_waitlist` funksiyasini chaqirish uchun faqat `hosting::add_to_waitlist` ni ko'rsatish kifoya qiladi.

**Fayl nomi: src/lib.rs**

```rust,ignore
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

*7-11-listing: Modulni `use` bilan scopega olib kirish*

Scopega `use` va yo'lni qo'shish fayl tizimida simvolik havola (symbolic link) yaratishga o'xshaydi. Crate ildiziga `use crate::front_of_house::hosting` ni qo'shsak, `hosting` endi shu scopeda, xuddi `hosting` moduli crate ildizida aniqlangandek, yaroqli nom bo'ladi. `use` bilan scopega olib kirilgan yo'llar ham boshqa yo'llar kabi maxfiylikni tekshiradi.

E'tibor bering, `use` qisqa nomni faqat shu `use` yozilgan scope uchun yaratadi. 7-12-listing `eat_at_restaurant` funksiyasini `customer` nomli yangi bola modulga ko'chiradi, bu esa endi `use` statementidan boshqa scope, shuning uchun funksiya tanasi kompilyatsiya bo'lmaydi.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

use crate::front_of_house::hosting;

mod customer {
    pub fn eat_at_restaurant() {
        hosting::add_to_waitlist();
    }
}
```

*7-12-listing: `use` statementi faqat o'zi turgan scopeda amal qiladi.*

Kompilyator xatosi qisqa nom `customer` moduli ichida endi amal qilmasligini ko'rsatadi:

```console
$ cargo build
   Compiling restaurant v0.1.0 (file:///projects/restaurant)
error[E0433]: cannot find module or crate `hosting` in this scope
  --> src/lib.rs:11:9
   |
11 |         hosting::add_to_waitlist();
   |         ^^^^^^^ use of unresolved module or unlinked crate `hosting`
   |
   = help: if you wanted to use a crate named `hosting`, use `cargo add hosting` to add it to your `Cargo.toml`
help: consider importing this module through its public re-export
   |
10 +     use crate::hosting;
   |

warning: unused import: `crate::front_of_house::hosting`
 --> src/lib.rs:7:5
  |
7 | use crate::front_of_house::hosting;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

For more information about this error, try `rustc --explain E0433`.
warning: `restaurant` (lib) generated 1 warning
error: could not compile `restaurant` (lib) due to 1 previous error; 1 warning emitted
```

E'tibor bering, `use` o'z scopeida endi ishlatilmayotgani haqida ogohlantirish ham bor! Bu muammoni tuzatish uchun `use` ni ham `customer` moduli ichiga ko'chiring yoki `customer` bola moduli ichida ota moduldagi qisqa nomga `super::hosting` orqali murojaat qiling.

<a id="creating-idiomatic-use-paths"></a>

## Idiomatik `use` yo'llarini yozish

7-11-listingda xuddi shu natijaga erishish uchun 7-13-listingdagidek `use` yo'lini `add_to_waitlist` funksiyasigacha ko'rsatish o'rniga, nega `use crate::front_of_house::hosting` ni ko'rsatib, keyin `eat_at_restaurant` da `hosting::add_to_waitlist` ni chaqirganimizga hayron bo'lgandirsiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

use crate::front_of_house::hosting::add_to_waitlist;

pub fn eat_at_restaurant() {
    add_to_waitlist();
}
```

*7-13-listing: `add_to_waitlist` funksiyasini `use` bilan scopega olib kirish, bu idiomatik emas*

7-11-listing ham, 7-13-listing ham bir xil vazifani bajarsa-da, funksiyani `use` bilan scopega olib kirishning idiomatik, ya'ni Rustda qabul qilingan usuli 7-11-listing. Funksiyaning ota modulini `use` bilan scopega olib kirsak, funksiyani chaqirganda ota modulni ko'rsatishimiz kerak bo'ladi. Funksiyani chaqirganda ota modulni ko'rsatish funksiya shu yerning o'zida aniqlanmaganini aniq bildiradi va shu bilan birga to'liq yo'lni takrorlashni eng kam darajaga tushiradi. 7-13-listingdagi kodda esa `add_to_waitlist` qayerda aniqlangani noaniq.

Boshqa tomondan, structlar, enumlar va boshqa elementlarni `use` bilan olib kirganda to'liq yo'lni ko'rsatish idiomatik hisoblanadi. 7-14-listing standart kutubxonadagi `HashMap` structini binary crate scopeiga olib kirishning idiomatik usulini ko'rsatadi.

**Fayl nomi: src/main.rs**

```rust
use std::collections::HashMap;

fn main() {
    let mut map = HashMap::new();
    map.insert(1, 2);
}
```

*7-14-listing: `HashMap` ni idiomatik usulda scopega olib kirish*

Bu idiomaning kuchli sababi yo'q: bu shunchaki shakllangan kelishuv va odamlar Rust kodini shunday o'qish va yozishga ko'nikib qolgan.

Bu idiomaning istisnosi bor: `use` statementlari bilan bir xil nomli ikkita elementni scopega olib kirayotgan bo'lsak, chunki Rust bunga ruxsat bermaydi. 7-15-listing nomi bir xil, lekin ota modullari har xil bo'lgan ikkita `Result` turini scopega qanday olib kirish va ularga qanday murojaat qilishni ko'rsatadi.

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::fmt;
use std::io;

fn function1() -> fmt::Result {
    // --snip--
}

fn function2() -> io::Result<()> {
    // --snip--
}
```

*7-15-listing: Bir xil nomli ikkita turni bitta scopega olib kirish uchun ularning ota modullaridan foydalanish kerak.*

Ko'rib turganingizdek, ota modullardan foydalanish ikkita `Result` turini farqlaydi. Buning o'rniga `use std::fmt::Result` va `use std::io::Result` ni ko'rsatganimizda, bitta scopeda ikkita `Result` turi bo'lib qolardi va `Result` ni ishlatganimizda Rust qaysi birini nazarda tutganimizni bilmasdi.

## `as` kalit so'zi bilan yangi nom berish

Bir xil nomli ikkita turni `use` bilan bitta scopega olib kirish muammosining yana bir yechimi bor: yo'ldan keyin `as` va tur uchun yangi lokal nomni, ya'ni *taxallusni* (alias) ko'rsatishimiz mumkin. 7-16-listing 7-15-listingdagi kodni yozishning boshqa usulini, ya'ni ikkita `Result` turidan birining nomini `as` yordamida o'zgartirishni ko'rsatadi.

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::fmt::Result;
use std::io::Result as IoResult;

fn function1() -> Result {
    // --snip--
}

fn function2() -> IoResult<()> {
    // --snip--
}
```

*7-16-listing: Turni scopega olib kirayotganda `as` kalit so'zi bilan nomini o'zgartirish*

Ikkinchi `use` statementida `std::io::Result` turi uchun yangi `IoResult` nomini tanladik, u scopega olib kirgan `std::fmt` dagi `Result` bilan ziddiyatga kirmaydi. 7-15-listing ham, 7-16-listing ham idiomatik hisoblanadi, shuning uchun tanlov o'zingizga havola!

## Nomlarni `pub use` bilan qayta eksport qilish

Nomni `use` kalit so'zi bilan scopega olib kirganimizda, nom biz import qilgan scope uchun private bo'ladi. O'sha scopedan tashqaridagi kod bu nomga xuddi shu scopeda aniqlangandek murojaat qila olishi uchun `pub` va `use` ni birlashtirishimiz mumkin. Bu usul *qayta eksport qilish* (re-exporting) deb ataladi, chunki biz elementni scopega olib kiramiz va shu bilan birga uni boshqalar o'z scopeiga olib kira oladigan qilamiz.

7-17-listing ildiz modulidagi `use` `pub use` ga o'zgartirilgan 7-11-listingdagi kodni ko'rsatadi.

**Fayl nomi: src/lib.rs**

```rust,ignore
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

*7-17-listing: `pub use` bilan nomni istalgan kod yangi scopedan foydalana oladigan qilish*

Bu o'zgarishdan oldin tashqi kod `add_to_waitlist` funksiyasini `restaurant::front_of_house::hosting::add_to_waitlist()` yo'li bilan chaqirishi kerak bo'lardi, buning uchun esa `front_of_house` moduli ham `pub` deb belgilanishi talab qilinardi. Endi bu `pub use` `hosting` modulini ildiz modulidan qayta eksport qilgani uchun, tashqi kod uning o'rniga `restaurant::hosting::add_to_waitlist()` yo'lidan foydalana oladi.

Qayta eksport qilish kodingizning ichki tuzilishi uni chaqiradigan dasturchilar soha haqida o'ylaydigan tuzilishdan farq qilganda foydali. Masalan, restoran o'xshatishimizda restoranni boshqaradigan odamlar “front of house” va “back of house” haqida o'ylaydi. Lekin restoranga kelgan mijozlar restoran qismlari haqida bunday atamalar bilan o'ylamasa kerak. `pub use` yordamida kodimizni bir tuzilish bilan yozib, boshqa tuzilishni ochib berishimiz mumkin. Bu kutubxonamizni ham uning ustida ishlaydigan dasturchilar, ham uni chaqiradigan dasturchilar uchun yaxshi tartiblangan qiladi. `pub use` ning yana bir misolini va u crateingiz hujjatlariga qanday ta'sir qilishini 14-bobning [“Qulay public API eksport qilish”][ch14-pub-use] bo'limida ko'ramiz.

## Tashqi paketlardan foydalanish

2-bobda tasodifiy sonlar olish uchun `rand` deb ataladigan tashqi paketdan foydalangan sonni topish o'yini loyihasini yozgan edik. Loyihamizda `rand` dan foydalanish uchun *Cargo.toml* ga mana bu qatorni qo'shgandik:

**Fayl nomi: Cargo.toml**

```toml
rand = "0.10.1"
```

*Cargo.toml* da `rand` ni bog'liqlik sifatida qo'shish Cargoga `rand` paketini va uning bog'liqliklarini [crates.io](https://crates.io/) dan yuklab olishni hamda `rand` ni loyihamizda foydalanish mumkin bo'lgan qilishni aytadi.

Keyin `rand` ta'riflarini paketimiz scopeiga olib kirish uchun crate nomi `rand` dan boshlanadigan `use` qatorini qo'shib, scopega olib kirmoqchi bo'lgan elementlarni sanab o'tdik. 2-bobning [“Tasodifiy son hosil qilish”][rand] bo'limida `rand::prelude` modulidagi elementlarni scopega olib kirib, `rand::rng` funksiyasini chaqirganimizni eslang:

```rust,ignore
use rand::prelude::*;

fn main() {
    let secret_number = rand::rng().random_range(1..=100);
}
```

Rust hamjamiyati a'zolari [crates.io](https://crates.io/) da ko'plab paketlarni ochiq qilib qo'ygan. Ularning istalganini paketingizga olib kirish xuddi shu qadamlardan iborat: ularni paketingizning *Cargo.toml* faylida yozish va cratelaridagi elementlarni `use` bilan scopega olib kirish.

E'tibor bering, standart `std` kutubxonasi ham paketimiz uchun tashqi crate hisoblanadi. Standart kutubxona Rust tili bilan birga kelgani uchun `std` ni qo'shish maqsadida *Cargo.toml* ni o'zgartirishimiz shart emas. Lekin undagi elementlarni paketimiz scopeiga olib kirish uchun unga `use` bilan murojaat qilishimiz kerak. Masalan, `HashMap` uchun mana bu qatordan foydalanamiz:

```rust
use std::collections::HashMap;
```

Bu standart kutubxona cratening nomi bo'lgan `std` dan boshlanadigan mutlaq yo'l.

## `use` ro'yxatlarini ichma-ich yo'llar bilan ixchamlash

Bitta crate yoki bitta modulda aniqlangan bir nechta elementdan foydalansak, har bir elementni alohida qatorda yozish fayllarimizda vertikal joyni ko'p egallashi mumkin. Masalan, 2-4-listingdagi sonni topish o'yinida bo'lgan mana bu ikkita `use` statementi `std` dagi elementlarni scopega olib kiradi:

**Fayl nomi: src/main.rs**

```rust,ignore
// --snip--
use std::cmp::Ordering;
use std::io;
// --snip--
```

Buning o'rniga xuddi shu elementlarni bitta qatorda scopega olib kirish uchun ichma-ich yo'llardan (nested paths) foydalanishimiz mumkin. Buning uchun 7-18-listingda ko'rsatilganidek, yo'lning umumiy qismini, keyin ikkita ikki nuqtani, so'ng yo'llarning farq qiladigan qismlari ro'yxatini jingalak qavslar ichida yozamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
// --snip--
use std::{cmp::Ordering, io};
// --snip--
```

*7-18-listing: Bir xil prefiksli bir nechta elementni scopega olib kirish uchun ichma-ich yo'l ko'rsatish*

Kattaroq dasturlarda bitta crate yoki moduldan ko'p elementni ichma-ich yo'llar bilan scopega olib kirish kerakli alohida `use` statementlari sonini ancha kamaytirishi mumkin!

Ichma-ich yo'lni yo'lning istalgan darajasida ishlatish mumkin, bu umumiy qismi bor ikkita `use` statementini birlashtirganda foydali. Masalan, 7-19-listingda ikkita `use` statementi ko'rsatilgan: biri `std::io` ni, ikkinchisi `std::io::Write` ni scopega olib kiradi.

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::io;
use std::io::Write;
```

*7-19-listing: Biri ikkinchisining ichki yo'li bo'lgan ikkita `use` statementi*

Bu ikki yo'lning umumiy qismi `std::io` va bu birinchi yo'lning to'liq o'zi. Bu ikki yo'lni bitta `use` statementiga birlashtirish uchun 7-20-listingda ko'rsatilganidek, ichma-ich yo'lda `self` dan foydalanishimiz mumkin.

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::io::{self, Write};
```

*7-20-listing: 7-19-listingdagi yo'llarni bitta `use` statementiga birlashtirish*

Bu qator `std::io` va `std::io::Write` ni scopega olib kiradi.

## Glob operatori bilan import qilish

Yo'lda aniqlangan *hamma* public elementlarni scopega olib kirmoqchi bo'lsak, o'sha yo'lni va undan keyin `*` glob operatorini ko'rsatishimiz mumkin:

```rust
use std::collections::*;
```

Bu `use` statementi `std::collections` da aniqlangan hamma public elementlarni joriy scopega olib kiradi. Glob operatoridan ehtiyot bo'lib foydalaning! Glob qaysi nomlar scopeda ekanini va dasturingizda ishlatilgan nom qayerda aniqlanganini aytishni qiyinlashtirishi mumkin. Bundan tashqari, bog'liqlik o'z ta'riflarini o'zgartirsa, siz import qilgan narsalar ham o'zgaradi. Masalan, bog'liqlik shu scopedagi sizning ta'rifingiz bilan bir xil nomli ta'rif qo'shsa, uni yangilaganingizda kompilyator xatolari chiqishi mumkin.

Glob operatori ko'pincha testlashda testlanayotgan hamma narsani `tests` moduliga olib kirish uchun ishlatiladi, bu haqda 11-bobning [“Testlar qanday yoziladi”][writing-tests] bo'limida gaplashamiz. Glob operatori ba'zan prelude patternining qismi sifatida ham ishlatiladi: bu pattern haqida ko'proq ma'lumot uchun [standart kutubxona hujjatlariga](https://doc.rust-lang.org/std/prelude/index.html#other-preludes) qarang.

[ch14-pub-use]: ch14-02-publishing-to-crates-io.md#exporting-a-convenient-public-api
[rand]: ch02-00-guessing-game-tutorial.md#generating-a-random-number
[writing-tests]: ch11-01-writing-tests.md#how-to-write-tests

---

[← 7.3. Modul daraxtidagi elementga murojaat qilish yo'llari](ch07-03-paths-for-referring-to-an-item-in-the-module-tree.md) | [Mundarija](README.md) | [7.5. Modullarni alohida fayllarga ajratish →](ch07-05-separating-modules-into-different-files.md)
