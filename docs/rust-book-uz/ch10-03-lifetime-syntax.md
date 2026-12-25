<a id="validating-references-with-lifetimes"></a>

# 10.3. Referencelarni lifetimelar bilan tekshirish

Lifetimelar biz allaqachon ishlatib kelayotgan yana bir generic turi. Ular turda biz xohlagan xatti-harakat borligini emas, referencelar bizga kerak bo'lgan vaqtgacha yaroqli bo'lishini ta'minlaydi.

4-bobning [“Referencelar va borrowing”][references-and-borrowing] bo'limida muhokama qilmagan bir tafsilotimiz shuki, Rustda har bir referencening lifetimei bor, bu o'sha reference yaroqli bo'lgan scope. Ko'pincha turlar aniqlanganidek, lifetimelar ham ko'pincha yashirin bo'ladi va kompilyator ularni o'zi aniqlaydi. Turlarni faqat bir nechta tur bo'lishi mumkin bo'lganda yozishimiz talab qilinadi. Xuddi shunga o'xshab, referencelarning lifetimelari bir necha xil usulda bog'lanishi mumkin bo'lganda, lifetimelarni yozishimiz shart. Ishlash vaqtida ishlatiladigan haqiqiy referencelar albatta yaroqli bo'lishini ta'minlash uchun Rust bu bog'lanishlarni generic lifetime parametrlari yordamida yozishimizni talab qiladi.

Lifetimelarni yozish boshqa dasturlash tillarining aksariyatida umuman yo'q tushuncha, shuning uchun bu sizga notanish tuyuladi. Bu bobda lifetimelarni to'liq qamrab olmasak ham, tushunchaga ko'nikishingiz uchun lifetime sintaksisi uchraydigan keng tarqalgan holatlarni muhokama qilamiz.

## Osilib qolgan (dangling) referencelar

Lifetimelarning asosiy maqsadi osilib qolgan referencelarning oldini olish. Ularga ruxsat berilganida, dastur mo'ljallanganidan boshqa ma'lumotga murojaat qilgan bo'lardi. Tashqi va ichki scopei bor 10-16-listingdagi dasturni ko'ring.

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let r;

    {
        let x = 5;
        r = &x;
    }

    println!("r: {r}");
}
```

*10-16-listing: Qiymati scopedan chiqib ketgan referencedan foydalanishga urinish*

> Eslatma: 10-16, 10-17 va 10-23-listinglardagi misollar o'zgaruvchilarni boshlang'ich qiymatsiz e'lon qiladi, shuning uchun o'zgaruvchi nomi tashqi scopeda mavjud bo'ladi. Bir qarashda bu Rustda null qiymatlar yo'qligiga ziddek tuyulishi mumkin. Biroq o'zgaruvchidan unga qiymat berishdan oldin foydalanmoqchi bo'lsak, kompilyatsiya xatosini olamiz, bu esa Rust haqiqatan ham null qiymatlarga ruxsat bermasligini ko'rsatadi.

Tashqi scope boshlang'ich qiymatsiz `r` nomli o'zgaruvchini, ichki scope esa boshlang'ich qiymati `5` bo'lgan `x` nomli o'zgaruvchini e'lon qiladi. Ichki scope ichida `r` ga qiymat sifatida `x` ga referenceni berishga urinamiz. Keyin ichki scope tugaydi va `r` dagi qiymatni chiqarishga urinamiz. Bu kod kompilyatsiya bo'lmaydi, chunki `r` ishora qilayotgan qiymat biz undan foydalanishga urinishimizdan oldin scopedan chiqib ketgan. Mana xato xabari:

```console
$ cargo run
   Compiling chapter10 v0.1.0 (file:///projects/chapter10)
error[E0597]: `x` does not live long enough
 --> src/main.rs:6:13
  |
5 |         let x = 5;
  |             - binding `x` declared here
6 |         r = &x;
  |             ^^ borrowed value does not live long enough
7 |     }
  |     - `x` dropped here while still borrowed
8 |
9 |     println!("r: {r}");
  |                   - borrow later used here

For more information about this error, try `rustc --explain E0597`.
error: could not compile `chapter10` (bin "chapter10") due to 1 previous error
```

Xato xabari `x` o'zgaruvchisi “does not live long enough” (yetarlicha uzoq yashamaydi) ekanini aytadi. Sababi, ichki scope 7-qatorda tugaganda `x` scopedan chiqadi. Lekin `r` tashqi scope uchun hali ham yaroqli: uning scopei kattaroq bo'lgani uchun u “uzoqroq yashaydi” deymiz. Rust bu kodning ishlashiga ruxsat berganida, `r` `x` scopedan chiqqanda bo'shatilgan xotiraga murojaat qilgan bo'lardi va `r` bilan qilmoqchi bo'lgan hech narsamiz to'g'ri ishlamasdi. Xo'sh, Rust bu kod yaroqsizligini qanday aniqlaydi? U borrow checkerdan foydalanadi.

## Borrow checker

Rust kompilyatorida hamma borrowlar yaroqli ekanini aniqlash uchun scopelarni solishtiradigan *borrow checker* bor. 10-17-listingda 10-16-listingdagi kod ko'rsatilgan, lekin o'zgaruvchilarning lifetimelarini ko'rsatadigan annotatsiyalar bilan.

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let r;                // ---------+-- 'a
                          //          |
    {                     //          |
        let x = 5;        // -+-- 'b  |
        r = &x;           //  |       |
    }                     // -+       |
                          //          |
    println!("r: {r}");   //          |
}                         // ---------+
```

