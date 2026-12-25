<a id="advanced-traits"></a>

# 20.2. Traitlarning ilg'or imkoniyatlari

Traitlarni birinchi marta 10-bobning [“Umumiy xatti-harakatni traitlar bilan belgilash”][traits] bo'limida ko'rib chiqdik, lekin ilg'orroq tafsilotlarini muhokama qilmadik. Endi Rust haqida ko'proq bilganingiz uchun, mayda tafsilotlarga kirishimiz mumkin.

## Bog'langan turlari bor traitlarni aniqlash

*Bog'langan turlar* tur o'rinbosarini trait bilan bog'laydi, shunda trait metodlarining ta'riflari o'z signaturalarida shu o'rinbosar turlardan foydalana oladi. Traitni implement qiluvchi muayyan implementatsiya uchun o'rinbosar tur o'rnida ishlatiladigan aniq turni ko'rsatadi. Shunday qilib, trait implement qilinmaguncha bu turlar aniq nima ekanini bilmasdan turib, ba'zi turlardan foydalanadigan traitni aniqlay olamiz.

Bu bobdagi ilg'or imkoniyatlarning ko'pini kamdan-kam kerak bo'ladi deb ta'rifladik. Bog'langan turlar o'rtada turadi: ular kitobning qolgan qismida tushuntirilgan imkoniyatlardan kamroq, lekin bu bobda muhokama qilingan boshqa ko'p imkoniyatlardan ko'proq ishlatiladi.

Bog'langan turi bor traitga bitta misol standart kutubxona taqdim etadigan `Iterator` traiti. Bog'langan tur `Item` deb nomlangan va `Iterator` traitini implement qiladigan tur aylanib chiqayotgan qiymatlarning turi o'rnida turadi. `Iterator` traitining ta'rifi 20-13-listingda ko'rsatilgan.

```rust,ignore
pub trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;
}
```

*20-13-listing: `Item` bog'langan turi bor `Iterator` traitining ta'rifi*

`Item` turi o'rinbosar va `next` metodining ta'rifi uning `Option<Self::Item>` turidagi qiymatlar qaytarishini ko'rsatadi. `Iterator` traitini implement qiluvchilar `Item` uchun aniq turni ko'rsatadi va `next` metodi ichida shu aniq turdagi qiymat bor `Option` qaytaradi.

Bog'langan turlar genericlarga o'xshash tushunchadek tuyulishi mumkin, chunki genericlar ham funksiya qaysi turlar bilan ishlay olishini ko'rsatmasdan, uni aniqlash imkonini beradi. Bu ikki tushuncha orasidagi farqni ko'rish uchun `Iterator` traitining `Counter` nomli turdagi implementatsiyasini ko'rib chiqamiz, unda `Item` turi `u32` deb ko'rsatilgan:

**Fayl nomi: src/lib.rs**

```rust,ignore
impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        // --snip--
```

Bu sintaksis genericlarnikiga o'xshash ko'rinadi. Unda nega 20-14-listingda ko'rsatilganidek, `Iterator` traitini shunchaki genericlar bilan aniqlamaymiz?

```rust,ignore
pub trait Iterator<T> {
    fn next(&mut self) -> Option<T>;
}
```

*20-14-listing: `Iterator` traitining genericlardan foydalanadigan faraziy ta'rifi*

Farqi shuki, 20-14-listingdagi kabi genericlardan foydalanganda har bir implementatsiyada turlarni annotatsiya qilishimiz shart; `Iterator<String> for Counter` ni yoki boshqa istalgan turni ham implement qila olganimiz uchun, `Counter` uchun `Iterator` ning bir nechta implementatsiyasi bo'lishi mumkin. Boshqacha aytganda, traitning generic parametri bo'lsa, uni bitta tur uchun bir necha marta, har safar generic tur parametrlarining aniq turlarini o'zgartirib implement qilish mumkin. `Counter` da `next` metodidan foydalanganimizda, `Iterator` ning qaysi implementatsiyasidan foydalanmoqchi ekanimizni bildirish uchun tur annotatsiyalarini yozishimiz kerak bo'lardi.

