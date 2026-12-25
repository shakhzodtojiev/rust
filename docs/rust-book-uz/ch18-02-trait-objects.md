<a id="using-trait-objects-to-abstract-over-shared-behavior"></a>

# 18.2. Umumiy xatti-harakatni trait objectlar bilan abstraksiyalash

8-bobda vectorlarning cheklovlaridan biri ular faqat bitta turdagi elementlarni saqlay olishi ekanini aytgan edik. 8-9-listingda buni chetlab o'tish usulini yaratdik: butun sonlar, suzuvchi nuqtali sonlar va matnni saqlaydigan variantlari bor `SpreadsheetCell` enumini aniqladik. Shunda har bir katakda har xil turdagi ma'lumotni saqlab, baribir kataklar qatorini ifodalaydigan vectorga ega bo'la oldik. Bir-birining o'rniga qo'yiladigan elementlarimiz kodimiz kompilyatsiya qilinayotganda bizga ma'lum bo'lgan turlarning qat'iy to'plami bo'lsa, bu juda yaxshi yechim.

Biroq ba'zan kutubxonamizdan foydalanuvchi ma'lum vaziyatda yaroqli bo'lgan turlar to'plamini kengaytira olishini xohlaymiz. Bunga qanday erishishimiz mumkinligini ko'rsatish uchun namuna sifatida grafik foydalanuvchi interfeysi (GUI) vositasini yaratamiz: u elementlar ro'yxatini aylanib chiqadi va har birini ekranga chizish uchun unda `draw` metodini chaqiradi, bu GUI vositalari uchun keng tarqalgan usul. GUI kutubxonasining tuzilmasini o'z ichiga oladigan `gui` nomli kutubxona crateini yaratamiz. Bu crateda odamlar foydalanishi uchun `Button` yoki `TextField` kabi ba'zi turlar bo'lishi mumkin. Bundan tashqari, `gui` foydalanuvchilari chizish mumkin bo'lgan o'z turlarini yaratmoqchi bo'ladi: masalan, bir dasturchi `Image`, boshqasi `SelectBox` qo'shishi mumkin.

Kutubxonani yozayotganda boshqa dasturchilar yaratmoqchi bo'lishi mumkin bo'lgan hamma turlarni bila olmaymiz va aniqlay olmaymiz. Lekin `gui` har xil turdagi ko'p qiymatlarni kuzatib borishi va har xil turdagi bu qiymatlarning har birida `draw` metodini chaqirishi kerakligini bilamiz. U `draw` metodini chaqirganimizda aynan nima bo'lishini bilishi shart emas, faqat qiymatda biz chaqira oladigan shu metod bo'lsa bo'ldi.

Buni vorislik bor tilda qilish uchun `draw` nomli metodi bor `Component` nomli klassni aniqlashimiz mumkin edi. `Button`, `Image` va `SelectBox` kabi boshqa klasslar `Component` dan meros olardi va shu tariqa `draw` metodiga ega bo'lardi. Ularning har biri o'z xatti-harakatini belgilash uchun `draw` metodini qayta yozishi mumkin edi, lekin freymvork hamma turlarga go'yo ular `Component` instancelaridek qarab, ularda `draw` ni chaqira olardi. Lekin Rustda vorislik bo'lmagani uchun, foydalanuvchilar kutubxona bilan mos yangi turlar yarata olishi uchun `gui` kutubxonasini boshqacha tuzishimiz kerak.

## Umumiy xatti-harakat uchun trait aniqlash

Biz xohlagan xatti-harakatni `gui` da implement qilish uchun `draw` nomli bitta metodi bor `Draw` nomli traitni aniqlaymiz. Keyin trait object oladigan vectorni aniqlay olamiz. *Trait object* ham biz ko'rsatgan traitni implement qiladigan turning instanceini, ham ishlash vaqtida shu turdagi trait metodlarini topish uchun ishlatiladigan jadvalni ko'rsatadi. Trait object yaratish uchun biror turdagi pointerni, masalan, referenceni yoki `Box<T>` smart pointerini, keyin `dyn` kalit so'zini, so'ngra tegishli traitni ko'rsatamiz. (Trait objectlar nega pointerdan foydalanishi shartligi haqida 20-bobning [“O'lchami dinamik turlar va `Sized` traiti”][dynamically-sized] bo'limida gaplashamiz.) Generic yoki aniq tur o'rniga trait objectlardan foydalana olamiz. Trait objectdan qayerda foydalansak ham, Rustning turlar tizimi shu kontekstda ishlatiladigan har qanday qiymat trait objectning traitini implement qilishini kompilyatsiya vaqtida ta'minlaydi. Natijada kompilyatsiya vaqtida mumkin bo'lgan hamma turlarni bilishimiz shart emas.

