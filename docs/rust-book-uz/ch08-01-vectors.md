# 8.1. Qiymatlar ro'yxatini vectorlarda saqlash

Birinchi ko'rib chiqadigan to'plam turimiz `Vec<T>`, u vector deb ham ataladi. Vectorlar hamma qiymatlarni xotirada yonma-yon joylashtiradigan bitta ma'lumot tuzilmasida birdan ortiq qiymatni saqlash imkonini beradi. Vectorlar faqat bir xil turdagi qiymatlarni saqlay oladi. Ular sizda elementlar ro'yxati bo'lganda, masalan, fayldagi matn qatorlari yoki xarid savatidagi mahsulotlar narxi bo'lganda foydali.

## Yangi vector yaratish

Yangi, bo'sh vector yaratish uchun 8-1-listingda ko'rsatilganidek, `Vec::new` funksiyasini chaqiramiz.

```rust
    let v: Vec<i32> = Vec::new();
```

*8-1-listing: `i32` turidagi qiymatlarni saqlash uchun yangi, bo'sh vector yaratish*

E'tibor bering, bu yerda tur annotatsiyasini qo'shdik. Bu vectorga hech qanday qiymat qo'shmayotganimiz uchun, Rust qanday elementlarni saqlamoqchi ekanimizni bilmaydi. Bu muhim jihat. Vectorlar genericlar yordamida implement qilingan. O'z turlaringiz bilan genericlardan qanday foydalanishni 10-bobda ko'rib chiqamiz. Hozircha shuni bilib qo'ying: standart kutubxona taqdim etgan `Vec<T>` turi istalgan turni saqlay oladi. Ma'lum turni saqlaydigan vector yaratganimizda, turni burchak qavslar ichida ko'rsatishimiz mumkin. 8-1-listingda Rustga `v` dagi `Vec<T>` `i32` turidagi elementlarni saqlashini aytdik.

Ko'pincha `Vec<T>` ni boshlang'ich qiymatlar bilan yaratasiz va Rust saqlamoqchi bo'lgan qiymat turini o'zi aniqlaydi, shuning uchun bunday tur annotatsiyasi kamdan-kam kerak bo'ladi. Rust qulaylik uchun `vec!` makrosini taqdim etadi, u siz bergan qiymatlarni saqlaydigan yangi vector yaratadi. 8-2-listing `1`, `2` va `3` qiymatlarini saqlaydigan yangi `Vec<i32>` yaratadi. Butun son turi `i32`, chunki 3-bobning [“Ma'lumot turlari”][data-types] bo'limida muhokama qilganimizdek, bu standart butun son turi.

```rust
    let v = vec![1, 2, 3];
```

*8-2-listing: Ichida qiymatlari bor yangi vector yaratish*

Boshlang'ich `i32` qiymatlarini berganimiz uchun Rust `v` ning turi `Vec<i32>` ekanini aniqlay oladi va tur annotatsiyasi kerak emas. Endi vectorni qanday o'zgartirishni ko'rib chiqamiz.

## Vectorni yangilash

Vector yaratib, keyin unga elementlar qo'shish uchun 8-3-listingda ko'rsatilganidek, `push` metodidan foydalanishimiz mumkin.

```rust
    let mut v = Vec::new();

    v.push(5);
    v.push(6);
    v.push(7);
    v.push(8);
```

*8-3-listing: Vectorga qiymat qo'shish uchun `push` metodidan foydalanish*

3-bobda muhokama qilinganidek, har qanday o'zgaruvchidagi kabi, uning qiymatini o'zgartira olishni xohlasak, uni `mut` kalit so'zi bilan o'zgaruvchan qilishimiz kerak. Ichiga joylagan sonlarimizning hammasi `i32` turida va Rust buni ma'lumotdan aniqlaydi, shuning uchun `Vec<i32>` annotatsiyasi kerak emas.

## Vector elementlarini o'qish

