# 3.3. Funksiyalar

Funksiyalar Rust kodida juda ko'p uchraydi. Tildagi eng muhim funksiyalardan birini, ya'ni ko'plab dasturlarning kirish nuqtasi bo'lgan `main` funksiyasini allaqachon ko'rdingiz. Yangi funksiyalarni e'lon qilish imkonini beradigan `fn` kalit so'zini ham ko'rdingiz.

Rust kodida funksiya va o'zgaruvchi nomlari uchun *snake case* uslubi qabul qilingan. Unda hamma harflar kichik bo'ladi va so'zlar pastki chiziq bilan ajratiladi. Funksiya ta'rifiga misol bo'ladigan dastur:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    println!("Hello, world!");

    another_function();
}

fn another_function() {
    println!("Another function.");
}
```

Rustda funksiyani `fn` dan keyin funksiya nomi va qavslar juftligini yozib aniqlaymiz. Jingalak qavslar kompilyatorga funksiya tanasi qayerda boshlanib, qayerda tugashini bildiradi.

O'zimiz aniqlagan istalgan funksiyani nomidan keyin qavslar juftligini yozib chaqira olamiz. `another_function` dasturda aniqlangani uchun uni `main` funksiyasi ichidan chaqirish mumkin. E'tibor bering, `another_function` ni manba kodda `main` funksiyasidan *keyin* aniqladik, undan oldin aniqlasak ham bo'lardi. Funksiyalaringizni qayerda aniqlashingiz Rust uchun muhim emas, faqat ular chaqiruvchi ko'ra oladigan scopeda aniqlangan bo'lishi kerak.

Funksiyalarni yanada o'rganish uchun *functions* nomli yangi binary loyiha boshlaymiz. `another_function` misolini *src/main.rs* fayliga joylang va ishga tushiring. Quyidagi natijani ko'rishingiz kerak:

```console
$ cargo run
   Compiling functions v0.1.0 (file:///projects/functions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.28s
     Running `target/debug/functions`
Hello, world!
Another function.
```

Qatorlar `main` funksiyasida qanday tartibda turgan bo'lsa, shu tartibda bajariladi. Avval “Hello, world!” xabari chiqadi, keyin `another_function` chaqiriladi va uning xabari chiqadi.

## Parametrlar

Funksiyalarni *parametrli* qilib aniqlash mumkin. Parametrlar funksiya signaturasining qismi bo'lgan maxsus o'zgaruvchilar. Funksiyaning parametrlari bo'lsa, ular uchun unga aniq qiymatlar bera olasiz. Texnik jihatdan bu aniq qiymatlar *argumentlar* deb ataladi, lekin kundalik suhbatda odamlar *parametr* va *argument* so'zlarini funksiya ta'rifidagi o'zgaruvchilar uchun ham, funksiyani chaqirganda beriladigan aniq qiymatlar uchun ham bir-birining o'rnida ishlataveradi.

`another_function` ning bu versiyasida parametr qo'shamiz:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    another_function(5);
}

fn another_function(x: i32) {
    println!("The value of x is: {x}");
}
```

Bu dasturni ishga tushirib ko'ring, quyidagi natijani olishingiz kerak:

```console
$ cargo run
   Compiling functions v0.1.0 (file:///projects/functions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.21s
     Running `target/debug/functions`
The value of x is: 5
```

`another_function` e'lonida `x` nomli bitta parametr bor. `x` ning turi `i32` deb ko'rsatilgan. `another_function` ga `5` ni berganimizda, `println!` makrosi `5` ni format stringida `x` turgan jingalak qavslar juftligi o'rniga qo'yadi.

Funksiya signaturalarida har bir parametrning turini e'lon qilish *shart*. Bu Rust dizaynida ataylab qabul qilingan qaror: funksiya ta'riflarida tur annotatsiyalarini talab qilish tufayli kompilyatorga qaysi turni nazarda tutganingizni bilish uchun kodning boshqa joylarida annotatsiya deyarli kerak bo'lmaydi. Funksiya qanday turlarni kutishini bilsa, kompilyator foydaliroq xato xabarlarini ham bera oladi.

Bir nechta parametr aniqlaganda parametr e'lonlarini vergul bilan ajrating, mana bunday:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    print_labeled_measurement(5, 'h');
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}
```

Bu misol ikki parametrli `print_labeled_measurement` nomli funksiya yaratadi. Birinchi parametr `value` deb nomlangan va turi `i32`. Ikkinchisi `unit_label` deb nomlangan va turi `char`. Keyin funksiya `value` ni ham, `unit_label` ni ham o'z ichiga olgan matnni chiqaradi.

Bu kodni ishga tushirib ko'ramiz. *functions* loyihangizdagi *src/main.rs* faylida turgan dasturni yuqoridagi misolga almashtiring va uni `cargo run` bilan ishga tushiring:

```console
$ cargo run
   Compiling functions v0.1.0 (file:///projects/functions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
     Running `target/debug/functions`
The measurement is: 5h
```

Funksiyani `value` uchun `5` va `unit_label` uchun `'h'` qiymati bilan chaqirganimiz sababli, dastur natijasida shu qiymatlar bor.

## Statementlar va ifodalar

Funksiya tanasi bir qator statementlardan iborat bo'lib, oxirida ixtiyoriy ravishda ifoda (expression) bo'lishi mumkin. Shu paytgacha ko'rgan funksiyalarimiz oxirida ifoda yo'q edi, lekin statementning qismi bo'lgan ifodani ko'rgansiz. Rust ifodalarga asoslangan til bo'lgani uchun bu farqni tushunish muhim. Boshqa tillarda aynan bunday ajratish yo'q, shuning uchun statement va ifodalar nima ekanini va ularning farqi funksiya tanasiga qanday ta'sir qilishini ko'rib chiqamiz.

- *Statementlar* biror ishni bajaradigan va qiymat qaytarmaydigan ko'rsatmalar.
- *Ifodalar* hisoblanib, natijaviy qiymat beradi.

Bir nechta misolni ko'rib chiqamiz.

Aslida statement va ifodalardan allaqachon foydalanganmiz. `let` kalit so'zi bilan o'zgaruvchi yaratib, unga qiymat berish statement. 3-1-listingda `let y = 6;` statement.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let y = 6;
}
```

*3-1-listing: Bitta statement bor `main` funksiyasi e'loni*

Funksiya ta'riflari ham statement, yuqoridagi butun misolning o'zi bitta statement. (Lekin, tez orada ko'ramizki, funksiyani chaqirish statement emas.)

Statementlar qiymat qaytarmaydi. Shuning uchun `let` statementini boshqa o'zgaruvchiga qiymat qilib berib bo'lmaydi. Quyidagi kod shunday qilishga urinadi va siz xato olasiz:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let x = (let y = 6);
}
```

Bu dasturni ishga tushirsangiz, chiqadigan xato quyidagicha bo'ladi:

```console
$ cargo run
   Compiling functions v0.1.0 (file:///projects/functions)
error: expected expression, found `let` statement
 --> src/main.rs:2:14
  |
2 |     let x = (let y = 6);
  |              ^^^
  |
  = note: only supported directly in conditions of `if` and `while` expressions

warning: unnecessary parentheses around assigned value
 --> src/main.rs:2:13
  |
2 |     let x = (let y = 6);
  |             ^         ^
  |
  = note: `#[warn(unused_parens)]` (part of `#[warn(unused)]`) on by default
help: remove these parentheses
  |
2 -     let x = (let y = 6);
2 +     let x = let y = 6;
  |

warning: `functions` (bin "functions") generated 1 warning
error: could not compile `functions` (bin "functions") due to 1 previous error; 1 warning emitted
```

`let y = 6` statementi qiymat qaytarmaydi, shuning uchun `x` bog'lanadigan narsa yo'q. Bu C va Ruby kabi boshqa tillardagidan farq qiladi, ularda qiymat berish amali o'sha berilgan qiymatni qaytaradi. U tillarda `x = y = 6` deb yozib, `x` va `y` ning ikkalasida ham `6` qiymati bo'lishiga erishish mumkin, Rustda esa bunday emas.

Ifodalar qiymatga hisoblanadi va Rustda yozadigan kodingizning qolgan katta qismini tashkil qiladi. `5 + 6` kabi matematik amalni olaylik, u `11` qiymatiga hisoblanadigan ifoda. Ifodalar statementlarning qismi bo'lishi mumkin: 3-1-listingda `let y = 6;` statementidagi `6` `6` qiymatiga hisoblanadigan ifoda. Funksiyani chaqirish ifoda. Makroni chaqirish ifoda. Jingalak qavslar bilan yaratilgan yangi scope bloki ham ifoda, masalan:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };

    println!("The value of y is: {y}");
}
```

Mana bu ifoda:

```rust,ignore
{
    let x = 3;
    x + 1
}
```

bu holda `4` ga hisoblanadigan blok. Bu qiymat `let` statementining qismi sifatida `y` ga bog'lanadi. E'tibor bering, `x + 1` qatorining oxirida nuqtali vergul yo'q, bu shu paytgacha ko'rgan aksariyat qatorlardan farq qiladi. Ifodalar oxirida nuqtali vergul bo'lmaydi. Ifoda oxiriga nuqtali vergul qo'ysangiz, uni statementga aylantirasiz va u endi qiymat qaytarmaydi. Keyin funksiya qaytaradigan qiymatlar va ifodalarni o'rganayotganda buni yodda tuting.

## Qiymat qaytaradigan funksiyalar

Funksiyalar o'zlarini chaqirgan kodga qiymat qaytarishi mumkin. Qaytariladigan qiymatlarga nom bermaymiz, lekin ularning turini o'q (`->`) dan keyin e'lon qilishimiz shart. Rustda funksiyaning qaytaradigan qiymati funksiya tanasi blokidagi oxirgi ifodaning qiymati bilan bir narsa. `return` kalit so'zi va qiymatni ko'rsatib, funksiyadan ertaroq qaytish mumkin, lekin aksariyat funksiyalar oxirgi ifodani o'z-o'zidan qaytaradi. Qiymat qaytaradigan funksiyaga misol:

**Fayl nomi: src/main.rs**

```rust
fn five() -> i32 {
    5
}

fn main() {
    let x = five();

    println!("The value of x is: {x}");
}
```

`five` funksiyasida na funksiya chaqiruvi, na makro, na hatto `let` statementi bor, faqat `5` sonining o'zi turibdi. Bu Rustda mutlaqo to'g'ri funksiya. E'tibor bering, funksiyaning qaytarish turi ham `-> i32` deb ko'rsatilgan. Bu kodni ishga tushirib ko'ring, natija quyidagicha bo'lishi kerak:

```console
$ cargo run
   Compiling functions v0.1.0 (file:///projects/functions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.30s
     Running `target/debug/functions`
The value of x is: 5
```

`five` dagi `5` funksiyaning qaytaradigan qiymati, shuning uchun qaytarish turi `i32`. Buni batafsilroq ko'rib chiqamiz. Ikkita muhim jihat bor. Birinchidan, `let x = five();` qatori o'zgaruvchiga boshlang'ich qiymat berish uchun funksiya qaytargan qiymatdan foydalanayotganimizni ko'rsatadi. `five` funksiyasi `5` qaytargani uchun bu qator quyidagi bilan bir xil:

```rust
let x = 5;
```

Ikkinchidan, `five` funksiyasining parametrlari yo'q va u qaytariladigan qiymat turini belgilaydi, lekin funksiya tanasi nuqtali vergulsiz yolg'iz `5` dan iborat, chunki u qiymatini qaytarmoqchi bo'lgan ifodamiz.

Yana bir misolni ko'ramiz:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x = plus_one(5);

    println!("The value of x is: {x}");
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
```

Bu kodni ishga tushirsangiz, `The value of x is: 6` chiqadi. Lekin `x + 1` turgan qator oxiriga nuqtali vergul qo'yib, uni ifodadan statementga aylantirsak nima bo'ladi?

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let x = plus_one(5);

    println!("The value of x is: {x}");
}

fn plus_one(x: i32) -> i32 {
    x + 1;
}
```

Bu kodni kompilyatsiya qilish quyidagi xatoni beradi:

```console
$ cargo run
   Compiling functions v0.1.0 (file:///projects/functions)
error[E0308]: mismatched types
 --> src/main.rs:7:24
  |
7 | fn plus_one(x: i32) -> i32 {
  |    --------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
8 |     x + 1;
  |          - help: remove this semicolon to return this value

For more information about this error, try `rustc --explain E0308`.
error: could not compile `functions` (bin "functions") due to 1 previous error
```

Asosiy xato xabari `mismatched types` (turlar mos kelmaydi) bu koddagi muammoning mag'zini ochib beradi. `plus_one` funksiyasining ta'rifi u `i32` qaytarishini aytadi, lekin statementlar qiymatga hisoblanmaydi, bu esa `()` unit turi bilan ifodalanadi. Shuning uchun hech narsa qaytarilmaydi, bu funksiya ta'rifiga zid keladi va xatoga olib keladi. Bu natijada Rust muammoni tuzatishga yordam berishi mumkin bo'lgan xabarni ham beradi: u nuqtali vergulni olib tashlashni taklif qiladi, bu xatoni tuzatadi.

---

[← 3.2. Ma'lumot turlari](ch03-02-data-types.md) | [Mundarija](README.md) | [3.4. Izohlar →](ch03-04-comments.md)
