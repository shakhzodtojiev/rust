# 19.1. Pattern ishlatish mumkin bo'lgan barcha joylar

Patternlar Rustda bir qancha joyda uchraydi va siz ulardan o'zingiz sezmagan holda ko'p foydalanib keldingiz! Bu bo'limda patternlar yaroqli bo'lgan hamma joylar muhokama qilinadi.

## `match` tarmoqlari

6-bobda muhokama qilinganidek, patternlardan `match` ifodalarining tarmoqlarida foydalanamiz. Rasman `match` ifodasi `match` kalit so'zi, solishtiriladigan qiymat va bitta yoki bir nechta tarmoqdan iborat; har bir tarmoqda pattern va qiymat shu patternga mos kelganda ishga tushiriladigan ifoda bo'ladi, mana bunday:

<pre><code>match <em>VALUE</em> {
    <em>PATTERN</em> => <em>EXPRESSION</em>,
    <em>PATTERN</em> => <em>EXPRESSION</em>,
    <em>PATTERN</em> => <em>EXPRESSION</em>,
}</code></pre>

Masalan, 6-5-listingda `x` o'zgaruvchisidagi `Option<i32>` qiymatini tekshiradigan `match` ifodasi mana bunday:

```rust,ignore
match x {
    None => None,
    Some(i) => Some(i + 1),
}
```

Bu `match` ifodasidagi patternlar har bir strelkaning chap tomonidagi `None` va `Some(i)`.

`match` ifodalariga qo'yiladigan bitta talab: ular to'liq qamrovli bo'lishi kerak, ya'ni `match` ifodasidagi qiymatning hamma imkoniyatlari hisobga olinishi shart. Har bir imkoniyatni qamrab olishning bir usuli oxirgi tarmoqqa qolgan hamma holatlarni oladigan (catch-all) pattern yozish: masalan, istalgan qiymatga mos keladigan o'zgaruvchi nomi hech qachon mos kelmay qolmaydi va shuning uchun qolgan har bir holatni qamrab oladi.

