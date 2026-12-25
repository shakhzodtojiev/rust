<a id="treating-smart-pointers-like-regular-references"></a>

# 15.2. Smart pointerlardan oddiy reference kabi foydalanish

`Deref` traitini implement qilish *dereference operatori* `*` ning xatti-harakatini moslashtirish imkonini beradi (uni ko'paytirish yoki glob operatori bilan adashtirmang). `Deref` ni smart pointer bilan oddiy reference kabi ishlash mumkin bo'ladigan qilib implement qilsangiz, referencelar ustida ishlaydigan kod yozib, shu koddan smart pointerlar bilan ham foydalana olasiz.

Avval dereference operatori oddiy referencelar bilan qanday ishlashini ko'rib chiqamiz. Keyin `Box<T>` kabi ishlaydigan maxsus tur aniqlashga urinamiz va dereference operatori nega yangi aniqlagan turimizda referencedagi kabi ishlamasligini ko'ramiz. `Deref` traitini implement qilish smart pointerlarning referencelarga o'xshash ishlashiga qanday imkon berishini o'rganamiz. Keyin Rustning deref coercion imkoniyatini va u referencelar bilan ham, smart pointerlar bilan ham ishlashimizga qanday yo'l qo'yishini ko'rib chiqamiz.

<a id="following-the-pointer-to-the-value-with-the-dereference-operator"></a>

## Reference orqali qiymatga borish

Oddiy reference pointerning bir turi va pointerni boshqa joyda saqlangan qiymatni ko'rsatadigan strelka deb tasavvur qilish mumkin. 15-6-listingda `i32` qiymatiga reference yaratamiz va keyin reference bo'ylab qiymatga borish uchun dereference operatoridan foydalanamiz.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x = 5;
    let y = &x;

    assert_eq!(5, x);
    assert_eq!(5, *y);
}
```

*15-6-listing: `i32` qiymatiga reference bo'ylab borish uchun dereference operatoridan foydalanish*

`x` o'zgaruvchisi `i32` turidagi `5` qiymatini saqlaydi. `y` ga `x` ga referenceni beramiz. `x` `5` ga tengligini tasdiqlay olamiz. Biroq `y` dagi qiymat haqida biror narsani tasdiqlamoqchi bo'lsak, kompilyator haqiqiy qiymatni solishtira olishi uchun reference bo'ylab u ko'rsatayotgan qiymatga borishda (*dereference* nomi ham shundan) `*y` dan foydalanishimiz kerak. `y` ni dereference qilganimizdan keyin, `y` ko'rsatayotgan butun son qiymatiga murojaat qilib, uni `5` bilan solishtira olamiz.

Buning o'rniga `assert_eq!(5, y);` deb yozmoqchi bo'lsak, mana bu kompilyatsiya xatosini olamiz:

```console
$ cargo run
   Compiling deref-example v0.1.0 (file:///projects/deref-example)
error[E0277]: can't compare `{integer}` with `&{integer}`
 --> src/main.rs:6:5
  |
6 |     assert_eq!(5, y);
  |     ^^^^^^^^^^^^^^^^ no implementation for `{integer} == &{integer}`
  |
  = help: the trait `PartialEq<&{integer}>` is not implemented for `{integer}`
  = help: the following other types implement trait `PartialEq<Rhs>`:
            f128
            f16
            f32
            f64
            i128
            i16
            i32
            i64
          and 8 others

For more information about this error, try `rustc --explain E0277`.
error: could not compile `deref-example` (bin "deref-example") due to 1 previous error
```

Sonni songa reference bilan solishtirishga ruxsat yo'q, chunki ular har xil turlar. Reference bo'ylab u ko'rsatayotgan qiymatga borish uchun dereference operatoridan foydalanishimiz shart.

## `Box<T>` dan reference kabi foydalanish

15-6-listingdagi kodni reference o'rniga `Box<T>` dan foydalanadigan qilib qayta yozishimiz mumkin. 15-7-listingda `Box<T>` da ishlatilgan dereference operatori 15-6-listingda referenceda ishlatilgan dereference operatori bilan bir xil ishlaydi.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x = 5;
    let y = Box::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *y);
}
```

*15-7-listing: `Box<i32>` da dereference operatoridan foydalanish*

15-7-listing bilan 15-6-listing orasidagi asosiy farq shuki, bu yerda `y` ni `x` ning qiymatini ko'rsatadigan reference emas, `x` ning nusxalangan qiymatini ko'rsatadigan box instancei qilib belgilaymiz. Oxirgi tasdiqda, `y` reference bo'lganda qilganimizdek, boxning pointeri bo'ylab borish uchun dereference operatoridan foydalana olamiz. Keyin o'z box turimizni aniqlab, `Box<T>` ning qaysi xususiyati dereference operatoridan foydalanishga imkon berishini o'rganamiz.

## O'z smart pointerimizni aniqlash

Smart pointer turlari standart holatda referencelardan qanday farq qilishini his qilish uchun, standart kutubxona taqdim etadigan `Box<T>` turiga o'xshash o'rovchi tur (wrapper) yaratamiz. Keyin dereference operatoridan foydalanish imkoniyatini qanday qo'shishni ko'rib chiqamiz.

> Eslatma: biz yaratmoqchi bo'lgan `MyBox<T>` turi bilan haqiqiy `Box<T>` orasida bitta katta farq bor: bizning versiyamiz ma'lumotini heapda saqlamaydi. Bu misolda `Deref` ga e'tibor qaratyapmiz, shuning uchun ma'lumot aslida qayerda saqlanishi pointerga o'xshash xatti-harakatdan kamroq ahamiyatga ega.

`Box<T>` turi oxir-oqibat bitta elementli tuple struct sifatida aniqlangan, shuning uchun 15-8-listing `MyBox<T>` turini xuddi shunday aniqlaydi. `Box<T>` da aniqlangan `new` funksiyasiga mos keladigan `new` funksiyasini ham aniqlaymiz.

**Fayl nomi: src/main.rs**

```rust
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}
```

*15-8-listing: `MyBox<T>` turini aniqlash*

`MyBox` nomli struct aniqlaymiz va `T` generic parametrini e'lon qilamiz, chunki turimiz istalgan turdagi qiymatlarni saqlashini xohlaymiz. `MyBox` turi `T` turidagi bitta elementi bor tuple struct. `MyBox::new` funksiyasi `T` turidagi bitta parametr oladi va berilgan qiymatni saqlaydigan `MyBox` instanceini qaytaradi.

15-7-listingdagi `main` funksiyasini 15-8-listingga qo'shib, uni `Box<T>` o'rniga o'zimiz aniqlagan `MyBox<T>` turidan foydalanadigan qilib o'zgartirib ko'ramiz. 15-9-listingdagi kod kompilyatsiya bo'lmaydi, chunki Rust `MyBox` ni qanday dereference qilishni bilmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let x = 5;
    let y = MyBox::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *y);
}
```

*15-9-listing: `MyBox<T>` dan referencelar va `Box<T>` dan foydalangandek foydalanishga urinish*

Natijadagi kompilyatsiya xatosi:

```console
$ cargo run
   Compiling deref-example v0.1.0 (file:///projects/deref-example)
error[E0614]: type `MyBox<{integer}>` cannot be dereferenced
  --> src/main.rs:14:19
   |
14 |     assert_eq!(5, *y);
   |                   ^^ can't be dereferenced

For more information about this error, try `rustc --explain E0614`.
error: could not compile `deref-example` (bin "deref-example") due to 1 previous error
```

`MyBox<T>` turimizni dereference qilib bo'lmaydi, chunki bu imkoniyatni turimizda implement qilmaganmiz. `*` operatori bilan dereference qilish imkonini berish uchun `Deref` traitini implement qilamiz.

## `Deref` traitini implement qilish

10-bobning [“Traitni tur uchun implement qilish”][impl-trait] bo'limida muhokama qilinganidek, traitni implement qilish uchun uning majburiy metodlariga implementatsiya berishimiz kerak. Standart kutubxona taqdim etadigan `Deref` traiti bizdan `self` ni borrow qiladigan va ichki ma'lumotga reference qaytaradigan `deref` nomli bitta metodni yozishni talab qiladi. 15-10-listingda `MyBox<T>` ta'rifiga qo'shiladigan `Deref` implementatsiyasi bor.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::ops::Deref;

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
```

*15-10-listing: `Deref` ni `MyBox<T>` uchun implement qilish*

`type Target = T;` sintaksisi `Deref` traiti foydalanadigan bog'langan turni aniqlaydi. Bog'langan turlar generic parametrni e'lon qilishning biroz boshqacha usuli, lekin hozircha ular haqida tashvishlanmang: ularni 20-bobda batafsilroq ko'rib chiqamiz.

`deref` `*` operatori bilan murojaat qilmoqchi bo'lgan qiymatimizga reference qaytarishi uchun `deref` metodining tanasini `&self.0` bilan to'ldiramiz. 5-bobning [“Tuple structlar bilan har xil turlar yaratish”][tuple-structs] bo'limidan eslang, `.0` tuple structdagi birinchi qiymatga murojaat qiladi. 15-9-listingdagi `MyBox<T>` qiymatida `*` ni chaqiradigan `main` funksiyasi endi kompilyatsiya bo'ladi va tasdiqlar o'tadi!

`Deref` traitisiz kompilyator faqat `&` referencelarni dereference qila oladi. `deref` metodi kompilyatorga `Deref` ni implement qiladigan istalgan turdagi qiymatni olib, `deref` metodini chaqirib, o'zi dereference qilishni biladigan referenceni olish imkonini beradi.

15-9-listingda `*y` ni yozganimizda, ichkarida Rust aslida mana bu kodni ishga tushirgan:

```rust,ignore
*(y.deref())
```

Rust `*` operatorini `deref` metodining chaqiruvi va keyin oddiy dereference bilan almashtiradi, shunda `deref` metodini chaqirish kerakmi yoki yo'qmi, o'ylab o'tirmaymiz. Rustning bu imkoniyati oddiy reference bo'ladimi yoki `Deref` ni implement qiladigan tur bo'ladimi, bir xil ishlaydigan kod yozish imkonini beradi.

`deref` metodi qiymatga reference qaytarishining va `*(y.deref())` dagi qavslar tashqarisidagi oddiy dereference hali ham zarurligining sababi ownership tizimi bilan bog'liq. `deref` metodi qiymatga reference o'rniga qiymatning o'zini qaytarganida, qiymat `self` dan tashqariga ko'chirilgan bo'lardi. Bu holda ham, dereference operatoridan foydalanadigan ko'pchilik hollarda ham `MyBox<T>` ichidagi ichki qiymatning ownershipini olishni xohlamaymiz.

E'tibor bering, kodimizda har safar `*` ishlatganimizda, `*` operatori `deref` metodining chaqiruvi va keyin `*` operatorining chaqiruvi bilan faqat bir marta almashtiriladi. `*` operatorini almashtirish cheksiz takrorlanmagani uchun, oxirida `i32` turidagi ma'lumotga ega bo'lamiz, u 15-9-listingdagi `assert_eq!` dagi `5` ga mos keladi.

<a id="using-deref-coercions-in-functions-and-methods"></a>

## Funksiya va metodlarda deref coerciondan foydalanish

*Deref coercion* `Deref` traitini implement qiladigan turga referenceni boshqa turga referencega aylantiradi. Masalan, deref coercion `&String` ni `&str` ga aylantira oladi, chunki `String` `Deref` traitini `&str` qaytaradigan qilib implement qiladi. Deref coercion Rust funksiyalar va metodlar argumentlarida bajaradigan qulaylik va u faqat `Deref` traitini implement qiladigan turlarda ishlaydi. U ma'lum turdagi qiymatga referenceni funksiya yoki metodga argument sifatida berganimizda va u funksiya yoki metod ta'rifidagi parametr turiga mos kelmaganda avtomatik bajariladi. `deref` metodining ketma-ket chaqiruvlari biz bergan turni parametrga kerakli turga aylantiradi.

Deref coercion Rustga funksiya va metod chaqiruvlarini yozadigan dasturchilar `&` va `*` bilan ko'p ochiq reference va dereference qo'shishi shart bo'lmasligi uchun qo'shilgan. Deref coercion imkoniyati referencelar bilan ham, smart pointerlar bilan ham ishlay oladigan ko'proq kod yozishga ham imkon beradi.

Deref coercion amalda qanday ishlashini ko'rish uchun 15-8-listingda aniqlagan `MyBox<T>` turimizdan va 15-10-listingda qo'shgan `Deref` implementatsiyasidan foydalanamiz. 15-11-listingda string slice parametri bor funksiyaning ta'rifi ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
fn hello(name: &str) {
    println!("Hello, {name}!");
}
```

*15-11-listing: `&str` turidagi `name` parametri bor `hello` funksiyasi*

`hello` funksiyasini argument sifatida string slice bilan chaqira olamiz, masalan, `hello("Rust");`. Deref coercion tufayli, 15-12-listingda ko'rsatilganidek, `hello` ni `MyBox<String>` turidagi qiymatga reference bilan ham chaqirish mumkin.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let m = MyBox::new(String::from("Rust"));
    hello(&m);
}
```

*15-12-listing: `hello` ni `MyBox<String>` qiymatiga reference bilan chaqirish, bu deref coercion tufayli ishlaydi*

Bu yerda `hello` funksiyasini `MyBox<String>` qiymatiga reference bo'lgan `&m` argumenti bilan chaqiryapmiz. 15-10-listingda `Deref` traitini `MyBox<T>` uchun implement qilganimiz sababli, Rust `deref` ni chaqirib, `&MyBox<String>` ni `&String` ga aylantira oladi. Standart kutubxona `String` uchun string slice qaytaradigan `Deref` implementatsiyasini beradi va bu `Deref` ning API hujjatlarida yozilgan. Rust `&String` ni `&str` ga aylantirish uchun `deref` ni yana chaqiradi, bu `hello` funksiyasining ta'rifiga mos keladi.

Rustda deref coercion bo'lmaganida, `hello` ni `&MyBox<String>` turidagi qiymat bilan chaqirish uchun 15-12-listingdagi kod o'rniga 15-13-listingdagi kodni yozishimiz kerak bo'lardi.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let m = MyBox::new(String::from("Rust"));
    hello(&(*m)[..]);
}
```

*15-13-listing: Rustda deref coercion bo'lmaganida yozishimiz kerak bo'lgan kod*

`(*m)` `MyBox<String>` ni `String` ga dereference qiladi. Keyin `&` va `[..]` `hello` signaturasiga mos kelishi uchun `String` ning butun stringga teng string sliceini oladi. Deref coercionsiz bu kodni, undagi shuncha belgi tufayli, o'qish, yozish va tushunish qiyinroq. Deref coercion bu aylantirishlarni Rust biz uchun avtomatik bajarishiga imkon beradi.

Tegishli turlar uchun `Deref` traiti aniqlangan bo'lsa, Rust turlarni tahlil qiladi va parametr turiga mos reference olish uchun `Deref::deref` dan necha marta kerak bo'lsa, shuncha marta foydalanadi. `Deref::deref` ni necha marta qo'yish kerakligi kompilyatsiya vaqtida aniqlanadi, shuning uchun deref coerciondan foydalanganda ishlash vaqtida hech qanday xarajat bo'lmaydi!

## O'zgaruvchan referencelar bilan deref coercion

O'zgarmas referencelarda `*` operatorini qayta aniqlash uchun `Deref` traitidan foydalanganingiz kabi, o'zgaruvchan referencelarda `*` operatorini qayta aniqlash uchun `DerefMut` traitidan foydalanishingiz mumkin.

Rust turlar va trait implementatsiyalarini uch holatda topganda deref coercion bajaradi:

1. `T: Deref<Target=U>` bo'lganda `&T` dan `&U` ga
2. `T: DerefMut<Target=U>` bo'lganda `&mut T` dan `&mut U` ga
3. `T: Deref<Target=U>` bo'lganda `&mut T` dan `&U` ga

Birinchi ikki holat bir xil, faqat ikkinchisi o'zgaruvchanlikni ham amalga oshiradi. Birinchi holat shuni aytadi: sizda `&T` bo'lsa va `T` biror `U` turiga `Deref` ni implement qilsa, bilintirmasdan `&U` ni ola olasiz. Ikkinchi holat xuddi shu deref coercion o'zgaruvchan referencelar uchun ham bajarilishini aytadi.

Uchinchi holat nozikroq: Rust o'zgaruvchan referenceni o'zgarmas referencega ham aylantiradi. Lekin teskarisi *mumkin emas*: o'zgarmas referencelar hech qachon o'zgaruvchan referencelarga aylantirilmaydi. Borrowing qoidalariga ko'ra, sizda o'zgaruvchan reference bo'lsa, u shu ma'lumotga yagona reference bo'lishi shart (aks holda dastur kompilyatsiya bo'lmasdi). Bitta o'zgaruvchan referenceni bitta o'zgarmas referencega aylantirish borrowing qoidalarini hech qachon buzmaydi. O'zgarmas referenceni o'zgaruvchan referencega aylantirish boshlang'ich o'zgarmas reference shu ma'lumotga yagona o'zgarmas reference bo'lishini talab qilardi, lekin borrowing qoidalari buni kafolatlamaydi. Shuning uchun Rust o'zgarmas referenceni o'zgaruvchan referencega aylantirish mumkin deb taxmin qila olmaydi.

[impl-trait]: ch10-02-traits.md#implementing-a-trait-on-a-type
[tuple-structs]: ch05-01-defining-structs.md#creating-different-types-with-tuple-structs

---

[← 15.1. Heapdagi ma'lumotga `Box<T>` bilan ishora qilish](ch15-01-box.md) | [Mundarija](README.md) | [15.3. Tozalash paytida `Drop` traiti bilan kod bajarish →](ch15-03-drop.md)
