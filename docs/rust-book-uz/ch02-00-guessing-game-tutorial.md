# 2-bob. Son topish o'yinini dasturlash

Birgalikda amaliy loyiha ustida ishlab, Rustga sho'ng'iymiz! Bu bob sizni Rustning bir nechta keng tarqalgan tushunchalari bilan tanishtiradi va ulardan haqiqiy dasturda qanday foydalanishni ko'rsatadi. `let`, `match`, metodlar, bog'langan funksiyalar, tashqi cratelar va boshqalar haqida bilib olasiz! Keyingi boblarda bu g'oyalarni batafsilroq o'rganamiz. Bu bobda esa faqat asoslarni mashq qilasiz.

Yangi boshlovchilar uchun klassik dasturlash masalasini, ya'ni son topish o'yinini yozamiz. U quyidagicha ishlaydi: dastur 1 dan 100 gacha tasodifiy butun son hosil qiladi. Keyin o'yinchidan taxminini kiritishni so'raydi. Taxmin kiritilgach, dastur u juda kichik yoki juda katta ekanini aytadi. Taxmin to'g'ri bo'lsa, o'yin tabrik xabarini chiqaradi va tugaydi.

## Yangi loyihani tayyorlash

Yangi loyihani tayyorlash uchun 1-bobda yaratgan *projects* papkangizga o'ting va Cargo yordamida quyidagicha yangi loyiha yarating:

```console
$ cargo new guessing_game
$ cd guessing_game
```

Birinchi buyruq `cargo new` birinchi argument sifatida loyiha nomini (`guessing_game`) oladi. Ikkinchi buyruq yangi loyiha papkasiga o'tadi.

Yaratilgan *Cargo.toml* fayliga qarang:

**Fayl nomi: Cargo.toml**

```toml
[package]
name = "guessing_game"
version = "0.1.0"
edition = "2024"

[dependencies]
```

1-bobda ko'rganingizdek, `cargo new` siz uchun “Hello, world!” dasturini yaratadi. *src/main.rs* fayliga qarang:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    println!("Hello, world!");
}
```

Endi bu “Hello, world!” dasturini `cargo run` buyrug'i bilan bir qadamda kompilyatsiya qilib, ishga tushiramiz:

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running `target/debug/guessing_game`
Hello, world!
```

`run` buyrug'i loyihani tez-tez o'zgartirib, sinab ko'rish kerak bo'lganda juda qulay. Bu o'yinda biz ham shunday qilamiz: har bir o'zgarishni keyingisiga o'tishdan oldin tez sinab ko'ramiz.

*src/main.rs* faylini qayta oching. Hamma kodni shu faylga yozasiz.

## Taxminni qayta ishlash

Son topish o'yinining birinchi qismi foydalanuvchidan ma'lumot kiritishni so'raydi, uni qayta ishlaydi va u kutilgan shaklda ekanini tekshiradi. Boshlanishiga o'yinchiga taxmin kiritishga imkon beramiz. 2-1-listingdagi kodni *src/main.rs* fayliga yozing.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::io;

