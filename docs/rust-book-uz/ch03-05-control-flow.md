<a id="control-flow"></a>

# 3.5. Boshqaruv oqimi

Shart `true` bo'lsa, biror kodni bajarish va shart `true` bo'lib turgan paytda biror kodni takror bajarish aksariyat dasturlash tillarining asosiy g'ishtlari. Rust kodining bajarilish oqimini boshqarish imkonini beradigan eng keng tarqalgan konstruksiyalar `if` ifodalari va sikllar.

## `if` ifodalari

`if` ifodasi kodingizni shartlarga qarab tarmoqlash imkonini beradi. Siz shartni berasiz va shunday deysiz: “Agar bu shart bajarilsa, mana bu kod blokini bajar. Agar shart bajarilmasa, bu kod blokini bajarma”.

`if` ifodasini o'rganish uchun *projects* papkangizda *branches* nomli yangi loyiha yarating. *src/main.rs* fayliga quyidagini yozing:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let number = 3;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }
}
```

Hamma `if` ifodalari `if` kalit so'zi bilan boshlanadi, undan keyin shart keladi. Bu holda shart `number` o'zgaruvchisining qiymati 5 dan kichik yoki yo'qligini tekshiradi. Shart `true` bo'lsa bajariladigan kod blokini shartdan keyin darhol, jingalak qavslar ichiga joylaymiz. `if` ifodalaridagi shartlarga bog'liq kod bloklari, 2-bobning [“Taxminni maxfiy son bilan solishtirish”][comparing-the-guess-to-the-secret-number] bo'limida muhokama qilgan `match` ifodalaridagi tarmoqlar kabi, ba'zan *tarmoqlar* (arms) deb ataladi.

Ixtiyoriy ravishda `else` ifodasini ham qo'shish mumkin, bu yerda biz shunday qildik. U shart `false` bo'lganda bajariladigan muqobil kod blokini beradi. `else` ifodasini bermasangiz va shart `false` bo'lsa, dastur `if` blokini shunchaki o'tkazib yuborib, keyingi kodga o'tadi.

Bu kodni ishga tushirib ko'ring, quyidagi natijani ko'rishingiz kerak:

```console
$ cargo run
   Compiling branches v0.1.0 (file:///projects/branches)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
     Running `target/debug/branches`
condition was true
```

Nima bo'lishini ko'rish uchun `number` ning qiymatini shart `false` bo'ladigan qiymatga o'zgartirib ko'ramiz:

```rust,ignore
    let number = 7;
```

Dasturni qayta ishga tushiring va natijaga qarang:

```console
$ cargo run
   Compiling branches v0.1.0 (file:///projects/branches)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
     Running `target/debug/branches`
condition was false
```

Yana shuni aytish kerakki, bu koddagi shart `bool` bo'lishi *shart*. Shart `bool` bo'lmasa, xato olamiz. Masalan, quyidagi kodni ishga tushirib ko'ring:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let number = 3;

    if number {
        println!("number was three");
    }
}
```

Bu safar `if` sharti `3` qiymatiga hisoblanadi va Rust xato beradi:

```console
$ cargo run
   Compiling branches v0.1.0 (file:///projects/branches)
error[E0308]: mismatched types
 --> src/main.rs:4:8
  |
4 |     if number {
  |        ^^^^^^ expected `bool`, found integer

For more information about this error, try `rustc --explain E0308`.
error: could not compile `branches` (bin "branches") due to 1 previous error
```

Xato Rust `bool` kutganini, lekin butun son olganini bildiradi. Ruby va JavaScript kabi tillardan farqli ravishda, Rust mantiqiy bo'lmagan turlarni mantiqiy turga avtomatik aylantirishga urinmaydi. Siz aniq bo'lishingiz va `if` ga shart sifatida har doim mantiqiy qiymat berishingiz kerak. Masalan, `if` kod bloki faqat son `0` ga teng bo'lmaganda ishlashini xohlasak, `if` ifodasini quyidagicha o'zgartirishimiz mumkin:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let number = 3;

    if number != 0 {
        println!("number was something other than zero");
    }
}
```

Bu kodni ishga tushirsangiz, `number was something other than zero` chiqadi.

### Bir nechta shartni `else if` bilan tekshirish

`if` va `else` ni `else if` ifodasida birlashtirib, bir nechta shartdan foydalanish mumkin. Masalan:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let number = 6;

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }
}
```

Bu dastur to'rtta yo'ldan biri bo'ylab ketishi mumkin. Uni ishga tushirgach, quyidagi natijani ko'rishingiz kerak:

```console
$ cargo run
   Compiling branches v0.1.0 (file:///projects/branches)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
     Running `target/debug/branches`
number is divisible by 3
```

Bu dastur bajarilganda har bir `if` ifodasini navbat bilan tekshiradi va sharti `true` ga hisoblangan birinchi tanani bajaradi. E'tibor bering, 6 soni 2 ga bo'linsa ham, `number is divisible by 2` natijasini ko'rmaymiz, `else` blokidagi `number is not divisible by 4, 3, or 2` matnini ham ko'rmaymiz. Chunki Rust faqat birinchi `true` shartning blokini bajaradi va uni topgach, qolganlarini tekshirmaydi ham.

Juda ko'p `else if` ifodasi kodingizni chalkashtirib yuborishi mumkin, shuning uchun ular bittadan ko'p bo'lsa, kodni refaktoring qilganingiz ma'qul. 6-bob aynan shunday holatlar uchun Rustning `match` deb ataladigan kuchli tarmoqlanish konstruksiyasini tasvirlaydi.

### `let` statementida `if` dan foydalanish

`if` ifoda bo'lgani uchun, natijani o'zgaruvchiga berish maqsadida uni 3-2-listingdagidek `let` statementining o'ng tomonida ishlatishimiz mumkin.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };

    println!("The value of number is: {number}");
}
```

*3-2-listing: `if` ifodasining natijasini o'zgaruvchiga berish*

`number` o'zgaruvchisi `if` ifodasining natijasiga qarab biror qiymatga bog'lanadi. Nima bo'lishini ko'rish uchun bu kodni ishga tushiring:

```console
$ cargo run
   Compiling branches v0.1.0 (file:///projects/branches)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.30s
     Running `target/debug/branches`
The value of number is: 5
```

Eslang, kod bloklari ulardagi oxirgi ifodaga hisoblanadi, sonlarning o'zi ham ifoda. Bu holda butun `if` ifodasining qiymati qaysi kod bloki bajarilishiga bog'liq. Demak, `if` ning har bir tarmog'idan natija bo'lishi mumkin bo'lgan qiymatlar bir xil turda bo'lishi kerak. 3-2-listingda `if` tarmog'ining ham, `else` tarmog'ining ham natijasi `i32` butun sonlari edi. Turlar mos kelmasa, quyidagi misoldagidek xato olamiz:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let condition = true;

    let number = if condition { 5 } else { "six" };

    println!("The value of number is: {number}");
}
```

Bu kodni kompilyatsiya qilmoqchi bo'lsak, xato olamiz. `if` va `else` tarmoqlaridagi qiymat turlari bir-biriga mos kelmaydi va Rust dasturda muammo aynan qayerda ekanini ko'rsatadi:

```console
$ cargo run
   Compiling branches v0.1.0 (file:///projects/branches)
error[E0308]: `if` and `else` have incompatible types
 --> src/main.rs:4:44
  |
4 |     let number = if condition { 5 } else { "six" };
  |                                 -          ^^^^^ expected integer, found `&str`
  |                                 |
  |                                 expected because of this

For more information about this error, try `rustc --explain E0308`.
error: could not compile `branches` (bin "branches") due to 1 previous error
```

`if` blokidagi ifoda butun songa, `else` blokidagi ifoda esa stringga hisoblanadi. Bu ishlamaydi, chunki o'zgaruvchilar bitta turga ega bo'lishi kerak va Rust kompilyatsiya vaqtida `number` o'zgaruvchisi qaysi turda ekanini aniq bilishi shart. `number` ning turini bilish kompilyatorga `number` ishlatilgan hamma joyda bu tur yaroqli ekanini tekshirish imkonini beradi. `number` ning turi faqat ishlash vaqtida aniqlanganda, Rust buni qila olmasdi. Kompilyator har bir o'zgaruvchi uchun bir nechta taxminiy turni kuzatib borishi kerak bo'lsa, u murakkabroq bo'lardi va kod haqida kamroq kafolat berardi.

## Sikllar bilan takrorlash

Kod blokini bir martadan ko'p bajarish ko'pincha foydali. Buning uchun Rust bir nechta *sikl* (loop) taqdim etadi. Ular sikl tanasidagi kodni oxirigacha bajarib, keyin darhol boshidan boshlaydi. Sikllar bilan tajriba qilish uchun *loops* nomli yangi loyiha yaratamiz.

Rustda uch xil sikl bor: `loop`, `while` va `for`. Har birini sinab ko'ramiz.

### Kodni `loop` bilan takrorlash

`loop` kalit so'zi Rustga kod blokini abadiy yoki siz ochiq to'xtatishni aytmaguningizcha qayta-qayta bajarishni aytadi.

Misol uchun, *loops* papkangizdagi *src/main.rs* faylini quyidagicha o'zgartiring:

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    loop {
        println!("again!");
    }
}
```

Bu dasturni ishga tushirsak, uni qo'lda to'xtatmagunimizcha `again!` to'xtovsiz qayta-qayta chiqaverishini ko'ramiz. Aksariyat terminallar cheksiz siklda qolib ketgan dasturni to'xtatish uchun <kbd>ctrl</kbd>-<kbd>C</kbd> klaviatura birikmasini qo'llab-quvvatlaydi. Sinab ko'ring:

```console
$ cargo run
   Compiling loops v0.1.0 (file:///projects/loops)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running `target/debug/loops`
again!
again!
again!
again!
^Cagain!
```

`^C` belgisi <kbd>ctrl</kbd>-<kbd>C</kbd> ni bosgan joyingizni bildiradi.

To'xtatish signali kelganda kod siklning qayerida bo'lganiga qarab, `^C` dan keyin `again!` so'zi chiqishi ham, chiqmasligi ham mumkin.

Yaxshiyamki, Rust sikldan kod yordamida chiqish yo'lini ham beradi. Sikl ichiga `break` kalit so'zini qo'yib, dasturga siklni qachon to'xtatishni aytish mumkin. Eslang, buni son topish o'yinida, 2-bobning [“To'g'ri topilgandan keyin chiqish”][quitting-after-a-correct-guess] bo'limida, foydalanuvchi to'g'ri sonni topib yutganda dasturdan chiqish uchun qilgan edik.

Son topish o'yinida `continue` ni ham ishlatgandik. U siklda dasturga shu iteratsiyadagi qolgan kodni o'tkazib yuborib, keyingi iteratsiyaga o'tishni aytadi.

### Sikldan qiymat qaytarish

`loop` ning qo'llanishlaridan biri: thread o'z ishini tugatganini tekshirish kabi, muvaffaqiyatsiz bo'lishi mumkinligini bilgan amalingizni qayta urinib ko'rish. Bu amal natijasini sikldan kodingizning qolgan qismiga uzatish ham kerak bo'lishi mumkin. Buning uchun qaytarilishi kerak bo'lgan qiymatni siklni to'xtatadigan `break` ifodasidan keyin yozing. Shunda u qiymat sikldan qaytariladi va undan foydalana olasiz, mana bunday:

```rust
fn main() {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}");
}
```

Sikldan oldin `counter` nomli o'zgaruvchini e'lon qilib, unga boshlang'ich `0` qiymatini beramiz. Keyin sikldan qaytgan qiymatni saqlash uchun `result` nomli o'zgaruvchini e'lon qilamiz. Siklning har bir iteratsiyasida `counter` o'zgaruvchisiga `1` ni qo'shamiz va `counter` `10` ga teng yoki yo'qligini tekshiramiz. Teng bo'lganda, `counter * 2` qiymati bilan `break` kalit so'zidan foydalanamiz. Sikldan keyin `result` ga qiymat beradigan statementni nuqtali vergul bilan tugatamiz. Oxirida `result` dagi qiymatni chiqaramiz, bu holda u `20`.

Sikl ichidan `return` ham qilish mumkin. `break` faqat joriy sikldan chiqadi, `return` esa har doim joriy funksiyadan chiqadi.

### Sikl yorliqlari bilan aniqlik kiritish

Sikl ichida sikl bo'lsa, `break` va `continue` shu joydagi eng ichki siklga ta'sir qiladi. Siklga ixtiyoriy ravishda *sikl yorlig'i* (loop label) qo'yish mumkin. Keyin uni `break` yoki `continue` bilan birga ishlatib, bu kalit so'zlar eng ichki siklga emas, yorliqli siklga tegishli ekanini ko'rsatasiz. Sikl yorliqlari bittalik qo'shtirnoq bilan boshlanishi shart. Ikkita ichma-ich siklli misol:

```rust
fn main() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}
```

Tashqi siklning `'counting_up` yorlig'i bor va u 0 dan 2 gacha sanaydi. Yorliqsiz ichki sikl 10 dan 9 gacha teskari sanaydi. Yorliq ko'rsatilmagan birinchi `break` faqat ichki sikldan chiqadi. `break 'counting_up;` statementi esa tashqi sikldan chiqadi. Bu kod quyidagini chiqaradi:

```console
$ cargo run
   Compiling loops v0.1.0 (file:///projects/loops)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.58s
     Running `target/debug/loops`
count = 0
remaining = 10
remaining = 9
count = 1
remaining = 10
remaining = 9
count = 2
remaining = 10
End count = 2
```

### Shartli sikllarni while bilan soddalashtirish

Dastur ko'pincha sikl ichida shartni tekshirishi kerak bo'ladi. Shart `true` ekan, sikl ishlaydi. Shart `true` bo'lmay qolganda dastur `break` ni chaqiradi va siklni to'xtatadi. Bunday xatti-harakatni `loop`, `if`, `else` va `break` ni birga ishlatib amalga oshirish mumkin, xohlasangiz, hozir dasturda sinab ko'ring. Lekin bu holat shunchalik ko'p uchraydiki, Rustda buning uchun `while` sikli deb ataladigan tayyor til konstruksiyasi bor. 3-3-listingda `while` yordamida dasturni uch marta aylantirib, har safar teskari sanaymiz, sikldan keyin esa xabar chiqarib, tugatamiz.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let mut number = 3;

    while number != 0 {
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");
}
```

*3-3-listing: Shart `true` ga hisoblanar ekan, kodni bajarish uchun `while` siklidan foydalanish*

Bu konstruksiya `loop`, `if`, `else` va `break` ishlatilganda kerak bo'ladigan ko'p ichma-ichlikni yo'qotadi va tushunarliroq. Shart `true` ga hisoblanar ekan, kod ishlaydi, aks holda sikldan chiqadi.

<a id="looping-through-a-collection-with-for"></a>

### To'plamni `for` bilan aylanib chiqish

Massiv kabi to'plam elementlarini `while` konstruksiyasi bilan ham aylanib chiqish mumkin. Masalan, 3-4-listingdagi sikl `a` massividagi har bir elementni chiqaradi.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    while index < 5 {
        println!("the value is: {}", a[index]);

        index += 1;
    }
}
```

*3-4-listing: To'plamning har bir elementini `while` sikli bilan aylanib chiqish*

Bu yerda kod massiv elementlarini boshidan sanab chiqadi. U `0` indeksdan boshlaydi va massivdagi oxirgi indeksga yetguncha (ya'ni `index < 5` endi `true` bo'lmaguncha) aylanadi. Bu kodni ishga tushirsangiz, massivdagi har bir element chiqadi:

```console
$ cargo run
   Compiling loops v0.1.0 (file:///projects/loops)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/loops`
the value is: 10
the value is: 20
the value is: 30
the value is: 40
the value is: 50
```

Kutilganidek, terminalda massivning beshta qiymati ham chiqadi. `index` bir payt kelib `5` qiymatiga yetsa ham, sikl massivdan oltinchi qiymatni olishga urinishdan oldin to'xtaydi.

Biroq bu usulda xato qilish oson: indeks qiymati yoki tekshiruv sharti noto'g'ri bo'lsa, dastur panic qilishi mumkin. Masalan, `a` massivining ta'rifini to'rt elementli qilib o'zgartirsangiz-u, shartni `while index < 4` ga o'zgartirishni unutsangiz, kod panic qiladi. U sekin ham, chunki kompilyator siklning har bir iteratsiyasida indeks massiv chegaralari ichida ekanini tekshiradigan kodni ishlash vaqti uchun qo'shadi.

Ixchamroq muqobil sifatida `for` siklidan foydalanib, to'plamdagi har bir element uchun biror kodni bajarish mumkin. `for` sikli 3-5-listingdagi kodga o'xshaydi.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }
}
```

*3-5-listing: To'plamning har bir elementini `for` sikli bilan aylanib chiqish*

Bu kodni ishga tushirsak, 3-4-listingdagi bilan bir xil natijani ko'ramiz. Bundan ham muhimi, endi kodning xavfsizligini oshirdik va massiv oxiridan chiqib ketish yoki oxirigacha bormay, ba'zi elementlarni o'tkazib yuborish natijasida paydo bo'lishi mumkin bo'lgan buglar ehtimolini yo'qotdik. `for` sikllaridan hosil qilingan mashina kodi ham samaraliroq bo'lishi mumkin, chunki har bir iteratsiyada indeksni massiv uzunligi bilan solishtirish shart emas.

`for` siklidan foydalansangiz, massivdagi qiymatlar sonini o'zgartirganda 3-4-listingdagi usuldagi kabi boshqa kodni ham o'zgartirishni eslab yurishingiz kerak bo'lmaydi.

`for` sikllarining xavfsizligi va ixchamligi ularni Rustda eng ko'p ishlatiladigan sikl konstruksiyasiga aylantiradi. Hatto 3-3-listingda `while` sikli ishlatilgan teskari sanash misolidagi kabi biror kodni ma'lum marta bajarmoqchi bo'lgan vaziyatlarda ham aksariyat Rustaceanlar `for` siklidan foydalanadi. Buning uchun standart kutubxona taqdim etadigan `Range` dan foydalaniladi. U bir sondan boshlab, boshqa songacha (o'sha son kirmaydi) bo'lgan hamma sonlarni ketma-ket hosil qiladi.