*10-17-listing: Mos ravishda `'a` va `'b` deb nomlangan `r` va `x` lifetimelarining annotatsiyalari*

Bu yerda `r` ning lifetimeini `'a` bilan, `x` ning lifetimeini `'b` bilan belgiladik. Ko'rib turganingizdek, ichki `'b` bloki tashqi `'a` lifetime blokidan ancha kichik. Kompilyatsiya vaqtida Rust ikkala lifetimening o'lchamini solishtiradi va `r` ning lifetimei `'a` ekanini, lekin u lifetimei `'b` bo'lgan xotiraga ishora qilishini ko'radi. `'b` `'a` dan qisqaroq bo'lgani uchun dastur rad etiladi: reference ishora qilayotgan narsa referencening o'zichalik uzoq yashamaydi.

10-18-listing kodni unda osilib qolgan reference bo'lmaydigan qilib tuzatadi va u hech qanday xatosiz kompilyatsiya bo'ladi.

```rust
fn main() {
    let x = 5;            // ----------+-- 'b
                          //           |
    let r = &x;           // --+-- 'a  |
                          //   |       |
    println!("r: {r}");   //   |       |
                          // --+       |
}                         // ----------+
```

*10-18-listing: Yaroqli reference, chunki ma'lumotning lifetimei referencenikidan uzunroq*

Bu yerda `x` ning lifetimei `'b`, bu holda u `'a` dan kattaroq. Demak, `r` `x` ga ishora qilishi mumkin, chunki Rust `x` yaroqli ekan, `r` dagi reference ham har doim yaroqli bo'lishini biladi.

Endi referencelarning lifetimelari qayerda ekanini va referencelar har doim yaroqli bo'lishini ta'minlash uchun Rust lifetimelarni qanday tahlil qilishini bilganingizdan keyin, funksiya parametrlari va qaytariladigan qiymatlardagi generic lifetimelarni o'rganamiz.

## Funksiyalarda generic lifetimelar

Ikkita string slicedan uzunrog'ini qaytaradigan funksiya yozamiz. Bu funksiya ikkita string slice oladi va bitta string slice qaytaradi. `longest` funksiyasini yozganimizdan keyin 10-19-listingdagi kod `The longest string is abcd` ni chiqarishi kerak.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";

    let result = longest(string1.as_str(), string2);
    println!("The longest string is {result}");
}
```

*10-19-listing: Ikkita string slicedan uzunrog'ini topish uchun `longest` funksiyasini chaqiradigan `main` funksiyasi*

E'tibor bering, funksiya stringlarni emas, reference bo'lgan string slicelarni olishini xohlaymiz, chunki `longest` funksiyasi parametrlarining ownershipini olishini xohlamaymiz. Nega 10-19-listingda ishlatgan parametrlarimiz aynan bizga kerakligi haqida batafsilroq o'qish uchun 4-bobdagi [“String slicelar parametr sifatida”][string-slices-as-parameters] bo'limiga qarang.

`longest` funksiyasini 10-20-listingda ko'rsatilganidek yozmoqchi bo'lsak, u kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}
```

*10-20-listing: Ikkita string slicedan uzunrog'ini qaytaradigan, lekin hali kompilyatsiya bo'lmaydigan `longest` funksiyasining implementatsiyasi*

Buning o'rniga lifetimelar haqida gapiradigan quyidagi xatoni olamiz:

```console
$ cargo run
   Compiling chapter10 v0.1.0 (file:///projects/chapter10)
error[E0106]: missing lifetime specifier
 --> src/main.rs:9:33
  |
9 | fn longest(x: &str, y: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `x` or `y`
help: consider introducing a named lifetime parameter
  |
9 | fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
  |           ++++     ++          ++          ++

For more information about this error, try `rustc --explain E0106`.
error: could not compile `chapter10` (bin "chapter10") due to 1 previous error
```

Yordam matni qaytarish turiga generic lifetime parametri kerakligini ko'rsatadi, chunki Rust qaytarilayotgan reference `x` ga yoki `y` ga ishora qilishini ayta olmaydi. Aslida buni biz ham bilmaymiz, chunki bu funksiya tanasidagi `if` bloki `x` ga, `else` bloki esa `y` ga reference qaytaradi!

