# 5.2. Structlardan foydalanadigan namuna dastur

Structlardan qachon foydalanish kerakligini tushunish uchun to'g'ri to'rtburchak yuzini hisoblaydigan dastur yozamiz. Alohida o'zgaruvchilardan boshlaymiz, keyin dasturni structlar ishlatadigan holga kelguncha refaktoring qilamiz.

Cargo yordamida *rectangles* nomli yangi binary loyiha yaratamiz. U to'g'ri to'rtburchakning piksellarda berilgan eni va bo'yini olib, uning yuzini hisoblaydi. 5-8-listingda loyihamizning *src/main.rs* faylida aynan shuni bajarish usullaridan biri bo'lgan qisqa dastur ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let width1 = 30;
    let height1 = 50;

    println!(
        "The area of the rectangle is {} square pixels.",
        area(width1, height1)
    );
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}
```

*5-8-listing: Alohida en va bo'y o'zgaruvchilari bilan berilgan to'g'ri to'rtburchak yuzini hisoblash*

Endi bu dasturni `cargo run` bilan ishga tushiring:

```console
$ cargo run
   Compiling rectangles v0.1.0 (file:///projects/rectangles)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s
     Running `target/debug/rectangles`
The area of the rectangle is 1500 square pixels.
```

Bu kod `area` funksiyasini har bir o'lcham bilan chaqirib, to'g'ri to'rtburchak yuzini to'g'ri topadi. Lekin kodni tushunarliroq va o'qish osonroq qilish uchun yana ko'proq narsa qila olamiz.

Bu kodning muammosi `area` signaturasida ko'rinib turibdi:

```rust,ignore
fn area(width: u32, height: u32) -> u32 {
```

`area` funksiyasi bitta to'g'ri to'rtburchak yuzini hisoblashi kerak, lekin biz yozgan funksiyaning ikkita parametri bor va bu parametrlar o'zaro bog'liqligi dasturimizning hech qayerida aniq emas. En va bo'yni birga guruhlash kodni o'qishli va boshqarishga qulayroq qiladi. Buni qilishning bir usulini 3-bobning [“Tuple turi”][the-tuple-type] bo'limida muhokama qilgan edik: tuplelardan foydalanish.

## Tuple bilan refaktoring

5-9-listingda dasturimizning tuplelardan foydalanadigan boshqa versiyasi ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let rect1 = (30, 50);

    println!(
        "The area of the rectangle is {} square pixels.",
        area(rect1)
    );
}

fn area(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}
```

*5-9-listing: To'g'ri to'rtburchakning eni va bo'yini tuple bilan berish*

Bir tomondan bu dastur yaxshiroq. Tuplelar biroz tartib qo'shish imkonini beradi va endi biz faqat bitta argument beryapmiz. Lekin boshqa tomondan bu versiya tushunarsizroq: tuplelar elementlariga nom bermaydi, shuning uchun tuple qismlariga indeks orqali murojaat qilishimiz kerak, bu esa hisob-kitobimizni kamroq ravshan qiladi.

Yuzni hisoblashda en bilan bo'yni chalkashtirish ahamiyatsiz, lekin to'g'ri to'rtburchakni ekranga chizmoqchi bo'lsak, bu muhim bo'ladi! `width` tuplening `0` indeksi, `height` esa `1` indeksi ekanini yodda tutishimiz kerak bo'lardi. Boshqa birov kodimizdan foydalansa, buni tushunib olish va yodda tutish unga yanada qiyin bo'ladi. Ma'lumotimizning ma'nosini kodda ifodalamaganimiz uchun endi xato qilib qo'yish osonroq.

## Struct bilan refaktoring

Ma'lumotga nom berib, ma'no qo'shish uchun structlardan foydalanamiz. Ishlatayotgan tuplemizni 5-10-listingda ko'rsatilganidek, butuni uchun ham, qismlari uchun ham nomi bor structga aylantirishimiz mumkin.

**Fayl nomi: src/main.rs**

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        area(&rect1)
    );
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
```

*5-10-listing: `Rectangle` structini aniqlash*

Bu yerda struct aniqladik va uni `Rectangle` deb nomladik. Jingalak qavslar ichida `width` va `height` maydonlarini aniqladik, ikkalasining turi ham `u32`. Keyin `main` da eni `30`, bo'yi `50` bo'lgan aniq bir `Rectangle` instanceini yaratdik.

`area` funksiyamiz endi biz `rectangle` deb nomlagan bitta parametr bilan aniqlangan. Uning turi `Rectangle` struct instanceining o'zgarmas borrowi. 4-bobda aytilganidek, structning ownershipini olishni emas, uni borrow qilishni xohlaymiz. Shunda `main` o'z ownershipini saqlab qoladi va `rect1` dan foydalanishda davom eta oladi. Funksiya signaturasida va funksiyani chaqirgan joyda `&` ishlatishimizning sababi shu.

`area` funksiyasi `Rectangle` instanceining `width` va `height` maydonlariga murojaat qiladi (e'tibor bering, borrow qilingan struct instanceining maydonlariga murojaat qilish maydon qiymatlarini ko'chirmaydi, shuning uchun structlarning borrowlarini tez-tez uchratasiz). Endi `area` funksiyamizning signaturasi aynan nimani nazarda tutganimizni aytadi: `Rectangle` ning `width` va `height` maydonlaridan foydalanib, uning yuzini hisobla. Bu en va bo'y o'zaro bog'liqligini bildiradi va tuplening `0` va `1` indeks qiymatlari o'rniga qiymatlarga tushunarli nom beradi. Bu ravshanlik uchun yutuq.

## Derive qilingan traitlar bilan imkoniyat qo'shish

Dasturimizni debug qilayotganda `Rectangle` instanceini chiqarib, uning hamma maydonlari qiymatini ko'ra olish foydali bo'lardi. 5-11-listing oldingi boblarda ishlatganimizdek [`println!` makrosidan][println] foydalanishga urinadi. Biroq bu ishlamaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("rect1 is {rect1}");
}
```

*5-11-listing: `Rectangle` instanceini chiqarishga urinish*

Bu kodni kompilyatsiya qilganda, asosiy xabari quyidagicha bo'lgan xato olamiz:

```text
error[E0277]: `Rectangle` doesn't implement `std::fmt::Display`
```

`println!` makrosi ko'p xil formatlashni bajara oladi va standart holatda jingalak qavslar `println!` ga `Display` deb ataladigan formatlashdan foydalanishni aytadi. Bu bevosita oxirgi foydalanuvchiga mo'ljallangan chiqish. Shu paytgacha ko'rgan primitiv turlar `Display` ni standart holatda implement qiladi, chunki `1` ni yoki boshqa primitiv turni foydalanuvchiga ko'rsatishning faqat bitta usuli bor. Lekin structlarda `println!` natijani qanday formatlashi kerakligi u qadar aniq emas, chunki ko'rsatish usullari ko'proq: vergullar kerakmi yoki yo'qmi? Jingalak qavslarni ham chiqarish kerakmi? Hamma maydonlar ko'rsatilsinmi? Shu noaniqlik tufayli Rust nima xohlayotganimizni taxmin qilishga urinmaydi va structlarda `println!` hamda `{}` o'rinbosari bilan ishlatish uchun tayyor `Display` implementatsiyasi yo'q.

Xatolarni o'qishda davom etsak, mana bu foydali eslatmani topamiz:

```text
help: the trait `std::fmt::Display` is not implemented for `Rectangle`
  --> src/main.rs:1:1
```

Sinab ko'ramiz! `println!` makrosining chaqiruvi endi `println!("rect1 is {rect1:?}");` ko'rinishida bo'ladi. Jingalak qavslar ichiga `:?` ko'rsatkichini qo'yish `println!` ga `Debug` deb ataladigan chiqish formatidan foydalanmoqchi ekanimizni bildiradi. `Debug` traiti structimizni dasturchilar uchun foydali ko'rinishda chiqarish imkonini beradi, shunda kodni debug qilayotganda uning qiymatini ko'ra olamiz.

Kodni shu o'zgarish bilan kompilyatsiya qiling. Attang! Yana xato olamiz:

```text
error[E0277]: `Rectangle` doesn't implement `Debug`
```

Lekin kompilyator yana foydali eslatma beradi:

```text
   |                        required by this formatting parameter
   |
```

Rustda debug ma'lumotini chiqarish imkoniyati *bor*, lekin uni structimiz uchun ochiq yoqishimiz kerak. Buning uchun 5-12-listingda ko'rsatilganidek, struct ta'rifidan oldin `#[derive(Debug)]` tashqi atributini qo'shamiz.

**Fayl nomi: src/main.rs**

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("rect1 is {rect1:?}");
}
```

*5-12-listing: `Debug` traitini derive qilish uchun atribut qo'shish va `Rectangle` instanceini debug formatida chiqarish*

Endi dasturni ishga tushirsak, hech qanday xato chiqmaydi va quyidagi natijani ko'ramiz:

```console
$ cargo run
   Compiling rectangles v0.1.0 (file:///projects/rectangles)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.48s
     Running `target/debug/rectangles`
rect1 is Rectangle { width: 30, height: 50 }
```

Ajoyib! Bu eng chiroyli natija emas, lekin u bu instancening hamma maydonlari qiymatini ko'rsatadi, bu debug qilishda albatta yordam beradi. Structlar kattaroq bo'lganda, biroz osonroq o'qiladigan natija foydali. Bunday hollarda `println!` stringida `{:?}` o'rniga `{:#?}` ishlatishimiz mumkin. Bu misolda `{:#?}` uslubi quyidagini chiqaradi:

```console
$ cargo run
   Compiling rectangles v0.1.0 (file:///projects/rectangles)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.48s
     Running `target/debug/rectangles`
rect1 is Rectangle {
    width: 30,
    height: 50,
}
```

Qiymatni `Debug` formatida chiqarishning yana bir usuli [`dbg!` makrosidan][dbg] foydalanish. U ifodaning ownershipini oladi (reference oladigan `println!` dan farqli ravishda), kodingizda `dbg!` makrosi chaqirilgan fayl va qator raqamini shu ifodaning natijaviy qiymati bilan birga chiqaradi va qiymatning ownershipini qaytaradi.

> Eslatma: `dbg!` makrosi standart xato konsol oqimiga (`stderr`) chiqaradi, `println!` esa standart chiqish konsol oqimiga (`stdout`) chiqaradi. `stderr` va `stdout` haqida [12-bobning “Xatolarni standart xato oqimiga yo'naltirish” bo'limida][err] batafsilroq gaplashamiz.

Bizni `width` maydoniga berilayotgan qiymat ham, `rect1` dagi butun structning qiymati ham qiziqtiradigan misol:

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let scale = 2;
    let rect1 = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };

    dbg!(&rect1);
}
```

`dbg!` ni `30 * scale` ifodasi atrofiga qo'yishimiz mumkin. `dbg!` ifoda qiymatining ownershipini qaytargani uchun `width` maydoni bu yerda `dbg!` chaqiruvi bo'lmagandagidek bir xil qiymatni oladi. `dbg!` `rect1` ning ownershipini olishini xohlamaymiz, shuning uchun keyingi chaqiruvda `rect1` ga reference ishlatamiz. Bu misolning natijasi quyidagicha:

```console
$ cargo run
   Compiling rectangles v0.1.0 (file:///projects/rectangles)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.61s
     Running `target/debug/rectangles`
[src/main.rs:10:16] 30 * scale = 60
[src/main.rs:14:5] &rect1 = Rectangle {
    width: 60,
    height: 50,
}
```

Natijaning birinchi qismi *src/main.rs* ning 10-qatoridan kelganini ko'ramiz, u yerda `30 * scale` ifodasini debug qilyapmiz va uning natijaviy qiymati `60` (butun sonlar uchun implement qilingan `Debug` formatlashi faqat ularning qiymatini chiqaradi). *src/main.rs* ning 14-qatoridagi `dbg!` chaqiruvi `&rect1` ning qiymatini, ya'ni `Rectangle` structini chiqaradi. Bu natijada `Rectangle` turining chiroyli `Debug` formatlashi ishlatilgan. Kodingiz nima qilayotganini tushunishga harakat qilayotganingizda `dbg!` makrosi juda foydali bo'lishi mumkin!

`Debug` traitidan tashqari, Rust `derive` atributi bilan ishlatish uchun bir nechta trait taqdim etgan. Ular o'z turlarimizga foydali xatti-harakat qo'sha oladi. Bu traitlar va ularning xatti-harakatlari [C ilovada][app-c] keltirilgan. Bu traitlarni o'zimizga xos xatti-harakat bilan qanday implement qilishni, shuningdek o'z traitlaringizni qanday yaratishni 10-bobda ko'rib chiqamiz. `derive` dan boshqa ko'plab atributlar ham bor, batafsil ma'lumot uchun [Rust Reference'ning “Attributes” bo'limiga][attributes] qarang.

`area` funksiyamiz juda tor vazifali: u faqat to'g'ri to'rtburchaklar yuzini hisoblaydi. Bu xatti-harakatni `Rectangle` structimizga yanada yaqinroq bog'lash foydali bo'lardi, chunki u boshqa hech qanday tur bilan ishlamaydi. `area` funksiyasini `Rectangle` turimizda aniqlangan `area` metodiga aylantirib, bu kodni refaktoring qilishda qanday davom etishimizni ko'ramiz.

[the-tuple-type]: ch03-02-data-types.md#the-tuple-type
[app-c]: appendix-03-derivable-traits.md
[println]: https://doc.rust-lang.org/std/macro.println.html
[dbg]: https://doc.rust-lang.org/std/macro.dbg.html
[err]: ch12-06-writing-to-stderr-instead-of-stdout.md
[attributes]: https://doc.rust-lang.org/reference/attributes.html

---

[← 5.1. Structlarni aniqlash va ulardan instance yaratish](ch05-01-defining-structs.md) | [Mundarija](README.md) | [5.3. Metodlar →](ch05-03-method-syntax.md)
