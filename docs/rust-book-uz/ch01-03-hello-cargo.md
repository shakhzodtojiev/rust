# 1.3. Hello, Cargo!

Cargo Rustning yig'ish tizimi va paket menejeri. Aksariyat Rustaceanlar Rust loyihalarini shu vosita bilan boshqaradi, chunki Cargo ko'p ishni siz uchun bajaradi: kodingizni yig'adi, kodingiz tayanadigan kutubxonalarni yuklab oladi va o'sha kutubxonalarni ham yig'adi. (Kodingizga kerak bo'lgan kutubxonalarni *bog'liqliklar* (dependencies) deb ataymiz.)

Shu paytgacha yozganimiz kabi eng oddiy Rust dasturlarida hech qanday bog'liqlik yo'q. “Hello, world!” loyihasini Cargo bilan yig'ganimizda, u Cargoning faqat kodni yig'adigan qismidan foydalanardi. Murakkabroq Rust dasturlari yozganingizda bog'liqliklar qo'shasiz va loyihani Cargo bilan boshlagan bo'lsangiz, bog'liqlik qo'shish ancha oson bo'ladi.

Rust loyihalarining mutlaq ko'pchiligi Cargodan foydalangani uchun, kitobning qolgan qismi siz ham Cargo ishlatyapsiz deb hisoblaydi. [“O'rnatish”][installation] bo'limida aytilgan rasmiy o'rnatuvchilardan foydalangan bo'lsangiz, Cargo Rust bilan birga o'rnatilgan. Rustni boshqa yo'l bilan o'rnatgan bo'lsangiz, Cargo bor-yo'qligini terminalda quyidagini kiritib tekshiring:

```console
$ cargo --version
```

Versiya raqamini ko'rsangiz, demak, u sizda bor! `command not found` kabi xatoni ko'rsangiz, Cargoni alohida qanday o'rnatishni bilish uchun o'zingiz foydalangan o'rnatish usulining hujjatlarini ko'ring.

## Cargo yordamida loyiha yaratish

Cargo yordamida yangi loyiha yaratamiz va u avvalgi “Hello, world!” loyihamizdan nimasi bilan farq qilishini ko'ramiz. *projects* papkasiga (yoki kodingizni saqlashga qaror qilgan joyga) qayting. Keyin istalgan operatsion tizimda quyidagini ishga tushiring:

```console
$ cargo new hello_cargo
$ cd hello_cargo
```

Birinchi buyruq *hello_cargo* nomli yangi papka va loyiha yaratadi. Loyihamizni *hello_cargo* deb nomladik, Cargo esa uning fayllarini xuddi shu nomli papkada yaratadi.

*hello_cargo* papkasiga kirib, fayllar ro'yxatini ko'ring. Cargo biz uchun ikkita fayl va bitta papka yaratganini ko'rasiz: *Cargo.toml* fayli va ichida *main.rs* fayli bor *src* papkasi.

U *.gitignore* fayli bilan birga yangi Git repozitoriysini ham yaratgan. `cargo new` ni mavjud Git repozitoriysi ichida ishga tushirsangiz, Git fayllari yaratilmaydi. Bu xatti-harakatni `cargo new --vcs=git` yordamida o'zgartirish mumkin.

> Eslatma: Git keng tarqalgan versiyalarni boshqarish tizimi. `--vcs` flagi yordamida `cargo new` boshqa versiyalarni boshqarish tizimidan foydalanadigan yoki umuman foydalanmaydigan qilish mumkin. Mavjud variantlarni ko'rish uchun `cargo new --help` buyrug'ini bering.

*Cargo.toml* faylini o'zingiz yoqtirgan matn muharririda oching. U 1-2-listingdagi kodga o'xshash bo'lishi kerak.

**Fayl nomi: Cargo.toml**

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
```

*1-2-listing: `cargo new` yaratgan _Cargo.toml_ faylining tarkibi*

Bu fayl [*TOML*][toml] (*Tom's Obvious, Minimal Language*) formatida. Cargo konfiguratsiyasi shu formatda yoziladi.

Birinchi qatordagi `[package]` bo'lim sarlavhasi bo'lib, undan keyingi qatorlar paketni sozlayotganini bildiradi. Bu faylga ko'proq ma'lumot qo'shganimiz sari boshqa bo'limlarni ham qo'shamiz.

Keyingi uch qator Cargoga dasturingizni kompilyatsiya qilish uchun kerakli konfiguratsiya ma'lumotlarini belgilaydi: nom, versiya va foydalaniladigan Rust editioni. `edition` kaliti haqida [E ilovada][appendix-e] gaplashamiz.

Oxirgi qatordagi `[dependencies]` loyihangizning bog'liqliklari sanab o'tiladigan bo'limning boshlanishi. Rustda kod paketlari *crate* deb ataladi. Bu loyiha uchun boshqa cratelar kerak bo'lmaydi, lekin 2-bobdagi birinchi loyihada kerak bo'ladi, bog'liqliklar bo'limidan o'shanda foydalanamiz.

Endi *src/main.rs* faylini ochib ko'ring:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    println!("Hello, world!");
}
```

