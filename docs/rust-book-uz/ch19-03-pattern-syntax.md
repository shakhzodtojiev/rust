# 19.3. Pattern sintaksisi

Bu bo'limda patternlarda yaroqli bo'lgan hamma sintaksisni jamlaymiz va ularning har biri nega va qachon kerak bo'lishi mumkinligini muhokama qilamiz.

## Literallarga moslash

6-bobda ko'rganingizdek, patternlarda to'g'ridan-to'g'ri literallarga moslash mumkin. Mana bu kodda bir nechta misol bor:

```rust
    let x = 1;

    match x {
        1 => println!("one"),
        2 => println!("two"),
        3 => println!("three"),
        _ => println!("anything"),
    }
```

Bu kod `one` ni chiqaradi, chunki `x` dagi qiymat `1`. Bu sintaksis kodingiz ma'lum aniq qiymatni olganda biror ish qilishini xohlaganingizda foydali.

## Nomlangan o'zgaruvchilarga moslash

Nomlangan o'zgaruvchilar istalgan qiymatga mos keladigan irrefutable patternlar va bu kitobda ulardan ko'p marta foydalandik. Biroq nomlangan o'zgaruvchilardan `match`, `if let` yoki `while let` ifodalarida foydalanganda bir murakkablik bor. Bu ifodalarning har biri yangi scope boshlagani uchun, ular ichida patternning qismi sifatida e'lon qilingan o'zgaruvchilar, hamma o'zgaruvchilarda bo'lgani kabi, konstruksiyadan tashqaridagi xuddi shu nomli o'zgaruvchilarni shadow qiladi. 19-11-listingda `Some(5)` qiymatli `x` nomli o'zgaruvchini va `10` qiymatli `y` o'zgaruvchisini e'lon qilamiz. Keyin `x` qiymati uchun `match` ifodasini yaratamiz. Match tarmoqlaridagi patternlarga va oxiridagi `println!` ga qarang va bu kodni ishga tushirishdan yoki o'qishda davom etishdan oldin kod nima chiqarishini aniqlashga harakat qiling.

**Fayl nomi: src/main.rs**

```rust
    let x = Some(5);
    let y = 10;

    match x {
        Some(50) => println!("Got 50"),
        Some(y) => println!("Matched, y = {y}"),
        _ => println!("Default case, x = {x:?}"),
    }

    println!("at the end: x = {x:?}, y = {y}");
```

*19-11-listing: Mavjud `y` o'zgaruvchisini shadow qiladigan yangi o'zgaruvchi kiritadigan tarmog'i bor `match` ifodasi*

`match` ifodasi ishlaganda nima bo'lishini qadamma-qadam ko'rib chiqamiz. Birinchi match tarmog'idagi pattern `x` ning belgilangan qiymatiga mos kelmaydi, shuning uchun kod davom etadi.

Ikkinchi match tarmog'idagi pattern `Some` qiymati ichidagi istalgan qiymatga mos keladigan `y` nomli yangi o'zgaruvchini kiritadi. `match` ifodasi ichidagi yangi scopeda bo'lganimiz uchun, bu yangi `y` o'zgaruvchisi, boshida `10` qiymati bilan e'lon qilgan `y` imiz emas. Bu yangi `y` bog'lamasi `Some` ichidagi istalgan qiymatga mos keladi, `x` da bizda aynan shu bor. Shuning uchun bu yangi `y` o'zgaruvchisi `x` dagi `Some` ning ichki qiymatiga bog'lanadi. Bu qiymat `5`, shuning uchun shu tarmoqning ifodasi bajariladi va `Matched, y = 5` ni chiqaradi.

`x` ning qiymati `Some(5)` o'rniga `None` bo'lganida, birinchi ikki tarmoqdagi patternlar mos kelmasdi, shuning uchun qiymat pastki chiziqqa mos kelardi. Pastki chiziq tarmog'ining patternida `x` o'zgaruvchisini kiritmadik, shuning uchun ifodadagi `x` hali ham shadow qilinmagan tashqi `x`. Bu faraziy holatda `match` ifodasi `Default case, x = None` ni chiqarardi.

`match` ifodasi tugagach, uning scopei tugaydi va ichki `y` ning scopei ham tugaydi. Oxirgi `println!` esa `at the end: x = Some(5), y = 10` ni chiqaradi.

