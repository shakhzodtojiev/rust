# 10.1. Generic ma'lumot turlari

Genericlardan funksiya signaturalari yoki structlar kabi elementlarning ta'riflarini yaratish uchun foydalanamiz, keyin ularni ko'plab har xil aniq ma'lumot turlari bilan ishlatishimiz mumkin. Avval genericlar yordamida funksiyalar, structlar, enumlar va metodlarni qanday aniqlashni ko'rib chiqamiz. Keyin genericlar kod tezligiga qanday ta'sir qilishini muhokama qilamiz.

## Funksiya ta'riflarida

Genericlardan foydalanadigan funksiyani aniqlaganda, genericlarni funksiya signaturasida odatda parametrlar va qaytariladigan qiymatning ma'lumot turlari yoziladigan joyga qo'yamiz. Bu kodimizni moslashuvchanroq qiladi va kod takrorlanishining oldini olib, funksiyamizni chaqiruvchilarga ko'proq imkoniyat beradi.

`largest` funksiyamizni davom ettirib, 10-4-listingda ikkalasi ham slicedagi eng katta qiymatni topadigan ikkita funksiya ko'rsatilgan. Keyin ularni genericlardan foydalanadigan bitta funksiyaga birlashtiramiz.

**Fayl nomi: src/main.rs**

```rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn largest_char(list: &[char]) -> &char {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    let number_list = vec![34, 50, 25, 100, 65];

    let result = largest_i32(&number_list);
    println!("The largest number is {result}");

    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = largest_char(&char_list);
    println!("The largest char is {result}");
}
```

*10-4-listing: Faqat nomlari va signaturalaridagi turlari bilan farq qiladigan ikkita funksiya*

`largest_i32` funksiyasi 10-3-listingda ajratib olgan, slicedagi eng katta `i32` ni topadigan funksiyamiz. `largest_char` funksiyasi slicedagi eng katta `char` ni topadi. Funksiya tanalaridagi kod bir xil, shuning uchun bitta funksiyaga generic tur parametrini kiritib, takrorlanishni yo'qotamiz.

Yangi yagona funksiyada turlarni parametrlashtirish uchun, funksiyaning qiymat parametrlariga nom berganimiz kabi, tur parametriga nom berishimiz kerak. Tur parametri nomi sifatida istalgan identifikatorni ishlatish mumkin. Lekin biz `T` dan foydalanamiz, chunki kelishuvga ko'ra, Rustda tur parametrlarining nomlari qisqa, ko'pincha faqat bitta harf bo'ladi va Rustda turlarni nomlash kelishuvi UpperCamelCase. *type* so'zining qisqartmasi bo'lgan `T` aksariyat Rust dasturchilarining standart tanlovi.

Funksiya tanasida parametrdan foydalansak, kompilyator bu nom nimani anglatishini bilishi uchun parametr nomini signaturada e'lon qilishimiz kerak. Xuddi shunga o'xshab, funksiya signaturasida tur parametri nomidan foydalansak, uni ishlatishdan oldin tur parametri nomini e'lon qilishimiz kerak. Generic `largest` funksiyasini aniqlash uchun tur nomlari e'lonini funksiya nomi bilan parametrlar ro'yxati orasiga, burchak qavslar `<>` ichiga joylaymiz, mana bunday:

```rust,ignore
fn largest<T>(list: &[T]) -> &T {
```

Bu ta'rifni “`largest` funksiyasi biror `T` turi bo'yicha generic” deb o'qiymiz. Bu funksiyada `list` nomli bitta parametr bor, u `T` turidagi qiymatlar slicei. `largest` funksiyasi xuddi shu `T` turidagi qiymatga reference qaytaradi.

