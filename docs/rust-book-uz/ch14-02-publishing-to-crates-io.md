# 14.2. Crateni Crates.io saytida nashr qilish

[crates.io](https://crates.io/) dagi paketlardan loyihamizning bog'liqliklari sifatida foydalandik, lekin o'z paketlaringizni nashr qilib, kodingizni boshqa odamlar bilan bo'lishishingiz ham mumkin. [crates.io](https://crates.io/) dagi crate registry paketlaringizning manba kodini tarqatadi, shuning uchun u asosan ochiq manbali kodni saqlaydi.

Rust va Cargoda nashr qilingan paketingizni odamlar topishi va undan foydalanishini osonlashtiradigan imkoniyatlar bor. Keyin shu imkoniyatlarning ba'zilari haqida gaplashamiz, so'ng paketni qanday nashr qilishni tushuntiramiz.

## Foydali hujjat izohlarini yozish

Paketlaringizni aniq hujjatlashtirish boshqa foydalanuvchilarga ulardan qanday va qachon foydalanishni bilishga yordam beradi, shuning uchun hujjat yozishga vaqt sarflash arziydi. 3-bobda Rust kodiga ikkita qiya chiziq `//` yordamida qanday izoh yozishni muhokama qilgan edik. Rustda hujjatlar uchun ham alohida izoh turi bor, u *hujjat izohi* (documentation comment) deb ataladi va HTML hujjat hosil qiladi. Bu HTML public API elementlarining hujjat izohlari tarkibini ko'rsatadi va crateingiz qanday *implement qilingani* emas, undan qanday *foydalanish* qiziqtiradigan dasturchilar uchun mo'ljallangan.

Hujjat izohlarida ikkita emas, uchta qiya chiziq `///` ishlatiladi va ular matnni formatlash uchun Markdown yozuvini qo'llab-quvvatlaydi. Hujjat izohlarini ular hujjatlashtirayotgan elementdan bevosita oldin joylang. 14-1-listingda `my_crate` nomli cratedagi `add_one` funksiyasi uchun hujjat izohlari ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
/// Berilgan songa bir qo'shadi.
///
/// # Examples
///
/// ```
/// let arg = 5;
/// let answer = my_crate::add_one(arg);
///
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

*14-1-listing: Funksiya uchun hujjat izohi*

Bu yerda `add_one` funksiyasi nima qilishining tavsifini beramiz, `Examples` sarlavhali bo'limni boshlaymiz va keyin `add_one` funksiyasidan qanday foydalanishni ko'rsatadigan kodni yozamiz. Bu hujjat izohidan HTML hujjatni `cargo doc` ni ishga tushirib hosil qilishimiz mumkin. Bu buyruq Rust bilan birga tarqatiladigan `rustdoc` vositasini ishga tushiradi va hosil qilingan HTML hujjatni *target/doc* papkasiga joylaydi.

Qulaylik uchun `cargo doc --open` ni ishga tushirish joriy crateingiz hujjatlari uchun (shuningdek, crateingizning hamma bog'liqliklari hujjatlari uchun) HTML yig'adi va natijani veb-brauzerda ochadi. `add_one` funksiyasiga o'ting va 14-1-rasmda ko'rsatilganidek, hujjat izohlaridagi matn qanday ko'rsatilishini ko'rasiz.

![`my_crate` dagi `add_one` funksiyasining brauzerda ko'rsatilgan HTML hujjati](img/trpl14-01.png)

*14-1-rasm: `add_one` funksiyasining HTML hujjati*

### Ko'p ishlatiladigan bo'limlar

14-1-listingda HTMLda “Examples” sarlavhali bo'lim yaratish uchun `# Examples` Markdown sarlavhasidan foydalandik. Crate mualliflari hujjatlarida odatda ishlatadigan yana ba'zi bo'limlar:

- **Panics**: hujjatlashtirilayotgan funksiya panic qilishi mumkin bo'lgan holatlar. Dasturlari panic qilishini xohlamaydigan funksiya chaqiruvchilari bunday holatlarda funksiyani chaqirmasligiga ishonch hosil qilishi kerak.
- **Errors**: funksiya `Result` qaytarsa, yuz berishi mumkin bo'lgan xato turlari va bu xatolar qanday sharoitlarda qaytarilishi mumkinligini tasvirlash chaqiruvchilarga foydali bo'lishi mumkin, shunda ular har xil xato turlarini har xil usulda qayta ishlaydigan kod yoza oladi.
- **Safety**: funksiyani chaqirish `unsafe` bo'lsa (unsafe haqida 20-bobda gaplashamiz), funksiya nega unsafe ekanini tushuntiradigan va funksiya chaqiruvchilardan amal qilishini kutadigan invariantlarni qamrab oladigan bo'lim bo'lishi kerak.

Ko'pchilik hujjat izohlariga bu bo'limlarning hammasi kerak emas, lekin bu foydalanuvchilar kodingizning qaysi jihatlarini bilishni xohlashini eslatib turadigan yaxshi ro'yxat.

<a id="documentation-comments-as-tests"></a>

### Hujjat izohlari test sifatida

Hujjat izohlariga misol kod bloklarini qo'shish kutubxonangizdan qanday foydalanishni ko'rsatishga yordam beradi va qo'shimcha afzalligi ham bor: `cargo test` ni ishga tushirish hujjatlaringizdagi kod misollarini test sifatida ishga tushiradi! Misollari bor hujjatdan yaxshiroq narsa yo'q. Lekin hujjat yozilgandan keyin kod o'zgargani uchun ishlamay qolgan misollardan yomonroq narsa ham yo'q. `cargo test` ni 14-1-listingdagi `add_one` funksiyasining hujjati bilan ishga tushirsak, test natijalarida quyidagicha ko'rinadigan bo'limni ko'ramiz:

```text
   Doc-tests my_crate

running 1 test
test src/lib.rs - add_one (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
```

Endi funksiyani yoki misolni misoldagi `assert_eq!` panic qiladigan qilib o'zgartirib, `cargo test` ni yana ishga tushirsak, hujjat testlari misol va kod bir-biriga mos kelmay qolganini ushlashini ko'ramiz!

### O'zi joylashgan element uchun izohlar

`//!` ko'rinishidagi hujjat izohi hujjatni izohlardan *keyingi* elementlarga emas, izohlarni *o'z ichiga olgan* elementga qo'shadi. Bunday hujjat izohlaridan odatda crateni yoki modulni butunligicha hujjatlashtirish uchun crate ildizi fayli (kelishuvga ko'ra *src/lib.rs*) ichida yoki modul ichida foydalanamiz.

Masalan, `add_one` funksiyasi bor `my_crate` crateining maqsadini tasvirlaydigan hujjat qo'shish uchun, 14-2-listingda ko'rsatilganidek, *src/lib.rs* faylining boshiga `//!` bilan boshlanadigan hujjat izohlarini qo'shamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
//! # My Crate
//!
//! `my_crate` ma'lum hisoblashlarni bajarishni qulayroq qiladigan
//! utilitlar to'plami.

/// Berilgan songa bir qo'shadi.
// --snip--
```

*14-2-listing: `my_crate` crateining butunligicha hujjati*

E'tibor bering, `//!` bilan boshlanadigan oxirgi qatordan keyin hech qanday kod yo'q. Izohlarni `///` o'rniga `//!` bilan boshlaganimiz uchun, bu izohdan keyingi elementni emas, shu izoh joylashgan elementni hujjatlashtiramiz. Bu holda o'sha element crate ildizi bo'lgan *src/lib.rs* fayli. Bu izohlar butun crateni tasvirlaydi.

`cargo doc --open` ni ishga tushirsak, 14-2-rasmda ko'rsatilganidek, bu izohlar `my_crate` hujjatlarining bosh sahifasida, cratedagi public elementlar ro'yxatidan yuqorida ko'rinadi.

Elementlar ichidagi hujjat izohlari ayniqsa cratelar va modullarni tasvirlash uchun foydali. Foydalanuvchilaringizga crate qanday tashkil qilinganini tushunishga yordam berish uchun ulardan foydalanib, konteynerning umumiy maqsadini tushuntiring.

![Butun crate uchun izohi bor, brauzerda ko'rsatilgan HTML hujjat](img/trpl14-02.png)

*14-2-rasm: `my_crate` ning butun crateni tasvirlaydigan izohi bilan ko'rsatilgan hujjati*

<a id="exporting-a-convenient-public-api"></a>

## Qulay public API eksport qilish

Crateni nashr qilganda public APIngizning tuzilmasi muhim e'tibor talab qiladigan narsa. Crateingizdan foydalanadigan odamlar tuzilma bilan sizchalik tanish emas va crateingizda katta modul ierarxiyasi bo'lsa, ishlatmoqchi bo'lgan qismlarini topishga qiynalishi mumkin.

7-bobda `pub` kalit so'zi yordamida elementlarni qanday public qilishni va `use` kalit so'zi bilan elementlarni scopega qanday olib kirishni ko'rib chiqdik. Biroq crateni ishlab chiqayotganingizda sizga mantiqan to'g'ri keladigan tuzilma foydalanuvchilaringiz uchun unchalik qulay bo'lmasligi mumkin. Structlaringizni bir nechta darajali ierarxiyada tashkil qilishni xohlashingiz mumkin, lekin keyin ierarxiyaning ichkarisida aniqlangan turdan foydalanmoqchi bo'lgan odamlar bu tur borligini topishga qiynalishi mumkin. `use my_crate::UsefulType;` o'rniga `use my_crate::some_module::another_module::UsefulType;` deb yozishga majbur bo'lish ham ularning g'ashiga tegishi mumkin.

Yaxshi xabar shuki, tuzilma boshqalarga boshqa kutubxonadan foydalanish uchun qulay *bo'lmasa*, ichki tuzilmangizni qayta tashkil qilishingiz shart emas: buning o'rniga `pub use` yordamida elementlarni qayta eksport qilib, private tuzilmangizdan farq qiladigan public tuzilma yaratishingiz mumkin. *Qayta eksport qilish* (re-exporting) bir joydagi public elementni olib, uni boshqa joyda, xuddi o'sha boshqa joyda aniqlangandek, public qiladi.

Masalan, badiiy tushunchalarni modellashtirish uchun `art` nomli kutubxona yaratdik deylik. Bu kutubxona ichida ikkita modul bor: 14-3-listingda ko'rsatilganidek, `PrimaryColor` va `SecondaryColor` nomli ikkita enum bor `kinds` moduli va `mix` nomli funksiya bor `utils` moduli.

**Fayl nomi: src/lib.rs**

```rust,ignore
//! # Art
//!
//! San'at tushunchalarini modellashtirish uchun kutubxona.

pub mod kinds {
    /// RYB rang modeliga ko'ra asosiy ranglar.
    pub enum PrimaryColor {
        Red,
        Yellow,
        Blue,
    }

    /// RYB rang modeliga ko'ra ikkilamchi ranglar.
    pub enum SecondaryColor {
        Orange,
        Green,
        Purple,
    }
}

pub mod utils {
    use crate::kinds::*;

    /// Ikki asosiy rangni teng miqdorda aralashtirib,
    /// ikkilamchi rang hosil qiladi.
    pub fn mix(c1: PrimaryColor, c2: PrimaryColor) -> SecondaryColor {
        // --snip--
    }
}
```

*14-3-listing: Elementlari `kinds` va `utils` modullariga tashkil qilingan `art` kutubxonasi*

14-3-rasmda `cargo doc` bu crate uchun hosil qilgan hujjatlarning bosh sahifasi qanday ko'rinishi ko'rsatilgan.

![`art` cratei uchun `kinds` va `utils` modullari ro'yxat qilingan, brauzerda ko'rsatilgan hujjat](img/trpl14-03.png)

*14-3-rasm: `art` hujjatlarining `kinds` va `utils` modullari ro'yxat qilingan bosh sahifasi*

E'tibor bering, `PrimaryColor` va `SecondaryColor` turlari ham, `mix` funksiyasi ham bosh sahifada ro'yxat qilinmagan. Ularni ko'rish uchun `kinds` va `utils` ustiga bosishimiz kerak.

Bu kutubxonaga bog'liq boshqa cratega `art` dagi elementlarni scopega olib kiradigan, hozir aniqlangan modul tuzilmasini ko'rsatadigan `use` statementlari kerak bo'ladi. 14-4-listingda `art` crateidan `PrimaryColor` va `mix` elementlaridan foydalanadigan crate misoli ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
use art::kinds::PrimaryColor;
use art::utils::mix;

fn main() {
    let red = PrimaryColor::Red;
    let yellow = PrimaryColor::Yellow;
    mix(red, yellow);
}
```

*14-4-listing: `art` crateining elementlaridan uning ichki tuzilmasi eksport qilingan holda foydalanadigan crate*

`art` crateidan foydalanadigan 14-4-listingdagi kod muallifi `PrimaryColor` `kinds` modulida, `mix` esa `utils` modulida ekanini aniqlashi kerak bo'lgan. `art` crateining modul tuzilmasi undan foydalanadiganlardan ko'ra `art` cratei ustida ishlaydigan dasturchilar uchun ko'proq ahamiyatli. Ichki tuzilma `art` crateidan qanday foydalanishni tushunmoqchi bo'lgan odamga hech qanday foydali ma'lumot bermaydi, aksincha, chalkashlik keltirib chiqaradi, chunki undan foydalanadigan dasturchilar qayerga qarash kerakligini aniqlashi va `use` statementlarida modul nomlarini ko'rsatishi shart.

Ichki tuzilmani public APIdan olib tashlash uchun, 14-5-listingda ko'rsatilganidek, 14-3-listingdagi `art` crate kodini elementlarni yuqori darajada qayta eksport qiladigan `pub use` statementlarini qo'shib o'zgartirishimiz mumkin.

**Fayl nomi: src/lib.rs**

```rust,ignore
//! # Art
//!
//! San'at tushunchalarini modellashtirish uchun kutubxona.

pub use self::kinds::PrimaryColor;
pub use self::kinds::SecondaryColor;
pub use self::utils::mix;

pub mod kinds {
    // --snip--
}

pub mod utils {
    // --snip--
}
```

*14-5-listing: Elementlarni qayta eksport qilish uchun `pub use` statementlarini qo'shish*

`cargo doc` bu crate uchun hosil qiladigan API hujjatlari endi, 14-4-rasmda ko'rsatilganidek, bosh sahifada qayta eksportlarni ro'yxat qiladi va ularga havola beradi, bu `PrimaryColor` va `SecondaryColor` turlarini hamda `mix` funksiyasini topishni osonlashtiradi.

![`art` cratei uchun bosh sahifasida qayta eksportlar bor, brauzerda ko'rsatilgan hujjat](img/trpl14-04.png)

*14-4-rasm: `art` hujjatlarining qayta eksportlar ro'yxat qilingan bosh sahifasi*

`art` crate foydalanuvchilari 14-4-listingda ko'rsatilganidek, 14-3-listingdagi ichki tuzilmani hali ham ko'rishi va ishlatishi yoki 14-6-listingda ko'rsatilganidek, 14-5-listingdagi qulayroq tuzilmadan foydalanishi mumkin.

**Fayl nomi: src/main.rs**

```rust,ignore
use art::PrimaryColor;
use art::mix;

fn main() {
    // --snip--
}
```

*14-6-listing: `art` cratedan qayta eksport qilingan elementlardan foydalanadigan dastur*

Ichma-ich modullar ko'p bo'lgan hollarda, turlarni `pub use` bilan yuqori darajada qayta eksport qilish crateingizdan foydalanadigan odamlarning tajribasini sezilarli o'zgartirishi mumkin. `pub use` ning yana bir keng tarqalgan ishlatilishi joriy cratedagi bog'liqlikning ta'riflarini qayta eksport qilib, o'sha crate ta'riflarini crateingizning public APIsi qismiga aylantirish.

Foydali public API tuzilmasini yaratish fandan ko'ra ko'proq san'at va foydalanuvchilaringiz uchun eng yaxshi ishlaydigan APIni topish uchun bir necha bor takrorlab ko'rishingiz mumkin. `pub use` ni tanlash crateingizni ichkarida qanday tuzishda erkinlik beradi va bu ichki tuzilmani foydalanuvchilaringizga ko'rsatadigan narsadan ajratadi. O'rnatgan cratelaringizdan ba'zilarining kodiga qarab, ularning ichki tuzilmasi public APIsidan farq qiladimi, ko'ring.

## Crates.io akkauntini ochish

Biror crateni nashr qilishdan oldin [crates.io](https://crates.io/) da akkaunt yaratishingiz va API token olishingiz kerak. Buning uchun [crates.io](https://crates.io/) bosh sahifasiga kiring va GitHub akkaunti orqali tizimga kiring. (Hozircha GitHub akkaunti shart, lekin kelajakda sayt akkaunt yaratishning boshqa usullarini ham qo'llab-quvvatlashi mumkin.) Tizimga kirganingizdan keyin [https://crates.io/me/](https://crates.io/me/) dagi akkaunt sozlamalariga o'ting va API kalitingizni oling. Keyin `cargo login` buyrug'ini ishga tushiring va so'ralganda API kalitingizni joylang, mana bunday:

```console
$ cargo login
abcdefghijklmnopqrstuvwxyz012345
```

Bu buyruq Cargoga API tokeningizni bildiradi va uni lokal ravishda *~/.cargo/credentials.toml* da saqlaydi. E'tibor bering, bu token maxfiy: uni hech kim bilan bo'lishmang. Biror sabab bilan uni kimgadir bersangiz, uni bekor qilib, [crates.io](https://crates.io/) da yangi token yaratishingiz kerak.

## Yangi cratega metama'lumot qo'shish

Nashr qilmoqchi bo'lgan crateingiz bor deylik. Nashr qilishdan oldin crate *Cargo.toml* faylining `[package]` bo'limiga ba'zi metama'lumotlarni qo'shishingiz kerak bo'ladi.

Crateingizga noyob nom kerak bo'ladi. Crate ustida lokal ishlayotganingizda uni xohlagan nom bilan atashingiz mumkin. Biroq [crates.io](https://crates.io/) dagi crate nomlari kim birinchi kelsa, o'shaniki tamoyili bo'yicha beriladi. Crate nomi band qilingach, boshqa hech kim shu nomli crateni nashr qila olmaydi. Crateni nashr qilishga urinishdan oldin ishlatmoqchi bo'lgan nomingizni qidirib ko'ring. Nom ishlatilgan bo'lsa, boshqa nom topishingiz va nashr qilish uchun yangi nomni ishlatishda *Cargo.toml* faylining `[package]` bo'limidagi `name` maydonini tahrirlashingiz kerak bo'ladi, mana bunday:

**Fayl nomi: Cargo.toml**

```toml
[package]
name = "guessing_game"
```

Noyob nom tanlagan bo'lsangiz ham, shu paytda crateni nashr qilish uchun `cargo publish` ni ishga tushirsangiz, ogohlantirish va keyin xato olasiz:

```console
$ cargo publish
    Updating crates.io index
warning: manifest has no description, license, license-file, documentation, homepage or repository.
See https://doc.rust-lang.org/cargo/reference/manifest.html#package-metadata for more info.
--snip--
error: failed to publish to registry at https://crates.io

Caused by:
  the remote server responded with an error (status 400 Bad Request): missing or empty metadata fields: description, license. Please see https://doc.rust-lang.org/cargo/reference/manifest.html for more information on configuring these fields
```

Bu xatoga olib keladi, chunki sizda ba'zi muhim ma'lumotlar yo'q: odamlar crateingiz nima qilishini va undan qanday shartlarda foydalanishi mumkinligini bilishi uchun tavsif va litsenziya talab qilinadi. *Cargo.toml* da atigi bir-ikki gapdan iborat tavsif qo'shing, chunki u qidiruv natijalarida crateingiz bilan birga ko'rinadi. `license` maydoni uchun *litsenziya identifikatori qiymatini* berishingiz kerak. Bu qiymat uchun ishlatishingiz mumkin bo'lgan identifikatorlar [Linux Foundationning Software Package Data Exchange (SPDX)][spdx] ro'yxatida bor. Masalan, crateingizni MIT litsenziyasi bilan litsenziyalaganingizni ko'rsatish uchun `MIT` identifikatorini qo'shing:

**Fayl nomi: Cargo.toml**

```toml
[package]
name = "guessing_game"
license = "MIT"
```

SPDXda yo'q litsenziyadan foydalanmoqchi bo'lsangiz, shu litsenziya matnini faylga joylashingiz, faylni loyihangizga qo'shishingiz va keyin `license` kaliti o'rniga shu fayl nomini ko'rsatish uchun `license-file` dan foydalanishingiz kerak.

Loyihangizga qaysi litsenziya mos kelishi haqida maslahat berish bu kitob doirasidan tashqarida. Rust hamjamiyatidagi ko'p odamlar loyihalarini Rust bilan bir xil usulda, `MIT OR Apache-2.0` ikki tomonlama litsenziyasi bilan litsenziyalaydi. Bu amaliyot loyihangizda bir nechta litsenziya bo'lishi uchun `OR` bilan ajratilgan bir nechta litsenziya identifikatorini ham ko'rsatish mumkinligini ko'rsatadi.

Noyob nom, versiya, tavsifingiz va litsenziya qo'shilgach, nashr qilishga tayyor loyihaning *Cargo.toml* fayli quyidagicha ko'rinishi mumkin:

**Fayl nomi: Cargo.toml**

```toml
[package]
name = "guessing_game"
version = "0.1.0"
edition = "2024"
description = "A fun game where you guess what number the computer has chosen."
license = "MIT OR Apache-2.0"

[dependencies]
```

[Cargo hujjatlarida](https://doc.rust-lang.org/cargo/) boshqalar crateingizni osonroq topishi va undan foydalanishini ta'minlash uchun ko'rsatishingiz mumkin bo'lgan boshqa metama'lumotlar tasvirlangan.

## Crates.io saytiga nashr qilish

Akkaunt yaratgan, API tokeningizni saqlagan, crateingizga nom tanlagan va kerakli metama'lumotlarni ko'rsatganingizdan keyin nashr qilishga tayyorsiz! Crateni nashr qilish boshqalar foydalanishi uchun ma'lum versiyani [crates.io](https://crates.io/) ga yuklaydi.

Ehtiyot bo'ling, chunki nashr qilish *doimiy*. Versiyani hech qachon qayta yozib bo'lmaydi va ma'lum holatlardan tashqari kodni o'chirib bo'lmaydi. Crates.io ning asosiy maqsadlaridan biri kodning doimiy arxivi bo'lib xizmat qilish, shunda [crates.io](https://crates.io/) dagi cratelarga bog'liq hamma loyihalarning yig'ilishi ishlashda davom etadi. Versiyalarni o'chirishga ruxsat berish bu maqsadni amalga oshirishni imkonsiz qilardi. Biroq nashr qilishingiz mumkin bo'lgan crate versiyalari soniga cheklov yo'q.

`cargo publish` buyrug'ini yana ishga tushiring. Endi u muvaffaqiyatli tugashi kerak:

```console
$ cargo publish
    Updating crates.io index
   Packaging guessing_game v0.1.0 (file:///projects/guessing_game)
    Packaged 6 files, 1.2KiB (895.0B compressed)
   Verifying guessing_game v0.1.0 (file:///projects/guessing_game)
   Compiling guessing_game v0.1.0
(file:///projects/guessing_game/target/package/guessing_game-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.19s
   Uploading guessing_game v0.1.0 (file:///projects/guessing_game)
    Uploaded guessing_game v0.1.0 to registry `crates-io`
note: waiting for `guessing_game v0.1.0` to be available at registry
`crates-io`.
You may press ctrl-c to skip waiting; the crate should be available shortly.
   Published guessing_game v0.1.0 at registry `crates-io`
```

Tabriklaymiz! Endi kodingizni Rust hamjamiyati bilan bo'lishdingiz va istalgan odam crateingizni loyihasining bog'liqligi sifatida oson qo'sha oladi.

## Mavjud cratening yangi versiyasini nashr qilish

Crateingizga o'zgartirishlar kiritib, yangi versiyani chiqarishga tayyor bo'lganingizda, *Cargo.toml* faylingizda ko'rsatilgan `version` qiymatini o'zgartirasiz va qayta nashr qilasiz. Kiritgan o'zgartirishlaringiz turiga qarab, mos keyingi versiya raqami qanday bo'lishini hal qilish uchun [Semantik versiyalash qoidalaridan][semver] foydalaning. Keyin yangi versiyani yuklash uchun `cargo publish` ni ishga tushiring.

## Crates.io saytidagi versiyalarni iste'moldan chiqarish

Cratening oldingi versiyalarini olib tashlay olmasangiz ham, kelajakdagi loyihalar ularni yangi bog'liqlik sifatida qo'shishining oldini olishingiz mumkin. Bu crate versiyasi biror sabab bilan buzilgan bo'lsa foydali. Bunday vaziyatlarda Cargo crate versiyasini yank qilishni qo'llab-quvvatlaydi.

Versiyani *yank qilish* (yanking) yangi loyihalar shu versiyaga bog'liq bo'lishining oldini oladi, unga bog'liq hamma mavjud loyihalarga esa davom etishga ruxsat beradi. Mohiyatan, yank *Cargo.lock* bor hamma loyihalar buzilmasligini va kelajakda hosil qilinadigan *Cargo.lock* fayllari yank qilingan versiyadan foydalanmasligini bildiradi.

Crate versiyasini yank qilish uchun, avval nashr qilgan crateingiz papkasida `cargo yank` ni ishga tushiring va qaysi versiyani yank qilmoqchi ekaningizni ko'rsating. Masalan, `guessing_game` nomli cratening 1.0.1 versiyasini nashr qilgan bo'lsak va uni yank qilmoqchi bo'lsak, `guessing_game` loyiha papkasida quyidagini ishga tushiramiz:

```console
$ cargo yank --vers 1.0.1
    Updating crates.io index
        Yank guessing_game@1.0.1
```

Buyruqqa `--undo` ni qo'shib, yankni bekor qilishingiz va loyihalarga shu versiyaga yana bog'liq bo'la boshlashga ruxsat berishingiz ham mumkin:

```console
$ cargo yank --vers 1.0.1 --undo
    Updating crates.io index
      Unyank guessing_game@1.0.1
```

Yank hech qanday kodni *o'chirmaydi*. Masalan, u tasodifan yuklangan maxfiy ma'lumotlarni o'chira olmaydi. Bunday bo'lsa, o'sha maxfiy ma'lumotlarni darhol almashtirishingiz shart.

[spdx]: https://spdx.org/licenses/
[semver]: https://semver.org/

---

[← 14.1. Buildni reliz profillari bilan sozlash](ch14-01-release-profiles.md) | [Mundarija](README.md) | [14.3. Cargo workspacelari →](ch14-03-cargo-workspaces.md)