Mavjud `y` o'zgaruvchisini shadow qiladigan yangi o'zgaruvchi kiritmasdan, tashqi `x` va `y` ning qiymatlarini taqqoslaydigan `match` ifodasini yaratish uchun match guard shartidan foydalanishimiz kerak bo'lardi. Match guardlar haqida keyinroq [“Match guardlar bilan shart qo'shish”](#adding-conditionals-with-match-guards) bo'limida gaplashamiz.

## Bir nechta patternga moslash

`match` ifodalarida `|` sintaksisi yordamida bir nechta patternga moslash mumkin, bu patternlar uchun *yoki* operatori. Masalan, mana bu kodda `x` ning qiymatini match tarmoqlariga solishtiramiz, ularning birinchisida *yoki* imkoniyati bor, ya'ni `x` ning qiymati shu tarmoqdagi qiymatlarning istalgan biriga mos kelsa, shu tarmoqning kodi ishlaydi:

```rust
    let x = 1;

    match x {
        1 | 2 => println!("one or two"),
        3 => println!("three"),
        _ => println!("anything"),
    }
```

Bu kod `one or two` ni chiqaradi.

## Qiymatlar oralig'iga `..=` bilan moslash

`..=` sintaksisi chegaralari ham kiradigan qiymatlar oralig'iga moslash imkonini beradi. Mana bu kodda pattern berilgan oraliqdagi qiymatlarning istalgan biriga mos kelsa, shu tarmoq bajariladi:

```rust
    let x = 5;

    match x {
        1..=5 => println!("one through five"),
        _ => println!("something else"),
    }
```

`x` ning qiymati `1`, `2`, `3`, `4` yoki `5` bo'lsa, birinchi tarmoq mos keladi. Bir nechta qiymatga moslashda bu sintaksis xuddi shu g'oyani `|` operatori bilan ifodalashdan qulayroq; `|` dan foydalanganimizda `1 | 2 | 3 | 4 | 5` deb yozishimiz kerak bo'lardi. Oraliqni ko'rsatish ancha qisqa, ayniqsa, aytaylik, 1 va 1000 orasidagi istalgan songa moslamoqchi bo'lsak!

Kompilyator oraliq bo'sh emasligini kompilyatsiya vaqtida tekshiradi va Rust oraliq bo'sh yoki bo'sh emasligini ayta oladigan yagona turlar `char` va son qiymatlari bo'lgani uchun, oraliqlardan faqat son yoki `char` qiymatlari bilan foydalanish mumkin.

`char` qiymatlari oraliqlaridan foydalanadigan misol:

```rust
    let x = 'c';

    match x {
        'a'..='j' => println!("early ASCII letter"),
        'k'..='z' => println!("late ASCII letter"),
        _ => println!("something else"),
    }
```

Rust `'c'` birinchi patternning oralig'ida ekanini aniqlaydi va `early ASCII letter` ni chiqaradi.

## Destructuring: qiymatlarni qismlarga ajratish

Structlar, enumlar va tuplelarning har xil qismlaridan foydalanish uchun ularni destructure qilishda ham patternlardan foydalana olamiz. Har bir qiymatni ko'rib chiqamiz.

### Structlar

19-12-listingda `x` va `y` nomli ikkita maydoni bor `Point` structi ko'rsatilgan, uni `let` statementidagi pattern yordamida qismlarga ajrata olamiz.

**Fayl nomi: src/main.rs**

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 0, y: 7 };

    let Point { x: a, y: b } = p;
    assert_eq!(0, a);
    assert_eq!(7, b);
}
```

*19-12-listing: Structning maydonlarini alohida o'zgaruvchilarga destructure qilish*

Bu kod `p` structining `x` va `y` maydonlari qiymatlariga mos keladigan `a` va `b` o'zgaruvchilarini yaratadi. Bu misol patterndagi o'zgaruvchi nomlari structning maydon nomlariga mos kelishi shart emasligini ko'rsatadi. Biroq qaysi o'zgaruvchilar qaysi maydonlardan kelganini eslab qolish oson bo'lishi uchun odatda o'zgaruvchi nomlari maydon nomlari bilan bir xil qilinadi. Bu odat keng tarqalgani va `let Point { x: x, y: y } = p;` deb yozishda takrorlanish ko'p bo'lgani uchun, Rustda struct maydonlariga mos patternlarning qisqa yozuvi bor: faqat struct maydonining nomini yozasiz va patterndan yaratilgan o'zgaruvchilar xuddi shu nomlarni oladi. 19-13-listing 19-12-listingdagi kod bilan bir xil ishlaydi, lekin `let` patternida yaratilgan o'zgaruvchilar `a` va `b` emas, `x` va `y`.

**Fayl nomi: src/main.rs**

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 0, y: 7 };

    let Point { x, y } = p;
    assert_eq!(0, x);
    assert_eq!(7, y);
}
```

*19-13-listing: Struct maydonlarini qisqa yozuv yordamida destructure qilish*

Bu kod `p` o'zgaruvchisining `x` va `y` maydonlariga mos keladigan `x` va `y` o'zgaruvchilarini yaratadi. Natijada `x` va `y` o'zgaruvchilarida `p` structidagi qiymatlar bo'ladi.

Hamma maydonlar uchun o'zgaruvchilar yaratish o'rniga, struct patternida literal qiymatlardan ham foydalanib destructure qilishimiz mumkin. Bu ba'zi maydonlarda ma'lum qiymatlar borligini tekshirib, ayni paytda boshqa maydonlarni destructure qilish uchun o'zgaruvchilar yaratish imkonini beradi.

