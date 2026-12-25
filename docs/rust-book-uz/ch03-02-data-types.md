<a id="data-types"></a>

# 3.2. Ma'lumot turlari

Rustdagi har bir qiymat ma'lum bir *ma'lumot turiga* (data type) tegishli. Bu Rustga qanday ma'lumot berilayotganini bildiradi, shunda u bu ma'lumot bilan qanday ishlashni biladi. Ma'lumot turlarining ikki guruhini ko'rib chiqamiz: skalyar va tarkibli.

Yodda tuting, Rust *statik turli* (statically typed) til, ya'ni u kompilyatsiya vaqtida hamma o'zgaruvchilarning turini bilishi shart. Kompilyator odatda qiymatga va undan qanday foydalanishimizga qarab, qaysi turni ishlatmoqchi ekanimizni o'zi aniqlay oladi. Bir nechta tur mumkin bo'lgan holatlarda, masalan, 2-bobning [“Taxminni maxfiy son bilan solishtirish”][comparing-the-guess-to-the-secret-number] bo'limida `String` ni `parse` yordamida son turiga aylantirganimizda, tur annotatsiyasini qo'shishimiz kerak, mana bunday:

```rust
let guess: u32 = "42".parse().expect("Not a number!");
```

Yuqoridagi koddagi `: u32` tur annotatsiyasini qo'shmasak, Rust quyidagi xatoni ko'rsatadi. Bu kompilyatorga qaysi turdan foydalanmoqchi ekanimizni bilish uchun bizdan ko'proq ma'lumot kerakligini bildiradi:

```console
$ cargo build
   Compiling no_type_annotations v0.1.0 (file:///projects/no_type_annotations)
error[E0284]: type annotations needed
 --> src/main.rs:2:9
  |
2 |     let guess = "42".parse().expect("Not a number!");
  |         ^^^^^        ----- type must be known at this point
  |
  = note: cannot satisfy `<_ as FromStr>::Err == _`
  = note: the type must also implement `FromStr`
note: required by a bound in `core::str::<impl str>::parse`
 --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/str/mod.rs:2782:4
help: consider giving `guess` an explicit type
  |
2 |     let guess: /* Type */ = "42".parse().expect("Not a number!");
  |              ++++++++++++

For more information about this error, try `rustc --explain E0284`.
error: could not compile `no_type_annotations` (bin "no_type_annotations") due to 1 previous error
```

Boshqa ma'lumot turlari uchun boshqacha tur annotatsiyalarini ko'rasiz.

## Skalyar turlar

*Skalyar* tur bitta qiymatni ifodalaydi. Rustda to'rtta asosiy skalyar tur bor: butun sonlar, suzuvchi nuqtali sonlar, mantiqiy qiymatlar va belgilar. Ular sizga boshqa dasturlash tillaridan tanish bo'lishi mumkin. Ular Rustda qanday ishlashini ko'rib chiqamiz.

<a id="integer-types"></a>

### Butun son turlari

