<a id="the-slice-type"></a>

# 4.3. Slice turi

*Slicelar* (bo'laklar) [to'plamdagi](ch08-00-common-collections.md) elementlarning uzluksiz ketma-ketligiga reference olish imkonini beradi. Slice referencening bir turi, shuning uchun unda ownership yo'q.

Kichik bir dasturlash masalasi: bo'sh joylar bilan ajratilgan so'zlardan iborat stringni olib, undagi birinchi so'zni qaytaradigan funksiya yozing. Funksiya stringda bo'sh joy topmasa, demak, butun string bitta so'z, shuning uchun butun stringni qaytarish kerak.

> Eslatma: slicelar bilan tanishtirish maqsadida bu bo'limda faqat ASCII ishlatiladi deb hisoblaymiz. UTF-8 bilan ishlash 8-bobning [“UTF-8 kodlangan matnni stringlarda saqlash”][strings] bo'limida to'liqroq muhokama qilinadi.

Slicelar hal qiladigan muammoni tushunish uchun bu funksiyaning signaturasini slicelarsiz qanday yozishimizni ko'rib chiqamiz:

```rust,ignore
fn first_word(s: &String) -> ?
```

`first_word` funksiyasida `&String` turidagi parametr bor. Bizga ownership kerak emas, shuning uchun bu maqul. (Rustda qabul qilingan uslubga ko'ra, funksiyalar zarur bo'lmasa, argumentlarining ownershipini olmaydi, buning sabablari davom etgan sari oydinlashadi.) Lekin nimani qaytarishimiz kerak? Bizda stringning *bir qismi* haqida gapirish usuli yo'q. Ammo so'z oxirining bo'sh joy bilan bildirilgan indeksini qaytarishimiz mumkin. 4-7-listingda ko'rsatilganidek, shuni sinab ko'ramiz.

**Fayl nomi: src/main.rs**

```rust
fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}
```

*4-7-listing: `String` parametridagi bayt indeksini qaytaradigan `first_word` funksiyasi*

`String` ni elementma-element ko'rib chiqib, qiymat bo'sh joy ekanini tekshirishimiz kerak bo'lgani uchun `as_bytes` metodi yordamida `String` ni baytlar massiviga aylantiramiz.

```rust,ignore
    let bytes = s.as_bytes();
```

Keyin `iter` metodi yordamida baytlar massivi ustida iterator yaratamiz:

```rust,ignore
    for (i, &item) in bytes.iter().enumerate() {
```

Iteratorlarni [13-bobda][ch13] batafsilroq muhokama qilamiz. Hozircha shuni bilib qo'ying: `iter` to'plamdagi har bir elementni qaytaradigan metod, `enumerate` esa `iter` natijasini o'rab, har bir elementni tuplening qismi sifatida qaytaradi. `enumerate` qaytargan tuplening birinchi elementi indeks, ikkinchi elementi esa elementga reference. Bu indeksni o'zimiz hisoblashdan biroz qulayroq.

`enumerate` metodi tuple qaytargani uchun bu tupleni qismlarga ajratishda patternlardan foydalanishimiz mumkin. Patternlarni [6-bobda][ch6] batafsilroq muhokama qilamiz. `for` siklida tupledagi indeks uchun `i`, tupledagi bitta bayt uchun `&item` bo'lgan patternni yozamiz. `.iter().enumerate()` dan elementga reference olganimiz uchun patternda `&` ishlatamiz.

`for` sikli ichida bayt literali sintaksisi yordamida bo'sh joyni bildiradigan baytni qidiramiz. Bo'sh joy topsak, uning o'rnini qaytaramiz. Aks holda `s.len()` yordamida string uzunligini qaytaramiz.

```rust,ignore
        if item == b' ' {
            return i;
        }
    }

    s.len()
```