10-5-listingda signaturasida generic ma'lumot turi ishlatilgan birlashtirilgan `largest` funksiyasining ta'rifi ko'rsatilgan. Listing funksiyani `i32` qiymatlari slicei yoki `char` qiymatlari bilan qanday chaqirish mumkinligini ham ko'rsatadi. E'tibor bering, bu kod hozircha kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn largest<T>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    let number_list = vec![34, 50, 25, 100, 65];

    let result = largest(&number_list);
    println!("The largest number is {result}");

    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = largest(&char_list);
    println!("The largest char is {result}");
}
```

*10-5-listing: Generic tur parametrlaridan foydalanadigan `largest` funksiyasi; bu hozircha kompilyatsiya bo'lmaydi*

Bu kodni hozir kompilyatsiya qilsak, mana bu xatoni olamiz:

```console
$ cargo run
   Compiling chapter10 v0.1.0 (file:///projects/chapter10)
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:5:17
  |
5 |         if item > largest {
  |            ---- ^ ------- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
  |             ++++++++++++++++++++++

For more information about this error, try `rustc --explain E0369`.
error: could not compile `chapter10` (bin "chapter10") due to 1 previous error
```

Yordam matnida `std::cmp::PartialOrd` tilga olingan, bu trait, traitlar haqida esa keyingi bo'limda gaplashamiz. Hozircha shuni bilib qo'ying: bu xato `largest` ning tanasi `T` bo'lishi mumkin bo'lgan hamma turlar uchun ishlamasligini aytadi. Tanada `T` turidagi qiymatlarni solishtirmoqchi bo'lganimiz uchun faqat qiymatlarini tartiblash mumkin bo'lgan turlardan foydalana olamiz. Solishtirish imkonini berish uchun standart kutubxonada turlarga implement qilish mumkin bo'lgan `std::cmp::PartialOrd` traiti bor (bu trait haqida ko'proq ma'lumot uchun C ilovaga qarang). 10-5-listingni tuzatish uchun yordam matnidagi taklifga amal qilib, `T` uchun yaroqli turlarni faqat `PartialOrd` ni implement qiladiganlari bilan cheklashimiz mumkin. Shunda listing kompilyatsiya bo'ladi, chunki standart kutubxona `PartialOrd` ni `i32` uchun ham, `char` uchun ham implement qilgan.

## Struct ta'riflarida

Structlarni ham `<>` sintaksisi yordamida bir yoki bir nechta maydonida generic tur parametridan foydalanadigan qilib aniqlashimiz mumkin. 10-6-listing istalgan turdagi `x` va `y` koordinata qiymatlarini saqlaydigan `Point<T>` structini aniqlaydi.

**Fayl nomi: src/main.rs**

```rust
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let integer = Point { x: 5, y: 10 };
    let float = Point { x: 1.0, y: 4.0 };
}
```

*10-6-listing: `T` turidagi `x` va `y` qiymatlarini saqlaydigan `Point<T>` structi*

Struct ta'riflarida genericlardan foydalanish sintaksisi funksiya ta'riflaridagiga o'xshaydi. Avval struct nomidan keyin darhol burchak qavslar ichida tur parametri nomini e'lon qilamiz. Keyin struct ta'rifida odatda aniq ma'lumot turlari yoziladigan joyda generic turdan foydalanamiz.

E'tibor bering, `Point<T>` ni aniqlashda faqat bitta generic tur ishlatganimiz uchun, bu ta'rif `Point<T>` structi biror `T` turi bo'yicha generic ekanini va `x` hamda `y` maydonlarining *ikkalasi ham* bir xil turda ekanini aytadi, o'sha tur qanday bo'lishidan qat'i nazar. 10-7-listingdagidek, `Point<T>` ning qiymatlari har xil turda bo'lgan instanceini yaratsak, kodimiz kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let wont_work = Point { x: 5, y: 4.0 };
}
```

*10-7-listing: `x` va `y` maydonlari bir xil turda bo'lishi shart, chunki ikkalasining generic ma'lumot turi bir xil: `T`.*

Bu misolda `x` ga `5` butun son qiymatini berganimizda, kompilyatorga `Point<T>` ning shu instancei uchun `T` generic turi butun son bo'lishini bildiramiz. Keyin `x` bilan bir xil turda deb aniqlagan `y` uchun `4.0` ni ko'rsatsak, turlar mos kelmasligi haqida mana bunday xato olamiz:

```console
$ cargo run
   Compiling chapter10 v0.1.0 (file:///projects/chapter10)
error[E0308]: mismatched types
 --> src/main.rs:7:38
  |
7 |     let wont_work = Point { x: 5, y: 4.0 };
  |                                      ^^^ expected integer, found floating-point number

For more information about this error, try `rustc --explain E0308`.
error: could not compile `chapter10` (bin "chapter10") due to 1 previous error
```

`x` va `y` ikkalasi ham generic, lekin har xil turda bo'lishi mumkin bo'lgan `Point` structini aniqlash uchun bir nechta generic tur parametridan foydalanishimiz mumkin. Masalan, 10-8-listingda `Point` ta'rifini `T` va `U` turlari bo'yicha generic bo'ladigan qilib o'zgartiramiz, bunda `x` `T` turida, `y` esa `U` turida.

**Fayl nomi: src/main.rs**

```rust
struct Point<T, U> {
    x: T,
    y: U,
}

fn main() {
    let both_integer = Point { x: 5, y: 10 };
    let both_float = Point { x: 1.0, y: 4.0 };
    let integer_and_float = Point { x: 5, y: 4.0 };
}
```

*10-8-listing: `x` va `y` har xil turdagi qiymatlar bo'lishi uchun ikkita tur bo'yicha generic `Point<T, U>`*

Endi `Point` ning ko'rsatilgan hamma instancelariga ruxsat bor! Ta'rifda xohlagancha generic tur parametri ishlatishingiz mumkin, lekin bir nechtadan ortig'i kodni o'qishni qiyinlashtiradi. Kodingizda ko'p generic turlar kerak bo'layotganini sezsangiz, bu kodingizni kichikroq bo'laklarga qayta tuzish kerakligini bildirishi mumkin.

## Enum ta'riflarida

Structlar bilan qilganimiz kabi, variantlarida generic ma'lumot turlarini saqlaydigan enumlarni ham aniqlashimiz mumkin. 6-bobda ishlatgan, standart kutubxona taqdim etadigan `Option<T>` enumiga yana bir nazar tashlaymiz:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Endi bu ta'rif sizga tushunarliroq bo'lishi kerak. Ko'rib turganingizdek, `Option<T>` enumi `T` turi bo'yicha generic va uning ikkita varianti bor: `T` turidagi bitta qiymatni saqlaydigan `Some` va hech qanday qiymat saqlamaydigan `None` varianti. `Option<T>` enumi yordamida ixtiyoriy qiymat degan mavhum tushunchani ifodalay olamiz va `Option<T>` generic bo'lgani uchun, ixtiyoriy qiymatning turi qanday bo'lishidan qat'i nazar, bu abstraksiyadan foydalanishimiz mumkin.

Enumlar ham bir nechta generic turdan foydalanishi mumkin. 9-bobda ishlatgan `Result` enumining ta'rifi bunga misol:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Result` enumi ikkita tur, `T` va `E` bo'yicha generic va uning ikkita varianti bor: `T` turidagi qiymatni saqlaydigan `Ok` va `E` turidagi qiymatni saqlaydigan `Err`. Bu ta'rif `Result` enumidan muvaffaqiyatli tugashi (biror `T` turidagi qiymat qaytarishi) yoki muvaffaqiyatsiz tugashi (biror `E` turidagi xato qaytarishi) mumkin bo'lgan amalimiz bor istalgan joyda foydalanishni qulay qiladi. Aslida 9-3-listingda faylni ochish uchun aynan shundan foydalangan edik: fayl muvaffaqiyatli ochilganda `T` `std::fs::File` turi bilan, faylni ochishda muammo bo'lganda `E` `std::io::Error` turi bilan to'ldirilgan edi.

Kodingizda faqat saqlaydigan qiymatlarining turlari bilan farq qiladigan bir nechta struct yoki enum ta'riflari bor vaziyatlarni sezsangiz, buning o'rniga generic turlardan foydalanib, takrorlanishning oldini olishingiz mumkin.

## Metod ta'riflarida

Structlar va enumlarda (5-bobda qilganimiz kabi) metodlar yozishimiz va ularning ta'riflarida ham generic turlardan foydalanishimiz mumkin. 10-9-listingda 10-6-listingda aniqlagan `Point<T>` structi va unda yozilgan `x` nomli metod ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

fn main() {
    let p = Point { x: 5, y: 10 };

    println!("p.x = {}", p.x());
}
```

*10-9-listing: `Point<T>` structida `T` turidagi `x` maydoniga reference qaytaradigan `x` nomli metodni yozish*

Bu yerda `Point<T>` da `x` maydonidagi ma'lumotga reference qaytaradigan `x` nomli metodni aniqladik.

E'tibor bering, metodlarni `Point<T>` turi uchun yozayotganimizni bildirishda `T` dan foydalana olishimiz uchun `T` ni `impl` dan keyin darhol e'lon qilishimiz kerak. `T` ni `impl` dan keyin generic tur sifatida e'lon qilsak, Rust `Point` ning burchak qavslaridagi tur aniq tur emas, generic tur ekanini aniqlay oladi. Bu generic parametr uchun struct ta'rifida e'lon qilingan generic parametrdan boshqa nom tanlashimiz mumkin edi, lekin bir xil nom ishlatish kelishuv hisoblanadi. Generic tur e'lon qiladigan `impl` ichida metod yozsangiz, generic tur o'rniga oxir-oqibat qanday aniq tur qo'yilishidan qat'i nazar, bu metod shu turning istalgan instanceida aniqlangan bo'ladi.

Turda metodlar aniqlaganda generic turlarga cheklovlar ham qo'yishimiz mumkin. Masalan, metodlarni istalgan generic turli `Point<T>` instancelarida emas, faqat `Point<f32>` instancelarida yozishimiz mumkin. 10-10-listingda aniq `f32` turidan foydalanamiz, ya'ni `impl` dan keyin hech qanday tur e'lon qilmaymiz.

**Fayl nomi: src/main.rs**

```rust,ignore
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}
```

*10-10-listing: Faqat `T` generic tur parametri o'rnida ma'lum aniq turi bor structga tegishli `impl` bloki*

Bu kod `Point<f32>` turida `distance_from_origin` metodi bo'lishini, `T` `f32` turida bo'lmagan boshqa `Point<T>` instancelarida esa bu metod aniqlanmasligini bildiradi. Metod nuqtamiz (0.0, 0.0) koordinatalaridagi nuqtadan qancha uzoqligini o'lchaydi va faqat suzuvchi nuqtali turlarda bor bo'lgan matematik amallardan foydalanadi.

Struct ta'rifidagi generic tur parametrlari har doim ham shu structning metod signaturalarida ishlatadiganlaringiz bilan bir xil bo'lavermaydi. Misol tushunarliroq bo'lishi uchun 10-11-listingda `Point` structi uchun `X1` va `Y1`, `mixup` metodi signaturasi uchun `X2` va `Y2` generic turlari ishlatilgan. Metod `self` `Point` dagi `x` qiymati (`X1` turida) va berilgan `Point` dagi `y` qiymati (`Y2` turida) bilan yangi `Point` instanceini yaratadi.

**Fayl nomi: src/main.rs**

```rust
struct Point<X1, Y1> {
    x: X1,
    y: Y1,
}