Bu funksiyani aniqlayotganimizda, unga beriladigan aniq qiymatlarni bilmaymiz, shuning uchun `if` holati bajariladimi yoki `else` holatimi, bilmaymiz. Beriladigan referencelarning aniq lifetimelarini ham bilmaymiz, shuning uchun qaytaradigan referenceimiz har doim yaroqli bo'lishini aniqlash uchun 10-17 va 10-18-listinglarda qilganimizdek scopelarga qaray olmaymiz. Borrow checker ham buni aniqlay olmaydi, chunki u `x` va `y` ning lifetimelari qaytariladigan qiymatning lifetimei bilan qanday bog'langanini bilmaydi. Bu xatoni tuzatish uchun referencelar orasidagi bog'lanishni belgilaydigan generic lifetime parametrlarini qo'shamiz, shunda borrow checker o'z tahlilini bajara oladi.

## Lifetime annotatsiyasi sintaksisi

Lifetime annotatsiyalari hech bir referencening qancha yashashini o'zgartirmaydi. Aksincha, ular lifetimelarga ta'sir qilmasdan, bir nechta reference lifetimelarining bir-biriga munosabatini tasvirlaydi. Signaturada generic tur parametri ko'rsatilsa, funksiyalar istalgan turni qabul qila olgani kabi, generic lifetime parametri ko'rsatilsa, funksiyalar istalgan lifetimeli referencelarni qabul qila oladi.

Lifetime annotatsiyalarining sintaksisi biroz g'ayrioddiy: lifetime parametrlarining nomlari apostrof (`'`) bilan boshlanishi shart va odatda generic turlar kabi, hammasi kichik harflarda va juda qisqa bo'ladi. Ko'pchilik birinchi lifetime annotatsiyasi uchun `'a` nomini ishlatadi. Lifetime parametri annotatsiyalarini referencening `&` belgisidan keyin qo'yamiz va annotatsiyani referencening turidan bo'sh joy bilan ajratamiz.

Bir nechta misol: lifetime parametri yo'q `i32` ga reference, `'a` nomli lifetime parametri bor `i32` ga reference va lifetimei ham `'a` bo'lgan `i32` ga o'zgaruvchan reference:

```rust,ignore
&i32        // reference
&'a i32     // lifetimei ochiq ko'rsatilgan reference
&'a mut i32 // lifetimei ochiq ko'rsatilgan o'zgaruvchan reference
```

Bitta lifetime annotatsiyasining o'zi unchalik ma'no bermaydi, chunki annotatsiyalar Rustga bir nechta referencening generic lifetime parametrlari bir-biriga qanday bog'langanini aytish uchun mo'ljallangan. `longest` funksiyasi misolida lifetime annotatsiyalari bir-biriga qanday bog'lanishini ko'rib chiqamiz.

## Funksiya signaturalarida

Funksiya signaturalarida lifetime annotatsiyalaridan foydalanish uchun, generic tur parametrlari bilan qilganimizdek, generic lifetime parametrlarini funksiya nomi bilan parametrlar ro'yxati orasidagi burchak qavslar ichida e'lon qilishimiz kerak.

Signatura quyidagi cheklovni ifodalashini xohlaymiz: qaytarilgan reference ikkala parametr yaroqli bo'lgan vaqt davomida yaroqli bo'ladi. Bu parametrlar lifetimelari va qaytariladigan qiymat orasidagi bog'lanish. Lifetimeni `'a` deb nomlaymiz va keyin 10-21-listingda ko'rsatilganidek, uni har bir referencega qo'shamiz.

**Fayl nomi: src/main.rs**

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

*10-21-listing: Signaturadagi hamma referencelarning lifetimei bir xil `'a` bo'lishi shartligini ko'rsatadigan `longest` funksiyasi ta'rifi*

10-19-listingdagi `main` funksiyasi bilan ishlatganimizda, bu kod kompilyatsiya bo'lishi va biz xohlagan natijani berishi kerak.

Funksiya signaturasi endi Rustga biror `'a` lifetimei uchun funksiya ikkita parametr olishini, ularning ikkalasi ham kamida `'a` lifetimeichalik yashaydigan string slicelar ekanini aytadi. Funksiya signaturasi Rustga funksiyadan qaytarilgan string slice ham kamida `'a` lifetimeichalik yashashini aytadi. Amalda bu `longest` funksiyasi qaytargan referencening lifetimei funksiya argumentlari ishora qilgan qiymatlar lifetimelarining kichigi bilan bir xil ekanini bildiradi. Rust bu kodni tahlil qilganda aynan shu bog'lanishlardan foydalanishini xohlaymiz.

Yodda tuting, bu funksiya signaturasida lifetime parametrlarini ko'rsatganimizda, berilgan yoki qaytarilgan hech bir qiymatning lifetimeini o'zgartirmaymiz. Aksincha, borrow checker bu cheklovlarga mos kelmaydigan qiymatlarni rad etishi kerakligini ko'rsatamiz. E'tibor bering, `longest` funksiyasi `x` va `y` aynan qancha yashashini bilishi shart emas, faqat `'a` o'rniga shu signaturani qanoatlantiradigan biror scopeni qo'yish mumkinligini bilishi kerak.