19-14-listingda `Point` qiymatlarini uch holatga ajratadigan `match` ifodasi bor: to'g'ridan-to'g'ri `x` o'qida yotadigan nuqtalar (bu `y = 0` bo'lganda to'g'ri), `y` o'qida yotadigan nuqtalar (`x = 0`) va hech qaysi o'qda yotmaydigan nuqtalar.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let p = Point { x: 0, y: 7 };

    match p {
        Point { x, y: 0 } => println!("On the x axis at {x}"),
        Point { x: 0, y } => println!("On the y axis at {y}"),
        Point { x, y } => {
            println!("On neither axis: ({x}, {y})");
        }
    }
}
```

*19-14-listing: Bitta patternda destructure qilish va literal qiymatlarga moslash*

Birinchi tarmoq `x` o'qida yotadigan istalgan nuqtaga mos keladi, chunki unda `y` maydoni faqat qiymati `0` literaliga teng bo'lsa, mos kelishi ko'rsatilgan. Pattern baribir shu tarmoq kodida foydalana oladigan `x` o'zgaruvchisini yaratadi.

Xuddi shunday, ikkinchi tarmoq `y` o'qidagi istalgan nuqtaga mos keladi, chunki unda `x` maydoni faqat qiymati `0` bo'lsa, mos kelishi ko'rsatilgan, va `y` maydonining qiymati uchun `y` o'zgaruvchisini yaratadi. Uchinchi tarmoqda hech qanday literal yo'q, shuning uchun u boshqa istalgan `Point` ga mos keladi va ham `x`, ham `y` maydonlari uchun o'zgaruvchilar yaratadi.

Bu misolda `x` da `0` bo'lgani uchun `p` qiymati ikkinchi tarmoqqa mos keladi, shuning uchun bu kod `On the y axis at 7` ni chiqaradi.

Eslang, `match` ifodasi birinchi mos patternni topgach, tarmoqlarni tekshirishni to'xtatadi, shuning uchun `Point { x: 0, y: 0 }` ham `x` o'qida, ham `y` o'qida yotsa ham, bu kod faqat `On the x axis at 0` ni chiqarardi.

### Enumlar

Bu kitobda enumlarni destructure qilganmiz (masalan, 6-bobdagi 6-5-listing), lekin enumni destructure qiladigan pattern enum ichida saqlanadigan ma'lumot qanday aniqlanganiga mos kelishini hali ochiq muhokama qilmadik. Misol sifatida 19-15-listingda 6-2-listingdagi `Message` enumidan foydalanamiz va har bir ichki qiymatni destructure qiladigan patternlari bor `match` yozamiz.

**Fayl nomi: src/main.rs**

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn main() {
    let msg = Message::ChangeColor(0, 160, 255);

    match msg {
        Message::Quit => {
            println!("The Quit variant has no data to destructure.");
        }
        Message::Move { x, y } => {
            println!("Move in the x direction {x} and in the y direction {y}");
        }
        Message::Write(text) => {
            println!("Text message: {text}");
        }
        Message::ChangeColor(r, g, b) => {
            println!("Change color to red {r}, green {g}, and blue {b}");
        }
    }
}
```

*19-15-listing: Har xil turdagi qiymatlarni saqlaydigan enum variantlarini destructure qilish*

Bu kod `Change color to red 0, green 160, and blue 255` ni chiqaradi. Boshqa tarmoqlardagi kod ishlashini ko'rish uchun `msg` ning qiymatini o'zgartirib ko'ring.

`Message::Quit` kabi hech qanday ma'lumoti yo'q enum variantlari uchun qiymatni bundan ortiq destructure qila olmaymiz. Faqat `Message::Quit` qiymatining o'ziga moslay olamiz va bu patternda o'zgaruvchilar yo'q.

`Message::Move` kabi structga o'xshash enum variantlari uchun structlarga moslashda yozadigan patternimizga o'xshash patterndan foydalana olamiz. Variant nomidan keyin jingalak qavslarni qo'yamiz va shu tarmoq kodida foydalanish uchun qismlarni ajratib oladigan o'zgaruvchilar bilan maydonlarni sanab o'tamiz. Bu yerda 19-13-listingdagi kabi qisqa yozuvdan foydalanamiz.

Bitta elementli tuple saqlaydigan `Message::Write` va uchta elementli tuple saqlaydigan `Message::ChangeColor` kabi tuplega o'xshash enum variantlari uchun pattern tuplelarga moslashda yozadigan patternimizga o'xshaydi. Patterndagi o'zgaruvchilar soni biz moslayotgan variantdagi elementlar soniga teng bo'lishi shart.

### Ichma-ich struct va enumlar