*Butun son* (integer) kasr qismi yo'q son. 2-bobda bitta butun son turidan, `u32` turidan foydalandik. Bu tur e'loni u bog'langan qiymat 32 bit joy egallaydigan ishorasiz butun son bo'lishi kerakligini bildiradi (ishorali butun son turlari `u` o'rniga `i` bilan boshlanadi). 3-1-jadval Rustdagi o'rnatilgan butun son turlarini ko'rsatadi. Butun son qiymatining turini e'lon qilish uchun bu variantlarning istalganidan foydalanishimiz mumkin.

*3-1-jadval: Rustdagi butun son turlari*

| Uzunligi | Ishorali | Ishorasiz |
| ------- | ------- | -------- |
| 8 bit | `i8` | `u8` |
| 16 bit | `i16` | `u16` |
| 32 bit | `i32` | `u32` |
| 64 bit | `i64` | `u64` |
| 128 bit | `i128` | `u128` |
| Arxitekturaga bog'liq | `isize` | `usize` |

Har bir variant ishorali yoki ishorasiz bo'lishi mumkin va uning aniq o'lchami bor. *Ishorali* (signed) va *ishorasiz* (unsigned) son manfiy bo'lishi mumkin-mumkin emasligini bildiradi. Boshqacha aytganda, son bilan birga ishora bo'lishi kerakmi (ishorali) yoki u faqat musbat bo'ladimi va shuning uchun ishorasiz ifodalansa bo'ladimi (ishorasiz). Bu sonlarni qog'ozga yozishga o'xshaydi: ishora muhim bo'lsa, son plyus yoki minus bilan yoziladi, son musbat ekani aniq bo'lsa, ishorasiz yoziladi. Ishorali sonlar [ikkilik to'ldiruvchi kod][twos-complement] (two's complement) ko'rinishida saqlanadi.

Har bir ishorali variant −(2<sup>n − 1</sup>) dan 2<sup>n − 1</sup> − 1 gacha (chegaralar ham kiradi) sonlarni saqlay oladi, bu yerda *n* shu variant ishlatadigan bitlar soni. Demak, `i8` −(2<sup>7</sup>) dan 2<sup>7</sup> − 1 gacha, ya'ni −128 dan 127 gacha sonlarni saqlay oladi. Ishorasiz variantlar 0 dan 2<sup>n</sup> − 1 gacha sonlarni saqlay oladi, demak, `u8` 0 dan 2<sup>8</sup> − 1 gacha, ya'ni 0 dan 255 gacha sonlarni saqlay oladi.

Bundan tashqari, `isize` va `usize` turlari dasturingiz ishlayotgan kompyuter arxitekturasiga bog'liq: 64 bitli arxitekturada 64 bit, 32 bitli arxitekturada 32 bit.

Butun son literallarini 3-2-jadvalda ko'rsatilgan shakllarning istalganida yozish mumkin. E'tibor bering, bir nechta son turida bo'la oladigan son literallari turni belgilash uchun tur qo'shimchasini qabul qiladi, masalan, `57u8`. Son literallarida o'qishni osonlashtirish uchun `_` ni ajratuvchi sifatida ham ishlatish mumkin. Masalan, `1_000` xuddi `1000` deb yozganingizdek qiymatga ega bo'ladi.

*3-2-jadval: Rustdagi butun son literallari*

| Son literallari | Misol |
| ---------------- | ------------- |
| O'nlik | `98_222` |
| O'n oltilik | `0xff` |
| Sakkizlik | `0o77` |
| Ikkilik | `0b1111_0000` |
| Bayt (faqat `u8`) | `b'A'` |

Xo'sh, qaysi butun son turidan foydalanishni qanday bilasiz? Ishonchingiz komil bo'lmasa, odatda Rustning standart tanlovlaridan boshlash yaxshi: butun son turlari standart holatda `i32` bo'ladi. `isize` yoki `usize` asosan biror to'plamga indeks bilan murojaat qilishda ishlatiladi.

> #### Butun sonlarda overflow
>
> Sizda 0 dan 255 gacha qiymat saqlay oladigan `u8` turidagi o'zgaruvchi bor deylik. O'zgaruvchiga bu oraliqdan tashqaridagi qiymatni, masalan, 256 ni bermoqchi bo'lsangiz, *butun sonlarda overflow* (sig'imdan oshib ketish) yuz beradi va bu ikki xil natijaga olib kelishi mumkin. Debug rejimda kompilyatsiya qilayotganingizda Rust butun sonlarda overflowni tekshiradigan kod qo'shadi, bunday holat yuz bersa, dasturingiz ishlash vaqtida *panic* qiladi. Dastur xato bilan tugaganda Rust *panic* atamasini ishlatadi. Paniclarni 9-bobning [“`panic!` va tuzatib bo'lmaydigan xatolar”][unrecoverable-errors-with-panic] bo'limida chuqurroq muhokama qilamiz.
>
> `--release` flagi bilan reliz rejimida kompilyatsiya qilayotganingizda esa Rust panicga olib keladigan bunday overflow tekshiruvlarini *qo'shmaydi*. Buning o'rniga, overflow yuz bersa, Rust *ikkilik to'ldiruvchi kod bo'yicha aylantirish* (two's complement wrapping) bajaradi. Qisqasi, tur saqlay oladigan eng katta qiymatdan oshgan qiymatlar tur saqlay oladigan eng kichik qiymatga “aylanib o'tadi”. `u8` holatida 256 qiymati 0 ga, 257 qiymati 1 ga aylanadi va hokazo. Dastur panic qilmaydi, lekin o'zgaruvchida siz kutmagan qiymat bo'lib qoladi. Butun sonlar overflowidagi bu aylanishga tayanish xato hisoblanadi.
>
> Overflow ehtimolini ochiq qayta ishlash uchun standart kutubxona primitiv son turlari uchun taqdim etgan quyidagi metodlar oilalaridan foydalanish mumkin:
>
> - `wrapping_add` kabi `wrapping_*` metodlari hamma kompilyatsiya rejimlarida aylantirishni bajaradi.
> - `checked_*` metodlari overflow bo'lsa, `None` qiymatini qaytaradi.
> - `overflowing_*` metodlari qiymatni va overflow bo'lgan-bo'lmaganini bildiruvchi mantiqiy qiymatni qaytaradi.
> - `saturating_*` metodlari qiymatni turning eng kichik yoki eng katta qiymatida to'xtatadi.

### Suzuvchi nuqtali son turlari

Rustda *suzuvchi nuqtali sonlar* (floating-point numbers), ya'ni o'nli kasr nuqtasi bor sonlar uchun ham ikkita primitiv tur bor. Bular `f32` va `f64`, o'lchamlari mos ravishda 32 bit va 64 bit. Standart tur `f64`, chunki zamonaviy protsessorlarda u taxminan `f32` bilan bir xil tezlikda ishlaydi, lekin aniqligi yuqoriroq. Hamma suzuvchi nuqtali turlar ishorali.

Suzuvchi nuqtali sonlarni amalda ko'rsatadigan misol:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x = 2.0; // f64

    let y: f32 = 3.0; // f32
}
```

Suzuvchi nuqtali sonlar IEEE-754 standarti bo'yicha ifodalanadi.

### Sonlar ustida amallar

Rust hamma son turlari uchun kutilgan asosiy matematik amallarni qo'llab-quvvatlaydi: qo'shish, ayirish, ko'paytirish, bo'lish va qoldiq. Butun sonlarni bo'lishda natija nolga qarab eng yaqin butun songacha kesiladi. Quyidagi kod har bir sonli amalni `let` statementida qanday ishlatishni ko'rsatadi:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    // addition
    let sum = 5 + 10;

    // subtraction
    let difference = 95.5 - 4.3;

    // multiplication
    let product = 4 * 30;

    // division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // Results in -1

    // remainder
    let remainder = 43 % 5;
}
```