Rustda structlar va enumlarni boshqa tillarning obyektlaridan ajratish uchun ularni “obyekt” deb atashdan saqlanishimizni aytgan edik. Struct yoki enumda struct maydonlaridagi ma'lumot va `impl` bloklaridagi xatti-harakat ajratilgan, boshqa tillarda esa ma'lumot va xatti-harakat birlashtirilgan bitta tushuncha ko'pincha obyekt deb ataladi. Trait objectlar boshqa tillardagi obyektlardan shu bilan farq qiladiki, trait objectga ma'lumot qo'sha olmaymiz. Trait objectlar boshqa tillardagi obyektlar kabi keng ko'lamda foydali emas: ularning aniq maqsadi umumiy xatti-harakat bo'yicha abstraksiyalash imkonini berish.

18-3-listingda `draw` nomli bitta metodi bor `Draw` nomli traitni qanday aniqlash ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub trait Draw {
    fn draw(&self);
}
```

*18-3-listing: `Draw` traitining ta'rifi*

Bu sintaksis 10-bobda traitlarni qanday aniqlash haqidagi muhokamalarimizdan tanish bo'lishi kerak. Keyin yangi sintaksis keladi: 18-4-listing `components` nomli vectorni saqlaydigan `Screen` nomli structni aniqlaydi. Bu vectorning turi `Box<dyn Draw>`, bu trait object; u `Box` ichidagi `Draw` traitini implement qiladigan istalgan turning o'rnini bosadi.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}
```

*18-4-listing: `Draw` traitini implement qiladigan trait objectlar vectorini saqlaydigan `components` maydoni bor `Screen` structining ta'rifi*

18-5-listingda ko'rsatilganidek, `Screen` structida `components` dagi har bir elementda `draw` metodini chaqiradigan `run` nomli metodni aniqlaymiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
impl Screen {
    pub fn run(&self) {
        for component in self.components.iter() {
            component.draw();
        }
    }
}
```

*18-5-listing: `Screen` da har bir komponentning `draw` metodini chaqiradigan `run` metodi*

Bu trait boundlari bor generic tur parametridan foydalanadigan structni aniqlashdan boshqacha ishlaydi. Generic tur parametrining o'rniga bir vaqtda faqat bitta aniq tur qo'yilishi mumkin, trait objectlarda esa ishlash vaqtida trait object o'rnini bir nechta aniq tur egallashi mumkin. Masalan, `Screen` structini 18-6-listingdagidek, generic tur va trait bound yordamida aniqlashimiz mumkin edi.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct Screen<T: Draw> {
    pub components: Vec<T>,
}

impl<T> Screen<T>
where
    T: Draw,
{
    pub fn run(&self) {
        for component in self.components.iter() {
            component.draw();
        }
    }
}
```

*18-6-listing: `Screen` structi va uning `run` metodining genericlar va trait boundlardan foydalanadigan muqobil implementatsiyasi*

Bu bizni komponentlarining hammasi `Button` turida yoki hammasi `TextField` turida bo'lgan ro'yxati bor `Screen` instancei bilan cheklaydi. Sizda faqat bir xil turdagi elementlar to'plamlari bo'lsa, genericlar va trait boundlardan foydalanish afzalroq, chunki ta'riflar kompilyatsiya vaqtida aniq turlardan foydalanadigan qilib monomorfizatsiya qilinadi.

Boshqa tomondan, trait objectlardan foydalanadigan usulda bitta `Screen` instancei ham `Box<Button>`, ham `Box<TextField>` bor `Vec<T>` ni saqlashi mumkin. Bu qanday ishlashini ko'rib chiqamiz, keyin ishlash vaqtidagi tezlikka ta'siri haqida gaplashamiz.

## Traitni implement qilish

Endi `Draw` traitini implement qiladigan ba'zi turlarni qo'shamiz. `Button` turini taqdim etamiz. Yana aytamiz, GUI kutubxonasini chindan implement qilish bu kitob doirasidan tashqarida, shuning uchun `draw` metodining tanasida hech qanday foydali implementatsiya bo'lmaydi. Implementatsiya qanday ko'rinishi mumkinligini tasavvur qilsak, 18-7-listingda ko'rsatilganidek, `Button` structida `width`, `height` va `label` maydonlari bo'lishi mumkin.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct Button {
    pub width: u32,
    pub height: u32,
    pub label: String,
}

