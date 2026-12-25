# 20.4. Funksiya va closurelarning ilg'or imkoniyatlari

Bu bo'limda funksiyalar va closurelarga oid ba'zi ilg'or imkoniyatlar, jumladan funksiya pointerlari va closure qaytarish ko'rib chiqiladi.

## Funksiya pointerlari

Closurelarni funksiyalarga qanday berish haqida gaplashdik; oddiy funksiyalarni ham funksiyalarga berishingiz mumkin! Bu usul yangi closure aniqlash o'rniga allaqachon aniqlangan funksiyani bermoqchi bo'lganingizda foydali. Funksiyalar `fn` turiga (kichik *f* bilan) avtomatik o'giriladi, uni `Fn` closure traiti bilan adashtirmang. `fn` turi *funksiya pointeri* deb ataladi. Funksiyalarni funksiya pointerlari bilan berish funksiyalardan boshqa funksiyalarga argument sifatida foydalanish imkonini beradi.

Parametr funksiya pointeri ekanini ko'rsatish sintaksisi closurelarnikiga o'xshaydi, bu 20-28-listingda ko'rsatilgan: unda parametriga 1 qo'shadigan `add_one` funksiyasini aniqladik. `do_twice` funksiyasi ikkita parametr oladi: `i32` parametrini olib, `i32` qaytaradigan istalgan funksiyaga funksiya pointeri va bitta `i32` qiymati. `do_twice` funksiyasi `f` funksiyasini unga `arg` qiymatini berib ikki marta chaqiradi, keyin ikkita funksiya chaqiruvining natijalarini qo'shadi. `main` funksiyasi `do_twice` ni `add_one` va `5` argumentlari bilan chaqiradi.

**Fayl nomi: src/main.rs**

```rust
fn add_one(x: i32) -> i32 {
    x + 1
}

fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

fn main() {
    let answer = do_twice(add_one, 5);

    println!("The answer is: {answer}");
}
```

*20-28-listing: Argument sifatida funksiya pointerini qabul qilish uchun `fn` turidan foydalanish*

Bu kod `The answer is: 12` ni chiqaradi. `do_twice` dagi `f` parametri `i32` turidagi bitta parametr oladigan va `i32` qaytaradigan `fn` ekanini ko'rsatamiz. Keyin `do_twice` tanasida `f` ni chaqira olamiz. `main` da `do_twice` ga birinchi argument sifatida `add_one` funksiya nomini bera olamiz.

Closurelardan farqli ravishda, `fn` trait emas, tur, shuning uchun trait bound sifatida `Fn` traitlaridan biri bor generic tur parametrini e'lon qilish o'rniga, parametr turi sifatida to'g'ridan-to'g'ri `fn` ni ko'rsatamiz.

Funksiya pointerlari uchta closure traitining hammasini (`Fn`, `FnMut` va `FnOnce`) implement qiladi, demak, closure kutadigan funksiyaga har doim argument sifatida funksiya pointerini bera olasiz. Funksiyalaringiz ham funksiyalarni, ham closurelarni qabul qila olishi uchun ularni generic tur va closure traitlaridan biri yordamida yozgan ma'qul.

Shunday bo'lsa ham, closurelarni emas, faqat `fn` ni qabul qilmoqchi bo'ladigan holatga bitta misol closurelari yo'q tashqi kod bilan ishlash: C funksiyalari argument sifatida funksiyalarni qabul qila oladi, lekin C tilida closurelar yo'q.

Shu joyning o'zida aniqlangan closuredan ham, nomlangan funksiyadan ham foydalanish mumkin bo'lgan holatga misol sifatida standart kutubxonadagi `Iterator` traiti taqdim etadigan `map` metodidan foydalanishni ko'ramiz. Sonlar vectorini stringlar vectoriga aylantirish uchun `map` metodida 20-29-listingdagi kabi closuredan foydalanishimiz mumkin.

```rust
    let list_of_numbers = vec![1, 2, 3];
    let list_of_strings: Vec<String> =
        list_of_numbers.iter().map(|i| i.to_string()).collect();
```