Maxsus `_` patterni istalgan narsaga mos keladi, lekin hech qachon o'zgaruvchiga bog'lanmaydi, shuning uchun u ko'pincha oxirgi match tarmog'ida ishlatiladi. Masalan, `_` patterni ko'rsatilmagan har qanday qiymatni e'tiborsiz qoldirmoqchi bo'lganingizda foydali bo'lishi mumkin. `_` patternini bu bobda keyinroq [“Patternda qiymatlarni e'tiborsiz qoldirish”][ignoring-values-in-a-pattern] bo'limida batafsilroq ko'rib chiqamiz.

## `let` statementlari

Bu bobgacha patternlardan faqat `match` va `if let` bilan foydalanishni ochiq muhokama qilgan edik, lekin aslida patternlardan boshqa joylarda, jumladan `let` statementlarida ham foydalanganmiz. Masalan, `let` bilan o'zgaruvchiga oddiy qiymat berishni ko'rib chiqing:

```rust
let x = 5;
```

Bunday `let` statementidan har safar foydalanganingizda, buni sezmagan bo'lsangiz ham, patternlardan foydalangansiz! Rasmanroq aytganda, `let` statementi mana bunday ko'rinadi:

<pre>
<code>let <em>PATTERN</em> = <em>EXPRESSION</em>;</code>
</pre>

PATTERN o'rnida o'zgaruvchi nomi bor `let x = 5;` kabi statementlarda o'zgaruvchi nomi patternning juda sodda shakli, xolos. Rust ifodani pattern bilan taqqoslaydi va topgan nomlariga qiymat beradi. Shunday qilib, `let x = 5;` misolida `x` “bu yerga mos kelgan narsani `x` o'zgaruvchisiga bog'la” degan ma'nodagi pattern. `x` nomi butun pattern bo'lgani uchun, bu pattern amalda “qiymat qanday bo'lishidan qat'i nazar, hamma narsani `x` o'zgaruvchisiga bog'la” degan ma'noni bildiradi.

`let` ning pattern matching tomonini aniqroq ko'rish uchun 19-1-listingni ko'rib chiqing, unda tupleni destructure qilish uchun `let` bilan patterndan foydalanilgan.

```rust
    let (x, y, z) = (1, 2, 3);
```

*19-1-listing: Tupleni destructure qilib, birdaniga uchta o'zgaruvchi yaratish uchun patterndan foydalanish*

Bu yerda tupleni patternga solishtiramiz. Rust `(1, 2, 3)` qiymatini `(x, y, z)` patterni bilan taqqoslaydi va qiymat patternga mos kelishini, ya'ni ikkalasida ham elementlar soni bir xilligini ko'radi, shuning uchun Rust `1` ni `x` ga, `2` ni `y` ga va `3` ni `z` ga bog'laydi. Bu tuple patternini ichiga uchta alohida o'zgaruvchi patterni joylangan deb tasavvur qilishingiz mumkin.

Patterndagi elementlar soni tupledagi elementlar soniga mos kelmasa, umumiy tur mos kelmaydi va kompilyator xatosini olamiz. Masalan, 19-2-listingda uchta elementli tupleni ikkita o'zgaruvchiga destructure qilishga urinish ko'rsatilgan, bu ishlamaydi.

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let (x, y) = (1, 2, 3);
```

*19-2-listing: O'zgaruvchilari tupledagi elementlar soniga mos kelmaydigan noto'g'ri tuzilgan pattern*

Bu kodni kompilyatsiya qilishga urinsak, mana bu tur xatosini olamiz:

```console
$ cargo run
   Compiling patterns v0.1.0 (file:///projects/patterns)
error[E0308]: mismatched types
 --> src/main.rs:2:9
  |
2 |     let (x, y) = (1, 2, 3);
  |         ^^^^^^   --------- this expression has type `({integer}, {integer}, {integer})`
  |         |
  |         expected a tuple with 3 elements, found one with 2 elements
  |
  = note: expected tuple `({integer}, {integer}, {integer})`
             found tuple `(_, _)`

For more information about this error, try `rustc --explain E0308`.
error: could not compile `patterns` (bin "patterns") due to 1 previous error
```

Xatoni tuzatish uchun, [“Patternda qiymatlarni e'tiborsiz qoldirish”][ignoring-values-in-a-pattern] bo'limida ko'radiganingizdek, `_` yoki `..` yordamida tupledagi bitta yoki bir nechta qiymatni e'tiborsiz qoldirishimiz mumkin. Muammo patternda o'zgaruvchilar juda ko'pligida bo'lsa, turlar mos kelishi uchun o'zgaruvchilarni ularning soni tupledagi elementlar soniga teng bo'lguncha olib tashlash kerak.

## Shartli `if let` ifodalari

6-bobda `if let` ifodalaridan asosan faqat bitta holatni tekshiradigan `match` ning ekvivalentini qisqaroq yozish usuli sifatida foydalanishni muhokama qildik. Xohlasangiz, `if let` ga mos `else` ham qo'shish mumkin, undagi kod `if let` dagi pattern mos kelmaganda ishlaydi.

19-3-listing `if let`, `else if` va `else if let` ifodalarini aralashtirib ishlatish ham mumkinligini ko'rsatadi. Bu bizga patternlar bilan taqqoslash uchun faqat bitta qiymatni ko'rsata oladigan `match` ifodasidan ko'ra ko'proq moslashuvchanlik beradi. Bundan tashqari, Rust ketma-ket `if let`, `else if` va `else if let` tarmoqlaridagi shartlar bir-biriga bog'liq bo'lishini talab qilmaydi.

19-3-listingdagi kod bir nechta shartni ketma-ket tekshirib, foningiz qanday rangda bo'lishini aniqlaydi. Bu misol uchun qiymatlari kodning o'ziga yozib qo'yilgan o'zgaruvchilar yaratdik, haqiqiy dastur ularni foydalanuvchi kiritgan ma'lumotdan olishi mumkin.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let favorite_color: Option<&str> = None;
    let is_tuesday = false;
    let age: Result<u8, _> = "34".parse();

    if let Some(color) = favorite_color {
        println!("Using your favorite color, {color}, as the background");
    } else if is_tuesday {
        println!("Tuesday is green day!");
    } else if let Ok(age) = age {
        if age > 30 {
            println!("Using purple as the background color");
        } else {
            println!("Using orange as the background color");
        }
    } else {
        println!("Using blue as the background color");
    }
}
```

*19-3-listing: `if let`, `else if`, `else if let` va `else` ni aralashtirish*

Foydalanuvchi sevimli rangini ko'rsatsa, shu rang fon sifatida ishlatiladi. Sevimli rang ko'rsatilmagan bo'lsa va bugun seshanba bo'lsa, fon rangi yashil bo'ladi. Aks holda, foydalanuvchi yoshini string sifatida ko'rsatsa va biz uni songa muvaffaqiyatli parse qila olsak, rang sonning qiymatiga qarab binafsha yoki to'q sariq bo'ladi. Bu shartlarning hech biri bajarilmasa, fon rangi ko'k bo'ladi.

Bunday shartli tuzilma murakkab talablarni qo'llab-quvvatlash imkonini beradi. Bu yerda kodning o'ziga yozib qo'yilgan qiymatlar bilan bu misol `Using purple as the background color` ni chiqaradi.

`if let` ham `match` tarmoqlari kabi mavjud o'zgaruvchilarni shadow qiladigan yangi o'zgaruvchilar kiritishi mumkinligini ko'rasiz: `if let Ok(age) = age` qatori `Ok` varianti ichidagi qiymat bor yangi `age` o'zgaruvchisini kiritib, mavjud `age` o'zgaruvchisini shadow qiladi. Demak, `if age > 30` shartini shu blok ichiga joylashimiz kerak: bu ikki shartni `if let Ok(age) = age && age > 30` qilib birlashtira olmaymiz. 30 bilan taqqoslamoqchi bo'lgan yangi `age` yangi scope jingalak qavs bilan boshlanmaguncha yaroqli bo'lmaydi.

`if let` ifodalaridan foydalanishning kamchiligi shuki, kompilyator to'liq qamrovlilikni tekshirmaydi, `match` ifodalarida esa tekshiradi. Oxirgi `else` blokini tushirib qoldirib, ba'zi holatlarni hisobga olmasak, kompilyator bizni bo'lishi mumkin bo'lgan mantiqiy bug haqida ogohlantirmasdi.

## Shartli `while let` sikllari

Tuzilishi `if let` ga o'xshash bo'lgan `while let` shartli siklida `while` sikli pattern mos kelib turgan vaqt davomida ishlaydi. 19-4-listingda threadlar orasida yuborilgan xabarlarni kutadigan `while let` siklini ko'rsatamiz, lekin bu holda u `Option` emas, `Result` ni tekshiradi.

```rust
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for val in [1, 2, 3] {
            tx.send(val).unwrap();
        }
    });

    while let Ok(value) = rx.recv() {
        println!("{value}");
    }
```

*19-4-listing: `rx.recv()` metodi `Ok` qaytarib turgan vaqt davomida qiymatlarni chiqarish uchun `while let` siklidan foydalanish*

Bu misol `1`, `2` va keyin `3` ni chiqaradi. `recv` metodi kanalning qabul qiluvchi tomonidan birinchi xabarni oladi va `Ok(value)` qaytaradi. 16-bobda `recv` ni birinchi marta ko'rganimizda xatoni to'g'ridan-to'g'ri unwrap qilgan edik yoki u bilan `for` sikli yordamida iterator sifatida ishlagan edik. Lekin 19-4-listing ko'rsatganidek, `while let` dan ham foydalana olamiz, chunki yuboruvchi mavjud bo'lsa, xabar kelgan har safar `recv` metodi `Ok` qaytaradi va yuboruvchi tomon uzilgach, `Err` hosil qiladi.

## `for` sikllari

`for` siklida `for` kalit so'zidan keyin darhol keladigan qiymat pattern. Masalan, `for x in y` da `x` pattern. 19-5-listingda `for` siklida tupleni destructure qilish, ya'ni qismlarga ajratish uchun `for` sikli bilan patterndan qanday foydalanish ko'rsatilgan.

```rust
    let v = vec!['a', 'b', 'c'];

    for (index, value) in v.iter().enumerate() {
        println!("{value} is at index {index}");
    }
```

*19-5-listing: Tupleni destructure qilish uchun `for` siklida patterndan foydalanish*

19-5-listingdagi kod mana buni chiqaradi:

```console
$ cargo run
   Compiling patterns v0.1.0 (file:///projects/patterns)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.52s
     Running `target/debug/patterns`
a is at index 0
b is at index 1
c is at index 2
```

Iteratorni `enumerate` metodi yordamida qiymat va shu qiymatning indeksini tuplega joylab beradigan qilib moslashtiramiz. Birinchi hosil qilingan qiymat `(0, 'a')` tuplei. Bu qiymat `(index, value)` patterniga solishtirilganda, index `0`, value esa `'a'` bo'ladi va natijaning birinchi qatori chiqariladi.

## Funksiya parametrlari

Funksiya parametrlari ham pattern bo'lishi mumkin. 19-6-listingdagi kod `i32` turidagi `x` nomli bitta parametr oladigan `foo` nomli funksiyani e'lon qiladi, u endi sizga tanish bo'lishi kerak.

```rust
fn foo(x: i32) {
    // kod shu yerda bo'ladi
}
```

*19-6-listing: Parametrlarida patternlardan foydalanadigan funksiya signaturasi*

`x` qismi pattern! `let` bilan qilganimizdek, funksiya argumentlaridagi tupleni ham patternga moslashimiz mumkin. 19-7-listingda tupleni funksiyaga berayotganda undagi qiymatlar ajratiladi.

**Fayl nomi: src/main.rs**

```rust
fn print_coordinates(&(x, y): &(i32, i32)) {
    println!("Current location: ({x}, {y})");
}

fn main() {
    let point = (3, 5);
    print_coordinates(&point);
}
```

*19-7-listing: Tupleni destructure qiladigan parametrlari bor funksiya*

Bu kod `Current location: (3, 5)` ni chiqaradi. `&(3, 5)` qiymatlari `&(x, y)` patterniga mos keladi, shuning uchun `x` ning qiymati `3`, `y` ning qiymati esa `5`.

Patternlardan closure parametrlari ro'yxatida ham funksiya parametrlari ro'yxatidagi kabi foydalana olamiz, chunki 13-bobda muhokama qilinganidek, closurelar funksiyalarga o'xshaydi.

Shu paytgacha patternlardan foydalanishning bir nechta usulini ko'rdingiz, lekin patternlar hamma joyda bir xil ishlamaydi. Ba'zi joylarda patternlar irrefutable bo'lishi shart; boshqa hollarda ular refutable bo'lishi mumkin. Keyin shu ikki tushunchani muhokama qilamiz.

[ignoring-values-in-a-pattern]: ch19-03-pattern-syntax.md#ignoring-values-in-a-pattern

---

[← 19-bob. Patternlar va matching](ch19-00-patterns.md) | [Mundarija](README.md) | [19.2. Refutability: pattern mos kelmay qolishi mumkinmi →](ch19-02-refutability.md)