Shu paytgacha misollarimizning hammasida bir daraja chuqurlikdagi structlar yoki enumlarga moslandi, lekin matching ichma-ich elementlarda ham ishlay oladi! Masalan, 19-16-listingda ko'rsatilganidek, 19-15-listingdagi kodni `ChangeColor` xabarida RGB va HSV ranglarini qo'llab-quvvatlaydigan qilib refaktoring qilishimiz mumkin.

```rust
enum Color {
    Rgb(i32, i32, i32),
    Hsv(i32, i32, i32),
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(Color),
}

fn main() {
    let msg = Message::ChangeColor(Color::Hsv(0, 160, 255));

    match msg {
        Message::ChangeColor(Color::Rgb(r, g, b)) => {
            println!("Change color to red {r}, green {g}, and blue {b}");
        }
        Message::ChangeColor(Color::Hsv(h, s, v)) => {
            println!("Change color to hue {h}, saturation {s}, value {v}");
        }
        _ => (),
    }
}
```

*19-16-listing: Ichma-ich enumlarga moslash*

`match` ifodasidagi birinchi tarmoqning patterni ichida `Color::Rgb` varianti bor `Message::ChangeColor` enum variantiga mos keladi; keyin pattern uchta ichki `i32` qiymatiga bog'lanadi. Ikkinchi tarmoqning patterni ham `Message::ChangeColor` enum variantiga mos keladi, lekin bu safar ichki enum `Color::Hsv` ga mos keladi. Ikkita enum qatnashsa ham, bu murakkab shartlarni bitta `match` ifodasida ko'rsata olamiz.

### Structlar va tuplelar

Destructure qilish patternlarini yanada murakkabroq usullarda aralashtirishimiz va ichma-ich joylashimiz mumkin. Mana bu misolda murakkab destructure ko'rsatilgan: structlar va tuplelar tuple ichiga joylangan va hamma primitiv qiymatlar ajratib olinadi:

```rust,ignore
    let ((feet, inches), Point { x, y }) = ((3, 10), Point { x: 3, y: -10 });
```

Bu kod murakkab turlarni tarkibiy qismlariga ajratish imkonini beradi, shunda bizni qiziqtirgan qiymatlardan alohida foydalana olamiz.

Patternlar bilan destructure qilish qiymatlarning qismlaridan, masalan, structning har bir maydonidagi qiymatdan alohida foydalanishning qulay usuli.

<a id="ignoring-values-in-a-pattern"></a>

## Patternda qiymatlarni e'tiborsiz qoldirish

Patternda qiymatlarni e'tiborsiz qoldirish ba'zan foydali ekanini ko'rdingiz, masalan, `match` ning oxirgi tarmog'ida aslida hech narsa qilmaydigan, lekin qolgan hamma mumkin bo'lgan qiymatlarni hisobga oladigan umumiy pattern kerak bo'lganda. Patternda butun qiymatlarni yoki qiymatlarning qismlarini e'tiborsiz qoldirishning bir nechta usuli bor: `_` patternidan foydalanish (buni ko'rdingiz), `_` patternidan boshqa pattern ichida foydalanish, pastki chiziq bilan boshlanadigan nomdan foydalanish yoki qiymatning qolgan qismlarini e'tiborsiz qoldirish uchun `..` dan foydalanish. Bu patternlarning har biridan qanday va nega foydalanishni ko'rib chiqamiz.

### Butun qiymat uchun `_`

Pastki chiziqdan istalgan qiymatga mos keladigan, lekin qiymatga bog'lanmaydigan wildcard pattern sifatida foydalandik. Bu `match` ifodasidagi oxirgi tarmoqda ayniqsa foydali, lekin undan istalgan patternda, jumladan 19-17-listingda ko'rsatilganidek, funksiya parametrlarida ham foydalana olamiz.

**Fayl nomi: src/main.rs**

```rust
fn foo(_: i32, y: i32) {
    println!("This code only uses the y parameter: {y}");
}

fn main() {
    foo(3, 4);
}
```

*19-17-listing: Funksiya signaturasida `_` dan foydalanish*

Bu kod birinchi argument sifatida berilgan `3` qiymatini butunlay e'tiborsiz qoldiradi va `This code only uses the y parameter: 4` ni chiqaradi.

Ko'p hollarda biror funksiya parametri endi kerak bo'lmasa, signaturani o'zgartirib, ishlatilmaydigan parametrni olib tashlaysiz. Funksiya parametrini e'tiborsiz qoldirish, masalan, traitni implement qilayotganingizda ayniqsa foydali bo'lishi mumkin: sizga ma'lum tur signaturasi kerak, lekin implementatsiyangizdagi funksiya tanasida parametrlardan biri kerak emas. Shunda ishlatilmagan funksiya parametrlari haqida kompilyator ogohlantirishini olmaysiz, nom ishlatganingizda esa olardingiz.

### Qiymatning bir qismi uchun ichki `_`