Vectorda saqlangan qiymatga reference olishning ikki usuli bor: indekslash orqali yoki `get` metodi yordamida. Quyidagi misollarda aniqroq bo'lishi uchun bu funksiyalardan qaytadigan qiymatlarning turlarini yozib qo'ydik.

8-4-listing vectordagi qiymatga murojaat qilishning ikkala usulini ko'rsatadi: indekslash sintaksisi va `get` metodi.

```rust
    let v = vec![1, 2, 3, 4, 5];

    let third: &i32 = &v[2];
    println!("The third element is {third}");

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }
```

*8-4-listing: Vectordagi elementga murojaat qilish uchun indekslash sintaksisi va `get` metodidan foydalanish*

Bu yerda bir nechta tafsilotga e'tibor bering. Uchinchi elementni olish uchun `2` indeks qiymatidan foydalanamiz, chunki vectorlar noldan boshlanadigan sonlar bilan indekslanadi. `&` va `[]` ishlatish shu indeksdagi elementga reference beradi. `get` metodini argument sifatida berilgan indeks bilan ishlatsak, `match` bilan foydalanish mumkin bo'lgan `Option<&T>` olamiz.

Rust elementga reference olishning bu ikki usulini shuning uchun beradiki, mavjud elementlar oralig'idan tashqaridagi indeksni ishlatmoqchi bo'lganingizda dastur qanday yo'l tutishini tanlay olasiz. Misol uchun, besh elementli vectorimiz bo'lsa va 8-5-listingda ko'rsatilganidek, har bir usul bilan 100-indeksdagi elementga murojaat qilmoqchi bo'lsak, nima bo'lishini ko'ramiz.

<img src="img/ferris/panics.svg" width="50" alt="Ferris"> *Bu kod panic qiladi!*

```rust
    let v = vec![1, 2, 3, 4, 5];

    let does_not_exist = &v[100];
    let does_not_exist = v.get(100);
```

*8-5-listing: Besh elementli vectorda 100-indeksdagi elementga murojaat qilishga urinish*

Bu kodni ishga tushirsak, birinchi `[]` usuli dasturni panic qildiradi, chunki u mavjud bo'lmagan elementga murojaat qiladi. Bu usul vector oxiridan keyingi elementga murojaat qilishga urinilganda dasturingiz ishdan to'xtashini xohlasangiz, eng yaxshi mos keladi.

`get` metodiga vectordan tashqaridagi indeks berilsa, u panic qilmasdan `None` qaytaradi. Vector oralig'idan tashqaridagi elementga murojaat qilish oddiy sharoitda ham vaqti-vaqti bilan yuz berishi mumkin bo'lsa, shu metoddan foydalanasiz. Shunda kodingizda 6-bobda muhokama qilinganidek, `Some(&element)` yoki `None` ni qayta ishlaydigan mantiq bo'ladi. Masalan, indeks son kiritayotgan odamdan kelayotgan bo'lishi mumkin. U tasodifan juda katta son kiritsa va dastur `None` qiymatini olsa, foydalanuvchiga hozirgi vectorda nechta element borligini aytib, to'g'ri qiymat kiritishga yana bir imkoniyat berishingiz mumkin. Bu imlo xatosi tufayli dasturni ishdan to'xtatishdan ko'ra foydalanuvchiga qulayroq bo'ladi!

Dasturda yaroqli reference bo'lsa, borrow checker bu reference va vector tarkibiga bo'lgan boshqa hamma referencelar yaroqli qolishini ta'minlash uchun ownership va borrowing qoidalarini (4-bobda ko'rib chiqilgan) talab qiladi. Bitta scopeda o'zgaruvchan va o'zgarmas referencelar birga bo'lishi mumkin emasligi haqidagi qoidani eslang. Bu qoida 8-6-listingda ham qo'llanadi: u yerda vectorning birinchi elementiga o'zgarmas reference ushlab turib, oxiriga element qo'shmoqchi bo'lamiz. Funksiyada keyinroq o'sha elementga ham murojaat qilmoqchi bo'lsak, bu dastur ishlamaydi.

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let mut v = vec![1, 2, 3, 4, 5];

    let first = &v[0];

    v.push(6);

    println!("The first element is: {first}");