impl<X1, Y1> Point<X1, Y1> {
    fn mixup<X2, Y2>(self, other: Point<X2, Y2>) -> Point<X1, Y2> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

fn main() {
    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "Hello", y: 'c' };

    let p3 = p1.mixup(p2);

    println!("p3.x = {}, p3.y = {}", p3.x, p3.y);
}
```

*10-11-listing: Struct ta'rifidagidan boshqa generic turlardan foydalanadigan metod*

`main` da `x` uchun `i32` (qiymati `5`) va `y` uchun `f64` (qiymati `10.4`) bo'lgan `Point` ni aniqladik. `p2` o'zgaruvchisi `x` uchun string slice (qiymati `"Hello"`) va `y` uchun `char` (qiymati `c`) bo'lgan `Point` structi. `p1` da `mixup` ni `p2` argumenti bilan chaqirish bizga `p3` ni beradi, uning `x` i `i32` bo'ladi, chunki `x` `p1` dan kelgan. `p3` o'zgaruvchisining `y` i `char` bo'ladi, chunki `y` `p2` dan kelgan. `println!` makrosi chaqiruvi `p3.x = 5, p3.y = c` ni chiqaradi.

Bu misolning maqsadi ba'zi generic parametrlar `impl` bilan, ba'zilari metod ta'rifi bilan e'lon qilinadigan vaziyatni ko'rsatish. Bu yerda `X1` va `Y1` generic parametrlari `impl` dan keyin e'lon qilingan, chunki ular struct ta'rifiga tegishli. `X2` va `Y2` generic parametrlari esa `fn mixup` dan keyin e'lon qilingan, chunki ular faqat shu metodga aloqador.

<a id="performance-of-code-using-generics"></a>

## Generic ishlatilgan kodning tezligi

Generic tur parametrlaridan foydalanganda ishlash vaqtida qo'shimcha xarajat bo'ladimi, deb o'ylayotgan bo'lishingiz mumkin. Yaxshi xabar shuki, generic turlardan foydalanish dasturingizni aniq turlar bilan ishlagandagidan sekinroq qilmaydi.

Rust bunga genericlardan foydalanadigan kodni kompilyatsiya vaqtida monomorfizatsiya qilish orqali erishadi. *Monomorfizatsiya* (monomorphization) kompilyatsiyada ishlatilgan aniq turlarni qo'yib, generic kodni aniq kodga aylantirish jarayoni. Bu jarayonda kompilyator 10-5-listingdagi generic funksiyani yaratish uchun bajargan qadamlarimizning teskarisini qiladi: kompilyator generic kod chaqirilgan hamma joylarni ko'rib chiqadi va generic kod chaqirilgan aniq turlar uchun kod hosil qiladi.

Buning qanday ishlashini standart kutubxonaning generic `Option<T>` enumi misolida ko'ramiz:

```rust
let integer = Some(5);
let float = Some(5.0);
```

Rust bu kodni kompilyatsiya qilganda, monomorfizatsiyani bajaradi. Shu jarayonda kompilyator `Option<T>` instancelarida ishlatilgan qiymatlarni o'qiydi va `Option<T>` ning ikki turini aniqlaydi: biri `i32`, ikkinchisi `f64`. Shunga ko'ra, u `Option<T>` ning generic ta'rifini `i32` va `f64` ga ixtisoslashgan ikkita ta'rifga yoyadi va shu bilan generic ta'rifni aniq ta'riflar bilan almashtiradi.

Kodning monomorfizatsiya qilingan versiyasi quyidagiga o'xshaydi (kompilyator bu yerda ko'rsatish uchun ishlatayotganimizdan boshqa nomlar ishlatadi):

**Fayl nomi: src/main.rs**

```rust
enum Option_i32 {
    Some(i32),
    None,
}

enum Option_f64 {
    Some(f64),
    None,
}

fn main() {
    let integer = Option_i32::Some(5);
    let float = Option_f64::Some(5.0);
}
```

Generic `Option<T>` kompilyator yaratgan aniq ta'riflar bilan almashtiriladi. Rust generic kodni har bir holatda tur aniq ko'rsatilgan kodga kompilyatsiya qilgani uchun genericlardan foydalanganda ishlash vaqtida hech qanday xarajat to'lamaymiz. Kod ishlaganda, u xuddi har bir ta'rifni qo'lda takrorlab yozgandagidek ishlaydi. Monomorfizatsiya jarayoni Rust genericlarini ishlash vaqtida nihoyatda samarali qiladi.

---

[← 10-bob. Generic turlar, traitlar va lifetimelar](ch10-00-generics.md) | [Mundarija](README.md) | [10.2. Umumiy xatti-harakatni traitlar bilan belgilash →](ch10-02-traits.md)