Cargo siz uchun xuddi 1-1-listingda yozganimizdek “Hello, world!” dasturini yaratibdi! Hozircha bizning loyihamiz bilan Cargo yaratgan loyihaning farqi shuki, Cargo kodni *src* papkasiga joylagan va yuqori papkada *Cargo.toml* konfiguratsiya fayli bor.

Cargo manba fayllaringiz *src* papkasi ichida bo'lishini kutadi. Loyihaning yuqori darajadagi papkasi faqat README fayllari, litsenziya ma'lumotlari, konfiguratsiya fayllari va kodingizga aloqasi yo'q boshqa narsalar uchun. Cargo loyihalaringizni tartibga solishga yordam beradi: har bir narsaning o'z joyi bor va har bir narsa o'z joyida.

“Hello, world!” loyihasida qilganimizdek Cargosiz loyiha boshlagan bo'lsangiz, uni Cargodan foydalanadigan loyihaga aylantirish mumkin. Loyiha kodini *src* papkasiga ko'chiring va mos *Cargo.toml* faylini yarating. *Cargo.toml* faylini olishning oson yo'li `cargo init` buyrug'ini berish: u faylni avtomatik yaratadi.

## Cargo loyihasini yig'ish va ishga tushirish

Endi “Hello, world!” dasturini Cargo bilan yig'ish va ishga tushirish nimasi bilan farq qilishini ko'ramiz! *hello_cargo* papkasida turib, quyidagi buyruq bilan loyihangizni yig'ing:

```console
$ cargo build
   Compiling hello_cargo v0.1.0 (file:///projects/hello_cargo)
    Finished dev [unoptimized + debuginfo] target(s) in 2.85 secs
```

Bu buyruq bajariladigan faylni joriy papkada emas, *target/debug/hello_cargo* da (Windowsda *target\debug\hello_cargo.exe*) yaratadi. Standart holatda debug build qilingani uchun Cargo binary faylni *debug* nomli papkaga joylaydi. Bajariladigan faylni quyidagi buyruq bilan ishga tushirish mumkin:

```console
$ ./target/debug/hello_cargo # or .\target\debug\hello_cargo.exe on Windows
Hello, world!
```

Hammasi joyida bo'lsa, terminalda `Hello, world!` chiqishi kerak. `cargo build` ni birinchi marta ishga tushirganda Cargo yuqori darajada yangi *Cargo.lock* faylini ham yaratadi. Bu fayl loyihangizdagi bog'liqliklarning aniq versiyalarini kuzatib boradi. Bu loyihada bog'liqlik yo'q, shuning uchun fayl ichi ancha bo'sh. Bu faylni hech qachon qo'lda o'zgartirishingiz kerak bo'lmaydi, uning tarkibini Cargo o'zi boshqaradi.

Hozirgina loyihani `cargo build` bilan yig'ib, `./target/debug/hello_cargo` bilan ishga tushirdik. Lekin `cargo run` yordamida kodni kompilyatsiya qilib, hosil bo'lgan faylni ishga tushirishni bitta buyruqda bajarish ham mumkin:

```console
$ cargo run
    Finished dev [unoptimized + debuginfo] target(s) in 0.0 secs
     Running `target/debug/hello_cargo`
Hello, world!
```

`cargo build` ni ishga tushirib, keyin binary faylning to'liq yo'lini yozishni eslab yurishdan ko'ra `cargo run` ishlatish qulayroq, shuning uchun aksariyat dasturchilar `cargo run` dan foydalanadi.

E'tibor bering, bu safar Cargo `hello_cargo` ni kompilyatsiya qilayotgani haqidagi natijani ko'rmadik. Cargo fayllar o'zgarmaganini aniqladi, shuning uchun qayta yig'masdan, binary faylni shunchaki ishga tushirdi. Manba kodni o'zgartirganingizda, Cargo loyihani ishga tushirishdan oldin qayta yig'gan bo'lardi va siz quyidagi natijani ko'rardingiz:

```console
$ cargo run
   Compiling hello_cargo v0.1.0 (file:///projects/hello_cargo)
    Finished dev [unoptimized + debuginfo] target(s) in 0.33 secs
     Running `target/debug/hello_cargo`
Hello, world!
```

Cargoda `cargo check` buyrug'i ham bor. Bu buyruq kodingiz kompilyatsiya bo'lishini tez tekshiradi, lekin bajariladigan fayl yaratmaydi:

```console
$ cargo check
   Checking hello_cargo v0.1.0 (file:///projects/hello_cargo)
    Finished dev [unoptimized + debuginfo] target(s) in 0.32 secs
```