Bu statementlardagi har bir ifoda matematik operatordan foydalanadi va bitta qiymatga hisoblanadi, bu qiymat keyin o'zgaruvchiga bog'lanadi. [B ilovada][appendix_b] Rust taqdim etadigan hamma operatorlar ro'yxati bor.

### Mantiqiy (Boolean) tur

Aksariyat boshqa dasturlash tillaridagi kabi, Rustda ham mantiqiy turning ikkita mumkin bo'lgan qiymati bor: `true` (rost) va `false` (yolg'on). Mantiqiy qiymatlarning o'lchami bir bayt. Rustda mantiqiy tur `bool` deb yoziladi. Masalan:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let t = true;

    let f: bool = false; // with explicit type annotation
}
```

Mantiqiy qiymatlar asosan `if` ifodasi kabi shartlarda ishlatiladi. Rustda `if` ifodalari qanday ishlashini [“Boshqaruv oqimi”][control-flow] bo'limida ko'rib chiqamiz.

### Belgi turi

Rustning `char` turi tilning eng sodda harfli turi. `char` qiymatlarini e'lon qilishga misollar:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let c = 'z';
    let z: char = 'ℤ'; // with explicit type annotation
    let heart_eyed_cat = '😻';
}
```

E'tibor bering, `char` literallari bittalik qo'shtirnoq bilan yoziladi, string literallari esa ikkitalik qo'shtirnoq bilan. Rustning `char` turi 4 bayt o'lchamda bo'lib, Unicode skalyar qiymatini ifodalaydi, ya'ni u oddiy ASCIIdan ancha ko'p narsani ifodalay oladi. Urg'uli harflar, xitoy, yapon va koreys belgilari, emojilar va kengligi nolga teng bo'sh joylar ham Rustda yaroqli `char` qiymatlari. Unicode skalyar qiymatlari `U+0000` dan `U+D7FF` gacha va `U+E000` dan `U+10FFFF` gacha bo'lgan oraliqlarda (chegaralar ham kiradi). Ammo “belgi” aslida Unicodeda alohida tushuncha emas, shuning uchun “belgi” haqidagi odamiy tasavvuringiz Rustdagi `char` bilan mos kelmasligi mumkin. Bu mavzuni 8-bobning [“UTF-8 kodlangan matnni stringlarda saqlash”][strings] bo'limida batafsil muhokama qilamiz.

## Tarkibli turlar

*Tarkibli turlar* (compound types) bir nechta qiymatni bitta turga birlashtira oladi. Rustda ikkita primitiv tarkibli tur bor: tuplelar va massivlar.

<a id="the-tuple-type"></a>

### Tuple turi