impl Draw for Button {
    fn draw(&self) {
        // tugmani haqiqatan chizadigan kod
    }
}
```

*18-7-listing: `Draw` traitini implement qiladigan `Button` structi*

`Button` dagi `width`, `height` va `label` maydonlari boshqa komponentlardagi maydonlardan farq qiladi; masalan, `TextField` turida xuddi shu maydonlar va qo'shimcha `placeholder` maydoni bo'lishi mumkin. Ekranga chizmoqchi bo'lgan har bir turimiz `Draw` traitini implement qiladi, lekin shu turni qanday chizishni belgilash uchun `draw` metodida har xil koddan foydalanadi, bu yerda `Button` qilgani kabi (aytilganidek, haqiqiy GUI kodisiz). Masalan, `Button` turida foydalanuvchi tugmani bosganda nima bo'lishiga oid metodlari bor qo'shimcha `impl` bloki bo'lishi mumkin. Bunday metodlar `TextField` kabi turlarga tegishli bo'lmaydi.

Kutubxonamizdan foydalanadigan kimdir `width`, `height` va `options` maydonlari bor `SelectBox` structini implement qilishga qaror qilsa, 18-8-listingda ko'rsatilganidek, u `SelectBox` turida ham `Draw` traitini implement qiladi.

**Fayl nomi: src/main.rs**

```rust,ignore
use gui::Draw;

struct SelectBox {
    width: u32,
    height: u32,
    options: Vec<String>,
}

impl Draw for SelectBox {
    fn draw(&self) {
        // tanlash oynasini haqiqatan chizadigan kod
    }
}
```

*18-8-listing: `gui` dan foydalanadigan va `SelectBox` structida `Draw` traitini implement qiladigan boshqa crate*

Endi kutubxonamiz foydalanuvchisi `Screen` instanceini yaratish uchun o'z `main` funksiyasini yoza oladi. `Screen` instanceiga u `SelectBox` va `Button` ni qo'sha oladi, buning uchun har birini `Box<T>` ga joylab, trait objectga aylantiradi. Keyin u `Screen` instanceida `run` metodini chaqira oladi, bu esa har bir komponentda `draw` ni chaqiradi. 18-9-listingda bu implementatsiya ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
use gui::{Button, Screen};

fn main() {
    let screen = Screen {
        components: vec![
            Box::new(SelectBox {
                width: 75,
                height: 10,
                options: vec![
                    String::from("Yes"),
                    String::from("Maybe"),
                    String::from("No"),
                ],
            }),
            Box::new(Button {
                width: 50,
                height: 10,
                label: String::from("OK"),
            }),
        ],
    };

    screen.run();
}
```

*18-9-listing: Bir xil traitni implement qiladigan har xil turdagi qiymatlarni saqlash uchun trait objectlardan foydalanish*

Kutubxonani yozganimizda kimdir `SelectBox` turini qo'shishi mumkinligini bilmagan edik, lekin `Screen` implementatsiyamiz yangi tur bilan ishlay oldi va uni chiza oldi, chunki `SelectBox` turi `Draw` traitini, demak, `draw` metodini ham implement qiladi.