Funksiyalarda lifetimelarni yozganda, annotatsiyalar funksiya tanasiga emas, funksiya signaturasiga yoziladi. Lifetime annotatsiyalari, signaturadagi turlar kabi, funksiya shartnomasining qismiga aylanadi. Funksiya signaturalarida lifetime shartnomasi bo'lgani Rust kompilyatori bajaradigan tahlilni soddalashtiradi. Funksiya annotatsiyasida yoki uni chaqirishda muammo bo'lsa, kompilyator xatolari kodimizning o'sha qismini va cheklovlarni aniqroq ko'rsata oladi. Buning o'rniga Rust kompilyatori lifetimelar bog'lanishini qanday nazarda tutganimiz haqida ko'proq o'zi xulosa qilganida, u faqat muammo sababidan ko'p qadam uzoqdagi kodimizni ko'rsata olishi mumkin edi.

`longest` ga aniq referencelarni berganimizda, `'a` o'rniga qo'yiladigan aniq lifetime `x` scopeining `y` scopei bilan ustma-ust tushadigan qismi bo'ladi. Boshqacha aytganda, `'a` generic lifetimei `x` va `y` lifetimelarining kichigiga teng aniq lifetimeni oladi. Qaytariladigan referenceni ham xuddi shu `'a` lifetime parametri bilan belgilaganimiz uchun, qaytarilgan reference ham `x` va `y` lifetimelarining kichigi davomida yaroqli bo'ladi.

Aniq lifetimelari har xil bo'lgan referencelarni berib, lifetime annotatsiyalari `longest` funksiyasini qanday cheklashini ko'ramiz. 10-22-listing oddiy misol.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let string1 = String::from("long string is long");

    {
        let string2 = String::from("xyz");
        let result = longest(string1.as_str(), string2.as_str());
        println!("The longest string is {result}");
    }
}
```

*10-22-listing: `longest` funksiyasini aniq lifetimelari har xil `String` qiymatlariga referencelar bilan ishlatish*

Bu misolda `string1` tashqi scope oxirigacha, `string2` ichki scope oxirigacha yaroqli va `result` ichki scope oxirigacha yaroqli bo'lgan narsaga ishora qiladi. Bu kodni ishga tushiring va borrow checker ma'qullashini ko'rasiz: u kompilyatsiya bo'ladi va `The longest string is long string is long` ni chiqaradi.

Keyin `result` dagi referencening lifetimei ikki argument lifetimelarining kichigi bo'lishi shartligini ko'rsatadigan misolni sinab ko'ramiz. `result` o'zgaruvchisining e'lonini ichki scopedan tashqariga ko'chiramiz, lekin `result` o'zgaruvchisiga qiymat berishni `string2` bor scope ichida qoldiramiz. Keyin `result` dan foydalanadigan `println!` ni ichki scope tugagandan keyin, ichki scopedan tashqariga ko'chiramiz. 10-23-listingdagi kod kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
    }
    println!("The longest string is {result}");
}
```

*10-23-listing: `string2` scopedan chiqib ketgandan keyin `result` dan foydalanishga urinish*

Bu kodni kompilyatsiya qilishga urinsak, mana bu xatoni olamiz:

```console
$ cargo run
   Compiling chapter10 v0.1.0 (file:///projects/chapter10)
error[E0597]: `string2` does not live long enough
 --> src/main.rs:6:44
  |
5 |         let string2 = String::from("xyz");
  |             ------- binding `string2` declared here
6 |         result = longest(string1.as_str(), string2.as_str());
  |                                            ^^^^^^^ borrowed value does not live long enough
7 |     }
  |     - `string2` dropped here while still borrowed
8 |     println!("The longest string is {result}");
  |                                      ------ borrow later used here

For more information about this error, try `rustc --explain E0597`.
error: could not compile `chapter10` (bin "chapter10") due to 1 previous error
```