*20-29-listing: Sonlarni stringlarga aylantirish uchun `map` metodi bilan closuredan foydalanish*

Yoki closure o'rniga `map` ga argument sifatida funksiya nomini berishimiz mumkin. Bu qanday ko'rinishi 20-30-listingda ko'rsatilgan.

```rust
    let list_of_numbers = vec![1, 2, 3];
    let list_of_strings: Vec<String> =
        list_of_numbers.iter().map(ToString::to_string).collect();
```

*20-30-listing: Sonlarni stringlarga aylantirish uchun `map` metodi bilan `String::to_string` funksiyasidan foydalanish*

E'tibor bering, [“Traitlarning ilg'or imkoniyatlari”][advanced-traits] bo'limida gaplashgan to'liq aniqlangan sintaksisdan foydalanishimiz shart, chunki `to_string` nomli bir nechta funksiya mavjud.

Bu yerda `ToString` traitida aniqlangan `to_string` funksiyasidan foydalanyapmiz, standart kutubxona bu traitni `Display` ni implement qiladigan istalgan tur uchun implement qilgan.

6-bobning [“Enum qiymatlari”][enum-values] bo'limidan eslang, biz aniqlaydigan har bir enum variantining nomi initsializator funksiyaga ham aylanadi. Bu initsializator funksiyalardan closure traitlarini implement qiladigan funksiya pointerlari sifatida foydalana olamiz, demak, 20-31-listingda ko'rinib turganidek, initsializator funksiyalarni closure oladigan metodlarga argument sifatida bera olamiz.

```rust
    enum Status {
        Value(u32),
        Stop,
    }

    let list_of_statuses: Vec<Status> = (0u32..20).map(Status::Value).collect();
```

*20-31-listing: Sonlardan `Status` instancelarini yaratish uchun `map` metodi bilan enum initsializatoridan foydalanish*

Bu yerda `Status::Value` ning initsializator funksiyasidan foydalanib, `map` chaqirilgan oraliqdagi har bir `u32` qiymatidan `Status::Value` instancelarini yaratamiz. Ba'zi odamlar bu uslubni, ba'zilar esa closurelardan foydalanishni afzal ko'radi. Ular bir xil kodga kompilyatsiya bo'ladi, shuning uchun sizga tushunarliroq bo'lganidan foydalaning.

## Closure qaytarish

Closurelar traitlar bilan ifodalanadi, demak, closurelarni to'g'ridan-to'g'ri qaytara olmaysiz. Trait qaytarmoqchi bo'ladigan ko'p hollarda buning o'rniga funksiyaning qaytariladigan qiymati sifatida shu traitni implement qiladigan aniq turdan foydalanishingiz mumkin. Biroq closurelar bilan odatda bunday qila olmaysiz, chunki ularning qaytarsa bo'ladigan aniq turi yo'q; masalan, closure o'z scopeidan biror qiymatni ushlab olsa, qaytarish turi sifatida `fn` funksiya pointeridan foydalanishga ruxsat berilmaydi.

Buning o'rniga odatda 10-bobda o'rgangan `impl Trait` sintaksisidan foydalanasiz. `Fn`, `FnOnce` va `FnMut` yordamida istalgan funksiya turini qaytarishingiz mumkin. Masalan, 20-32-listingdagi kod bemalol kompilyatsiya bo'ladi.

```rust
fn returns_closure() -> impl Fn(i32) -> i32 {
    |x| x + 1
}
```

*20-32-listing: `impl Trait` sintaksisi yordamida funksiyadan closure qaytarish*

Biroq 13-bobning [“Closure turlarini aniqlash va annotatsiya qilish”][closure-types] bo'limida ta'kidlaganimizdek, har bir closurening o'z alohida turi ham bo'ladi. Signaturasi bir xil, lekin implementatsiyalari har xil bo'lgan bir nechta funksiya bilan ishlashingiz kerak bo'lsa, ular uchun trait objectdan foydalanishingiz kerak bo'ladi. 20-33-listingda ko'rsatilgandek kod yozsangiz, nima bo'lishini ko'ring.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let handlers = vec![returns_closure(), returns_initialized_closure(123)];
    for handler in handlers {
        let output = handler(5);
        println!("{output}");
    }
}