fn main() {
    println!("Guess the number!");

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
```

*2-1-listing: Foydalanuvchidan taxminni olib, uni ekranga chiqaradigan kod*

Bu kodda ma'lumot ko'p, shuning uchun uni qatorma-qator ko'rib chiqamiz. Foydalanuvchi kiritgan ma'lumotni olish va keyin natijani chiqarish uchun `io` kirish/chiqish kutubxonasini scopega olib kirishimiz kerak. `io` kutubxonasi `std` deb nomlanuvchi standart kutubxonadan keladi:

```rust,ignore
use std::io;
```

Standart holatda Rustda standart kutubxonada aniqlangan va har bir dastur scopega avtomatik olib kiriladigan elementlar to'plami bor. Bu to'plam *prelude* deb ataladi, undagi hamma narsani [standart kutubxona hujjatlarida][prelude] ko'rish mumkin.

Agar ishlatmoqchi bo'lgan turingiz preludeda bo'lmasa, uni `use` statementi bilan ochiq ko'rsatib, scopega olib kirishingiz kerak. `std::io` kutubxonasi ko'plab foydali imkoniyatlarni, jumladan foydalanuvchi kiritgan ma'lumotni qabul qilish imkonini beradi.

1-bobda ko'rganingizdek, `main` funksiyasi dasturga kirish nuqtasi:

```rust,ignore
fn main() {
```

`fn` sintaksisi yangi funksiyani e'lon qiladi, `()` qavslari parametrlar yo'qligini bildiradi, `{` jingalak qavsi esa funksiya tanasini boshlaydi.

1-bobda yana bilib olganingizdek, `println!` stringni ekranga chiqaradigan makro:

```rust,ignore
    println!("Guess the number!");

    println!("Please input your guess.");
```

Bu kod o'yin nima ekanini aytadigan va foydalanuvchidan ma'lumot kiritishni so'raydigan matnni chiqaradi.

<a id="storing-values-with-variables"></a>

### Qiymatlarni o'zgaruvchilarda saqlash

Endi foydalanuvchi kiritgan ma'lumotni saqlash uchun *o'zgaruvchi* yaratamiz, mana bunday:

```rust,ignore
    let mut guess = String::new();
```

Dastur qiziq bo'la boshladi! Shu kichkina qatorda ko'p narsa sodir bo'lyapti. O'zgaruvchini yaratish uchun `let` statementidan foydalanamiz. Yana bir misol:

```rust,ignore
let apples = 5;
```

Bu qator `apples` nomli yangi o'zgaruvchi yaratadi va uni `5` qiymatiga bog'laydi. Rustda o'zgaruvchilar standart holatda o'zgarmas (immutable) bo'ladi, ya'ni o'zgaruvchiga qiymat berilgach, u qiymat o'zgarmaydi. Bu tushunchani 3-bobning [“O'zgaruvchilar va o'zgaruvchanlik”][variables-and-mutability] bo'limida batafsil muhokama qilamiz. O'zgaruvchini o'zgaruvchan (mutable) qilish uchun nomi oldiga `mut` qo'shamiz:

```rust,ignore
let apples = 5; // o'zgarmas
let mut bananas = 5; // o'zgaruvchan
```

> Eslatma: `//` sintaksisi qator oxirigacha davom etadigan izohni boshlaydi. Rust izohdagi hamma narsani e'tiborsiz qoldiradi. Izohlarni [3-bobda][comments] batafsilroq muhokama qilamiz.

Son topish o'yiniga qaytsak, endi bilasizki, `let mut guess` `guess` nomli o'zgaruvchan o'zgaruvchini yaratadi. Tenglik belgisi (`=`) Rustga hozir o'zgaruvchiga biror narsani bog'lamoqchi ekanimizni bildiradi. Tenglik belgisining o'ng tomonida `guess` bog'lanadigan qiymat turibdi. U `String::new` ni chaqirish natijasi, bu funksiya `String` turining yangi instanceini qaytaradi. [`String`][string] standart kutubxona taqdim etadigan, uzayishi mumkin bo'lgan, UTF-8 kodlangan matn turi.

`::new` qatoridagi `::` sintaksisi `new` `String` turining bog'langan funksiyasi ekanini bildiradi. *Bog'langan funksiya* (associated function) biror tur uchun, bu yerda `String` uchun implement qilingan funksiya. Bu `new` funksiyasi yangi, bo'sh string yaratadi. `new` funksiyasini ko'plab turlarda uchratasiz, chunki u biror turdagi yangi qiymat yaratadigan funksiyalar uchun keng tarqalgan nom.

Demak, `let mut guess = String::new();` qatori to'liq holda `String` ning yangi, bo'sh instanceiga bog'langan o'zgaruvchan o'zgaruvchi yaratdi. Uh!

### Foydalanuvchi kiritgan ma'lumotni olish

Eslang, dasturning birinchi qatorida `use std::io;` bilan standart kutubxonaning kirish/chiqish imkoniyatlarini qo'shgan edik. Endi `io` modulidagi `stdin` funksiyasini chaqiramiz, u foydalanuvchi kiritgan ma'lumot bilan ishlash imkonini beradi:

```rust,ignore
    io::stdin()
        .read_line(&mut guess)
```

Agar dastur boshida `io` modulini `use std::io;` bilan import qilmaganimizda ham, bu funksiyadan `std::io::stdin` deb yozib foydalana olardik. `stdin` funksiyasi [`std::io::Stdin`][iostdin] instanceini qaytaradi. Bu terminalingizning standart kirishi uchun dastakni (handle) ifodalaydigan tur.

Keyingi `.read_line(&mut guess)` qatori foydalanuvchidan ma'lumot olish uchun standart kirish dastagining [`read_line`][read_line] metodini chaqiradi. Foydalanuvchi kiritgan ma'lumotni qaysi stringga saqlash kerakligini aytish uchun `read_line` ga `&mut guess` ni argument sifatida beramiz. `read_line` ning to'liq vazifasi: foydalanuvchi standart kirishga nima yozsa, uni olib, stringga qo'shib qo'yish (stringdagi mavjud matnni o'chirmasdan). Shuning uchun unga o'sha stringni argument sifatida beramiz. Metod stringning ichini o'zgartira olishi uchun string argumenti o'zgaruvchan bo'lishi kerak.

`&` belgisi bu argument *reference* ekanini bildiradi. Reference kodingizning bir nechta qismi bitta ma'lumotdan uni xotirada qayta-qayta nusxalamasdan foydalanishiga imkon beradi. Referencelar murakkab imkoniyat va Rustning asosiy afzalliklaridan biri ulardan xavfsiz va oson foydalanish mumkinligidir. Bu dasturni tugatish uchun ularning ko'p tafsilotlarini bilishingiz shart emas. Hozircha shuni bilish yetarli: o'zgaruvchilar kabi, referencelar ham standart holatda o'zgarmas. Shuning uchun uni o'zgaruvchan qilish uchun `&guess` emas, `&mut guess` deb yozish kerak. (4-bob referencelarni batafsilroq tushuntiradi.)

<a id="handling-potential-failure-with-result"></a>

### Ehtimoliy xatoni `Result` bilan qayta ishlash

Hali ham o'sha kod qatori ustida ishlayapmiz. Hozir matnning uchinchi qatorini muhokama qilyapmiz, lekin e'tibor bering, u hali ham bitta mantiqiy kod qatorining qismi. Keyingi qism mana bu metod:

```rust,ignore
        .expect("Failed to read line");
```

Bu kodni quyidagicha yozish ham mumkin edi:

```rust,ignore
io::stdin().read_line(&mut guess).expect("Failed to read line");
```

Lekin bitta uzun qatorni o'qish qiyin, shuning uchun uni bo'lib yozgan ma'qul. Metodni `.method_name()` sintaksisi bilan chaqirganda, uzun qatorlarni bo'lish uchun yangi qator va bo'sh joylar qo'shish ko'pincha foydali. Endi bu qator nima qilishini muhokama qilamiz.

Yuqorida aytilganidek, `read_line` foydalanuvchi kiritgan narsani biz bergan stringga joylaydi, lekin u `Result` qiymatini ham qaytaradi. [`Result`][result] ko'pincha *enum* deb ataladigan [*enumeration*][enums] (sanab o'tiladigan tur) bo'lib, u bir nechta mumkin bo'lgan holatdan bittasida bo'la oladigan tur. Har bir mumkin bo'lgan holatni *variant* deb ataymiz.

[6-bob][enums] enumlarni batafsilroq yoritadi. Bu `Result` turlarining maqsadi xatolar bilan ishlash uchun ma'lumotni ifodalash.

`Result` variantlari `Ok` va `Err`. `Ok` varianti amal muvaffaqiyatli bajarilganini bildiradi va ichida muvaffaqiyatli hosil qilingan qiymat bo'ladi. `Err` varianti amal bajarilmaganini bildiradi va ichida nega yoki qanday qilib bajarilmagani haqida ma'lumot bo'ladi.

Har qanday turdagi qiymatlar kabi, `Result` turidagi qiymatlarda ham metodlar bor. `Result` instanceida [`expect` metodi][expect] bor, uni chaqirishingiz mumkin. Agar bu `Result` instancei `Err` qiymati bo'lsa, `expect` dasturni to'xtatadi va `expect` ga argument sifatida bergan xabaringizni ko'rsatadi. `read_line` metodi `Err` qaytarsa, bu katta ehtimol bilan operatsion tizimdan kelgan xato natijasi bo'ladi. Agar bu `Result` instancei `Ok` qiymati bo'lsa, `expect` `Ok` ichida turgan qiymatni oladi va ishlatishingiz uchun aynan o'sha qiymatni qaytaradi. Bu holda u qiymat foydalanuvchi kiritgan ma'lumotdagi baytlar soni.

`expect` ni chaqirmasangiz, dastur kompilyatsiya bo'ladi, lekin ogohlantirish olasiz:

```console
$ cargo build
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
warning: unused `Result` that must be used
  --> src/main.rs:10:5
   |
10 |     io::stdin().read_line(&mut guess);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: this `Result` may be an `Err` variant, which should be handled
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
   |
10 |     let _ = io::stdin().read_line(&mut guess);
   |     +++++++

warning: `guessing_game` (bin "guessing_game") generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.59s
```

Rust `read_line` qaytargan `Result` qiymatidan foydalanmaganingiz haqida ogohlantiradi, ya'ni dastur ehtimoliy xatoni qayta ishlamagan.

Ogohlantirishni yo'qotishning to'g'ri yo'li xatoni qayta ishlaydigan kod yozish. Lekin bizning holatda muammo chiqsa, dastur shunchaki to'xtashini xohlaymiz, shuning uchun `expect` dan foydalanish mumkin. Xatolardan keyin ishni davom ettirish haqida [9-bobda][recover] bilib olasiz.

### Qiymatlarni `println!` o'rinbosarlari bilan chiqarish

Yopuvchi jingalak qavsni hisobga olmaganda, shu paytgacha yozilgan kodda muhokama qiladigan yana bitta qator qoldi:

```rust,ignore
    println!("You guessed: {guess}");
```

Bu qator endi foydalanuvchi kiritgan ma'lumot turgan stringni chiqaradi. `{}` jingalak qavslar juftligi o'rinbosar (placeholder): `{}` ni qiymatni joyida ushlab turadigan kichkina qisqichbaqa qisqichlari deb tasavvur qiling. O'zgaruvchi qiymatini chiqarishda o'zgaruvchi nomini jingalak qavslar ichiga yozish mumkin. Ifodani hisoblash natijasini chiqarishda esa format stringiga bo'sh jingalak qavslar qo'ying, keyin format stringidan so'ng har bir bo'sh jingalak qavsda chiqariladigan ifodalarni xuddi shu tartibda, vergul bilan ajratib yozing. Bitta `println!` chaqiruvida o'zgaruvchi va ifoda natijasini chiqarish quyidagicha bo'ladi:

```rust
let x = 5;
let y = 10;

println!("x = {x} and y + 2 = {}", y + 2);
```

Bu kod `x = 5 and y + 2 = 12` deb chiqaradi.

### Birinchi qismni sinab ko'rish

Son topish o'yinining birinchi qismini sinab ko'ramiz. Uni `cargo run` bilan ishga tushiring:

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.44s
     Running `target/debug/guessing_game`
Guess the number!
Please input your guess.
6
You guessed: 6
```

Shu bilan o'yinning birinchi qismi tayyor: klaviaturadan ma'lumot olib, uni ekranga chiqaryapmiz.

## Maxfiy sonni hosil qilish

Endi foydalanuvchi topishga harakat qiladigan maxfiy sonni hosil qilishimiz kerak. O'yinni bir necha marta o'ynash qiziq bo'lishi uchun maxfiy son har safar boshqacha bo'lishi lozim. O'yin juda qiyin bo'lmasligi uchun 1 dan 100 gacha tasodifiy sondan foydalanamiz. Rust standart kutubxonasida hali tasodifiy sonlar bilan ishlash imkoniyati yo'q. Lekin Rust jamoasi bunday imkoniyatga ega [`rand` crateni][randcrate] taqdim etadi.

### Crate yordamida imkoniyatlarni kengaytirish

Eslang, crate bu Rust manba kod fayllari to'plami. Biz yaratayotgan loyiha binary crate, ya'ni bajariladigan dastur. `rand` esa kutubxona crate: unda boshqa dasturlarda ishlatishga mo'ljallangan kod bor va uni o'zini alohida ishga tushirib bo'lmaydi.

Tashqi cratelarni muvofiqlashtirishda Cargo o'zining eng kuchli tomonini ko'rsatadi. `rand` ishlatadigan kod yozishdan oldin *Cargo.toml* faylini o'zgartirib, `rand` crateni bog'liqlik sifatida qo'shishimiz kerak. Shu faylni oching va eng pastiga, Cargo siz uchun yaratgan `[dependencies]` bo'limi sarlavhasi ostiga quyidagi qatorni qo'shing. `rand` ni aynan bu yerdagidek, shu versiya raqami bilan yozing, aks holda bu bobdagi kod misollari ishlamasligi mumkin:

**Fayl nomi: Cargo.toml**

```toml
[dependencies]
rand = "0.10.1"
```

*Cargo.toml* faylida sarlavhadan keyingi hamma narsa boshqa bo'lim boshlangunga qadar shu bo'limga tegishli. `[dependencies]` da loyihangiz qaysi tashqi cratelarga va ularning qaysi versiyalariga bog'liqligini Cargoga aytasiz. Bu holda `rand` crateni `0.10.1` semantik versiya ko'rsatkichi bilan yozdik. Cargo [semantik versiyalashni][semver] (ba'zan *SemVer* deb ataladi) tushunadi. Bu versiya raqamlarini yozish standarti. `0.10.1` ko'rsatkichi aslida `^0.10.1` ning qisqa yozuvi bo'lib, kamida 0.10.1, lekin 0.11.0 dan past bo'lgan har qanday versiyani bildiradi.

Cargo bu versiyalarning public APIsi 0.10.1 versiyasi bilan mos keladi deb hisoblaydi. Bu ko'rsatkich bu bobdagi kod bilan kompilyatsiya bo'ladigan eng so'nggi tuzatish (patch) relizini olishingizni ta'minlaydi. 0.11.0 yoki undan yuqori versiyalarda API keyingi misollardagi bilan bir xil bo'lishiga kafolat yo'q.

Endi koddagi hech narsani o'zgartirmasdan, 2-2-listingda ko'rsatilganidek loyihani yig'amiz.

```console
$ cargo build
    Updating crates.io index
     Locking 8 packages to latest Rust 1.96.0 compatible versions
  Downloaded rand_core v0.10.1
  Downloaded chacha20 v0.10.1
  Downloaded rand v0.10.1
  Downloaded 3 crates (162.9KiB) in 0.59s
   Compiling libc v0.2.186
   Compiling rand_core v0.10.1
   Compiling getrandom v0.4.3
   Compiling cfg-if v1.0.4
   Compiling chacha20 v0.10.1
   Compiling rand v0.10.1
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.03s
```

*2-2-listing: `rand` crateni bog'liqlik sifatida qo'shgandan keyin `cargo build` ishga tushirilgandagi natija*

Sizda versiya raqamlari boshqacha bo'lishi mumkin (lekin SemVer tufayli ularning hammasi kod bilan mos keladi!), qatorlar ham boshqacha bo'lishi (operatsion tizimga qarab) va boshqa tartibda chiqishi mumkin.

Tashqi bog'liqlik qo'shganimizda, Cargo o'sha bog'liqlikka kerak bo'lgan hamma narsaning eng so'nggi versiyalarini *registry* (reyestr) dan oladi. Bu [Crates.io][cratesio] ma'lumotlarining nusxasi. Crates.io Rust ekotizimidagi odamlar ochiq kodli Rust loyihalarini boshqalar foydalanishi uchun joylaydigan sayt.

Registryni yangilagandan keyin Cargo `[dependencies]` bo'limini tekshiradi va ro'yxatdagi hali yuklab olinmagan cratelarni yuklab oladi. Bu holda biz faqat `rand` ni bog'liqlik sifatida yozgan bo'lsak ham, Cargo `rand` ishlashi uchun kerak bo'lgan boshqa cratelarni ham oldi. Cratelarni yuklab olgandan keyin Rust ularni kompilyatsiya qiladi, so'ng tayyor bog'liqliklar bilan loyihani kompilyatsiya qiladi.

Hech narsani o'zgartirmasdan darhol `cargo build` ni qayta ishga tushirsangiz, `Finished` qatoridan boshqa hech qanday natija chiqmaydi. Cargo bog'liqliklarni allaqachon yuklab olib, kompilyatsiya qilganini va siz *Cargo.toml* faylida ular haqida hech narsani o'zgartirmaganingizni biladi. Cargo kodingizda ham hech narsa o'zgarmaganini biladi, shuning uchun uni ham qayta kompilyatsiya qilmaydi. Qiladigan ishi bo'lmagani uchun shunchaki tugaydi.

*src/main.rs* faylini ochib, arzimas o'zgarish kiritib, saqlab, qayta yig'sangiz, faqat ikki qator natija ko'rasiz:

```console
$ cargo build
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
```

Bu qatorlar Cargo buildni faqat *src/main.rs* faylidagi kichik o'zgarishingiz bilan yangilayotganini ko'rsatadi. Bog'liqliklaringiz o'zgarmagan, shuning uchun Cargo ular uchun allaqachon yuklab olib, kompilyatsiya qilgan narsalarini qayta ishlatish mumkinligini biladi.

#### Buildlar bir xil chiqishini ta'minlash

Cargoda siz yoki boshqa birov kodingizni har safar yig'ganda bir xil natija chiqishini ta'minlaydigan mexanizm bor: siz boshqacha ko'rsatmaguningizcha, Cargo faqat siz belgilagan bog'liqlik versiyalaridan foydalanadi. Masalan, keyingi hafta `rand` cratening 0.10.2 versiyasi chiqdi va unda muhim xato tuzatilgan, lekin kodingizni buzadigan regressiya ham bor deylik. Buning oldini olish uchun Rust `cargo build` ni birinchi marta ishga tushirganingizda *Cargo.lock* faylini yaratadi, hozir u *guessing_game* papkasida bor.

Loyihani birinchi marta yig'ganingizda, Cargo shartlarga mos keladigan hamma bog'liqlik versiyalarini aniqlaydi va ularni *Cargo.lock* fayliga yozadi. Loyihani keyinchalik yig'ganingizda, Cargo *Cargo.lock* fayli borligini ko'radi va versiyalarni qaytadan aniqlab o'tirmasdan, unda ko'rsatilgan versiyalardan foydalanadi. Bu sizga avtomatik ravishda bir xil chiqadigan build beradi. Boshqacha aytganda, *Cargo.lock* fayli tufayli siz ochiq ko'rsatib yangilamaguningizcha loyihangiz 0.10.1 da qoladi. *Cargo.lock* fayli buildlar bir xil chiqishi uchun muhim bo'lgani sababli, u ko'pincha loyihadagi boshqa kod bilan birga versiyalarni boshqarish tizimiga qo'shiladi.

#### Crateni yangi versiyaga yangilash

Crateni chindan ham *yangilamoqchi* bo'lsangiz, Cargo `update` buyrug'ini taqdim etadi. U *Cargo.lock* faylini e'tiborsiz qoldiradi va *Cargo.toml* dagi shartlaringizga mos keladigan eng so'nggi versiyalarni aniqlaydi. Keyin Cargo o'sha versiyalarni *Cargo.lock* fayliga yozadi. Aks holda, standart holatda Cargo faqat 0.10.1 dan katta va 0.11.0 dan kichik versiyalarni qidiradi. Agar `rand` crate 0.10.2 va 0.999.0 degan ikkita yangi versiyani chiqargan bo'lsa, `cargo update` ni ishga tushirganda quyidagini ko'rasiz:

```console
$ cargo update
    Updating crates.io index
     Locking 1 package to latest Rust 1.96.0 compatible version
    Updating rand v0.10.1 -> v0.10.2 (available: v0.999.0)
```

Cargo 0.999.0 relizini e'tiborsiz qoldiradi. Shu paytda *Cargo.lock* faylida ham o'zgarishni ko'rasiz: endi siz foydalanayotgan `rand` crate versiyasi 0.10.2 deb yozilgan bo'ladi. `rand` ning 0.999.0 versiyasidan yoki 0.999.*x* turkumidagi istalgan versiyadan foydalanish uchun *Cargo.toml* faylini quyidagicha o'zgartirishingiz kerak bo'lardi (bu o'zgarishni aslida qilmang, chunki keyingi misollar `rand` 0.10 ni nazarda tutadi):

```toml
[dependencies]
rand = "0.999.0"
```

Keyingi safar `cargo build` ni ishga tushirganingizda, Cargo mavjud cratelar registrysini yangilaydi va `rand` talablaringizni siz ko'rsatgan yangi versiyaga qarab qayta hisoblaydi.

[Cargo][doccargo] va [uning ekotizimi][doccratesio] haqida aytadigan gap yana ko'p, ularni 14-bobda muhokama qilamiz, lekin hozircha shularni bilish yetarli. Cargo kutubxonalarni qayta ishlatishni juda osonlashtiradi, shuning uchun Rustaceanlar bir nechta paketdan yig'iladigan kichikroq loyihalar yoza oladi.

<a id="generating-a-random-number"></a>

### Tasodifiy son hosil qilish

Endi `rand` yordamida topiladigan sonni hosil qilishni boshlaymiz. Keyingi qadam: *src/main.rs* faylini 2-3-listingda ko'rsatilganidek yangilash.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {secret_number}");

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
```

*2-3-listing: Tasodifiy son hosil qiladigan kodni qo'shish*

Avval `use rand::prelude::*;` qatorini qo'shamiz. `prelude` modulida `rand` cratening eng ko'p ishlatiladigan qismlari bor, `use` esa ularni dasturimiz scopeida ishlatish imkonini beradi.

Keyin o'rtaga ikkita qator qo'shamiz. Birinchi qatorda `rand::rng` funksiyasini chaqiramiz. U biz foydalanadigan aniq tasodifiy sonlar generatorini beradi: bu generator joriy bajarilish threadiga tegishli va boshlang'ich qiymatni (seed) operatsion tizimdan oladi. Keyin tasodifiy sonlar generatorining `random_range` metodini chaqiramiz. Bu metodni `RngExt` traiti belgilaydi, u biz `use rand::prelude::*;` statementi bilan scopega olib kirgan `rand::prelude` modulining qismi. `random_range` metodi argument sifatida oraliq (range) ifodasini oladi va shu oraliqda tasodifiy son hosil qiladi. Bu yerda ishlatayotgan oraliq ifodasi `start..=end` ko'rinishida bo'lib, pastki va yuqori chegaralarni ham o'z ichiga oladi. Shuning uchun 1 dan 100 gacha son so'rash uchun `1..=100` deb yozamiz.

> Eslatma: qaysi elementlarni scopega olib kirish hamda cratening qaysi metod va funksiyalarini chaqirish kerakligini o'z-o'zidan bilib qolmaysiz, shuning uchun har bir cratening foydalanish ko'rsatmalari yozilgan hujjatlari bor. Cargoning yana bir ajoyib imkoniyati: `cargo doc --open` buyrug'i hamma bog'liqliklaringiz taqdim etgan hujjatlarni lokal yig'ib, brauzerda ochadi. Masalan, `rand` cratening boshqa imkoniyatlari qiziqtirsa, `cargo doc --open` ni ishga tushiring va chapdagi yon panelda `rand` ni bosing.

Ikkinchi yangi qator maxfiy sonni chiqaradi. Dasturni ishlab chiqish paytida uni sinash uchun bu foydali, lekin yakuniy versiyadan uni o'chirib tashlaymiz. Dastur boshlanishi bilanoq javobni chiqarib qo'ysa, bu o'yin bo'lmay qoladi!

Dasturni bir necha marta ishga tushirib ko'ring:

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 7
Please input your guess.
4
You guessed: 4

$ cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 83
Please input your guess.
5
You guessed: 5
```

Har safar boshqa tasodifiy son chiqishi va ularning hammasi 1 dan 100 gacha bo'lishi kerak. Ogohlantirishlar chiqsa, ularga e'tibor bermasangiz ham bo'ladi. Xato chiqsa, *Cargo.toml* faylida `rand = "0.10.1"` borligini tekshiring. `rand` ning kelajakdagi versiyalarida API boshqacha bo'lishi mumkin, lekin `0.10` turkumidagi har qanday versiya bu bobdagi kod bilan ishlashi kerak.

<a id="comparing-the-guess-to-the-secret-number"></a>

## Taxminni maxfiy son bilan solishtirish

Endi foydalanuvchi kiritgan ma'lumot va tasodifiy son bor, ularni solishtirishimiz mumkin. Bu qadam 2-4-listingda ko'rsatilgan. E'tibor bering, bu kod hozircha kompilyatsiya bo'lmaydi, sababini tushuntiramiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    // --snip--

    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
```

*2-4-listing: Ikki sonni solishtirishdan qaytishi mumkin bo'lgan qiymatlarni qayta ishlash*

Avval yana bitta `use` statementini qo'shib, standart kutubxonadan `std::cmp::Ordering` nomli turni scopega olib kiramiz. `Ordering` turi ham enum, uning `Less` (kichik), `Greater` (katta) va `Equal` (teng) variantlari bor. Ikki qiymatni solishtirganda shu uchta natija bo'lishi mumkin.

Keyin pastga `Ordering` turidan foydalanadigan beshta yangi qator qo'shamiz. `cmp` metodi ikki qiymatni solishtiradi va uni solishtirsa bo'ladigan har qanday narsada chaqirish mumkin. U solishtirmoqchi bo'lgan narsangizga referenceni oladi: bu yerda `guess` ni `secret_number` bilan solishtiryapti. Keyin u `use` statementi bilan scopega olib kirgan `Ordering` enumining variantini qaytaradi. `guess` va `secret_number` qiymatlari bilan `cmp` chaqiruvi `Ordering` ning qaysi variantini qaytarganiga qarab, keyin nima qilishni hal qilish uchun [`match`][match] ifodasidan foydalanamiz.

`match` ifodasi *tarmoqlardan* (arms) iborat. Tarmoq solishtiriladigan *pattern* va `match` ga berilgan qiymat shu tarmoq patterniga mos kelsa bajariladigan koddan tuzilgan. Rust `match` ga berilgan qiymatni oladi va har bir tarmoqning patternini navbat bilan ko'rib chiqadi. Patternlar va `match` konstruksiyasi Rustning kuchli imkoniyatlari: ular kodingiz duch kelishi mumkin bo'lgan turli vaziyatlarni ifodalash imkonini beradi va ularning hammasini qayta ishlaganingizni ta'minlaydi. Bu imkoniyatlar mos ravishda 6-bob va 19-bobda batafsil yoritiladi.

Bu yerda ishlatgan `match` ifodamizni misolda ko'rib chiqamiz. Foydalanuvchi 50 deb taxmin qildi, tasodifiy hosil qilingan maxfiy son esa bu safar 38 deylik.

Kod 50 ni 38 bilan solishtirganda, `cmp` metodi `Ordering::Greater` qaytaradi, chunki 50 soni 38 dan katta. `match` ifodasi `Ordering::Greater` qiymatini oladi va har bir tarmoqning patternini tekshira boshlaydi. U birinchi tarmoqning patterni `Ordering::Less` ga qaraydi va `Ordering::Greater` qiymati `Ordering::Less` ga mos kelmasligini ko'radi, shuning uchun bu tarmoqdagi kodni o'tkazib yuborib, keyingi tarmoqqa o'tadi. Keyingi tarmoqning patterni `Ordering::Greater`, u esa `Ordering::Greater` ga *mos keladi*! Shu tarmoqqa tegishli kod bajariladi va ekranga `Too big!` chiqadi. `match` ifodasi birinchi muvaffaqiyatli moslikdan keyin tugaydi, shuning uchun bu vaziyatda oxirgi tarmoqqa qaramaydi.

Biroq 2-4-listingdagi kod hali kompilyatsiya bo'lmaydi. Sinab ko'ramiz:

```console
$ cargo build
   Compiling libc v0.2.186
   Compiling getrandom v0.4.3
   Compiling rand_core v0.10.1
   Compiling cfg-if v1.0.0
   Compiling chacha20 v0.10.1
   Compiling rand v0.10.1
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
error[E0308]: mismatched types
  --> src/main.rs:23:21
   |
23 |     match guess.cmp(&secret_number) {
   |                 --- ^^^^^^^^^^^^^^ expected `&String`, found `&{integer}`
   |                 |
   |                 arguments to this method are incorrect
   |
   = note: expected reference `&String`
              found reference `&{integer}`
note: method defined here
  --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/cmp.rs:1012:7

For more information about this error, try `rustc --explain E0308`.
error: could not compile `guessing_game` (bin "guessing_game") due to 1 previous error
```

Xatoning mag'zi shuki, unda *mos kelmaydigan turlar* (mismatched types) bor. Rustda kuchli, statik turlar tizimi bor. Shu bilan birga, unda turni aniqlash (type inference) ham bor. `let mut guess = String::new()` deb yozganimizda, Rust `guess` `String` bo'lishi kerakligini o'zi aniqladi va bizdan turni yozishni talab qilmadi. `secret_number` esa son turi. Rustning bir nechta son turi 1 dan 100 gacha qiymat ola oladi: 32 bitli son `i32`, ishorasiz 32 bitli son `u32`, 64 bitli son `i64` va boshqalar. Boshqacha ko'rsatilmasa, Rust standart holatda `i32` ni oladi. Rust boshqa son turini aniqlashiga sabab bo'ladigan tur ma'lumotini boshqa joyda qo'shmasangiz, `secret_number` ning turi shu bo'ladi. Xatoning sababi: Rust string bilan son turini solishtira olmaydi.

Pirovardida dastur o'qigan `String` ni maxfiy son bilan son sifatida solishtira olishimiz uchun uni son turiga aylantirmoqchimiz. Buning uchun `main` funksiyasining tanasiga mana bu qatorni qo'shamiz:

**Fayl nomi: src/main.rs**

```rust,ignore
    // --snip--

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    let guess: u32 = guess.trim().parse().expect("Please type a number!");

    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
```

Qator quyidagicha:

```rust,ignore
let guess: u32 = guess.trim().parse().expect("Please type a number!");
```

`guess` nomli o'zgaruvchi yaratamiz. To'xtang, dasturda `guess` nomli o'zgaruvchi allaqachon bor emasmidi? Bor, lekin Rust bizga `guess` ning oldingi qiymatini yangisi bilan to'sib qo'yishga (shadow qilishga) ruxsat beradi va bu qulay. *Shadowing* bizni, masalan, `guess_str` va `guess` kabi ikkita alohida o'zgaruvchi yaratishga majburlamasdan, `guess` nomini qayta ishlatish imkonini beradi. Buni [3-bobda][shadowing] batafsilroq ko'rib chiqamiz, hozircha esa shuni bilib qo'ying: bu imkoniyat ko'pincha qiymatni bir turdan boshqa turga aylantirmoqchi bo'lganda ishlatiladi.

Bu yangi o'zgaruvchini `guess.trim().parse()` ifodasiga bog'laymiz. Ifodadagi `guess` kiritilgan ma'lumot string holida turgan asl `guess` o'zgaruvchisini bildiradi. `String` instanceidagi `trim` metodi boshidagi va oxiridagi bo'sh joylarni olib tashlaydi. Stringni faqat sonli ma'lumot saqlay oladigan `u32` ga aylantirishdan oldin buni qilishimiz shart. `read_line` ishini tugatishi uchun foydalanuvchi taxminini kiritib, <kbd>enter</kbd> ni bosishi kerak, bu esa stringga yangi qator belgisini qo'shadi. Masalan, foydalanuvchi <kbd>5</kbd> deb yozib, <kbd>enter</kbd> ni bossa, `guess` shunday ko'rinadi: `5\n`. `\n` “yangi qator”ni bildiradi. (Windowsda <kbd>enter</kbd> ni bosish karetkani qaytarish va yangi qator belgilarini, ya'ni `\r\n` ni beradi.) `trim` metodi `\n` yoki `\r\n` ni olib tashlaydi, natijada faqat `5` qoladi.

[Stringlarning `parse` metodi][parse] stringni boshqa turga aylantiradi. Bu yerda undan stringni songa aylantirish uchun foydalanamiz. Rustga aynan qaysi son turi kerakligini `let guess: u32` deb aytishimiz kerak. `guess` dan keyingi ikki nuqta (`:`) Rustga o'zgaruvchining turini yozayotganimizni bildiradi. Rustda bir nechta o'rnatilgan son turi bor, bu yerda ko'rayotganingiz `u32` ishorasiz 32 bitli butun son. Kichik musbat son uchun u yaxshi tanlov. Boshqa son turlari haqida [3-bobda][integers] bilib olasiz.

Bundan tashqari, bu dasturdagi `u32` annotatsiyasi va `secret_number` bilan solishtirish tufayli Rust `secret_number` ham `u32` bo'lishi kerakligini aniqlaydi. Demak, endi bir xil turdagi ikki qiymat solishtiriladi!

`parse` metodi faqat mantiqan songa aylantirish mumkin bo'lgan belgilar bilan ishlaydi, shuning uchun osongina xato berishi mumkin. Masalan, stringda `A👍%` bo'lsa, uni songa aylantirishning iloji yo'q. Bajarilmay qolishi mumkinligi uchun `parse` metodi xuddi `read_line` metodi kabi `Result` turini qaytaradi (yuqorida [“Ehtimoliy xatoni `Result` bilan qayta ishlash”](#handling-potential-failure-with-result) bo'limida muhokama qilingan). Bu `Result` bilan ham xuddi shunday ishlaymiz, ya'ni yana `expect` metodidan foydalanamiz. `parse` stringdan son yarata olmagani uchun `Result` ning `Err` variantini qaytarsa, `expect` chaqiruvi o'yinni to'xtatadi va biz bergan xabarni chiqaradi. `parse` stringni songa muvaffaqiyatli aylantira olsa, `Result` ning `Ok` variantini qaytaradi va `expect` `Ok` qiymati ichidagi bizga kerakli sonni qaytaradi.

Endi dasturni ishga tushiramiz:

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.26s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 58
Please input your guess.
  76
You guessed: 76
Too big!
```

Ajoyib! Taxmin oldiga bo'sh joylar qo'shilgan bo'lsa ham, dastur foydalanuvchi 76 deb taxmin qilganini tushundi. Har xil ma'lumot kiritilganda qanday ishlashini tekshirish uchun dasturni bir necha marta ishga tushiring: sonni to'g'ri toping, juda katta son kiriting va juda kichik son kiriting.

O'yinning katta qismi endi ishlayapti, lekin foydalanuvchi faqat bitta taxmin qila oladi. Sikl qo'shib, buni o'zgartiramiz!

## Sikl yordamida bir necha marta taxmin qilish

`loop` kalit so'zi cheksiz sikl yaratadi. Foydalanuvchiga sonni topish uchun ko'proq imkoniyat berish maqsadida sikl qo'shamiz:

**Fayl nomi: src/main.rs**

```rust,ignore
    // --snip--

    println!("The secret number is: {secret_number}");

    loop {
        println!("Please input your guess.");

        // --snip--

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => println!("You win!"),
        }
    }
}
```

Ko'rib turganingizdek, taxmin kiritishni so'rashdan boshlab hamma narsani sikl ichiga ko'chirdik. Sikl ichidagi qatorlarni yana to'rttadan bo'sh joy bilan ichkariga suring va dasturni qayta ishga tushiring. Endi dastur to'xtovsiz yangi taxmin so'rayveradi, bu esa yangi muammo tug'diradi. Foydalanuvchi o'yindan chiqa olmaydiganga o'xshaydi!

Foydalanuvchi dasturni har doim <kbd>ctrl</kbd>-<kbd>C</kbd> klaviatura birikmasi bilan to'xtatishi mumkin. Lekin bu to'ymas maxluqdan qutulishning yana bir yo'li bor. Uni [“Taxminni maxfiy son bilan solishtirish”](#comparing-the-guess-to-the-secret-number) bo'limida `parse` ni muhokama qilganda aytgan edik: foydalanuvchi son bo'lmagan javob kiritsa, dastur to'xtaydi. Foydalanuvchiga chiqish imkonini berish uchun shundan foydalanishimiz mumkin, mana bunday:

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 59
Please input your guess.
45
You guessed: 45
Too small!
Please input your guess.
60
You guessed: 60
Too big!
Please input your guess.
59
You guessed: 59
You win!
Please input your guess.
quit

thread 'main' (6694925) panicked at src/main.rs:28:47:
Please type a number!: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

`quit` deb yozish o'yinni tugatadi, lekin e'tibor bersangiz, son bo'lmagan boshqa har qanday ma'lumot ham shunday qiladi. Yumshoq qilib aytganda, bu eng yaxshi yechim emas: to'g'ri son topilganda ham o'yin to'xtashini xohlaymiz.

<a id="quitting-after-a-correct-guess"></a>

### To'g'ri topilgandan keyin chiqish

`break` statementini qo'shib, foydalanuvchi yutganda o'yin tugaydigan qilamiz:

**Fayl nomi: src/main.rs**

```rust,ignore
        // --snip--

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
```

`You win!` dan keyin `break` qatorini qo'shish foydalanuvchi maxfiy sonni to'g'ri topganda dasturni sikldan chiqaradi. Sikldan chiqish dasturdan chiqishni ham anglatadi, chunki sikl `main` ning oxirgi qismi.

### Noto'g'ri kiritilgan ma'lumotni qayta ishlash

O'yinni yanada yaxshilash uchun foydalanuvchi son bo'lmagan narsa kiritganda dasturni to'xtatish o'rniga, son bo'lmagan kiritmani e'tiborsiz qoldiramiz, shunda foydalanuvchi taxmin qilishda davom eta oladi. Buning uchun `guess` `String` dan `u32` ga aylantiriladigan qatorni 2-5-listingda ko'rsatilganidek o'zgartiramiz.

**Fayl nomi: src/main.rs**

```rust,ignore
        // --snip--

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        // --snip--
```

*2-5-listing: Son bo'lmagan taxminda dasturni to'xtatish o'rniga uni e'tiborsiz qoldirib, yangi taxmin so'rash*

Xatoda dasturni to'xtatishdan xatoni qayta ishlashga o'tish uchun `expect` chaqiruvini `match` ifodasiga almashtiramiz. Eslang, `parse` `Result` turini qaytaradi, `Result` esa `Ok` va `Err` variantlari bor enum. Bu yerda ham xuddi `cmp` metodining `Ordering` natijasi bilan qilganimizdek `match` ifodasidan foydalanyapmiz.

`parse` stringni songa muvaffaqiyatli aylantira olsa, hosil bo'lgan son turgan `Ok` qiymatini qaytaradi. Bu `Ok` qiymati birinchi tarmoqning patterniga mos keladi va `match` ifodasi `parse` hosil qilib `Ok` qiymati ichiga joylagan `num` qiymatini shunchaki qaytaradi. Bu son aynan kerakli joyga, ya'ni biz yaratayotgan yangi `guess` o'zgaruvchisiga tushadi.

`parse` stringni songa aylantira *olmasa*, xato haqida ko'proq ma'lumot turgan `Err` qiymatini qaytaradi. `Err` qiymati birinchi `match` tarmog'idagi `Ok(num)` patterniga mos kelmaydi, lekin ikkinchi tarmoqdagi `Err(_)` patterniga mos keladi. Pastki chiziq `_` hamma narsani qamrab oluvchi qiymat: bu misolda ichida qanday ma'lumot bo'lishidan qat'i nazar, hamma `Err` qiymatlariga mos kelsin demoqchimiz. Shuning uchun dastur ikkinchi tarmoqdagi kodni, ya'ni `continue` ni bajaradi. U dasturga `loop` ning keyingi iteratsiyasiga o'tib, yangi taxmin so'rashni aytadi. Shunday qilib, dastur `parse` duch kelishi mumkin bo'lgan hamma xatolarni amalda e'tiborsiz qoldiradi!

Endi dasturdagi hamma narsa kutilganidek ishlashi kerak. Sinab ko'ramiz:

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 61
Please input your guess.
10
You guessed: 10
Too small!
Please input your guess.
99
You guessed: 99
Too big!
Please input your guess.
foo
Please input your guess.
61
You guessed: 61
You win!
```