Qiymatning faqat bir qismini e'tiborsiz qoldirish uchun `_` dan boshqa pattern ichida ham foydalana olamiz, masalan, qiymatning faqat bir qismini tekshirmoqchi bo'lsagu, tegishli kodda boshqa qismlari kerak bo'lmasa. 19-18-listingda sozlama qiymatini boshqaradigan kod ko'rsatilgan. Biznes talablari shunday: foydalanuvchi sozlamaning mavjud moslashtirilgan qiymatini qayta yoza olmasligi kerak, lekin u sozlamani bekor qila oladi va hozir belgilanmagan bo'lsa, unga qiymat bera oladi.

```rust
    let mut setting_value = Some(5);
    let new_setting_value = Some(10);

    match (setting_value, new_setting_value) {
        (Some(_), Some(_)) => {
            println!("Can't overwrite an existing customized value");
        }
        _ => {
            setting_value = new_setting_value;
        }
    }

    println!("setting is {setting_value:?}");
```

*19-18-listing: `Some` ichidagi qiymatdan foydalanishimiz kerak bo'lmaganda `Some` variantlariga mos patternlar ichida pastki chiziqdan foydalanish*

Bu kod `Can't overwrite an existing customized value` ni va keyin `setting is Some(5)` ni chiqaradi. Birinchi match tarmog'ida ikkala `Some` variantining ichidagi qiymatlarga moslashimiz yoki ulardan foydalanishimiz shart emas, lekin `setting_value` va `new_setting_value` ning ikkalasi ham `Some` varianti bo'lgan holatni tekshirishimiz kerak. Bu holda `setting_value` ni o'zgartirmaslik sababini chiqaramiz va u o'zgartirilmaydi.

Ikkinchi tarmoqdagi `_` patterni ifodalaydigan boshqa hamma hollarda (`setting_value` yoki `new_setting_value` dan biri `None` bo'lsa), `setting_value` ga `new_setting_value` qiymatini berishga ruxsat bermoqchimiz.

Ma'lum qiymatlarni e'tiborsiz qoldirish uchun bitta patternning bir nechta joyida ham pastki chiziqdan foydalana olamiz. 19-19-listingda beshta elementli tupledagi ikkinchi va to'rtinchi qiymatlarni e'tiborsiz qoldirish misoli ko'rsatilgan.

```rust
    let numbers = (2, 4, 8, 16, 32);

    match numbers {
        (first, _, third, _, fifth) => {
            println!("Some numbers: {first}, {third}, {fifth}");
        }
    }
```

*19-19-listing: Tuplening bir nechta qismini e'tiborsiz qoldirish*

Bu kod `Some numbers: 2, 8, 32` ni chiqaradi, `4` va `16` qiymatlari esa e'tiborsiz qoldiriladi.

### Ishlatilmagan o'zgaruvchi: nomini `_` bilan boshlash

O'zgaruvchi yaratib, undan hech qayerda foydalanmasangiz, Rust odatda ogohlantirish beradi, chunki ishlatilmagan o'zgaruvchi bug bo'lishi mumkin. Biroq ba'zan hali foydalanmaydigan o'zgaruvchini yarata olish foydali, masalan, prototip yaratayotganda yoki loyihani endi boshlayotganda. Bunday vaziyatda o'zgaruvchi nomini pastki chiziq bilan boshlab, Rustga ishlatilmagan o'zgaruvchi haqida ogohlantirmasligini ayta olasiz. 19-20-listingda ikkita ishlatilmagan o'zgaruvchi yaratamiz, lekin bu kodni kompilyatsiya qilganimizda ulardan faqat bittasi haqida ogohlantirish olishimiz kerak.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let _x = 5;
    let y = 10;
}
```

*19-20-listing: Ishlatilmagan o'zgaruvchi haqida ogohlantirish olmaslik uchun o'zgaruvchi nomini pastki chiziq bilan boshlash*

Bu yerda `y` o'zgaruvchisidan foydalanmaganimiz haqida ogohlantirish olamiz, lekin `_x` dan foydalanmaganimiz haqida ogohlantirish olmaymiz.

E'tibor bering, faqat `_` dan foydalanish bilan pastki chiziqdan boshlanadigan nomdan foydalanish orasida nozik farq bor. `_x` sintaksisi baribir qiymatni o'zgaruvchiga bog'laydi, `_` esa umuman bog'lamaydi. Bu farq muhim bo'ladigan holatni ko'rsatish uchun 19-21-listing bizga xato beradi.

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let s = Some(String::from("Hello!"));

    if let Some(_s) = s {
        println!("found a string");
    }

    println!("{s:?}");
```

*19-21-listing: Pastki chiziq bilan boshlanadigan ishlatilmagan o'zgaruvchi baribir qiymatni bog'laydi, bu qiymatning ownershipini olishi mumkin.*

