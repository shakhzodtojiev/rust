# 20.3. Turlarning ilg'or imkoniyatlari

Rustning turlar tizimida shu paytgacha aytib o'tgan, lekin hali muhokama qilmagan ba'zi imkoniyatlar bor. Avval newtypelarni umumiy muhokama qilib, ular tur sifatida nega foydali ekanini ko'rib chiqamiz. Keyin newtypelarga o'xshash, lekin semantikasi biroz boshqacha bo'lgan imkoniyatga, ya'ni tur taxalluslariga o'tamiz. `!` turi va o'lchami dinamik turlarni ham muhokama qilamiz.

## Newtype patterni bilan tur xavfsizligi va abstraksiya

Bu bo'limda avvalgi [“Tashqi traitlarni newtype patterni bilan implement qilish”][newtype] bo'limini o'qigansiz deb hisoblaymiz. Newtype patterni shu paytgacha muhokama qilganlarimizdan tashqari vazifalarda ham foydali, jumladan qiymatlar hech qachon chalkashib ketmasligini statik ta'minlash va qiymatning o'lchov birligini bildirish uchun. Birliklarni bildirish uchun newtypelardan foydalanish misolini 20-16-listingda ko'rdingiz: eslang, `Millimeters` va `Meters` structlari `u32` qiymatlarini newtypega o'ragan edi. Parametri `Millimeters` turida bo'lgan funksiya yozsak, shu funksiyani tasodifan `Meters` turidagi yoki oddiy `u32` qiymati bilan chaqirishga harakat qiladigan dasturni kompilyatsiya qila olmasdik.

Newtype patternidan turning ba'zi implementatsiya tafsilotlarini abstraksiyalash uchun ham foydalana olamiz: yangi tur private ichki turning APIsidan farq qiladigan public API taqdim etishi mumkin.

Newtypelar ichki implementatsiyani yashirishi ham mumkin. Masalan, odamning ismi bilan bog'langan IDsini saqlaydigan `HashMap<i32, String>` ni o'rash uchun `People` turini taqdim etishimiz mumkin. `People` dan foydalanadigan kod faqat biz taqdim etgan public API bilan, masalan, `People` to'plamiga ism stringini qo'shadigan metod bilan ishlaydi; bu kod ichkarida ismlarga `i32` ID berishimizni bilishi shart emas. Newtype patterni 18-bobning [“Implementatsiya tafsilotlarini yashiradigan inkapsulyatsiya”][encapsulation-that-hides-implementation-details] bo'limida muhokama qilgan inkapsulyatsiyaga erishib, implementatsiya tafsilotlarini yashirishning yengil usuli.

<a id="type-synonyms-and-type-aliases"></a>

## Tur sinonimlari va tur taxalluslari (type aliases)

Rust mavjud turga boshqa nom berish uchun *tur taxallusini* (type alias) e'lon qilish imkonini beradi. Buning uchun `type` kalit so'zidan foydalanamiz. Masalan, `i32` ga `Kilometers` taxallusini mana bunday yaratishimiz mumkin:

```rust
    type Kilometers = i32;
```

Endi `Kilometers` taxallusi `i32` ning *sinonimi*; 20-16-listingda yaratgan `Millimeters` va `Meters` turlarimizdan farqli ravishda, `Kilometers` alohida, yangi tur emas. `Kilometers` turidagi qiymatlarga `i32` turidagi qiymatlar bilan bir xil munosabatda bo'linadi:

```rust
    type Kilometers = i32;

    let x: i32 = 5;
    let y: Kilometers = 5;

    println!("x + y = {}", x + y);
```

`Kilometers` va `i32` bir xil tur bo'lgani uchun, ikkala turdagi qiymatlarni qo'sha olamiz va `Kilometers` qiymatlarini `i32` parametrlarini oladigan funksiyalarga bera olamiz. Biroq bu usulda avvalroq muhokama qilingan newtype patterni beradigan turlarni tekshirish afzalliklariga ega bo'lmaymiz. Boshqacha aytganda, biror joyda `Kilometers` va `i32` qiymatlarini adashtirib qo'ysak, kompilyator bizga xato bermaydi.

Tur sinonimlarining asosiy foydalanish holati takrorlanishni kamaytirish. Masalan, mana bunday uzun turimiz bo'lishi mumkin:

```rust,ignore
Box<dyn Fn() + Send + 'static>
```

Bu uzun turni kodning hamma joyida funksiya signaturalarida va tur annotatsiyalari sifatida yozish zerikarli va xatoga olib kelishi mumkin. 20-25-listingdagi kabi kod bilan to'la loyihani tasavvur qiling.

```rust,ignore
    let f: Box<dyn Fn() + Send + 'static> = Box::new(|| println!("hi"));

    fn takes_long_type(f: Box<dyn Fn() + Send + 'static>) {
        // --snip--
    }

    fn returns_long_type() -> Box<dyn Fn() + Send + 'static> {
        // --snip--
    }
```