Endi stringdagi birinchi so'z oxirining indeksini topish usulimiz bor, lekin bir muammo bor. Biz shunchaki `usize` qaytaryapmiz, lekin bu son faqat `&String` bilan birga ma'noga ega. Boshqacha aytganda, u `String` dan alohida qiymat bo'lgani uchun, kelajakda ham yaroqli bo'lishiga kafolat yo'q. 4-7-listingdagi `first_word` funksiyasidan foydalanadigan 4-8-listingdagi dasturni ko'ring.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s); // word 5 qiymatini oladi

    s.clear(); // bu Stringni bo'shatadi, u "" ga teng bo'lib qoladi

    // word bu yerda hali ham 5 qiymatiga ega, lekin s da 5 qiymatini ma'noli
    // ishlatish mumkin bo'lgan matn qolmagan, demak, word endi butunlay yaroqsiz!
}
```

*4-8-listing: `first_word` funksiyasini chaqirish natijasini saqlab, keyin `String` tarkibini o'zgartirish*

Bu dastur hech qanday xatosiz kompilyatsiya bo'ladi, `s.clear()` chaqirilgandan keyin `word` dan foydalansak ham shunday bo'lardi. `word` `s` ning holatiga umuman bog'lanmagani uchun `word` da hali ham `5` qiymati turibdi. Birinchi so'zni ajratib olish uchun o'sha `5` qiymatini `s` o'zgaruvchisi bilan ishlatishimiz mumkin edi, lekin bu bug bo'lardi, chunki `word` ga `5` ni saqlaganimizdan beri `s` ning tarkibi o'zgargan.

`word` dagi indeks `s` dagi ma'lumot bilan mos kelmay qolishidan xavotirlanib yurish zerikarli va xatoga moyil! `second_word` funksiyasini yozsak, bu indekslarni boshqarish yanada mo'rtlashadi. Uning signaturasi quyidagicha bo'lishi kerak edi:

```rust,ignore
fn second_word(s: &String) -> (usize, usize) {
```

Endi boshlang'ich *va* oxirgi indeksni kuzatyapmiz va bizda ma'lum holatdagi ma'lumotdan hisoblangan, lekin o'sha holatga umuman bog'lanmagan qiymatlar yanada ko'paydi. Bir-biriga mos holda ushlab turish kerak bo'lgan uchta bog'lanmagan o'zgaruvchi suzib yuribdi.

Yaxshiyamki, Rustda bu muammoning yechimi bor: string slicelar.

<a id="string-slices"></a>

## String slicelar

*String slice* `String` elementlarining uzluksiz ketma-ketligiga reference bo'lib, quyidagicha ko'rinadi:

```rust
    let s = String::from("hello world");

    let hello = &s[0..5];
    let world = &s[6..11];
```

`hello` butun `String` ga emas, qo'shimcha `[0..5]` qismida ko'rsatilgan `String` ning bir bo'lagiga reference. Slicelarni kvadrat qavslar ichida `[starting_index..ending_index]` ko'rinishidagi oraliq bilan yaratamiz. Bu yerda *`starting_index`* slicedagi birinchi o'rin, *`ending_index`* esa slicedagi oxirgi o'rindan bitta katta. Ichkarida slice ma'lumot tuzilmasi boshlang'ich o'rinni va slice uzunligini saqlaydi, bu uzunlik *`ending_index`* minus *`starting_index`* ga teng. Demak, `let world = &s[6..11];` holatida `world` `s` ning 6-indeksidagi baytga ko'rsatuvchi pointer va `5` ga teng uzunlikdan iborat slice bo'ladi.

4-7-rasm buni diagrammada ko'rsatadi.

<img src="img/trpl04-07.svg" width="50%" alt="Uch jadval: s ning stackdagi ma'lumotini ifodalaydigan jadval heapdagi “hello world” string ma'lumoti jadvalining 0-indeksidagi baytga ko'rsatadi. Uchinchi jadval world sliceining stackdagi ma'lumotini ifodalaydi, uning uzunligi 5 va u heapdagi ma'lumot jadvalining 6-baytiga ko'rsatadi.">

*4-7-rasm: `String` ning bir qismiga ishora qiladigan string slice*

Rustning `..` oraliq sintaksisida 0-indeksdan boshlamoqchi bo'lsangiz, ikki nuqtadan oldingi qiymatni tashlab ketish mumkin. Boshqacha aytganda, bular teng:

```rust
let s = String::from("hello");

let slice = &s[0..2];
let slice = &s[..2];
```

Xuddi shuningdek, slice `String` ning oxirgi baytini o'z ichiga olsa, oxirgi sonni tashlab ketish mumkin. Ya'ni bular teng:

```rust
let s = String::from("hello");

let len = s.len();

let slice = &s[3..len];
let slice = &s[3..];
```

Butun stringdan slice olish uchun ikkala qiymatni ham tashlab ketish mumkin. Demak, bular teng:

```rust
let s = String::from("hello");

let len = s.len();

let slice = &s[0..len];
let slice = &s[..];
```

> Eslatma: string slice oralig'ining indekslari yaroqli UTF-8 belgi chegaralariga to'g'ri kelishi kerak. Ko'p baytli belgining o'rtasidan string slice yaratmoqchi bo'lsangiz, dasturingiz xato bilan tugaydi.

Bularning hammasini hisobga olib, `first_word` ni slice qaytaradigan qilib qayta yozamiz. “String slice”ni bildiradigan tur `&str` deb yoziladi:

**Fayl nomi: src/main.rs**

```rust
fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
```

So'z oxirining indeksini xuddi 4-7-listingdagidek, bo'sh joy birinchi uchragan o'rinni qidirib topamiz. Bo'sh joyni topganda, boshlang'ich va oxirgi indeks sifatida string boshini va bo'sh joy indeksini ishlatib, string slice qaytaramiz.

Endi `first_word` ni chaqirsak, asosiy ma'lumotga bog'langan bitta qiymat olamiz. Bu qiymat slicening boshlanish nuqtasiga reference va slicedagi elementlar sonidan iborat.

Slice qaytarish `second_word` funksiyasi uchun ham ishlaydi:

```rust,ignore
fn second_word(s: &String) -> &str {
```

Endi bizda buzib qo'yish ancha qiyin bo'lgan sodda API bor, chunki kompilyator `String` ichiga olingan referencelar yaroqli qolishini ta'minlaydi. 4-8-listingdagi dasturda birinchi so'z oxirining indeksini olib, keyin stringni tozalaganimizda indeksimiz yaroqsiz bo'lib qolgan bugni eslaysizmi? O'sha kod mantiqan noto'g'ri edi, lekin darhol hech qanday xato ko'rsatmagan. Bo'shatilgan string bilan birinchi so'z indeksidan foydalanishga urinsak, muammolar keyinroq chiqardi. Slicelar bu bugni imkonsiz qiladi va kodimizda muammo borligini ancha erta bildiradi. `first_word` ning sliceli versiyasidan foydalanish kompilyatsiya xatosini beradi:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s);

    s.clear(); // xato!

    println!("the first word is: {word}");
}
```

Kompilyator xatosi:

```console
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:18:5
   |
16 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
17 |
18 |     s.clear(); // xato!
   |     ^^^^^^^^^ mutable borrow occurs here
19 |
20 |     println!("the first word is: {word}");
   |                                   ---- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

Borrowing qoidalarini eslang: biror narsaga o'zgarmas referenceimiz bo'lsa, unga o'zgaruvchan reference ham ola olmaymiz. `clear` `String` ni bo'shatishi kerak bo'lgani uchun unga o'zgaruvchan reference kerak. `clear` chaqiruvidan keyingi `println!` `word` dagi referencedan foydalanadi, shuning uchun o'zgarmas reference shu nuqtada hali faol bo'lishi kerak. Rust `clear` dagi o'zgaruvchan reference va `word` dagi o'zgarmas reference bir vaqtda mavjud bo'lishini taqiqlaydi va kompilyatsiya muvaffaqiyatsiz tugaydi. Rust APImizdan foydalanishni osonlashtiribgina qolmay, xatolarning butun bir sinfini kompilyatsiya vaqtidayoq yo'qotdi!

### String literallar ham slice

String literallar binary fayl ichida saqlanishini aytganimizni eslang. Endi slicelar haqida bilganimizdan keyin string literallarni to'g'ri tushunishimiz mumkin:

```rust
let s = "Hello, world!";
```

Bu yerda `s` ning turi `&str`: bu binary faylning o'sha aniq joyiga ko'rsatadigan slice. String literallarning o'zgarmasligi sababi ham shu: `&str` o'zgarmas reference.

<a id="string-slices-as-parameters"></a>

### String slicelar parametr sifatida

Literallardan ham, `String` qiymatlaridan ham slice olish mumkinligini bilish bizni `first_word` ning yana bir yaxshilanishiga, ya'ni uning signaturasiga olib keladi:

```rust,ignore
fn first_word(s: &String) -> &str {
```

Tajribaliroq Rustacean buning o'rniga 4-9-listingda ko'rsatilgan signaturani yozadi, chunki u bir xil funksiyani `&String` qiymatlari bilan ham, `&str` qiymatlari bilan ham ishlatish imkonini beradi.

```rust,ignore
fn first_word(s: &str) -> &str {
```

*4-9-listing: `s` parametrining turi sifatida string slice ishlatib, `first_word` funksiyasini yaxshilash*

Bizda string slice bo'lsa, uni to'g'ridan-to'g'ri bera olamiz. `String` bo'lsa, `String` ning sliceini yoki `String` ga referenceni bera olamiz. Bu moslashuvchanlik deref coercionlardan foydalanadi, bu imkoniyatni 15-bobning [“Funksiya va metodlarda deref coerciondan foydalanish”][deref-coercions] bo'limida ko'rib chiqamiz.

Funksiyani `String` ga reference o'rniga string slice oladigan qilib aniqlash hech qanday imkoniyatni yo'qotmasdan APImizni umumiyroq va foydaliroq qiladi:

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let my_string = String::from("hello world");

    // `first_word` qisman yoki to'liq `String` slicelari bilan ishlaydi.
    let word = first_word(&my_string[0..6]);
    let word = first_word(&my_string[..]);
    // `first_word` funksiyasi `String` ga referencelar bilan ham ishlaydi, ular
    // to'liq `String` slicelariga teng kuchli.
    let word = first_word(&my_string);

    let my_string_literal = "hello world";

    // `first_word` string literallarning qisman yoki to'liq slicelari bilan
    // ishlaydi.
    let word = first_word(&my_string_literal[0..6]);
    let word = first_word(&my_string_literal[..]);

    // String literallarning o'zi allaqachon string slice bo'lgani uchun
    // bu slice sintaksisisiz ham ishlaydi!
    let word = first_word(my_string_literal);
}
```

## Boshqa slicelar

String slicelar, tushunganingizdek, faqat stringlarga xos. Lekin umumiyroq slice turi ham bor. Mana bu massivni olaylik:

```rust
let a = [1, 2, 3, 4, 5];
```

Stringning bir qismiga murojaat qilmoqchi bo'lganimiz kabi, massivning bir qismiga ham murojaat qilmoqchi bo'lishimiz mumkin. Buni quyidagicha qilamiz:

```rust
let a = [1, 2, 3, 4, 5];

let slice = &a[1..3];

assert_eq!(slice, &[2, 3]);
```

Bu slicening turi `&[i32]`. U string slicelar kabi, birinchi elementga reference va uzunlikni saqlab ishlaydi. Bunday sliceni boshqa har xil to'plamlar uchun ham ishlatasiz. Bu to'plamlarni 8-bobda vectorlar haqida gaplashganda batafsil muhokama qilamiz.

## Xulosa

Ownership, borrowing va slice tushunchalari Rust dasturlarida xotira xavfsizligini kompilyatsiya vaqtida ta'minlaydi. Rust tili boshqa tizimli dasturlash tillari kabi xotiradan foydalanishni nazorat qilish imkonini beradi. Lekin ma'lumot egasi scopedan chiqqanda o'sha ma'lumotni avtomatik tozalashi tufayli, bunday nazoratga ega bo'lish uchun qo'shimcha kod yozib, uni debug qilishingiz shart emas.

Ownership Rustning ko'plab boshqa qismlari ishlashiga ta'sir qiladi, shuning uchun bu tushunchalar haqida kitobning qolgan qismida ham gaplashamiz. Endi 5-bobga o'tib, ma'lumot bo'laklarini `struct` ichida birlashtirishni ko'ramiz.

[ch13]: ch13-02-iterators.md
[ch6]: ch06-02-match.md#patterns-that-bind-to-values
[strings]: ch08-02-strings.md#storing-utf-8-encoded-text-with-strings
[deref-coercions]: ch15-02-deref.md#using-deref-coercions-in-functions-and-methods

---

[← 4.2. Referencelar va borrowing](ch04-02-references-and-borrowing.md) | [Mundarija](README.md) | [5-bob. Bog'liq ma'lumotlarni structlarga birlashtirish →](ch05-00-structs.md)