Xato olamiz, chunki `s` qiymati baribir `_s` ga ko'chiriladi, bu esa `s` dan yana foydalanishimizga yo'l qo'ymaydi. Biroq pastki chiziqning o'zidan foydalanish qiymatni hech qachon bog'lamaydi. 19-22-listing hech qanday xatosiz kompilyatsiya bo'ladi, chunki `s` qiymati `_` ga ko'chirilmaydi.

```rust
    let s = Some(String::from("Hello!"));

    if let Some(_) = s {
        println!("found a string");
    }

    println!("{s:?}");
```

*19-22-listing: Pastki chiziqdan foydalanish qiymatni bog'lamaydi.*

Bu kod bemalol ishlaydi, chunki `s` ni hech qachon hech narsaga bog'lamaymiz; u ko'chirilmaydi.

### Qiymatning qolgan qismlari uchun `..`

Ko'p qismlari bor qiymatlarda ma'lum qismlardan foydalanib, qolganlarini e'tiborsiz qoldirish uchun `..` sintaksisidan foydalana olamiz, shunda har bir e'tiborsiz qoldirilgan qiymat uchun pastki chiziq yozish kerak bo'lmaydi. `..` patterni qiymatning patternda ochiq ko'rsatilmagan hamma qismlarini e'tiborsiz qoldiradi. 19-23-listingda uch o'lchovli fazodagi koordinatani saqlaydigan `Point` structimiz bor. `match` ifodasida faqat `x` koordinatasi bilan ishlamoqchimiz va `y` va `z` maydonlaridagi qiymatlarni e'tiborsiz qoldirmoqchimiz.

```rust
    struct Point {
        x: i32,
        y: i32,
        z: i32,
    }

    let origin = Point { x: 0, y: 0, z: 0 };

    match origin {
        Point { x, .. } => println!("x is {x}"),
    }
```

*19-23-listing: `..` yordamida `Point` ning `x` dan boshqa hamma maydonlarini e'tiborsiz qoldirish*

`x` qiymatini yozamiz va keyin shunchaki `..` patternini qo'shamiz. Bu `y: _` va `z: _` ni yozib chiqishdan tezroq, ayniqsa faqat bir yoki ikkita maydon kerak bo'lgan vaziyatlarda ko'p maydonli structlar bilan ishlaganda.

`..` sintaksisi qancha kerak bo'lsa, shuncha qiymatga yoyiladi. 19-24-listingda `..` dan tuple bilan qanday foydalanish ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let numbers = (2, 4, 8, 16, 32);

    match numbers {
        (first, .., last) => {
            println!("Some numbers: {first}, {last}");
        }
    }
}
```

*19-24-listing: Tuplening faqat birinchi va oxirgi qiymatlariga moslash va boshqa hamma qiymatlarni e'tiborsiz qoldirish*

Bu kodda birinchi va oxirgi qiymatlar `first` va `last` ga mos keladi. `..` o'rtadagi hamma narsaga mos keladi va ularni e'tiborsiz qoldiradi.

Biroq `..` dan bir ma'noli foydalanish shart. Qaysi qiymatlar moslash uchun mo'ljallangani va qaysilari e'tiborsiz qoldirilishi kerakligi noaniq bo'lsa, Rust bizga xato beradi. 19-25-listingda `..` dan noaniq foydalanish misoli ko'rsatilgan, shuning uchun u kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let numbers = (2, 4, 8, 16, 32);

    match numbers {
        (.., second, ..) => {
            println!("Some numbers: {second}")
        },
    }
}
```

*19-25-listing: `..` dan noaniq foydalanishga urinish*

Bu misolni kompilyatsiya qilsak, mana bu xatoni olamiz:

```console
$ cargo run
   Compiling patterns v0.1.0 (file:///projects/patterns)
error: `..` can only be used once per tuple pattern
 --> src/main.rs:5:22
  |
5 |         (.., second, ..) => {
  |          --          ^^ can only be used once per tuple pattern
  |          |
  |          previously used here

error: could not compile `patterns` (bin "patterns") due to 1 previous error
```

Rust qiymatni `second` ga moslashdan oldin tupledagi nechta qiymatni va undan keyin yana nechta qiymatni e'tiborsiz qoldirishni aniqlay olmaydi. Bu kod `2` ni e'tiborsiz qoldirib, `second` ni `4` ga bog'lab, keyin `8`, `16` va `32` ni e'tiborsiz qoldirmoqchi ekanimizni; yoki `2` va `4` ni e'tiborsiz qoldirib, `second` ni `8` ga bog'lab, keyin `16` va `32` ni e'tiborsiz qoldirmoqchi ekanimizni va hokazolarni anglatishi mumkin. `second` o'zgaruvchi nomi Rust uchun hech qanday maxsus ma'noga ega emas, shuning uchun kompilyator xatosini olamiz, chunki `..` dan bunday ikki joyda foydalanish noaniq.

<a id="adding-conditionals-with-match-guards"></a>