*20-25-listing: Uzun turdan ko'p joyda foydalanish*

Tur taxallusi takrorlanishni kamaytirib, bu kod bilan ishlashni osonlashtiradi. 20-26-listingda uzun tur uchun `Thunk` nomli taxallus kiritdik va turdan foydalanilgan hamma joyni qisqaroq `Thunk` taxallusi bilan almashtira olamiz.

```rust,ignore
    type Thunk = Box<dyn Fn() + Send + 'static>;

    let f: Thunk = Box::new(|| println!("hi"));

    fn takes_long_type(f: Thunk) {
        // --snip--
    }

    fn returns_long_type() -> Thunk {
        // --snip--
    }
```

*20-26-listing: Takrorlanishni kamaytirish uchun `Thunk` tur taxallusini kiritish*

Bu kodni o'qish va yozish ancha oson! Tur taxallusi uchun ma'noli nom tanlash niyatingizni bildirishga ham yordam beradi (*thunk* keyinroq hisoblanadigan kodni bildiradigan so'z, shuning uchun bu saqlab qo'yiladigan closure uchun mos nom).

Tur taxalluslari takrorlanishni kamaytirish uchun `Result<T, E>` turi bilan ham ko'p ishlatiladi. Standart kutubxonadagi `std::io` modulini ko'rib chiqing. I/O amallari amal bajarilmay qolgan vaziyatlarni qayta ishlash uchun ko'pincha `Result<T, E>` qaytaradi. Bu kutubxonada yuz berishi mumkin bo'lgan hamma I/O xatolarini ifodalaydigan `std::io::Error` structi bor. `std::io` dagi ko'p funksiyalar `E` o'rnida `std::io::Error` turgan `Result<T, E>` qaytaradi, masalan, `Write` traitidagi mana bu funksiyalar:

```rust,ignore
use std::fmt;
use std::io::Error;

pub trait Write {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Error>;
    fn flush(&mut self) -> Result<(), Error>;

    fn write_all(&mut self, buf: &[u8]) -> Result<(), Error>;
    fn write_fmt(&mut self, fmt: fmt::Arguments) -> Result<(), Error>;
}
```

`Result<..., Error>` ko'p takrorlanadi. Shuning uchun `std::io` da mana bu tur taxallusi e'lon qilingan:

```rust,ignore
type Result<T> = std::result::Result<T, std::io::Error>;
```

Bu e'lon `std::io` modulida bo'lgani uchun, to'liq nomli `std::io::Result<T>` taxallusidan, ya'ni `E` o'rniga `std::io::Error` qo'yilgan `Result<T, E>` dan foydalana olamiz. `Write` traiti funksiyalarining signaturalari oxirida mana bunday ko'rinadi:

```rust,ignore
pub trait Write {
    fn write(&mut self, buf: &[u8]) -> Result<usize>;
    fn flush(&mut self) -> Result<()>;

    fn write_all(&mut self, buf: &[u8]) -> Result<()>;
    fn write_fmt(&mut self, fmt: fmt::Arguments) -> Result<()>;
}
```

Tur taxallusi ikki jihatdan yordam beradi: kodni yozishni osonlashtiradi *va* butun `std::io` bo'ylab bir xil interfeys beradi. U taxallus bo'lgani uchun, bu shunchaki yana bir `Result<T, E>`, demak, u bilan `Result<T, E>` da ishlaydigan istalgan metoddan, shuningdek, `?` operatori kabi maxsus sintaksisdan foydalana olamiz.

## Hech qachon qaytmaydigan never turi

Rustda `!` nomli maxsus tur bor, u turlar nazariyasida *bo'sh tur* (empty type) deb ataladi, chunki uning qiymatlari yo'q. Biz uni *never turi* deb atashni afzal ko'ramiz, chunki funksiya hech qachon qaytmaydigan bo'lsa, u qaytarish turi o'rnida turadi. Mana misol:

```rust,ignore
fn bar() -> ! {
    // --snip--
}
```

Bu kod “`bar` funksiyasi never qaytaradi” deb o'qiladi. Never qaytaradigan funksiyalar *diverging funksiyalar* deb ataladi. `!` turidagi qiymatlarni yarata olmaymiz, shuning uchun `bar` hech qachon qayta olmaydi.

Lekin hech qachon qiymat yaratib bo'lmaydigan turning nima foydasi bor? Son topish o'yinining qismi bo'lgan 2-5-listingdagi kodni eslang; uning bir qismini bu yerda, 20-27-listingda takrorladik.

```rust,ignore
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
```

*20-27-listing: `continue` bilan tugaydigan tarmog'i bor `match`*