```

*8-6-listing: Elementga reference ushlab turib, vectorga element qo'shishga urinish*

Bu kodni kompilyatsiya qilish mana bu xatoni beradi:

```console
$ cargo run
   Compiling collections v0.1.0 (file:///projects/collections)
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:6:5
  |
4 |     let first = &v[0];
  |                  - immutable borrow occurs here
5 |
6 |     v.push(6);
  |     ^^^^^^^^^ mutable borrow occurs here
7 |
8 |     println!("The first element is: {first}");
  |                                      ----- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `collections` (bin "collections") due to 1 previous error
```

8-6-listingdagi kod ishlashi kerakdek ko'rinishi mumkin: nega birinchi elementga bo'lgan reference vector oxiridagi o'zgarishlar bilan qiziqishi kerak? Bu xato vectorlar qanday ishlashi bilan bog'liq: vectorlar qiymatlarni xotirada yonma-yon joylashtirgani uchun, vector hozir saqlanayotgan joyda hamma elementlarni yonma-yon qo'yishga joy yetmasa, oxiriga yangi element qo'shish yangi xotira ajratish va eski elementlarni yangi joyga nusxalashni talab qilishi mumkin. Bunday holda birinchi elementga bo'lgan reference bo'shatilgan xotiraga ko'rsatib qolardi. Borrowing qoidalari dasturlar bunday vaziyatga tushib qolishining oldini oladi.

> Eslatma: `Vec<T>` turining implementatsiya tafsilotlari haqida ko'proq bilish uchun [“The Rustonomicon”][nomicon] ga qarang.

## Vectordagi qiymatlarni aylanib chiqish

Vectordagi har bir elementga navbati bilan murojaat qilish uchun indekslar bilan bittadan murojaat qilish o'rniga hamma elementlarni aylanib chiqamiz. 8-7-listing `i32` qiymatli vectorning har bir elementiga o'zgarmas reference olish va ularni chiqarish uchun `for` siklidan qanday foydalanishni ko'rsatadi.

```rust
    let v = vec![100, 32, 57];
    for i in &v {
        println!("{i}");
    }
```

*8-7-listing: Vectorning elementlarini `for` sikli bilan aylanib chiqib, har birini chiqarish*

O'zgaruvchan vectorning hamma elementlariga o'zgarish kiritish uchun har bir elementga o'zgaruvchan referencelar bo'yicha ham aylanib chiqishimiz mumkin. 8-8-listingdagi `for` sikli har bir elementga `50` qo'shadi.

```rust
    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50;
    }