Bog'langan turlar bilan turlarni annotatsiya qilishimiz shart emas, chunki traitni bitta turda bir necha marta implement qila olmaymiz. Bog'langan turlardan foydalanadigan ta'rif bor 20-13-listingda `Item` ning turi nima bo'lishini faqat bir marta tanlay olamiz, chunki faqat bitta `impl Iterator for Counter` bo'lishi mumkin. `Counter` da `next` ni chaqirgan har bir joyda `u32` qiymatlari iteratorini xohlashimizni ko'rsatishimiz shart emas.

Bog'langan turlar trait shartnomasining ham qismiga aylanadi: traitni implement qiluvchilar bog'langan tur o'rinbosari o'rnida turadigan turni berishi shart. Bog'langan turlarning nomi ko'pincha tur qanday ishlatilishini tasvirlaydi va bog'langan turni API hujjatlarida hujjatlashtirish yaxshi odat.

## Standart generic parametrlar va operatorlarni qayta yuklash (overloading)

Generic tur parametrlaridan foydalanganda generic tur uchun standart aniq turni ko'rsatishimiz mumkin. Standart tur mos kelsa, traitni implement qiluvchilar aniq turni ko'rsatishi shart bo'lmaydi. Standart tur generic turni e'lon qilganda `<PlaceholderType=ConcreteType>` sintaksisi bilan ko'rsatiladi.

Bu usul foydali bo'ladigan vaziyatga ajoyib misol *operatorlarni qayta yuklash* (operator overloading), bunda ma'lum vaziyatlarda operatorning (masalan, `+` ning) xatti-harakatini moslashtirasiz.

Rust o'z operatorlaringizni yaratishga yoki ixtiyoriy operatorlarni qayta yuklashga ruxsat bermaydi. Lekin `std::ops` da sanab o'tilgan amallar va ularga mos traitlarni, operator bilan bog'liq traitlarni implement qilib, qayta yuklashingiz mumkin. Masalan, 20-15-listingda ikkita `Point` instanceini bir-biriga qo'shish uchun `+` operatorini qayta yuklaymiz. Buni `Point` structi uchun `Add` traitini implement qilib bajaramiz.

**Fayl nomi: src/main.rs**

```rust
use std::ops::Add;

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn main() {
    assert_eq!(
        Point { x: 1, y: 0 } + Point { x: 2, y: 3 },
        Point { x: 3, y: 3 }
    );
}
```

*20-15-listing: `Point` instancelari uchun `+` operatorini qayta yuklash maqsadida `Add` traitini implement qilish*

`add` metodi yangi `Point` yaratish uchun ikkita `Point` instanceining `x` qiymatlarini va ikkita `Point` instanceining `y` qiymatlarini qo'shadi. `Add` traitida `add` metodidan qaytariladigan turni belgilaydigan `Output` nomli bog'langan tur bor.

Bu koddagi standart generic tur `Add` traitining ichida. Uning ta'rifi mana bunday:

```rust
trait Add<Rhs=Self> {
    type Output;

    fn add(self, rhs: Rhs) -> Self::Output;
}
```