O'sha paytda bu koddagi ba'zi tafsilotlarni o'tkazib yuborgan edik. 6-bobning [“`match` boshqaruv konstruksiyasi”][the-match-control-flow-construct] bo'limida `match` tarmoqlarining hammasi bir xil tur qaytarishi shartligini muhokama qilgan edik. Masalan, mana bu kod ishlamaydi:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let guess = match guess.trim().parse() {
        Ok(_) => 5,
        Err(_) => "hello",
    };
```

Bu kodda `guess` ning turi bir vaqtda butun son *va* string bo'lishi kerak bo'lardi, Rust esa `guess` ning faqat bitta turi bo'lishini talab qiladi. Xo'sh, `continue` nima qaytaradi? 20-27-listingda bir tarmoqdan `u32` qaytarib, `continue` bilan tugaydigan boshqa tarmoq yozishimizga qanday ruxsat berilgan?

Taxmin qilganingizdek, `continue` ning qiymati `!`. Ya'ni Rust `guess` ning turini aniqlaganda ikkala match tarmog'iga qaraydi: birinchisining qiymati `u32`, ikkinchisining qiymati `!`. `!` hech qachon qiymatga ega bo'la olmagani uchun, Rust `guess` ning turi `u32` degan qarorga keladi.

Bu xatti-harakatning rasmiy ta'rifi shunday: `!` turidagi ifodalarni boshqa istalgan turga avtomatik o'girish (coercion) mumkin. Bu `match` tarmog'ini `continue` bilan tugatishga ruxsat berilgan, chunki `continue` qiymat qaytarmaydi; buning o'rniga u boshqaruvni sikl boshiga qaytaradi, shuning uchun `Err` holatida `guess` ga hech qachon qiymat bermaymiz.

Never turi `panic!` makrosi bilan ham foydali. Qiymat berish yoki panic qilish uchun `Option<T>` qiymatlarida chaqiradigan `unwrap` funksiyamizni eslang, uning ta'rifi mana bunday:

```rust,ignore
impl<T> Option<T> {
    pub fn unwrap(self) -> T {
        match self {
            Some(val) => val,
            None => panic!("called `Option::unwrap()` on a `None` value"),
        }
    }
}
```

Bu kodda 20-27-listingdagi `match` dagi kabi narsa sodir bo'ladi: Rust `val` ning turi `T` ekanini va `panic!` ning turi `!` ekanini ko'radi, shuning uchun butun `match` ifodasining natijasi `T` bo'ladi. Bu kod ishlaydi, chunki `panic!` qiymat hosil qilmaydi; u dasturni tugatadi. `None` holatida `unwrap` dan qiymat qaytarmaymiz, shuning uchun bu kod yaroqli.

Turi `!` bo'lgan oxirgi ifoda sikl:

```rust,ignore
    print!("forever ");

    loop {
        print!("and ever ");
    }
```

Bu yerda sikl hech qachon tugamaydi, shuning uchun ifodaning turi `!`. Biroq `break` qo'shganimizda bunday bo'lmasdi, chunki sikl `break` ga yetganda to'xtardi.

<a id="dynamically-sized-types-and-the-sized-trait"></a>

## O'lchami dinamik turlar va `Sized` traiti

Rust o'z turlari haqida ma'lum tafsilotlarni, masalan, ma'lum turdagi qiymat uchun qancha joy ajratishni bilishi kerak. Shu sababli turlar tizimining bir burchagi boshida biroz chalkash tuyuladi: bu *o'lchami dinamik turlar* (dynamically sized types) tushunchasi. Ba'zan *DSTlar* yoki *o'lchamsiz turlar* (unsized types) deb ataladigan bu turlar o'lchamini faqat ishlash vaqtida bilish mumkin bo'lgan qiymatlardan foydalanib kod yozish imkonini beradi.

Kitob davomida foydalanib kelayotgan `str` nomli o'lchami dinamik turning tafsilotlarini ko'rib chiqamiz. Ha, to'g'ri, `&str` emas, aynan `str` ning o'zi DST. Ko'p hollarda, masalan, foydalanuvchi kiritgan matnni saqlaganda, string qancha uzun ekanini ishlash vaqtigacha bila olmaymiz. Demak, `str` turidagi o'zgaruvchi yarata olmaymiz, `str` turidagi argument ham ola olmaymiz. Mana bu ishlamaydigan kodni ko'rib chiqing:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let s1: str = "Hello there!";
    let s2: str = "How's it going?";
```

Rust ma'lum turdagi istalgan qiymat uchun qancha xotira ajratishni bilishi kerak va bitta turdagi hamma qiymatlar bir xil hajmdagi xotiradan foydalanishi shart. Rust bu kodni yozishga ruxsat berganida, bu ikkita `str` qiymati bir xil joy egallashi kerak bo'lardi. Lekin ularning uzunliklari har xil: `s1` ga 12 bayt, `s2` ga esa 15 bayt xotira kerak. Shuning uchun o'lchami dinamik turni saqlaydigan o'zgaruvchi yaratib bo'lmaydi.