fn returns_closure() -> impl Fn(i32) -> i32 {
    |x| x + 1
}

fn returns_initialized_closure(init: i32) -> impl Fn(i32) -> i32 {
    move |x| x + init
}
```

*20-33-listing: `impl Fn` turlarini qaytaradigan funksiyalar aniqlagan closurelardan `Vec<T>` yaratish*

Bu yerda ikkalasi ham `impl Fn(i32) -> i32` qaytaradigan ikkita funksiyamiz bor: `returns_closure` va `returns_initialized_closure`. E'tibor bering, ular qaytaradigan closurelar bir xil traitni implement qilsa ham, har xil. Buni kompilyatsiya qilishga harakat qilsak, Rust bu ishlamasligini bildiradi:

```text
$ cargo build
   Compiling functions-example v0.1.0 (file:///projects/functions-example)
error[E0308]: mismatched types
  --> src/main.rs:2:44
   |
 2 |     let handlers = vec![returns_closure(), returns_initialized_closure(123)];
   |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected opaque type, found a different opaque type
...
 9 | fn returns_closure() -> impl Fn(i32) -> i32 {
   |                         ------------------- the expected opaque type
...
13 | fn returns_initialized_closure(init: i32) -> impl Fn(i32) -> i32 {
   |                                              ------------------- the found opaque type
   |
   = note: expected opaque type `impl Fn(i32) -> i32`
              found opaque type `impl Fn(i32) -> i32`
   = note: distinct uses of `impl Trait` result in different opaque types

For more information about this error, try `rustc --explain E0308`.
error: could not compile `functions-example` (bin "functions-example") due to 1 previous error
```

Xato xabari shuni aytadiki, `impl Trait` qaytargan har safar Rust noyob *opaque tur* yaratadi: bunday turda Rust biz uchun nima qurganining tafsilotlarini ko'ra olmaymiz, Rust hosil qiladigan turni o'zimiz yozish uchun taxmin ham qila olmaymiz. Shuning uchun bu funksiyalar bir xil traitni, ya'ni `Fn(i32) -> i32` ni implement qiladigan closurelar qaytarsa ham, Rust ularning har biri uchun hosil qiladigan opaque turlar har xil. (Bu 17-bobning [“`Pin` turi va `Unpin` traiti”][future-types] bo'limida ko'rganimizdek, Rust alohida async bloklar uchun, hatto ularning natija turi bir xil bo'lsa ham, har xil aniq turlar hosil qilishiga o'xshaydi.) Bu muammoning yechimini shu paytgacha bir necha marta ko'rdik: 20-34-listingdagi kabi trait objectdan foydalana olamiz.

```rust
fn returns_closure() -> Box<dyn Fn(i32) -> i32> {
    Box::new(|x| x + 1)
}

fn returns_initialized_closure(init: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + init)
}
```

*20-34-listing: Turlari bir xil bo'lishi uchun `Box<dyn Fn>` qaytaradigan funksiyalar aniqlagan closurelardan `Vec<T>` yaratish*

Bu kod bemalol kompilyatsiya bo'ladi. Trait objectlar haqida ko'proq bilish uchun 18-bobning [“Umumiy xatti-harakatni trait objectlar bilan abstraksiyalash”][trait-objects] bo'limiga qarang.

Keyin makrolarni ko'rib chiqamiz!

[advanced-traits]: ch20-02-advanced-traits.md#advanced-traits
[enum-values]: ch06-01-defining-an-enum.md#enum-values
[closure-types]: ch13-01-closures.md#closure-type-inference-and-annotation
[future-types]: ch17-03-more-futures.md
[trait-objects]: ch18-02-trait-objects.md

---

[← 20.3. Turlarning ilg'or imkoniyatlari](ch20-03-advanced-types.md) | [Mundarija](README.md) | [20.5. Makrolar →](ch20-05-macros.md)