## Match guardlar bilan shart qo'shish

*Match guard* bu `match` tarmog'ida patterndan keyin yoziladigan qo'shimcha `if` sharti, tarmoq tanlanishi uchun u ham bajarilishi kerak. Match guardlar patternning o'zi bilan ifodalab bo'lmaydigan murakkabroq g'oyalarni ifodalashda foydali. Biroq e'tibor bering, ulardan faqat `match` ifodalarida foydalanish mumkin, `if let` yoki `while let` ifodalarida emas.

Shart patternda yaratilgan o'zgaruvchilardan foydalanishi mumkin. 19-26-listingda birinchi tarmog'ida `Some(x)` patterni va `if x % 2 == 0` match guardi bor `match` ko'rsatilgan (son juft bo'lsa, shart `true` bo'ladi).

```rust
    let num = Some(4);

    match num {
        Some(x) if x % 2 == 0 => println!("The number {x} is even"),
        Some(x) => println!("The number {x} is odd"),
        None => (),
    }
```

*19-26-listing: Patternga match guard qo'shish*

Bu misol `The number 4 is even` ni chiqaradi. `num` birinchi tarmoqdagi pattern bilan taqqoslanganda mos keladi, chunki `Some(4)` qiymati `Some(x)` ga mos keladi. Keyin match guard `x` ni 2 ga bo'lgandagi qoldiq 0 ga tengligini tekshiradi va teng bo'lgani uchun birinchi tarmoq tanlanadi.

`num` buning o'rniga `Some(5)` bo'lganida, birinchi tarmoqdagi match guard `false` bo'lardi, chunki 5 ni 2 ga bo'lgandagi qoldiq 1, u esa 0 ga teng emas. Shunda Rust ikkinchi tarmoqqa o'tardi va u mos kelardi, chunki ikkinchi tarmoqda match guard yo'q va shuning uchun u istalgan `Some` variantiga mos keladi.

`if x % 2 == 0` shartini pattern ichida ifodalashning yo'li yo'q, shuning uchun match guard bizga shu mantiqni ifodalash imkonini beradi. Bu qo'shimcha imkoniyatning kamchiligi shuki, match guard ifodalari qatnashganda kompilyator to'liq qamrovlilikni tekshirishga harakat qilmaydi.

19-11-listingni muhokama qilganda patterndagi shadow qilish muammomizni hal qilish uchun match guardlardan foydalanishimiz mumkinligini aytgan edik. Eslang, `match` dan tashqaridagi o'zgaruvchidan foydalanish o'rniga `match` ifodasidagi pattern ichida yangi o'zgaruvchi yaratgan edik. Shu yangi o'zgaruvchi tufayli tashqi o'zgaruvchining qiymati bilan solishtira olmagan edik. 19-27-listingda bu muammoni tuzatish uchun match guarddan qanday foydalanishimiz mumkinligi ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x = Some(5);
    let y = 10;

    match x {
        Some(50) => println!("Got 50"),
        Some(n) if n == y => println!("Matched, n = {n}"),
        _ => println!("Default case, x = {x:?}"),
    }

    println!("at the end: x = {x:?}, y = {y}");
}
```

*19-27-listing: Tashqi o'zgaruvchi bilan tenglikni tekshirish uchun match guarddan foydalanish*

Bu kod endi `Default case, x = Some(5)` ni chiqaradi. Ikkinchi match tarmog'idagi pattern tashqi `y` ni shadow qiladigan yangi `y` o'zgaruvchisini kiritmaydi, demak, match guardda tashqi `y` dan foydalana olamiz. Patternni tashqi `y` ni shadow qiladigan `Some(y)` qilib yozish o'rniga `Some(n)` deb yozamiz. Bu hech narsani shadow qilmaydigan yangi `n` o'zgaruvchisini yaratadi, chunki `match` dan tashqarida `n` o'zgaruvchisi yo'q.

`if n == y` match guardi pattern emas va shuning uchun yangi o'zgaruvchilar kiritmaydi. Bu `y` uni shadow qiladigan yangi `y` emas, aynan tashqi `y` *ning o'zi* va `n` ni `y` bilan taqqoslab, qiymati tashqi `y` bilan bir xil bo'lgan qiymatni qidira olamiz.

Bir nechta patternni ko'rsatish uchun match guardda *yoki* operatori `|` dan ham foydalanishingiz mumkin; match guard sharti hamma patternlarga tegishli bo'ladi. 19-28-listingda `|` dan foydalanadigan patternni match guard bilan birlashtirgandagi ustuvorlik ko'rsatilgan. Bu misolning muhim qismi shuki, `if y` match guardi faqat `6` ga tegishlidek ko'rinishi mumkin bo'lsa ham, `if y` aslida `4`, `5` *va* `6` ga tegishli.

```rust
    let x = 4;
    let y = false;

    match x {
        4 | 5 | 6 if y => println!("yes"),
        _ => println!("no"),
    }