Xato `result` `println!` statementi uchun yaroqli bo'lishi uchun `string2` tashqi scope oxirigacha yaroqli bo'lishi kerakligini ko'rsatadi. Rust buni biladi, chunki funksiya parametrlari va qaytariladigan qiymatlarning lifetimelarini bir xil `'a` lifetime parametri bilan belgiladik.

Inson sifatida biz bu kodga qarab, `string1` `string2` dan uzunroq ekanini va demak, `result` da `string1` ga reference bo'lishini ko'ra olamiz. `string1` hali scopedan chiqmagani uchun `string1` ga reference `println!` statementi uchun hali ham yaroqli bo'ladi. Biroq kompilyator bu holda reference yaroqli ekanini ko'ra olmaydi. Biz Rustga `longest` funksiyasi qaytargan referencening lifetimei berilgan referencelar lifetimelarining kichigi bilan bir xil deb aytdik. Shuning uchun borrow checker 10-23-listingdagi kodni yaroqsiz reference bo'lishi mumkin deb hisoblab, unga ruxsat bermaydi.

`longest` funksiyasiga beriladigan referencelarning qiymatlari va lifetimelarini hamda qaytarilgan referencedan qanday foydalanishni o'zgartirib, yana tajribalar o'ylab ko'ring. Kompilyatsiya qilishdan oldin tajribalaringiz borrow checkerdan o'tadimi yoki yo'qmi, taxmin qiling, keyin haq ekaningizni tekshiring!

## O'zaro bog'liqlik

Lifetime parametrlarini qanday ko'rsatishingiz kerakligi funksiyangiz nima qilayotganiga bog'liq. Masalan, `longest` funksiyasining implementatsiyasini eng uzun string sliceni emas, har doim birinchi parametrni qaytaradigan qilib o'zgartirsak, `y` parametrida lifetime ko'rsatishimiz shart bo'lmaydi. Quyidagi kod kompilyatsiya bo'ladi:

**Fayl nomi: src/main.rs**

```rust
fn longest<'a>(x: &'a str, y: &str) -> &'a str {
    x
}
```

`x` parametri va qaytarish turi uchun `'a` lifetime parametrini ko'rsatdik, lekin `y` parametri uchun ko'rsatmadik, chunki `y` ning lifetimei `x` ning lifetimei bilan ham, qaytariladigan qiymat bilan ham hech qanday bog'lanmagan.

Funksiyadan reference qaytarganda, qaytarish turining lifetime parametri parametrlardan birining lifetime parametriga mos kelishi kerak. Qaytarilgan reference parametrlardan biriga ishora *qilmasa*, u shu funksiya ichida yaratilgan qiymatga ishora qilishi shart. Biroq bu osilib qolgan reference bo'lardi, chunki qiymat funksiya oxirida scopedan chiqadi. `longest` funksiyasining kompilyatsiya bo'lmaydigan mana bu implementatsiyasini ko'ring:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn longest<'a>(x: &str, y: &str) -> &'a str {
    let result = String::from("really long string");
    result.as_str()
}
```

Bu yerda qaytarish turi uchun `'a` lifetime parametrini ko'rsatgan bo'lsak ham, bu implementatsiya kompilyatsiya bo'lmaydi, chunki qaytariladigan qiymatning lifetimei parametrlarning lifetimei bilan umuman bog'lanmagan. Biz oladigan xato xabari:

```console
$ cargo run
   Compiling chapter10 v0.1.0 (file:///projects/chapter10)
error[E0515]: cannot return value referencing local variable `result`
  --> src/main.rs:11:5
   |
11 |     result.as_str()
   |     ------^^^^^^^^^
   |     |
   |     returns a value referencing data owned by the current function
   |     `result` is borrowed here

For more information about this error, try `rustc --explain E0515`.
error: could not compile `chapter10` (bin "chapter10") due to 1 previous error
```

Muammo shundaki, `result` `longest` funksiyasining oxirida scopedan chiqadi va tozalanadi. Biz esa funksiyadan `result` ga reference qaytarishga ham urinyapmiz. Osilib qolgan referenceni o'zgartiradigan lifetime parametrlarini ko'rsatishning iloji yo'q va Rust osilib qolgan reference yaratishimizga yo'l qo'ymaydi. Bu holda eng yaxshi tuzatish reference emas, o'z ma'lumotiga egalik qiladigan ma'lumot turini qaytarish, shunda qiymatni tozalash uchun chaqiruvchi funksiya javobgar bo'ladi.

Oxir-oqibat lifetime sintaksisi funksiyalarning turli parametrlari va qaytariladigan qiymatlari lifetimelarini bir-biriga bog'lash haqida. Ular bog'langandan keyin Rustda xotira jihatidan xavfsiz amallarga ruxsat berish hamda osilib qolgan pointerlar yaratadigan yoki boshqacha tarzda xotira xavfsizligini buzadigan amallarni taqiqlash uchun yetarlicha ma'lumot bo'ladi.

## Struct ta'riflarida

Shu paytgacha aniqlagan structlarimizning hammasi o'z ma'lumotiga egalik qiladigan turlarni saqlaydi. Structlarni reference saqlaydigan qilib ham aniqlashimiz mumkin, lekin bunda struct ta'rifidagi har bir referencega lifetime annotatsiyasini qo'shishimiz kerak bo'ladi. 10-24-listingda string slice saqlaydigan `ImportantExcerpt` nomli struct bor.