Bu kod umuman olganda tanish ko'rinishi kerak: bitta metodi va bog'langan turi bor trait. Yangi qismi `Rhs=Self`: bu sintaksis *standart tur parametrlari* (default type parameters) deb ataladi. `Rhs` generic tur parametri (“right-hand side”, ya'ni “o'ng tomon” so'zlarining qisqartmasi) `add` metodidagi `rhs` parametrining turini belgilaydi. `Add` traitini implement qilganda `Rhs` uchun aniq turni ko'rsatmasak, `Rhs` ning turi standart holatda `Self` bo'ladi, bu esa biz `Add` ni implement qilayotgan tur.

`Point` uchun `Add` ni implement qilganimizda `Rhs` ning standart qiymatidan foydalandik, chunki ikkita `Point` instanceini qo'shmoqchi edik. Endi standart qiymatdan foydalanish o'rniga `Rhs` turini moslashtirmoqchi bo'lganimizda `Add` traitini implement qilish misolini ko'ramiz.

Bizda har xil birliklardagi qiymatlarni saqlaydigan ikkita struct, `Millimeters` va `Meters` bor. Mavjud turni boshqa struct bilan bunday yupqa o'rash *newtype patterni* deb ataladi, uni [“Tashqi traitlarni newtype patterni bilan implement qilish”][newtype] bo'limida batafsilroq tasvirlaymiz. Millimetrdagi qiymatlarni metrdagi qiymatlarga qo'shmoqchimiz va `Add` implementatsiyasi o'girishni to'g'ri bajarishini xohlaymiz. 20-16-listingda ko'rsatilganidek, `Rhs` sifatida `Meters` ni olib, `Millimeters` uchun `Add` ni implement qila olamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::ops::Add;

struct Millimeters(u32);
struct Meters(u32);

impl Add<Meters> for Millimeters {
    type Output = Millimeters;

    fn add(self, other: Meters) -> Millimeters {
        Millimeters(self.0 + (other.0 * 1000))
    }
}
```

*20-16-listing: `Millimeters` va `Meters` ni qo'shish uchun `Millimeters` da `Add` traitini implement qilish*

`Millimeters` va `Meters` ni qo'shish uchun standart `Self` dan foydalanish o'rniga `impl Add<Meters>` ni yozib, `Rhs` tur parametrining qiymatini belgilaymiz.

Standart tur parametrlaridan asosan ikki maqsadda foydalanasiz:

1. Mavjud kodni buzmasdan turni kengaytirish uchun
2. Ko'pchilik foydalanuvchilarga kerak bo'lmaydigan ma'lum hollarda moslashtirish imkonini berish uchun

Standart kutubxonaning `Add` traiti ikkinchi maqsadga misol: odatda ikkita bir xil turni qo'shasiz, lekin `Add` traiti bundan tashqari moslashtirish imkonini ham beradi. `Add` traiti ta'rifida standart tur parametridan foydalanilgani uchun ko'p hollarda qo'shimcha parametrni ko'rsatishingiz shart emas. Boshqacha aytganda, biroz shablon kod yozish kerak bo'lmaydi, bu esa traitdan foydalanishni osonlashtiradi.

Birinchi maqsad ikkinchisiga o'xshaydi, lekin teskari tomondan: mavjud traitga tur parametri qo'shmoqchi bo'lsangiz, unga standart qiymat berishingiz mumkin, shunda mavjud implementatsiya kodini buzmasdan traitning funksionalligini kengaytirish mumkin bo'ladi.

## Bir xil nomli metodlarni farqlash

Rustda hech narsa traitda boshqa traitning metodi bilan bir xil nomli metod bo'lishiga to'sqinlik qilmaydi, ikkala traitni bitta tur uchun implement qilishingizga ham Rust yo'l qo'yadi. To'g'ridan-to'g'ri turning o'zida traitlardagi metodlar bilan bir xil nomli metodni implement qilish ham mumkin.

Bir xil nomli metodlarni chaqirganda qaysi biridan foydalanmoqchi ekaningizni Rustga aytishingiz kerak bo'ladi. 20-17-listingdagi kodni ko'rib chiqing, unda ikkalasida ham `fly` nomli metod bor `Pilot` va `Wizard` traitlarini aniqladik. Keyin ikkala traitni o'zida allaqachon `fly` nomli metod implement qilingan `Human` turi uchun implement qilamiz. Har bir `fly` metodi boshqacha ish qiladi.

**Fayl nomi: src/main.rs**

```rust
trait Pilot {
    fn fly(&self);
}

trait Wizard {
    fn fly(&self);
}

struct Human;

impl Pilot for Human {
    fn fly(&self) {
        println!("This is your captain speaking.");
    }
}

impl Wizard for Human {
    fn fly(&self) {
        println!("Up!");
    }
}

impl Human {
    fn fly(&self) {
        println!("*waving arms furiously*");
    }
}
```

*20-17-listing: `fly` metodi bor ikkita trait aniqlangan va `Human` turi uchun implement qilingan, `Human` ning o'zida ham `fly` metodi to'g'ridan-to'g'ri implement qilingan.*

`Human` instanceida `fly` ni chaqirsak, 20-18-listingda ko'rsatilganidek, kompilyator standart holatda to'g'ridan-to'g'ri turda implement qilingan metodni chaqiradi.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let person = Human;
    person.fly();
}
```

*20-18-listing: `Human` instanceida `fly` ni chaqirish*

Bu kodni ishga tushirsak, `*waving arms furiously*` chiqadi, bu Rust to'g'ridan-to'g'ri `Human` da implement qilingan `fly` metodini chaqirganini ko'rsatadi.

`Pilot` traitining yoki `Wizard` traitining `fly` metodlarini chaqirish uchun qaysi `fly` metodini nazarda tutayotganimizni ko'rsatadigan ochiqroq sintaksisdan foydalanishimiz kerak. 20-19-listingda bu sintaksis ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let person = Human;
    Pilot::fly(&person);
    Wizard::fly(&person);
    person.fly();
}
```

*20-19-listing: Qaysi traitning `fly` metodini chaqirmoqchi ekanimizni ko'rsatish*

Metod nomidan oldin trait nomini ko'rsatish Rustga `fly` ning qaysi implementatsiyasini chaqirmoqchi ekanimizni aniqlashtiradi. `Human::fly(&person)` deb ham yozishimiz mumkin edi, bu 20-19-listingda ishlatgan `person.fly()` bilan teng kuchli, lekin aniqlik kiritish kerak bo'lmasa, bu biroz uzunroq yozuv.

Bu kodni ishga tushirsak, mana bu chiqadi:

```console
$ cargo run
   Compiling traits-example v0.1.0 (file:///projects/traits-example)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.46s
     Running `target/debug/traits-example`
This is your captain speaking.
Up!
*waving arms furiously*
```

`fly` metodi `self` parametrini olgani uchun, bitta *traitni* implement qiladigan ikkita *turimiz* bo'lganida, Rust `self` ning turiga qarab traitning qaysi implementatsiyasidan foydalanishni aniqlay olardi.

Biroq metod bo'lmagan bog'langan funksiyalarda `self` parametri yo'q. Bir xil nomli, metod bo'lmagan funksiyalarni aniqlaydigan bir nechta tur yoki trait bo'lsa, to'liq aniqlangan sintaksisdan foydalanmasangiz, Rust qaysi turni nazarda tutayotganingizni har doim ham bila olmaydi. Masalan, 20-20-listingda hamma kuchukchalarni Spot deb nomlamoqchi bo'lgan hayvonlar boshpanasi uchun trait yaratamiz. Metod bo'lmagan bog'langan `baby_name` funksiyasi bor `Animal` traitini yozamiz. `Animal` traiti `Dog` structi uchun implement qilingan, shu structning o'zida ham metod bo'lmagan bog'langan `baby_name` funksiyasini to'g'ridan-to'g'ri yozamiz.

**Fayl nomi: src/main.rs**

```rust
trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Dog {
    fn baby_name() -> String {
        String::from("Spot")
    }
}

impl Animal for Dog {
    fn baby_name() -> String {
        String::from("puppy")
    }
}

fn main() {
    println!("A baby dog is called a {}", Dog::baby_name());
}
```

*20-20-listing: Bog'langan funksiyasi bor trait va shu traitni implement qiladigan, o'zida ham xuddi shu nomli bog'langan funksiyasi bor tur*

Hamma kuchukchalarni Spot deb nomlash kodini `Dog` da aniqlangan `baby_name` bog'langan funksiyasida implement qilamiz. `Dog` turi `Animal` traitini ham implement qiladi, bu trait hamma hayvonlarga xos xususiyatlarni tasvirlaydi. Itning bolasi inglizchada “puppy” (kuchukcha) deyiladi va bu `Dog` dagi `Animal` traiti implementatsiyasida, `Animal` traiti bilan bog'langan `baby_name` funksiyasida ifodalangan.

`main` da `Dog::baby_name` funksiyasini chaqiramiz, u to'g'ridan-to'g'ri `Dog` da aniqlangan bog'langan funksiyani chaqiradi. Bu kod mana buni chiqaradi:

```console
$ cargo run
   Compiling traits-example v0.1.0 (file:///projects/traits-example)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.54s
     Running `target/debug/traits-example`
A baby dog is called a Spot
```

Bu natija biz xohlagan narsa emas. Kod `A baby dog is called a puppy` ni chiqarishi uchun `Dog` da implement qilgan `Animal` traitimizning qismi bo'lgan `baby_name` funksiyasini chaqirmoqchimiz. 20-19-listingda foydalangan trait nomini ko'rsatish usuli bu yerda yordam bermaydi; `main` ni 20-21-listingdagi kodga o'zgartirsak, kompilyatsiya xatosini olamiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    println!("A baby dog is called a {}", Animal::baby_name());
}
```

*20-21-listing: `Animal` traitining `baby_name` funksiyasini chaqirishga urinish, lekin Rust qaysi implementatsiyadan foydalanishni bilmaydi*

`Animal::baby_name` da `self` parametri yo'qligi va `Animal` traitini implement qiladigan boshqa turlar ham bo'lishi mumkinligi uchun, Rust `Animal::baby_name` ning qaysi implementatsiyasini xohlashimizni aniqlay olmaydi. Mana bu kompilyator xatosini olamiz:

```console
$ cargo run
   Compiling traits-example v0.1.0 (file:///projects/traits-example)
error[E0790]: cannot call associated function on trait without specifying the corresponding `impl` type
  --> src/main.rs:20:43
   |
 2 |     fn baby_name() -> String;
   |     ------------------------- `Animal::baby_name` defined here
...
20 |     println!("A baby dog is called a {}", Animal::baby_name());
   |                                           ^^^^^^^^^^^^^^^^^^^ cannot call associated function of trait
   |
help: use the fully-qualified path to the only available implementation
   |
20 |     println!("A baby dog is called a {}", <Dog as Animal>::baby_name());
   |                                           +++++++       +

For more information about this error, try `rustc --explain E0790`.
error: could not compile `traits-example` (bin "traits-example") due to 1 previous error
```

Aniqlik kiritish va Rustga `Animal` ning boshqa biror tur uchun implementatsiyasidan emas, `Dog` uchun `Animal` implementatsiyasidan foydalanmoqchi ekanimizni aytish uchun to'liq aniqlangan sintaksisdan foydalanishimiz kerak. 20-22-listingda to'liq aniqlangan sintaksisdan qanday foydalanish ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    println!("A baby dog is called a {}", <Dog as Animal>::baby_name());
}
```

*20-22-listing: `Animal` traitining `Dog` da implement qilingan `baby_name` funksiyasini chaqirmoqchi ekanimizni ko'rsatish uchun to'liq aniqlangan sintaksisdan foydalanish*

Burchak qavslar ichida Rustga tur annotatsiyasini beryapmiz. U bu funksiya chaqiruvi uchun `Dog` turiga `Animal` deb qaramoqchi ekanimizni aytib, `Animal` traitining `Dog` da implement qilingan `baby_name` metodini chaqirmoqchi ekanimizni bildiradi. Bu kod endi biz xohlagan narsani chiqaradi:

```console
$ cargo run
   Compiling traits-example v0.1.0 (file:///projects/traits-example)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.48s
     Running `target/debug/traits-example`
A baby dog is called a puppy
```

Umuman, to'liq aniqlangan sintaksis mana bunday yoziladi:

```rust,ignore
<Type as Trait>::function(receiver_if_method, next_arg, ...);
```

Metod bo'lmagan bog'langan funksiyalarda `receiver` bo'lmaydi: faqat boshqa argumentlar ro'yxati bo'ladi. To'liq aniqlangan sintaksisdan funksiyalar yoki metodlarni chaqiradigan hamma joyda foydalanishingiz mumkin. Biroq bu sintaksisning Rust dasturdagi boshqa ma'lumotlardan aniqlay oladigan istalgan qismini tushirib qoldirishga ruxsat berilgan. Bu uzunroq sintaksis faqat bir xil nomdan foydalanadigan bir nechta implementatsiya bo'lib, qaysi birini chaqirmoqchi ekaningizni aniqlashda Rustga yordam kerak bo'lgan hollarda kerak bo'ladi.

## Supertraitlardan foydalanish

Ba'zan boshqa traitga bog'liq trait ta'rifini yozishingiz mumkin: tur birinchi traitni implement qilishi uchun shu tur ikkinchi traitni ham implement qilishini talab qilmoqchi bo'lasiz. Buni trait ta'rifingiz ikkinchi traitning bog'langan elementlaridan foydalana olishi uchun qilasiz. Trait ta'rifingiz tayanadigan trait sizning traitingizning *supertraiti* deb ataladi.

Masalan, berilgan qiymatni yulduzchalardan iborat ramkaga olib chiqaradigan `outline_print` metodi bor `OutlinePrint` traitini yozmoqchimiz, deylik. Ya'ni standart kutubxonaning `Display` traitini `(x, y)` ko'rinishida chiqadigan qilib implement qiladigan `Point` structi berilgan bo'lsa, `x` uchun `1` va `y` uchun `3` qiymati bor `Point` instanceida `outline_print` ni chaqirganimizda, u mana buni chiqarishi kerak:

```text
**********
*        *
* (1, 3) *
*        *
**********
```

`outline_print` metodining implementatsiyasida `Display` traitining funksionalligidan foydalanmoqchimiz. Shuning uchun `OutlinePrint` traiti faqat `Display` ni ham implement qiladigan va `OutlinePrint` ga kerakli funksionallikni beradigan turlar uchun ishlashini ko'rsatishimiz kerak. Buni trait ta'rifida `OutlinePrint: Display` deb yozib qila olamiz. Bu usul traitga trait bound qo'shishga o'xshaydi. 20-23-listingda `OutlinePrint` traitining implementatsiyasi ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
use std::fmt;

trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let output = self.to_string();
        let len = output.len();
        println!("{}", "*".repeat(len + 4));
        println!("*{}*", " ".repeat(len + 2));
        println!("* {output} *");
        println!("*{}*", " ".repeat(len + 2));
        println!("{}", "*".repeat(len + 4));
    }
}
```

*20-23-listing: `Display` funksionalligini talab qiladigan `OutlinePrint` traitini implement qilish*

`OutlinePrint` uchun `Display` traiti kerakligini ko'rsatganimiz uchun, `Display` ni implement qiladigan istalgan turda avtomatik implement qilinadigan `to_string` funksiyasidan foydalana olamiz. Trait nomidan keyin ikki nuqta qo'yib, `Display` traitini ko'rsatmasdan `to_string` dan foydalanishga harakat qilganimizda, joriy scopeda `&Self` turi uchun `to_string` nomli metod topilmadi degan xato olardik.

`Display` ni implement qilmaydigan turda, masalan, `Point` structida `OutlinePrint` ni implement qilishga harakat qilsak, nima bo'lishini ko'ramiz:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
struct Point {
    x: i32,
    y: i32,
}

impl OutlinePrint for Point {}
```

`Display` talab qilinishi, lekin implement qilinmagani haqida xato olamiz:

```console
$ cargo run
   Compiling traits-example v0.1.0 (file:///projects/traits-example)
error[E0277]: `Point` doesn't implement `std::fmt::Display`
  --> src/main.rs:20:23
   |
20 | impl OutlinePrint for Point {}
   |                       ^^^^^ unsatisfied trait bound
   |
help: the trait `std::fmt::Display` is not implemented for `Point`
  --> src/main.rs:15:1
   |
15 | struct Point {
   | ^^^^^^^^^^^^
note: required by a bound in `OutlinePrint`
  --> src/main.rs:3:21
   |
 3 | trait OutlinePrint: fmt::Display {
   |                     ^^^^^^^^^^^^ required by this bound in `OutlinePrint`

error[E0277]: `Point` doesn't implement `std::fmt::Display`
  --> src/main.rs:24:7
   |
24 |     p.outline_print();
   |       ^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `std::fmt::Display` is not implemented for `Point`
  --> src/main.rs:15:1
   |
15 | struct Point {
   | ^^^^^^^^^^^^
note: required by a bound in `OutlinePrint::outline_print`
  --> src/main.rs:3:21
   |
 3 | trait OutlinePrint: fmt::Display {
   |                     ^^^^^^^^^^^^ required by this bound in `OutlinePrint::outline_print`
 4 |     fn outline_print(&self) {
   |        ------------- required by a bound in this associated function

For more information about this error, try `rustc --explain E0277`.
error: could not compile `traits-example` (bin "traits-example") due to 2 previous errors
```

Buni tuzatish uchun `Point` da `Display` ni implement qilib, `OutlinePrint` qo'yadigan talabni bajaramiz, mana bunday:

**Fayl nomi: src/main.rs**

```rust,ignore
use std::fmt;

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
```

Shunda `Point` da `OutlinePrint` traitini implement qilish muvaffaqiyatli kompilyatsiya bo'ladi va `Point` instanceini yulduzchalardan iborat ramka ichida ko'rsatish uchun unda `outline_print` ni chaqira olamiz.

<a id="implementing-external-traits-with-the-newtype-pattern"></a>

## Tashqi traitlarni newtype patterni bilan implement qilish

10-bobning [“Traitni tur uchun implement qilish”][implementing-a-trait-on-a-type] bo'limida yetim qoidasini aytib o'tgan edik: traitni turda faqat trait yoki tur, yoki ikkalasi ham crateimizga tegishli bo'lsagina implement qilishimiz mumkin. Bu cheklovni newtype patterni yordamida chetlab o'tish mumkin, unda tuple structda yangi tur yaratiladi. (Tuple structlarni 5-bobning [“Tuple structlar bilan har xil turlar yaratish”][tuple-structs] bo'limida ko'rib chiqqanmiz.) Tuple structda bitta maydon bo'ladi va u traitni implement qilmoqchi bo'lgan turimizning yupqa o'rovchisi bo'ladi. Shunda o'rovchi tur crateimizga tegishli bo'ladi va traitni o'rovchida implement qila olamiz. *Newtype* atamasi Haskell dasturlash tilidan kelib chiqqan. Bu patterndan foydalanish ishlash vaqtida tezlikni pasaytirmaydi va o'rovchi tur kompilyatsiya vaqtida olib tashlanadi.

Misol sifatida `Vec<T>` da `Display` ni implement qilmoqchimiz, deylik, yetim qoidasi buni to'g'ridan-to'g'ri qilishimizga yo'l qo'ymaydi, chunki `Display` traiti ham, `Vec<T>` turi ham crateimizdan tashqarida aniqlangan. `Vec<T>` instanceini saqlaydigan `Wrapper` structini yaratishimiz mumkin; keyin 20-24-listingda ko'rsatilganidek, `Wrapper` da `Display` ni implement qilib, `Vec<T>` qiymatidan foydalana olamiz.

**Fayl nomi: src/main.rs**

```rust
use std::fmt;

struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

fn main() {
    let w = Wrapper(vec![String::from("hello"), String::from("world")]);
    println!("w = {w}");
}
```

*20-24-listing: `Display` ni implement qilish uchun `Vec<String>` ni o'raydigan `Wrapper` turini yaratish*

`Display` implementatsiyasi ichki `Vec<T>` ga murojaat qilish uchun `self.0` dan foydalanadi, chunki `Wrapper` tuple struct va `Vec<T>` shu tupledagi 0-indeksdagi element. Shunda `Wrapper` da `Display` traitining funksionalligidan foydalana olamiz.

Bu usulning kamchiligi shuki, `Wrapper` yangi tur, shuning uchun unda o'zi saqlayotgan qiymatning metodlari yo'q. `Vec<T>` ning hamma metodlarini to'g'ridan-to'g'ri `Wrapper` da ishni `self.0` ga topshiradigan qilib implement qilishimiz kerak bo'lardi, shunda `Wrapper` ga xuddi `Vec<T>` kabi munosabatda bo'la olardik. Yangi turda ichki turning har bir metodi bo'lishini xohlasak, ichki turni qaytaradigan qilib `Wrapper` da `Deref` traitini implement qilish yechim bo'lardi (`Deref` traitini implement qilishni 15-bobning [“Smart pointerlardan oddiy reference kabi foydalanish”][smart-pointer-deref] bo'limida muhokama qilganmiz). `Wrapper` turida ichki turning hamma metodlari bo'lishini xohlamasak, masalan, `Wrapper` turining xatti-harakatini cheklash uchun, faqat o'zimiz xohlagan metodlarni qo'lda implement qilishimiz kerak bo'lardi.

Bu newtype patterni traitlar qatnashmaganda ham foydali. Endi e'tiborimizni boshqa narsaga qaratib, Rustning turlar tizimi bilan ishlashning ba'zi ilg'or usullarini ko'rib chiqamiz.

[newtype]: #implementing-external-traits-with-the-newtype-pattern
[implementing-a-trait-on-a-type]: ch10-02-traits.md#implementing-a-trait-on-a-type
[traits]: ch10-02-traits.md
[smart-pointer-deref]: ch15-02-deref.md#treating-smart-pointers-like-regular-references
[tuple-structs]: ch05-01-defining-structs.md#creating-different-types-with-tuple-structs

---

[← 20.1. Unsafe Rust](ch20-01-unsafe-rust.md) | [Mundarija](README.md) | [20.3. Turlarning ilg'or imkoniyatlari →](ch20-03-advanced-types.md)