Bu tushuncha, ya'ni qiymatning aniq turiga emas, faqat qiymat javob beradigan xabarlarga e'tibor berish, dinamik turlangan tillardagi *duck typing* (o'rdakcha turlash) tushunchasiga o'xshaydi: agar u o'rdakdek yursa va o'rdakdek g'aqillasa, demak u o'rdak! 18-5-listingdagi `Screen` ning `run` implementatsiyasida `run` har bir komponentning aniq turi nima ekanini bilishi shart emas. U komponent `Button` ning yoki `SelectBox` ning instancei ekanini tekshirmaydi, shunchaki komponentning `draw` metodini chaqiradi. `components` vectoridagi qiymatlarning turi sifatida `Box<dyn Draw>` ni ko'rsatib, `Screen` ga `draw` metodini chaqirish mumkin bo'lgan qiymatlar kerakligini belgiladik.

Duck typingdan foydalanadigan kodga o'xshash kod yozish uchun trait objectlar va Rustning turlar tizimidan foydalanishning afzalligi shundaki, qiymat ma'lum metodni implement qiladimi-yo'qmi, ishlash vaqtida hech qachon tekshirishimiz kerak bo'lmaydi va metodni implement qilmagan qiymatda uni baribir chaqirib, xato olishdan ham xavotirlanmaymiz. Qiymatlar trait objectlarga kerakli traitlarni implement qilmasa, Rust kodimizni kompilyatsiya qilmaydi.

Masalan, 18-10-listingda komponent sifatida `String` bilan `Screen` yaratishga harakat qilsak, nima bo'lishi ko'rsatilgan.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use gui::Screen;

fn main() {
    let screen = Screen {
        components: vec![Box::new(String::from("Hi"))],
    };

    screen.run();
}
```

*18-10-listing: Trait objectning traitini implement qilmaydigan turdan foydalanishga urinish*

`String` turi `Draw` traitini implement qilmagani uchun mana bu xatoni olamiz:

```console
$ cargo run
   Compiling gui v0.1.0 (file:///projects/gui)
error[E0277]: the trait bound `String: Draw` is not satisfied
  --> src/main.rs:5:26
   |
 5 |         components: vec![Box::new(String::from("Hi"))],
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Draw` is not implemented for `String`
   |
help: the trait `Draw` is implemented for `Button`
  --> src/lib.rs:23:1
   |
23 | impl Draw for Button {
   | ^^^^^^^^^^^^^^^^^^^^
   = note: required for the cast from `Box<String>` to `Box<dyn Draw>`

For more information about this error, try `rustc --explain E0277`.
error: could not compile `gui` (bin "gui") due to 1 previous error
```

Bu xato bizga ikki narsadan birini bildiradi: yo `Screen` ga bermoqchi bo'lmagan narsamizni beryapmiz va boshqa tur berishimiz kerak, yoki `Screen` unda `draw` ni chaqira olishi uchun `String` da `Draw` ni implement qilishimiz kerak.

## Dinamik dispatch bajarish

10-bobning [“Generic ishlatilgan kodning tezligi”][performance-of-code-using-generics] bo'limida kompilyator genericlarda bajaradigan monomorfizatsiya jarayoni haqidagi muhokamamizni eslang: kompilyator generic tur parametri o'rniga ishlatadigan har bir aniq turimiz uchun funksiyalar va metodlarning generic bo'lmagan implementatsiyalarini yaratadi. Monomorfizatsiya natijasida hosil bo'ladigan kod *statik dispatch* bajaradi, ya'ni kompilyator qaysi metodni chaqirayotganingizni kompilyatsiya vaqtida biladi. Bu *dinamik dispatchning* teskarisi, unda kompilyator qaysi metodni chaqirayotganingizni kompilyatsiya vaqtida ayta olmaydi. Dinamik dispatch hollarida kompilyator qaysi metodni chaqirishni ishlash vaqtida biladigan kod yaratadi.

Trait objectlardan foydalanganimizda Rust dinamik dispatchdan foydalanishi shart. Kompilyator trait objectlardan foydalanadigan kod bilan ishlatilishi mumkin bo'lgan hamma turlarni bilmaydi, shuning uchun qaysi turda implement qilingan qaysi metodni chaqirishni ham bilmaydi. Buning o'rniga ishlash vaqtida Rust qaysi metodni chaqirishni bilish uchun trait object ichidagi pointerlardan foydalanadi. Bu qidiruv ishlash vaqtida statik dispatchda bo'lmaydigan xarajat keltirib chiqaradi. Dinamik dispatch kompilyatorga metod kodini inline qilishga ham yo'l qo'ymaydi, bu esa o'z navbatida ba'zi optimallashtirishlarga to'sqinlik qiladi va Rustda dinamik dispatchdan qayerda foydalanish mumkinu, qayerda mumkin emasligi haqida *dyn compatibility* deb ataladigan qoidalar bor. Bu qoidalar bu muhokama doirasidan tashqarida, lekin ular haqida [ma'lumotnomada][dyn-compatibility] ko'proq o'qishingiz mumkin. Biroq 18-5-listingda yozgan kodimizda qo'shimcha moslashuvchanlikka erishdik va 18-9-listingdagi holatni qo'llab-quvvatlay oldik, shuning uchun bu hisobga olish kerak bo'lgan murosa.

[performance-of-code-using-generics]: ch10-01-syntax.md#performance-of-code-using-generics
[dynamically-sized]: ch20-03-advanced-types.md#dynamically-sized-types-and-the-sized-trait
[dyn-compatibility]: https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility

---

[← 18.1. Obyektga yo'naltirilgan tillarning xususiyatlari](ch18-01-what-is-oo.md) | [Mundarija](README.md) | [18.3. Obyektga yo'naltirilgan dizayn patternini yozish →](ch18-03-oo-design-patterns.md)