**Fayl nomi: src/main.rs**

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let i = ImportantExcerpt {
        part: first_sentence,
    };
}
```

*10-24-listing: Reference saqlaydigan, shuning uchun lifetime annotatsiyasini talab qiladigan struct*

Bu structda string slice saqlaydigan bitta `part` maydoni bor, string slice esa reference. Generic ma'lumot turlaridagi kabi, struct ta'rifi tanasida lifetime parametridan foydalana olishimiz uchun generic lifetime parametrining nomini struct nomidan keyin burchak qavslar ichida e'lon qilamiz. Bu annotatsiya `ImportantExcerpt` instancei `part` maydonida saqlagan referencedan uzoqroq yashay olmasligini bildiradi.

Bu yerda `main` funksiyasi `novel` o'zgaruvchisi egalik qiladigan `String` ning birinchi gapiga reference saqlaydigan `ImportantExcerpt` structining instanceini yaratadi. `novel` dagi ma'lumot `ImportantExcerpt` instancei yaratilishidan oldin mavjud. Bundan tashqari, `ImportantExcerpt` scopedan chiqmaguncha `novel` scopedan chiqmaydi, shuning uchun `ImportantExcerpt` instanceidagi reference yaroqli.

## Lifetimeni tushirib qoldirish (elision)

Har bir referencening lifetimei borligini va referencelardan foydalanadigan funksiyalar yoki structlar uchun lifetime parametrlarini ko'rsatish kerakligini bilib oldingiz. Biroq 4-9-listingda lifetime annotatsiyalarisiz kompilyatsiya bo'lgan funksiyamiz bor edi, u 10-25-listingda yana ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
```

*10-25-listing: Parametri va qaytarish turi reference bo'lsa ham lifetime annotatsiyalarisiz kompilyatsiya bo'lgan, 4-9-listingda aniqlagan funksiyamiz*

Bu funksiya lifetime annotatsiyalarisiz kompilyatsiya bo'lishining sababi tarixiy: Rustning ilk versiyalarida (1.0 dan oldin) bu kod kompilyatsiya bo'lmasdi, chunki har bir referencega ochiq lifetime kerak edi. O'sha paytda funksiya signaturasi quyidagicha yozilgan bo'lardi:

```rust,ignore
fn first_word<'a>(s: &'a str) -> &'a str {
```

Ko'p Rust kodi yozilgandan keyin Rust jamoasi dasturchilar ma'lum vaziyatlarda bir xil lifetime annotatsiyalarini qayta-qayta yozayotganini aniqladi. Bu vaziyatlarni oldindan bilish mumkin edi va ular bir nechta deterministik patternga bo'ysunardi. Ishlab chiquvchilar bu patternlarni kompilyator kodiga yozdi, shunda borrow checker bu vaziyatlarda lifetimelarni o'zi aniqlay oladigan bo'ldi va ochiq annotatsiyalarga ehtiyoj qolmadi.

Rust tarixining bu qismi muhim, chunki yana ko'proq deterministik patternlar paydo bo'lib, kompilyatorga qo'shilishi mumkin. Kelajakda yanada kamroq lifetime annotatsiyalari talab qilinishi mumkin.

Rustning referencelar tahliliga yozilgan patternlar *lifetimeni tushirib qoldirish qoidalari* (lifetime elision rules) deb ataladi. Bular dasturchilar amal qilishi kerak bo'lgan qoidalar emas, balki kompilyator ko'rib chiqadigan maxsus holatlar to'plami. Kodingiz shu holatlarga mos kelsa, lifetimelarni ochiq yozishingiz shart emas.

Tushirib qoldirish qoidalari hamma narsani aniqlab bermaydi. Rust qoidalarni qo'llagandan keyin ham referencelarning lifetimelari haqida noaniqlik qolsa, kompilyator qolgan referencelarning lifetimei qanday bo'lishini taxmin qilmaydi. Taxmin qilish o'rniga kompilyator lifetime annotatsiyalarini qo'shib hal qilishingiz mumkin bo'lgan xato beradi.

Funksiya yoki metod parametrlaridagi lifetimelar *kirish lifetimelari* (input lifetimes), qaytariladigan qiymatlardagi lifetimelar esa *chiqish lifetimelari* (output lifetimes) deb ataladi.

Ochiq annotatsiyalar bo'lmaganda, kompilyator referencelarning lifetimelarini aniqlash uchun uchta qoidadan foydalanadi. Birinchi qoida kirish lifetimelariga, ikkinchi va uchinchi qoidalar chiqish lifetimelariga tegishli. Kompilyator uchala qoidaning oxiriga yetib borsa-yu, lifetimeini aniqlay olmagan referencelar qolsa, u xato bilan to'xtaydi. Bu qoidalar `fn` ta'riflariga ham, `impl` bloklariga ham tegishli.