Zo'r! Oxirgi kichik o'zgarish bilan son topish o'yinini tugatamiz. Eslang, dastur hali ham maxfiy sonni chiqaryapti. Bu sinash uchun yaxshi edi, lekin o'yinni buzadi. Maxfiy sonni chiqaradigan `println!` ni o'chiramiz. 2-6-listing yakuniy kodni ko'rsatadi.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
```

*2-6-listing: Son topish o'yinining to'liq kodi*

Shu bilan son topish o'yinini muvaffaqiyatli yaratdingiz. Tabriklaymiz!

## Xulosa

Bu loyiha sizni Rustning ko'plab yangi tushunchalari bilan amalda tanishtirdi: `let`, `match`, funksiyalar, tashqi cratelardan foydalanish va boshqalar. Keyingi bir necha bobda bu tushunchalarni batafsilroq o'rganasiz. 3-bob aksariyat dasturlash tillarida bor bo'lgan o'zgaruvchilar, ma'lumot turlari va funksiyalar kabi tushunchalarni yoritadi va ulardan Rustda qanday foydalanishni ko'rsatadi. 4-bob ownershipni o'rganadi. Bu Rustni boshqa tillardan ajratib turadigan imkoniyat. 5-bob structlar va metod sintaksisini muhokama qiladi, 6-bob esa enumlar qanday ishlashini tushuntiradi.

[prelude]: https://doc.rust-lang.org/std/prelude/index.html
[variables-and-mutability]: ch03-01-variables-and-mutability.md#variables-and-mutability
[comments]: ch03-04-comments.md
[string]: https://doc.rust-lang.org/std/string/struct.String.html
[iostdin]: https://doc.rust-lang.org/std/io/struct.Stdin.html
[read_line]: https://doc.rust-lang.org/std/io/struct.Stdin.html#method.read_line
[result]: https://doc.rust-lang.org/std/result/enum.Result.html
[enums]: ch06-00-enums.md
[expect]: https://doc.rust-lang.org/std/result/enum.Result.html#method.expect
[recover]: ch09-02-recoverable-errors-with-result.md
[randcrate]: https://crates.io/crates/rand
[semver]: http://semver.org
[cratesio]: https://crates.io/
[doccargo]: https://doc.rust-lang.org/cargo/
[doccratesio]: https://doc.rust-lang.org/cargo/reference/publishing.html
[match]: ch06-02-match.md
[shadowing]: ch03-01-variables-and-mutability.md#shadowing
[parse]: https://doc.rust-lang.org/std/primitive.str.html#method.parse
[integers]: ch03-02-data-types.md#integer-types

---

[← 1.3. Hello, Cargo!](ch01-03-hello-cargo.md) | [Mundarija](README.md) | [3-bob. Dasturlashning umumiy tushunchalari →](ch03-00-common-programming-concepts.md)