```

*8-8-listing: Vector elementlariga o'zgaruvchan referencelar bo'yicha aylanib chiqish*

O'zgaruvchan reference ishora qilayotgan qiymatni o'zgartirish uchun, `+=` operatoridan foydalanishdan oldin `i` dagi qiymatga yetib borish maqsadida `*` dereference operatorini ishlatishimiz kerak. Dereference operatori haqida 15-bobning [“Reference orqali qiymatga borish”][deref] bo'limida batafsilroq gaplashamiz.

O'zgarmas bo'lsin, o'zgaruvchan bo'lsin, vectorni aylanib chiqish borrow checker qoidalari tufayli xavfsiz. 8-7-listing va 8-8-listingdagi `for` sikli tanalarida elementlar qo'shmoqchi yoki olib tashlamoqchi bo'lsak, 8-6-listingdagi kod bergan xatoga o'xshash kompilyator xatosini olamiz. `for` sikli ushlab turgan vectorga reference butun vectorni bir vaqtda o'zgartirishning oldini oladi.

## Har xil turlarni saqlash uchun enumdan foydalanish

Vectorlar faqat bir xil turdagi qiymatlarni saqlay oladi. Bu noqulay bo'lishi mumkin: har xil turdagi elementlar ro'yxatini saqlash kerak bo'ladigan holatlar albatta bor. Yaxshiyamki, enum variantlari bitta enum turi ostida aniqlanadi, shuning uchun har xil turdagi elementlarni ifodalash uchun bitta tur kerak bo'lsa, enum aniqlab, undan foydalanishimiz mumkin!

Masalan, elektron jadvalning bir qatoridagi qiymatlarni olmoqchimiz deylik. Bu qatorning ba'zi ustunlarida butun sonlar, ba'zilarida suzuvchi nuqtali sonlar, ba'zilarida esa stringlar bor. Variantlari har xil qiymat turlarini saqlaydigan enum aniqlashimiz mumkin va hamma enum variantlari bir xil tur, ya'ni shu enum turi hisoblanadi. Keyin o'sha enumni saqlaydigan vector yaratib, oxir-oqibat har xil turlarni saqlashimiz mumkin. Buni 8-9-listingda ko'rsatdik.

```rust
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
```

*8-9-listing: Har xil turdagi qiymatlarni bitta vectorda saqlash uchun enum aniqlash*

Rust har bir elementni saqlash uchun heapda aynan qancha xotira kerakligini bilishi uchun vectorda qanday turlar bo'lishini kompilyatsiya vaqtida bilishi kerak. Bu vectorda qaysi turlarga ruxsat berilganini ham ochiq ko'rsatishimiz kerak. Rust vectorga istalgan turni saqlashga ruxsat berganida, bir yoki bir nechta tur vector elementlari ustida bajariladigan amallarda xatoga olib kelishi mumkin edi. Enum va `match` ifodasini birga ishlatish, 6-bobda muhokama qilinganidek, Rust har bir mumkin bo'lgan holat qayta ishlanganini kompilyatsiya vaqtida ta'minlashini bildiradi.

Dastur ishlash vaqtida vectorda saqlash uchun qanday turlarni olishining to'liq ro'yxatini bilmasangiz, enum usuli ishlamaydi. Buning o'rniga 18-bobda ko'rib chiqadigan trait objectdan foydalanishingiz mumkin.

Endi vectorlardan foydalanishning eng keng tarqalgan usullarini muhokama qilganimizdan keyin, standart kutubxona `Vec<T>` da aniqlagan ko'plab foydali metodlarning hammasi uchun [API hujjatlarini][vec-api] albatta ko'rib chiqing. Masalan, `push` dan tashqari, `pop` metodi oxirgi elementni olib tashlaydi va qaytaradi.

## Vector drop qilinsa, elementlari ham drop qilinadi

Boshqa har qanday `struct` kabi, vector ham 8-10-listingda izohlarda ko'rsatilganidek, scopedan chiqqanda bo'shatiladi.

```rust
    {
        let v = vec![1, 2, 3, 4];

        // v bilan biror ish qilamiz
    } // <- v shu yerda scopedan chiqadi va xotirasi bo'shatiladi
```

*8-10-listing: Vector va uning elementlari qayerda drop qilinishini ko'rsatish*

Vector drop qilinganda, uning butun tarkibi ham drop qilinadi, ya'ni u saqlagan butun sonlar tozalanadi. Borrow checker vector tarkibiga bo'lgan hamma referencelar faqat vectorning o'zi yaroqli bo'lgan paytda ishlatilishini ta'minlaydi.

Keyingi to'plam turiga o'tamiz: `String`!

[data-types]: ch03-02-data-types.md#data-types
[nomicon]: https://doc.rust-lang.org/nomicon/vec/vec.html
[vec-api]: https://doc.rust-lang.org/std/vec/struct.Vec.html
[deref]: ch15-02-deref.md#following-the-pointer-to-the-value-with-the-dereference-operator

---

[← 8-bob. Keng tarqalgan to'plamlar](ch08-00-common-collections.md) | [Mundarija](README.md) | [8.2. UTF-8 kodlangan matnni stringlarda saqlash →](ch08-02-strings.md)