Nega bajariladigan fayl kerak bo'lmasligi mumkin? Ko'pincha `cargo check` `cargo build` dan ancha tez ishlaydi, chunki u bajariladigan fayl yaratish qadamini o'tkazib yuboradi. Kod yozish davomida ishingizni doim tekshirib tursangiz, `cargo check` loyihangiz hali ham kompilyatsiya bo'layotganini tezroq bildiradi! Shuning uchun ko'plab Rustaceanlar dastur yozish davomida uning kompilyatsiya bo'lishini tekshirish uchun vaqti-vaqti bilan `cargo check` ni ishga tushiradi. Bajariladigan faylni ishlatishga tayyor bo'lganda esa `cargo build` ni ishga tushiradi.

Cargo haqida shu paytgacha o'rganganlarimizni takrorlaymiz:

- `cargo new` bilan loyiha yaratish mumkin.
- `cargo build` bilan loyihani yig'ish mumkin.
- `cargo run` bilan loyihani bir qadamda yig'ish va ishga tushirish mumkin.
- `cargo check` bilan binary fayl yaratmasdan, loyihada xato bor-yo'qligini tekshirish mumkin.
- Cargo yig'ish natijasini kodimiz turgan papkada emas, *target/debug* papkasida saqlaydi.

Cargodan foydalanishning yana bir afzalligi shuki, qaysi operatsion tizimda ishlashingizdan qat'i nazar, buyruqlar bir xil. Shuning uchun bundan buyon Linux va macOS hamda Windows uchun alohida ko'rsatmalar bermaymiz.

## Reliz uchun yig'ish

Loyihangiz nihoyat relizga tayyor bo'lganda, uni optimallashtirishlar bilan kompilyatsiya qilish uchun `cargo build --release` dan foydalaning. Bu buyruq bajariladigan faylni *target/debug* emas, *target/release* papkasida yaratadi. Optimallashtirishlar Rust kodingizni tezroq ishlatadi, lekin ularni yoqish dasturning kompilyatsiya vaqtini uzaytiradi. Shuning uchun ikki xil profil bor: biri ishlab chiqish uchun, bunda tez va tez-tez qayta yig'ish kerak bo'ladi, ikkinchisi foydalanuvchiga beradigan yakuniy dasturni yig'ish uchun, u qayta-qayta yig'ilmaydi va iloji boricha tez ishlaydi. Kodingizning ishlash vaqtini o'lchayotgan bo'lsangiz, albatta `cargo build --release` ni ishga tushiring va o'lchovni *target/release* dagi bajariladigan fayl bilan qiling.

## Cargo qoidalaridan foydalanish

Oddiy loyihalarda Cargo shunchaki `rustc` ishlatishga nisbatan ko'p foyda bermaydi, lekin dasturlaringiz murakkablashgani sari u o'z qadrini ko'rsatadi. Dastur bir nechta faylga o'sganda yoki unga bog'liqlik kerak bo'lganda, yig'ishni muvofiqlashtirishni Cargoga topshirish ancha oson.

`hello_cargo` loyihasi oddiy bo'lsa ham, u Rust bilan ishlash davomida foydalanadigan haqiqiy vositalarning ko'pini allaqachon ishlatyapti. Aslida, istalgan mavjud loyiha ustida ishlash uchun quyidagi buyruqlar bilan kodni Git orqali yuklab olib, loyiha papkasiga o'tib, uni yig'ishingiz mumkin:

```console
$ git clone example.org/someproject
$ cd someproject
$ cargo build
```

Cargo haqida ko'proq ma'lumotni [uning hujjatlaridan][cargo] o'qing.

## Xulosa

Siz Rust sayohatini ajoyib boshladingiz! Bu bobda quyidagilarni o'rgandingiz:

- `rustup` yordamida Rustning eng so'nggi barqaror versiyasini o'rnatish.
- Rustning yangiroq versiyasiga yangilash.
- Lokal o'rnatilgan hujjatlarni ochish.
- To'g'ridan-to'g'ri `rustc` yordamida “Hello, world!” dasturini yozish va ishga tushirish.
- Cargo qoidalari asosida yangi loyiha yaratish va ishga tushirish.

Endi Rust kodini o'qish va yozishga ko'nikish uchun kattaroq dastur yaratishning ayni vaqti. Shuning uchun 2-bobda son topish o'yini dasturini yaratamiz. Agar avval dasturlashning umumiy tushunchalari Rustda qanday ishlashini o'rganishni istasangiz, 3-bobga o'ting, keyin 2-bobga qayting.

[installation]: ch01-01-installation.md#installation
[toml]: https://toml.io
[appendix-e]: appendix-05-editions.md
[cargo]: https://doc.rust-lang.org/cargo/

---

[← 1.2. Hello, World!](ch01-02-hello-world.md) | [Mundarija](README.md) | [2-bob. Son topish o'yinini dasturlash →](ch02-00-guessing-game-tutorial.md)