*Tuple* har xil turdagi bir nechta qiymatni bitta tarkibli turga birlashtirishning umumiy usuli. Tuplelarning uzunligi o'zgarmas: e'lon qilingandan keyin ularni kattalashtirib yoki kichraytirib bo'lmaydi.

Tuple yaratish uchun qavslar ichiga vergul bilan ajratilgan qiymatlar ro'yxatini yozamiz. Tupledagi har bir o'rinning o'z turi bor va tupledagi turli qiymatlarning turi bir xil bo'lishi shart emas. Bu misolda ixtiyoriy tur annotatsiyalarini qo'shdik:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);
}
```

`tup` o'zgaruvchisi butun tuplega bog'lanadi, chunki tuple bitta tarkibli element hisoblanadi. Tupledan alohida qiymatlarni olish uchun pattern matching yordamida tuple qiymatini qismlarga ajratish (destructure qilish) mumkin, mana bunday:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let tup = (500, 6.4, 1);

    let (x, y, z) = tup;

    println!("The value of y is: {y}");
}
```

Bu dastur avval tuple yaratadi va uni `tup` o'zgaruvchisiga bog'laydi. Keyin `let` bilan pattern ishlatib, `tup` ni oladi va uni uchta alohida `x`, `y` va `z` o'zgaruvchisiga aylantiradi. Bu *destructuring* deb ataladi, chunki u bitta tupleni uch qismga ajratadi. Oxirida dastur `y` ning qiymatini, ya'ni `6.4` ni chiqaradi.

Tuple elementiga nuqta (`.`) va undan keyin kerakli qiymatning indeksini yozib, to'g'ridan-to'g'ri ham murojaat qilish mumkin. Masalan:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x: (i32, f64, u8) = (500, 6.4, 1);

    let five_hundred = x.0;

    let six_point_four = x.1;

    let one = x.2;
}
```

Bu dastur `x` tupleni yaratadi, keyin tuplening har bir elementiga mos indeksi orqali murojaat qiladi. Aksariyat dasturlash tillaridagi kabi, tupledagi birinchi indeks 0.

Ichida hech qanday qiymat yo'q tuplening maxsus nomi bor: *unit*. Bu qiymat ham, unga mos tur ham `()` deb yoziladi va bo'sh qiymatni yoki bo'sh qaytarish turini ifodalaydi. Ifodalar boshqa hech qanday qiymat qaytarmasa, o'z-o'zidan unit qiymatini qaytaradi.

### Massiv turi

Bir nechta qiymatdan iborat to'plam hosil qilishning yana bir usuli *massiv* (array). Tupledan farqli ravishda, massivning hamma elementlari bir xil turda bo'lishi kerak. Ba'zi boshqa tillardagi massivlardan farqli ravishda, Rustda massivlarning uzunligi o'zgarmas.

Massivdagi qiymatlarni kvadrat qavslar ichida, vergul bilan ajratib yozamiz:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let a = [1, 2, 3, 4, 5];
}
```

Massivlar ma'lumotingiz heapda emas, shu paytgacha ko'rgan boshqa turlar kabi stackda joylashishini xohlaganda (stack va heapni [4-bobda][stack-and-heap] batafsilroq muhokama qilamiz) yoki elementlar soni har doim bir xil bo'lishini ta'minlamoqchi bo'lganda foydali. Lekin massiv vector turi kabi moslashuvchan emas. Vector standart kutubxona taqdim etadigan o'xshash to'plam turi bo'lib, uning ichidagi narsalar heapda turgani uchun u kattalashishi yoki kichrayishi *mumkin*. Massiv yoki vectordan qaysi birini ishlatishni bilmasangiz, katta ehtimol bilan vector ishlatishingiz kerak. [8-bob][vectors] vectorlarni batafsilroq muhokama qiladi.

Biroq elementlar soni o'zgarmasligini bilsangiz, massivlar foydaliroq. Masalan, dasturda oy nomlarini ishlatayotgan bo'lsangiz, ehtimol, vector emas, massiv ishlatasiz, chunki unda har doim 12 ta element bo'lishini bilasiz:

```rust
let months = ["January", "February", "March", "April", "May", "June", "July",
              "August", "September", "October", "November", "December"];
```

Massiv turi kvadrat qavslar ichida har bir elementning turi, nuqtali vergul va keyin massivdagi elementlar soni bilan yoziladi, mana bunday:

```rust
let a: [i32; 5] = [1, 2, 3, 4, 5];
```

Bu yerda `i32` har bir elementning turi. Nuqtali verguldan keyingi `5` soni massivda beshta element borligini bildiradi.

