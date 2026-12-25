# Rust dasturlash tili

*The Rust Programming Language* kitobining to'liq, norasmiy o'zbekcha tarjimasi. Kitob Rustni noldan o'rgatadi: o'rnatishdan boshlab ko'p threadli veb-server yozishgacha.

- **Sayt:** [shakhzodtojiev.github.io/rust](https://shakhzodtojiev.github.io/rust/). Unda qidiruv bor, ▶ tugmasi chiqqan misollarni esa sahifaning o'zida ishga tushirish mumkin.
- **Asl kitob:** inglizcha matn [rust-lang/book](https://github.com/rust-lang/book) repozitoriysining [`0dc9b6b`](https://github.com/rust-lang/book/tree/0dc9b6b273e51160f839868c1b8287a4e4221cec) commitidan (2026-yil 3-dekabr) olingan. Uning veb-versiyasi: [doc.rust-lang.org/book](https://doc.rust-lang.org/book/).
- **Mualliflar:** Steve Klabnik, Carol Nichols va Chris Krycho, Rust hamjamiyati hissalari bilan.
- **Kod misollari** asl kitobdagidek qoldirilgan, faqat ulardagi izohlar o'zbekchaga o'girilgan. Dastur chiqaradigan matnlar va kompilyator xabarlari inglizcha, chunki ularni o'z kompyuteringizda ham shu ko'rinishda ko'rasiz.
- **Rasmlar** asl kitobdan olingan, ulardagi yozuvlar inglizcha. Har bir rasmning o'zbekcha tavsifi bor.
- **Tuzatilgan joy:** 20-bobning [“Makrolar”](ch20-05-macros.md) bo'limida asl matn `vec!` makrosi patternini tushuntirayotib, adashib 20-29-listingni ko'rsatadi. Tarjimada to'g'ri raqam, 20-35-listing yozilgan.
- **Atamalar:** ownership, trait, closure kabi atamalar inglizcha qoldirilgan, ularning qisqacha ma'nosi [Atamalar](#atamalar) bo'limida.
- **Litsenziya:** asl kitob kabi, [MIT](LICENSE-MIT) yoki [Apache 2.0](LICENSE-APACHE) litsenziyasi, xohlaganingizni tanlaysiz. Asl matn huquqi: “Copyright (c) 2010 The Rust Project Developers”.

## Mundarija

- [Rust dasturlash tili](title-page.md)
- [So'zboshi](foreword.md)
- [Kirish](ch00-00-introduction.md)
- [1-bob. Ishni boshlash](ch01-00-getting-started.md)
  - [1.1. O'rnatish](ch01-01-installation.md)
  - [1.2. Hello, World!](ch01-02-hello-world.md)
  - [1.3. Hello, Cargo!](ch01-03-hello-cargo.md)
- [2-bob. Son topish o'yinini dasturlash](ch02-00-guessing-game-tutorial.md)
- [3-bob. Dasturlashning umumiy tushunchalari](ch03-00-common-programming-concepts.md)
  - [3.1. O'zgaruvchilar va o'zgaruvchanlik](ch03-01-variables-and-mutability.md)
  - [3.2. Ma'lumot turlari](ch03-02-data-types.md)
  - [3.3. Funksiyalar](ch03-03-how-functions-work.md)
  - [3.4. Izohlar](ch03-04-comments.md)
  - [3.5. Boshqaruv oqimi](ch03-05-control-flow.md)
- [4-bob. Ownershipni tushunish](ch04-00-understanding-ownership.md)
  - [4.1. Ownership nima?](ch04-01-what-is-ownership.md)
  - [4.2. Referencelar va borrowing](ch04-02-references-and-borrowing.md)
  - [4.3. Slice turi](ch04-03-slices.md)
- [5-bob. Bog'liq ma'lumotlarni structlarga birlashtirish](ch05-00-structs.md)
  - [5.1. Structlarni aniqlash va ulardan instance yaratish](ch05-01-defining-structs.md)
  - [5.2. Structlardan foydalanadigan namuna dastur](ch05-02-example-structs.md)
  - [5.3. Metodlar](ch05-03-method-syntax.md)
- [6-bob. Enumlar va pattern matching](ch06-00-enums.md)
  - [6.1. Enumni aniqlash](ch06-01-defining-an-enum.md)
  - [6.2. `match` boshqaruv konstruksiyasi](ch06-02-match.md)
  - [6.3. `if let` va `let...else` bilan ixcham boshqaruv oqimi](ch06-03-if-let.md)
- [7-bob. Paketlar, cratelar va modullar](ch07-00-managing-growing-projects-with-packages-crates-and-modules.md)
  - [7.1. Paketlar va cratelar](ch07-01-packages-and-crates.md)
  - [7.2. Scope va maxfiylikni modullar bilan boshqarish](ch07-02-defining-modules-to-control-scope-and-privacy.md)
  - [7.3. Modul daraxtidagi elementga murojaat qilish yo'llari](ch07-03-paths-for-referring-to-an-item-in-the-module-tree.md)
  - [7.4. Yo'llarni `use` kalit so'zi bilan scopega olib kirish](ch07-04-bringing-paths-into-scope-with-the-use-keyword.md)
  - [7.5. Modullarni alohida fayllarga ajratish](ch07-05-separating-modules-into-different-files.md)
- [8-bob. Keng tarqalgan to'plamlar](ch08-00-common-collections.md)
  - [8.1. Qiymatlar ro'yxatini vectorlarda saqlash](ch08-01-vectors.md)
  - [8.2. UTF-8 kodlangan matnni stringlarda saqlash](ch08-02-strings.md)
  - [8.3. Kalitlarni qiymatlari bilan hash mapda saqlash](ch08-03-hash-maps.md)
- [9-bob. Xatolar bilan ishlash](ch09-00-error-handling.md)
  - [9.1. `panic!` va tuzatib bo'lmaydigan xatolar](ch09-01-unrecoverable-errors-with-panic.md)
  - [9.2. `Result` va tuzatib bo'ladigan xatolar](ch09-02-recoverable-errors-with-result.md)
  - [9.3. `panic!` qilish kerakmi yoki `panic!` qilmaslikmi?](ch09-03-to-panic-or-not-to-panic.md)
- [10-bob. Generic turlar, traitlar va lifetimelar](ch10-00-generics.md)
  - [10.1. Generic ma'lumot turlari](ch10-01-syntax.md)
  - [10.2. Umumiy xatti-harakatni traitlar bilan belgilash](ch10-02-traits.md)
  - [10.3. Referencelarni lifetimelar bilan tekshirish](ch10-03-lifetime-syntax.md)
- [11-bob. Avtomatik testlar yozish](ch11-00-testing.md)
  - [11.1. Testlar qanday yoziladi](ch11-01-writing-tests.md)
  - [11.2. Testlarning ishga tushishini boshqarish](ch11-02-running-tests.md)
  - [11.3. Testlarni tashkil qilish](ch11-03-test-organization.md)
- [12-bob. I/O loyihasi: buyruqlar qatori dasturini yaratish](ch12-00-an-io-project.md)
  - [12.1. Buyruqlar qatori argumentlarini qabul qilish](ch12-01-accepting-command-line-arguments.md)
  - [12.2. Faylni o'qish](ch12-02-reading-a-file.md)
  - [12.3. Modullilik va xatolar bilan ishlashni yaxshilash uchun refaktoring](ch12-03-improving-error-handling-and-modularity.md)
  - [12.4. Test asosida ishlab chiqish (TDD) bilan imkoniyat qo'shish](ch12-04-testing-the-librarys-functionality.md)
  - [12.5. Muhit o'zgaruvchilari bilan ishlash](ch12-05-working-with-environment-variables.md)
  - [12.6. Xatolarni standart xato oqimiga yo'naltirish](ch12-06-writing-to-stderr-instead-of-stdout.md)
- [13-bob. Funksional til imkoniyatlari: iteratorlar va closurelar](ch13-00-functional-features.md)
  - [13.1. Closurelar](ch13-01-closures.md)
  - [13.2. Elementlar ketma-ketligini iteratorlar bilan qayta ishlash](ch13-02-iterators.md)
  - [13.3. I/O loyihamizni yaxshilash](ch13-03-improving-our-io-project.md)
  - [13.4. Tezlik: sikllar va iteratorlar](ch13-04-performance.md)
- [14-bob. Cargo va Crates.io haqida batafsilroq](ch14-00-more-about-cargo.md)
  - [14.1. Buildni reliz profillari bilan sozlash](ch14-01-release-profiles.md)
  - [14.2. Crateni Crates.io saytida nashr qilish](ch14-02-publishing-to-crates-io.md)
  - [14.3. Cargo workspacelari](ch14-03-cargo-workspaces.md)
  - [14.4. Binary fayllarni `cargo install` bilan o'rnatish](ch14-04-installing-binaries.md)
  - [14.5. Cargoni o'z buyruqlaringiz bilan kengaytirish](ch14-05-extending-cargo.md)
- [15-bob. Smart pointerlar](ch15-00-smart-pointers.md)
  - [15.1. Heapdagi ma'lumotga `Box<T>` bilan ishora qilish](ch15-01-box.md)
  - [15.2. Smart pointerlardan oddiy reference kabi foydalanish](ch15-02-deref.md)
  - [15.3. Tozalash paytida `Drop` traiti bilan kod bajarish](ch15-03-drop.md)
  - [15.4. `Rc<T>`: referencelarni sanaydigan smart pointer](ch15-04-rc.md)
  - [15.5. `RefCell<T>` va ichki o'zgaruvchanlik (interior mutability) patterni](ch15-05-interior-mutability.md)
  - [15.6. Reference halqalari xotirani sizdirishi mumkin](ch15-06-reference-cycles.md)
- [16-bob. Qo'rquvsiz concurrency](ch16-00-concurrency.md)
  - [16.1. Kodni bir vaqtda bajarish uchun threadlardan foydalanish](ch16-01-threads.md)
  - [16.2. Threadlar orasida ma'lumotni xabar uzatish bilan yuborish](ch16-02-message-passing.md)
  - [16.3. Umumiy holatli concurrency](ch16-03-shared-state.md)
  - [16.4. `Send` va `Sync` bilan kengaytiriladigan concurrency](ch16-04-extensible-concurrency-sync-and-send.md)
- [17-bob. Asinxron dasturlash asoslari: async, await, futurelar va streamlar](ch17-00-async-await.md)
  - [17.1. Futurelar va async sintaksisi](ch17-01-futures-and-syntax.md)
  - [17.2. Concurrencyni async bilan qo'llash](ch17-02-concurrency-with-async.md)
  - [17.3. Boshqaruvni runtimega berish](ch17-03-more-futures.md)
  - [17.4. Streamlar: ketma-ket keladigan futurelar](ch17-04-streams.md)
  - [17.5. Async traitlariga yaqinroqdan nazar](ch17-05-traits-for-async.md)
  - [17.6. Hammasini birlashtiramiz: futurelar, tasklar va threadlar](ch17-06-futures-tasks-threads.md)
- [18-bob. Obyektga yo'naltirilgan dasturlash imkoniyatlari](ch18-00-oop.md)
  - [18.1. Obyektga yo'naltirilgan tillarning xususiyatlari](ch18-01-what-is-oo.md)
  - [18.2. Umumiy xatti-harakatni trait objectlar bilan abstraksiyalash](ch18-02-trait-objects.md)
  - [18.3. Obyektga yo'naltirilgan dizayn patternini yozish](ch18-03-oo-design-patterns.md)
- [19-bob. Patternlar va matching](ch19-00-patterns.md)
  - [19.1. Pattern ishlatish mumkin bo'lgan barcha joylar](ch19-01-all-the-places-for-patterns.md)
  - [19.2. Refutability: pattern mos kelmay qolishi mumkinmi](ch19-02-refutability.md)
  - [19.3. Pattern sintaksisi](ch19-03-pattern-syntax.md)
- [20-bob. Ilg'or imkoniyatlar](ch20-00-advanced-features.md)
  - [20.1. Unsafe Rust](ch20-01-unsafe-rust.md)
  - [20.2. Traitlarning ilg'or imkoniyatlari](ch20-02-advanced-traits.md)
  - [20.3. Turlarning ilg'or imkoniyatlari](ch20-03-advanced-types.md)
  - [20.4. Funksiya va closurelarning ilg'or imkoniyatlari](ch20-04-advanced-functions-and-closures.md)
  - [20.5. Makrolar](ch20-05-macros.md)
- [21-bob. Yakuniy loyiha: ko'p threadli veb-server yaratish](ch21-00-final-project-a-web-server.md)
  - [21.1. Bitta threadli veb-server yaratish](ch21-01-single-threaded.md)
  - [21.2. Bitta threadli serverdan ko'p threadli serverga](ch21-02-multithreaded.md)
  - [21.3. Ohista to'xtatish (graceful shutdown) va tozalash](ch21-03-graceful-shutdown-and-cleanup.md)
- [Ilovalar](appendix-00.md)
  - [A ilova: kalit so'zlar](appendix-01-keywords.md)
  - [B ilova: operatorlar va belgilar](appendix-02-operators.md)
  - [C ilova: derive qilinadigan traitlar](appendix-03-derivable-traits.md)
  - [D ilova: foydali dasturlash vositalari](appendix-04-useful-development-tools.md)
  - [E ilova: editionlar](appendix-05-editions.md)
  - [F ilova: kitobning tarjimalari](appendix-06-translation.md)
  - [G ilova: Rust qanday yaratiladi va “nightly Rust”](appendix-07-nightly-rust.md)

## Atamalar

| Atama | Qisqacha ma'nosi |
| --- | --- |
| ownership | egalik: har bir qiymatning bitta egasi bo'lishi va ega scopedan chiqqanda qiymat tozalanishi haqidagi qoidalar |
| move (ko'chirish) | ownershipning bir o'zgaruvchidan boshqasiga o'tishi |
| borrowing, borrow qilish | qiymatning ownershipini olmasdan, undan reference orqali vaqtincha foydalanish |
| reference | qiymatga egalik qilmasdan unga ishora qiladigan va har doim yaroqli bo'lishi kafolatlangan pointer |
| lifetime | reference yaroqli bo'lib turadigan kod oralig'i |
| slice | to'plamdagi ketma-ket elementlarning bir qismiga reference |
| scope | nom yaroqli bo'lgan kod oralig'i |
| stack, heap | xotiraning ikki qismi: stackda o'lchami oldindan ma'lum qiymatlar, heapda o'lchami o'zgarishi mumkin bo'lgan ma'lumotlar saqlanadi |
| drop qilish | qiymat scopedan chiqqanda uning resurslarini tozalash |
| struct | bir-biriga bog'liq qiymatlarni bitta nom ostida jamlaydigan tur |
| enum | qiymati bir nechta variantdan biri bo'ladigan tur |
| instance | struct yoki enumning aniq qiymatlar bilan yaratilgan nusxasi |
| pattern | qiymatning shaklini tekshiradigan va uni qismlarga ajratadigan yozuv, masalan, `match` tarmoqlarida |
| statement | amal bajaradigan, lekin qiymat qaytarmaydigan ko'rsatma; qiymat qaytaradigani ifoda deb ataladi |
| shadow qilish | oldingi o'zgaruvchi nomi bilan yangi o'zgaruvchi e'lon qilish |
| generic | aniq tur o'rniga tur parametri ishlatilgan kod |
| trait | turlar uchun umumiy xatti-harakatni belgilaydigan metodlar to'plami |
| implement qilish, implementatsiya | tur uchun trait metodlarini yozish va yozilgan kodning o'zi |
| trait bound | generic tur qaysi traitlarni implement qilishi shartligini ko'rsatadigan cheklov |
| trait object | aniq turi ishlash vaqtida ma'lum bo'ladigan, berilgan traitni implement qiladigan qiymat (`dyn Trait`) |
| closure | o'zi yozilgan joydagi qiymatlardan foydalana oladigan nomsiz funksiya |
| iterator | elementlarni birma-bir beradigan qiymat |
| crate | kompilyator bir martada ko'rib chiqadigan kod birligi: kutubxona yoki binary |
| workspace | birga ishlab chiqiladigan paketlar to'plami |
| prelude | har bir dasturga avtomatik qo'shiladigan nomlar ro'yxati |
| panic | dastur tuzatib bo'lmaydigan xatoga duch kelib to'xtashi |
| smart pointer | pointer kabi ishlaydigan, lekin qo'shimcha imkoniyatlari bor tur |
| thread | bitta dastur ichida boshqa qismlar bilan bir vaqtda bajarila oladigan oqim |
| concurrency | dasturning turli qismlari bir-biridan mustaqil bajarilishi |
| mutex | ma'lumotga bir vaqtda faqat bitta threadni qo'yadigan qulf |
| future | natijasi hozir tayyor bo'lmasligi, keyinroq tayyor bo'lishi mumkin bo'lgan qiymat |
| runtime | async kodni ishga tushiradigan va boshqaradigan kutubxona |
| unsafe | kompilyator to'g'riligini tekshira olmaydigan amallarga ruxsat beradigan kod |