Teskari sanash `for` sikli va hali gapirmagan yana bir metod, ya'ni oraliqni teskari aylantiradigan `rev` bilan quyidagicha ko'rinadi:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!");
}
```

Bu kod biroz chiroyliroq, shunday emasmi?

## Xulosa

Uddaladingiz! Bu ancha katta bob edi: siz o'zgaruvchilar, skalyar va tarkibli ma'lumot turlari, funksiyalar, izohlar, `if` ifodalari va sikllar haqida bilib oldingiz! Bu bobda muhokama qilingan tushunchalarni mashq qilish uchun quyidagilarni bajaradigan dasturlar yozib ko'ring:

- Haroratni Farengeyt va Selsiy orasida aylantirish.
- *n*-Fibonachchi sonini hosil qilish.
- “The Twelve Days of Christmas” Rojdestvo qo'shig'ining so'zlarini qo'shiqdagi takrorlanishdan foydalanib chiqarish.

Davom etishga tayyor bo'lganingizda, Rustning boshqa dasturlash tillarida odatda *uchramaydigan* tushunchasi haqida gaplashamiz: ownership.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.md#comparing-the-guess-to-the-secret-number
[quitting-after-a-correct-guess]: ch02-00-guessing-game-tutorial.md#quitting-after-a-correct-guess

---

[← 3.4. Izohlar](ch03-04-comments.md) | [Mundarija](README.md) | [4-bob. Ownershipni tushunish →](ch04-00-understanding-ownership.md)