Massivni hamma elementi bir xil qiymatga ega bo'ladigan qilib ham yaratish mumkin. Buning uchun kvadrat qavslar ichida boshlang'ich qiymatni, keyin nuqtali vergulni va massiv uzunligini yozing, mana bunday:

```rust
let a = [3; 5];
```

`a` nomli massivda `5` ta element bo'ladi va ularning hammasi boshida `3` qiymatiga ega bo'ladi. Bu `let a = [3, 3, 3, 3, 3];` deb yozish bilan bir xil, lekin qisqaroq.

### Massiv elementiga murojaat qilish

Massiv stackda joylashishi mumkin bo'lgan, o'lchami ma'lum va o'zgarmas yaxlit xotira bo'lagi. Massiv elementlariga indeks orqali murojaat qilish mumkin, mana bunday:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let a = [1, 2, 3, 4, 5];

    let first = a[0];
    let second = a[1];
}
```

Bu misolda `first` nomli o'zgaruvchi `1` qiymatini oladi, chunki massivning `[0]` indeksida shu qiymat turibdi. `second` nomli o'zgaruvchi massivning `[1]` indeksidan `2` qiymatini oladi.

### Massiv elementiga noto'g'ri murojaat qilish

Massiv oxiridan tashqaridagi elementga murojaat qilsangiz nima bo'lishini ko'ramiz. 2-bobdagi son topish o'yiniga o'xshab, foydalanuvchidan massiv indeksini oladigan mana bu kodni ishga tushirdingiz deylik:

**Fayl nomi: src/main.rs**

<img src="img/ferris/panics.svg" width="50" alt="Ferris"> *Bu kod panic qiladi!*

```rust
use std::io;

fn main() {
    let a = [1, 2, 3, 4, 5];

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index];

    println!("The value of the element at index {index} is: {element}");
}
```

Bu kod muvaffaqiyatli kompilyatsiya bo'ladi. Kodni `cargo run` bilan ishga tushirib, `0`, `1`, `2`, `3` yoki `4` ni kiritsangiz, dastur massivdagi shu indeksda turgan qiymatni chiqaradi. Buning o'rniga massiv oxiridan tashqaridagi sonni, masalan, `10` ni kiritsangiz, quyidagiga o'xshash natijani ko'rasiz:

```console
thread 'main' panicked at src/main.rs:19:19:
index out of bounds: the len is 5 but the index is 10
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Dastur indeks bilan murojaat qilishda noto'g'ri qiymat ishlatilgan joyda ishlash vaqtidagi xatoga (runtime error) duch keldi. U xato xabari bilan tugadi va oxirgi `println!` statementini bajarmadi. Indeks orqali elementga murojaat qilmoqchi bo'lganingizda, Rust siz ko'rsatgan indeks massiv uzunligidan kichik ekanini tekshiradi. Indeks uzunlikdan katta yoki unga teng bo'lsa, Rust panic qiladi. Bu tekshiruv ishlash vaqtida bajarilishi kerak, ayniqsa bu holatda, chunki keyinchalik kodni ishga tushirganda foydalanuvchi qanday qiymat kiritishini kompilyator bila olmaydi.

Bu Rustning xotira xavfsizligi tamoyillari amalda ishlashiga misol. Ko'plab past darajadagi tillarda bunday tekshiruv qilinmaydi va noto'g'ri indeks bersangiz, yaroqsiz xotiraga murojaat qilinishi mumkin. Rust xotiraga murojaat qilishga ruxsat berib, ishni davom ettirish o'rniga darhol to'xtab, sizni bunday xatodan himoya qiladi. 9-bob Rustda xatolar bilan ishlashni va panic ham qilmaydigan, yaroqsiz xotiraga murojaat ham qilmaydigan, o'qish oson va xavfsiz kodni qanday yozishni batafsilroq muhokama qiladi.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.md#comparing-the-guess-to-the-secret-number
[twos-complement]: https://en.wikipedia.org/wiki/Two%27s_complement
[control-flow]: ch03-05-control-flow.md#control-flow
[strings]: ch08-02-strings.md#storing-utf-8-encoded-text-with-strings
[stack-and-heap]: ch04-01-what-is-ownership.md#the-stack-and-the-heap
[vectors]: ch08-01-vectors.md
[unrecoverable-errors-with-panic]: ch09-01-unrecoverable-errors-with-panic.md
[appendix_b]: appendix-02-operators.md

---

[← 3.1. O'zgaruvchilar va o'zgaruvchanlik](ch03-01-variables-and-mutability.md) | [Mundarija](README.md) | [3.3. Funksiyalar →](ch03-03-how-functions-work.md)