```

*19-28-listing: Bir nechta patternni match guard bilan birlashtirish*

Match sharti tarmoq faqat `x` ning qiymati `4`, `5` yoki `6` ga teng *va* `y` ning qiymati `true` bo'lsagina mos kelishini bildiradi. Bu kod ishlaganda birinchi tarmoqning patterni mos keladi, chunki `x` ning qiymati `4`, lekin `if y` match guardi `false`, shuning uchun birinchi tarmoq tanlanmaydi. Kod ikkinchi tarmoqqa o'tadi, u mos keladi va bu dastur `no` ni chiqaradi. Buning sababi shuki, `if` sharti faqat oxirgi `6` qiymatiga emas, butun `4 | 5 | 6` patterniga tegishli. Boshqacha aytganda, match guardning patternga nisbatan ustuvorligi mana bunday ishlaydi:

```text
(4 | 5 | 6) if y => ...
```

mana bunday emas:

```text
4 | 5 | (6 if y) => ...
```

Kodni ishga tushirgandan keyin ustuvorlik qanday ishlashi aniq ko'rinadi: match guard faqat `|` operatori yordamida ko'rsatilgan qiymatlar ro'yxatidagi oxirgi qiymatga qo'llanganida, tarmoq mos kelardi va dastur `yes` ni chiqarardi.

## `@` bog'lamalaridan foydalanish

*At* operatori `@` qiymat patternga mos kelishini tekshirish bilan birga shu qiymatni saqlaydigan o'zgaruvchi yaratish imkonini beradi. 19-29-listingda `Message::Hello` ning `id` maydoni `3..=7` oralig'ida ekanini tekshirmoqchimiz. Tarmoq bilan bog'liq kodda foydalana olishimiz uchun qiymatni `id` o'zgaruvchisiga ham bog'lamoqchimiz.

```rust
    enum Message {
        Hello { id: i32 },
    }

    let msg = Message::Hello { id: 5 };

    match msg {
        Message::Hello { id: id @ 3..=7 } => {
            println!("Found an id in range: {id}")
        }
        Message::Hello { id: 10..=12 } => {
            println!("Found an id in another range")
        }
        Message::Hello { id } => println!("Found some other id: {id}"),
    }
```

*19-29-listing: Patternda qiymatni tekshirish bilan birga unga bog'lanish uchun `@` dan foydalanish*

Bu misol `Found an id in range: 5` ni chiqaradi. `3..=7` oralig'idan oldin `id @` ni yozib, oraliqqa mos kelgan qiymatni `id` nomli o'zgaruvchiga saqlaymiz va ayni paytda qiymat oraliq patterniga mos kelishini ham tekshiramiz.

Patternda faqat oraliq ko'rsatilgan ikkinchi tarmoqda tarmoq bilan bog'liq kodda `id` maydonining haqiqiy qiymati bor o'zgaruvchi yo'q. `id` maydonining qiymati 10, 11 yoki 12 bo'lishi mumkin edi, lekin shu patternga tegishli kod uning qaysi biri ekanini bilmaydi. Pattern kodi `id` maydonidagi qiymatdan foydalana olmaydi, chunki `id` qiymatini o'zgaruvchiga saqlamadik.

Oraliqsiz o'zgaruvchi yozgan oxirgi tarmog'imizda esa qiymat tarmoq kodida foydalanish uchun `id` nomli o'zgaruvchida mavjud. Sababi, struct maydonining qisqa yozuvidan foydalandik. Lekin bu tarmoqda birinchi ikki tarmoqdagidek `id` maydonidagi qiymatni hech qanday tekshirmadik: bu patternga istalgan qiymat mos kelardi.

`@` dan foydalanish bitta pattern ichida qiymatni tekshirish va uni o'zgaruvchiga saqlash imkonini beradi.

## Xulosa

Rust patternlari har xil turdagi ma'lumotlarni ajratishda juda foydali. Ular `match` ifodalarida ishlatilganda, Rust patternlaringiz mumkin bo'lgan har bir qiymatni qamrab olishini ta'minlaydi, aks holda dasturingiz kompilyatsiya bo'lmaydi. `let` statementlari va funksiya parametrlaridagi patternlar bu konstruksiyalarni foydaliroq qiladi, chunki qiymatlarni kichikroq qismlarga destructure qilish va shu qismlarni o'zgaruvchilarga berish imkonini beradi. Ehtiyojlarimizga mos sodda yoki murakkab patternlar yarata olamiz.

Keyin kitobning oxiridan bitta oldingi bobida Rustning turli imkoniyatlarining ba'zi ilg'or jihatlarini ko'rib chiqamiz.

---

[← 19.2. Refutability: pattern mos kelmay qolishi mumkinmi](ch19-02-refutability.md) | [Mundarija](README.md) | [20-bob. Ilg'or imkoniyatlar →](ch20-00-advanced-features.md)