Birinchi qoida shuki, kompilyator reference bo'lgan har bir parametrga lifetime parametri beradi. Boshqacha aytganda, bitta parametrli funksiya bitta lifetime parametri oladi: `fn foo<'a>(x: &'a i32)`; ikkita parametrli funksiya ikkita alohida lifetime parametri oladi: `fn foo<'a, 'b>(x: &'a i32, y: &'b i32)`; va hokazo.

Ikkinchi qoida shuki, kirish lifetime parametri aynan bitta bo'lsa, o'sha lifetime hamma chiqish lifetime parametrlariga beriladi: `fn foo<'a>(x: &'a i32) -> &'a i32`.

Uchinchi qoida shuki, kirish lifetime parametrlari bir nechta bo'lib, bu metod bo'lgani uchun ulardan biri `&self` yoki `&mut self` bo'lsa, `self` ning lifetimei hamma chiqish lifetime parametrlariga beriladi. Bu uchinchi qoida metodlarni o'qish va yozishni ancha yoqimli qiladi, chunki kamroq belgi kerak bo'ladi.

O'zimizni kompilyator deb tasavvur qilaylik. 10-25-listingdagi `first_word` funksiyasi signaturasidagi referencelarning lifetimelarini aniqlash uchun shu qoidalarni qo'llaymiz. Signatura referencelar bilan bog'langan hech qanday lifetimesiz boshlanadi:

```rust,ignore
fn first_word(s: &str) -> &str {
```

Keyin kompilyator har bir parametr o'z lifetimeini olishini aytadigan birinchi qoidani qo'llaydi. Odatdagidek uni `'a` deb ataymiz, demak, endi signatura quyidagicha:

```rust,ignore
fn first_word<'a>(s: &'a str) -> &str {
```

Ikkinchi qoida ham qo'llanadi, chunki kirish lifetimei aynan bitta. Ikkinchi qoidaga ko'ra, bitta kirish parametrining lifetimei chiqish lifetimeiga beriladi, shuning uchun signatura endi quyidagicha:

```rust,ignore
fn first_word<'a>(s: &'a str) -> &'a str {
```

Endi bu funksiya signaturasidagi hamma referencelarning lifetimei bor va kompilyator dasturchidan bu funksiya signaturasida lifetimelarni yozishni talab qilmasdan tahlilini davom ettira oladi.

Yana bir misolni ko'ramiz, bu safar 10-20-listingda u bilan ishlashni boshlaganimizda lifetime parametrlari bo'lmagan `longest` funksiyasidan foydalanamiz:

```rust,ignore
fn longest(x: &str, y: &str) -> &str {
```

Birinchi qoidani qo'llaymiz: har bir parametr o'z lifetimeini oladi. Bu safar bitta emas, ikkita parametrimiz bor, shuning uchun ikkita lifetimeimiz bo'ladi:

```rust,ignore
fn longest<'a, 'b>(x: &'a str, y: &'b str) -> &str {
```

Ko'rib turganingizdek, ikkinchi qoida qo'llanmaydi, chunki kirish lifetimei bittadan ko'p. Uchinchi qoida ham qo'llanmaydi, chunki `longest` metod emas, funksiya, shuning uchun parametrlarning hech biri `self` emas. Uchala qoidani ko'rib chiqqandan keyin ham qaytarish turining lifetimei qandayligini aniqlay olmadik. 10-20-listingdagi kodni kompilyatsiya qilishga urinib, xato olganimizning sababi shu: kompilyator lifetimeni tushirib qoldirish qoidalarini ko'rib chiqdi, lekin baribir signaturadagi referencelarning hamma lifetimelarini aniqlay olmadi.

Uchinchi qoida aslida faqat metod signaturalarida qo'llangani uchun, keyin lifetimelarni shu kontekstda ko'rib chiqamiz va uchinchi qoida tufayli nega metod signaturalarida lifetimelarni ko'pincha yozish shart emasligini ko'ramiz.

## Metod ta'riflarida

Lifetimelari bor structda metodlar yozganimizda, 10-11-listingda ko'rsatilganidek, generic tur parametrlari bilan bir xil sintaksisdan foydalanamiz. Lifetime parametrlarini qayerda e'lon qilishimiz va ishlatishimiz ular struct maydonlariga bog'liqmi yoki metod parametrlari va qaytariladigan qiymatlarga bog'liqmi, shunga qarab belgilanadi.

Struct maydonlarining lifetime nomlari har doim `impl` kalit so'zidan keyin e'lon qilinishi va keyin struct nomidan so'ng ishlatilishi kerak, chunki bu lifetimelar struct turining qismi.

`impl` bloki ichidagi metod signaturalarida referencelar struct maydonlaridagi referencelarning lifetimeiga bog'langan yoki mustaqil bo'lishi mumkin. Bundan tashqari, lifetimeni tushirib qoldirish qoidalari tufayli metod signaturalarida ko'pincha lifetime annotatsiyalari kerak bo'lmaydi. 10-24-listingda aniqlagan `ImportantExcerpt` nomli struct yordamida bir nechta misolni ko'rib chiqamiz.

Avval yagona parametri `self` ga reference bo'lgan va hech narsaga reference bo'lmagan `i32` qiymatini qaytaradigan `level` nomli metoddan foydalanamiz:

```rust,ignore
impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
}
```

`impl` dan keyin lifetime parametrini e'lon qilish va uni tur nomidan keyin ishlatish shart, lekin birinchi tushirib qoldirish qoidasi tufayli `self` ga referencening lifetimeini yozishimiz shart emas.

Uchinchi lifetimeni tushirib qoldirish qoidasi qo'llanadigan misol:

```rust,ignore
impl<'a> ImportantExcerpt<'a> {
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {announcement}");
        self.part
    }
}
```

Bu yerda ikkita kirish lifetimei bor, shuning uchun Rust birinchi lifetimeni tushirib qoldirish qoidasini qo'llab, `&self` ga ham, `announcement` ga ham o'z lifetimeini beradi. Keyin parametrlardan biri `&self` bo'lgani uchun qaytarish turi `&self` ning lifetimeini oladi va hamma lifetimelar aniqlangan bo'ladi.

## Static lifetime

Muhokama qilishimiz kerak bo'lgan maxsus lifetimelardan biri `'static`, u tegishli reference dasturning butun ishlash davomida yashashi *mumkinligini* bildiradi. Hamma string literallarning lifetimei `'static`, uni quyidagicha yozishimiz mumkin:

```rust
let s: &'static str = "I have a static lifetime.";
```

Bu stringning matni to'g'ridan-to'g'ri dasturning binary faylida saqlanadi, u esa har doim mavjud. Shuning uchun hamma string literallarning lifetimei `'static`.

Xato xabarlarida `'static` lifetimeidan foydalanish taklifini ko'rishingiz mumkin. Lekin reference uchun lifetime sifatida `'static` ni ko'rsatishdan oldin, bu reference haqiqatan ham dasturingizning butun umri davomida yashaydimi va siz shuni xohlaysizmi, o'ylab ko'ring. Ko'pincha `'static` lifetimeini taklif qiladigan xato xabari osilib qolgan reference yaratishga urinishdan yoki mavjud lifetimelar mos kelmasligidan kelib chiqadi. Bunday hollarda yechim `'static` lifetimeini ko'rsatish emas, o'sha muammolarni tuzatish.

## Generic tur parametrlari, trait boundlar va lifetimelar birgalikda

Generic tur parametrlari, trait boundlar va lifetimelarni bitta funksiyada birga ko'rsatish sintaksisini qisqacha ko'rib chiqamiz!

```rust
use std::fmt::Display;

fn longest_with_an_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str
where
    T: Display,
{
    println!("Announcement! {ann}");
    if x.len() > y.len() { x } else { y }
}
```

Bu 10-21-listingdagi ikkita string slicedan uzunrog'ini qaytaradigan `longest` funksiyasi. Lekin endi unda `T` generic turidagi `ann` nomli qo'shimcha parametr bor, uning o'rnida `where` bandida ko'rsatilganidek, `Display` traitini implement qiladigan istalgan tur bo'lishi mumkin. Bu qo'shimcha parametr `{}` yordamida chiqariladi, shuning uchun `Display` trait boundi zarur. Lifetimelar genericning bir turi bo'lgani uchun, `'a` lifetime parametri va `T` generic tur parametrining e'lonlari funksiya nomidan keyingi burchak qavslar ichidagi bitta ro'yxatga yoziladi.

## Xulosa

Bu bobda ko'p narsani ko'rib chiqdik! Endi generic tur parametrlari, traitlar va trait boundlar hamda generic lifetime parametrlarini bilganingizdan keyin, ko'plab har xil vaziyatlarda ishlaydigan, takrorlanmaydigan kod yozishga tayyorsiz. Generic tur parametrlari kodni har xil turlarga qo'llash imkonini beradi. Traitlar va trait boundlar turlar generic bo'lsa ham, ularda kodga kerakli xatti-harakat bo'lishini ta'minlaydi. Bu moslashuvchan kodda osilib qolgan referencelar bo'lmasligini ta'minlash uchun lifetime annotatsiyalaridan qanday foydalanishni o'rgandingiz. Bu tahlilning hammasi kompilyatsiya vaqtida bajariladi va ishlash vaqtidagi tezlikka ta'sir qilmaydi!

Ishonsangiz-ishonmasangiz, bu bobda muhokama qilgan mavzularimizda o'rganadigan yana ko'p narsa bor: 18-bobda traitlardan foydalanishning yana bir usuli bo'lgan trait objectlar muhokama qilinadi. Lifetime annotatsiyalari bilan bog'liq, faqat juda ilg'or vaziyatlarda kerak bo'ladigan murakkabroq holatlar ham bor, ular uchun [Rust Reference][reference] ni o'qishingiz kerak. Lekin keyin kodingiz kerakli tarzda ishlayotganiga ishonch hosil qilishingiz uchun Rustda testlar yozishni o'rganasiz.

[references-and-borrowing]: ch04-02-references-and-borrowing.md#references-and-borrowing
[string-slices-as-parameters]: ch04-03-slices.md#string-slices-as-parameters
[reference]: https://doc.rust-lang.org/reference/trait-bounds.html

---

[← 10.2. Umumiy xatti-harakatni traitlar bilan belgilash](ch10-02-traits.md) | [Mundarija](README.md) | [11-bob. Avtomatik testlar yozish →](ch11-00-testing.md)