Xo'sh, nima qilamiz? Bu holda javobni allaqachon bilasiz: `s1` va `s2` ning turini `str` emas, string slice (`&str`) qilamiz. 4-bobning [“String slicelar”][string-slices] bo'limidan eslang, slice ma'lumot tuzilmasi faqat slicening boshlanish joyi va uzunligini saqlaydi. Demak, `&T` o'zi `T` joylashgan xotira manzilini saqlaydigan bitta qiymat bo'lsa, string slice *ikkita* qiymat: `str` ning manzili va uning uzunligi. Shuning uchun string slice qiymatining o'lchamini kompilyatsiya vaqtida bila olamiz: u `usize` uzunligidan ikki baravar katta. Ya'ni string slice ishora qiladigan string qancha uzun bo'lishidan qat'i nazar, uning o'lchamini har doim bilamiz. Umuman olganda, Rustda o'lchami dinamik turlardan shunday foydalaniladi: ularda dinamik ma'lumotning o'lchamini saqlaydigan qo'shimcha metama'lumot bor. O'lchami dinamik turlarning oltin qoidasi shuki, ularning qiymatlarini har doim biror pointer orqasiga joylashimiz shart.

`str` ni har xil pointerlar bilan birlashtira olamiz: masalan, `Box<str>` yoki `Rc<str>`. Aslida buni avval ham ko'rgansiz, lekin boshqa o'lchami dinamik tur bilan: traitlar bilan. Har bir trait o'lchami dinamik tur, unga trait nomi bilan murojaat qila olamiz. 18-bobning [“Umumiy xatti-harakatni trait objectlar bilan abstraksiyalash”][using-trait-objects-to-abstract-over-shared-behavior] bo'limida traitlardan trait object sifatida foydalanish uchun ularni pointer orqasiga, masalan, `&dyn Trait` yoki `Box<dyn Trait>` ga joylashimiz shartligini aytgan edik (`Rc<dyn Trait>` ham ishlaydi).

DSTlar bilan ishlash uchun Rustda turning o'lchami kompilyatsiya vaqtida ma'lum yoki ma'lum emasligini aniqlaydigan `Sized` traiti bor. Bu trait o'lchami kompilyatsiya vaqtida ma'lum bo'lgan hamma narsa uchun avtomatik implement qilinadi. Bundan tashqari, Rust har bir generic funksiyaga yashirin tarzda `Sized` boundini qo'shadi. Ya'ni mana bunday generic funksiya ta'rifiga:

```rust,ignore
fn generic<T>(t: T) {
    // --snip--
}
```

aslida go'yo mana buni yozgandek qaraladi:

```rust,ignore
fn generic<T: Sized>(t: T) {
    // --snip--
}
```

Standart holatda generic funksiyalar faqat o'lchami kompilyatsiya vaqtida ma'lum bo'lgan turlar bilan ishlaydi. Biroq bu cheklovni yumshatish uchun mana bu maxsus sintaksisdan foydalanishingiz mumkin:

```rust,ignore
fn generic<T: ?Sized>(t: &T) {
    // --snip--
}
```

`?Sized` trait boundi “`T` `Sized` bo'lishi ham, bo'lmasligi ham mumkin” degan ma'noni bildiradi va bu yozuv generic turlarning o'lchami kompilyatsiya vaqtida ma'lum bo'lishi shart degan standart holatni bekor qiladi. Bu ma'nodagi `?Trait` sintaksisidan faqat `Sized` uchun foydalanish mumkin, boshqa hech qanday trait uchun emas.

Yana e'tibor bering, `t` parametrining turini `T` dan `&T` ga o'zgartirdik. Tur `Sized` bo'lmasligi mumkin bo'lgani uchun, undan biror pointer orqasida foydalanishimiz kerak. Bu holda referenceni tanladik.

Keyin funksiyalar va closurelar haqida gaplashamiz!

[encapsulation-that-hides-implementation-details]: ch18-01-what-is-oo.md#encapsulation-that-hides-implementation-details
[string-slices]: ch04-03-slices.md#string-slices
[the-match-control-flow-construct]: ch06-02-match.md#the-match-control-flow-construct
[using-trait-objects-to-abstract-over-shared-behavior]: ch18-02-trait-objects.md#using-trait-objects-to-abstract-over-shared-behavior
[newtype]: ch20-02-advanced-traits.md#implementing-external-traits-with-the-newtype-pattern

---

[← 20.2. Traitlarning ilg'or imkoniyatlari](ch20-02-advanced-traits.md) | [Mundarija](README.md) | [20.4. Funksiya va closurelarning ilg'or imkoniyatlari →](ch20-04-advanced-functions-and-closures.md)
