<a id="references-and-borrowing"></a>

# 4.2. Referencelar va borrowing

4-5-listingdagi tuple kodining muammosi shundaki, `calculate_length` chaqiruvidan keyin ham `String` dan foydalana olishimiz uchun `String` ni chaqiruvchi funksiyaga qaytarishimiz kerak, chunki `String` `calculate_length` ga ko'chirilgan edi. Buning o'rniga `String` qiymatiga reference berishimiz mumkin. Reference pointerga o'xshaydi: u manzil bo'lib, o'sha manzilda saqlangan ma'lumotga borish uchun undan foydalanamiz. Bu ma'lumotning egasi esa boshqa bir o'zgaruvchi. Pointerdan farqli ravishda, reference butun hayoti davomida ma'lum turdagi yaroqli qiymatga ko'rsatishi kafolatlangan.

Qiymatning ownershipini olish o'rniga, parametr sifatida obyektga reference oladigan `calculate_length` funksiyasini quyidagicha aniqlab, ishlatasiz:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let s1 = String::from("hello");

    let len = calculate_length(&s1);

    println!("The length of '{s1}' is {len}.");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}
```

Birinchidan, e'tibor bering, o'zgaruvchi e'lonidagi va funksiya qaytaradigan qiymatdagi hamma tuple kodi yo'qoldi. Ikkinchidan, `calculate_length` ga `&s1` ni berayotganimizga va uning ta'rifida `String` emas, `&String` olayotganimizga e'tibor bering. Bu ampersandlar referencelarni bildiradi va ular qiymatning ownershipini olmasdan unga murojaat qilish imkonini beradi. 4-6-rasm bu tushunchani tasvirlaydi.

![Uch jadval: s jadvalida faqat s1 jadvaliga ko'rsatuvchi pointer bor. s1 jadvalida s1 ning stackdagi ma'lumoti bor va u heapdagi string ma'lumotiga ko'rsatadi.](img/trpl04-06.svg)

*4-6-rasm: `String` turidagi `s1` ga ko'rsatayotgan `&String` turidagi `s` diagrammasi*

> Eslatma: `&` yordamida reference olishning teskarisi *dereference qilish* (dereferencing) bo'lib, u `*` dereference operatori bilan bajariladi. Dereference operatorining ba'zi qo'llanishlarini 8-bobda ko'ramiz, tafsilotlarini esa 15-bobda muhokama qilamiz.

Bu yerdagi funksiya chaqiruviga yaqinroqdan qaraymiz:

```rust,ignore
    let s1 = String::from("hello");

    let len = calculate_length(&s1);
```

`&s1` sintaksisi `s1` qiymatiga *ishora qiladigan*, lekin unga egalik qilmaydigan reference yaratish imkonini beradi. Reference unga egalik qilmagani uchun, reference ishlatilmay qolganda u ko'rsatayotgan qiymat drop qilinmaydi.

Xuddi shuningdek, funksiya signaturasi `s` parametrining turi reference ekanini bildirish uchun `&` dan foydalanadi. Tushuntiruvchi izohlar qo'shamiz:

```rust
fn calculate_length(s: &String) -> usize { // s Stringga reference
    s.len()
} // Bu yerda s scopedan chiqadi. Lekin s o'zi ishora qiladigan qiymatning
  // egasi bo'lmagani uchun String drop qilinmaydi.
```

`s` o'zgaruvchisi yaroqli bo'lgan scope har qanday funksiya parametrining scopei bilan bir xil, lekin `s` ishlatilmay qolganda reference ko'rsatayotgan qiymat drop qilinmaydi, chunki `s` da ownership yo'q. Funksiyalarda parametr sifatida haqiqiy qiymatlar o'rniga referencelar bo'lsa, ownershipni qaytarish uchun qiymatlarni qaytarishimiz shart emas, chunki ownership bizda umuman bo'lmagan.

Reference yaratish amalini *borrowing* (qarzga olish) deb ataymiz. Hayotdagi kabi, biror narsa kimningdir mulki bo'lsa, uni undan qarzga olishingiz mumkin. Ishingiz tugagach, uni qaytarib berishingiz kerak. U sizniki emas.

Xo'sh, borrow qilgan narsamizni o'zgartirmoqchi bo'lsak nima bo'ladi? 4-6-listingdagi kodni sinab ko'ring. Oldindan aytib qo'yamiz: u ishlamaydi!

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let s = String::from("hello");

    change(&s);
}

fn change(some_string: &String) {
    some_string.push_str(", world");
}
```

*4-6-listing: Borrow qilingan qiymatni o'zgartirishga urinish*

Mana xato:

```console
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0596]: cannot borrow `*some_string` as mutable, as it is behind a `&` reference
 --> src/main.rs:8:5
  |
8 |     some_string.push_str(", world");
  |     ^^^^^^^^^^^ `some_string` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
7 | fn change(some_string: &mut String) {
  |                         +++

For more information about this error, try `rustc --explain E0596`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

O'zgaruvchilar standart holatda o'zgarmas bo'lgani kabi, referencelar ham shunday. Bizda referencei bor narsani o'zgartirishga ruxsat yo'q.

## O'zgaruvchan (mutable) referencelar

4-6-listingdagi kodni *o'zgaruvchan reference* (mutable reference) ishlatadigan bir nechta kichik o'zgarish bilan tuzatib, borrow qilingan qiymatni o'zgartiradigan qilishimiz mumkin:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let mut s = String::from("hello");

    change(&mut s);
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
```

Avval `s` ni `mut` qilamiz. Keyin `change` funksiyasini chaqirgan joyda `&mut s` bilan o'zgaruvchan reference yaratamiz va funksiya signaturasini `some_string: &mut String` bilan o'zgaruvchan reference qabul qiladigan qilib yangilaymiz. Bu `change` funksiyasi borrow qilgan qiymatini o'zgartirishini juda aniq ko'rsatadi.

O'zgaruvchan referencelarning bitta katta cheklovi bor: qiymatga o'zgaruvchan referenceingiz bo'lsa, o'sha qiymatga boshqa hech qanday reference bo'lishi mumkin emas. `s` ga ikkita o'zgaruvchan reference yaratishga urinadigan mana bu kod ishlamaydi:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let mut s = String::from("hello");

    let r1 = &mut s;
    let r2 = &mut s;

    println!("{r1}, {r2}");
```

Mana xato:

```console
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:5:14
  |
4 |     let r1 = &mut s;
  |              ------ first mutable borrow occurs here
5 |     let r2 = &mut s;
  |              ^^^^^^ second mutable borrow occurs here
6 |
7 |     println!("{r1}, {r2}");
  |                -- first borrow later used here

For more information about this error, try `rustc --explain E0499`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

Bu xato kod noto'g'ri ekanini aytadi, chunki `s` ni bir vaqtning o'zida bir martadan ko'p o'zgaruvchan qilib borrow qilib bo'lmaydi. Birinchi o'zgaruvchan borrow `r1` da va u `println!` da ishlatilguncha davom etishi kerak. Lekin bu o'zgaruvchan reference yaratilishi bilan ishlatilishi orasida `r2` da `r1` bilan bir xil ma'lumotni borrow qiladigan yana bitta o'zgaruvchan reference yaratishga urindik.

Bir vaqtning o'zida bir xil ma'lumotga bir nechta o'zgaruvchan reference bo'lishiga yo'l qo'ymaydigan bu cheklov o'zgartirishga ruxsat beradi, lekin juda nazoratli tarzda. Yangi Rustaceanlar aynan shu narsa bilan qiynaladi, chunki aksariyat tillar xohlagan paytda o'zgartirishga imkon beradi. Bu cheklovning foydasi shuki, Rust data racelarning oldini kompilyatsiya vaqtida oladi. *Data race* (ma'lumotlar poygasi) race conditionga o'xshaydi va mana bu uch narsa birga yuz berganda sodir bo'ladi:

- Ikki yoki undan ko'p pointer bir vaqtning o'zida bir xil ma'lumotga murojaat qiladi.
- Pointerlarning kamida bittasi ma'lumotga yozish uchun ishlatilyapti.
- Ma'lumotga murojaatni sinxronlashtiradigan hech qanday mexanizm ishlatilmayapti.

Data racelar aniqlanmagan xatti-harakatga (undefined behavior) olib keladi, ularni ishlash vaqtida topmoqchi bo'lsangiz, aniqlash va tuzatish qiyin bo'lishi mumkin. Rust data race bor kodni kompilyatsiya qilishdan bosh tortib, bu muammoning oldini oladi!

Har doimgidek, jingalak qavslar bilan yangi scope yaratib, bir nechta o'zgaruvchan reference bo'lishiga imkon berish mumkin, faqat ular *bir vaqtda* bo'lmasligi kerak:

```rust
    let mut s = String::from("hello");

    {
        let r1 = &mut s;
    } // r1 shu yerda scopedan chiqadi, demak, bemalol yangi reference yarata olamiz.

    let r2 = &mut s;
```

Rust o'zgaruvchan va o'zgarmas referencelarni birga ishlatish uchun ham shunga o'xshash qoidani talab qiladi. Bu kod xato beradi:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let mut s = String::from("hello");

    let r1 = &s; // muammo yo'q
    let r2 = &s; // muammo yo'q
    let r3 = &mut s; // KATTA MUAMMO

    println!("{r1}, {r2}, and {r3}");
```

Mana xato:

```console
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
 --> src/main.rs:6:14
  |
4 |     let r1 = &s; // muammo yo'q
  |              -- immutable borrow occurs here
5 |     let r2 = &s; // muammo yo'q
6 |     let r3 = &mut s; // KATTA MUAMMO
  |              ^^^^^^ mutable borrow occurs here
7 |
8 |     println!("{r1}, {r2}, and {r3}");
  |                -- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

Uh! Bir xil qiymatga o'zgarmas referenceimiz bo'lib turganda, o'zgaruvchan referenceimiz *ham* bo'lishi mumkin emas.

O'zgarmas referencedan foydalanayotganlar qiymat ular ishlatib turgan paytda birdan o'zgarib qolishini kutmaydi! Lekin bir nechta o'zgarmas referencega ruxsat beriladi, chunki ma'lumotni faqat o'qiyotganlarning hech biri boshqalarning uni o'qishiga ta'sir qila olmaydi.

E'tibor bering, referencening scopei u paydo bo'lgan joydan boshlanib, u oxirgi marta ishlatilgan joygacha davom etadi. Masalan, mana bu kod kompilyatsiya bo'ladi, chunki o'zgarmas referencelar oxirgi marta o'zgaruvchan reference paydo bo'lishidan oldin, `println!` da ishlatilgan:

```rust
    let mut s = String::from("hello");

    let r1 = &s; // muammo yo'q
    let r2 = &s; // muammo yo'q
    println!("{r1} and {r2}");
    // r1 va r2 o'zgaruvchilari shu joydan keyin ishlatilmaydi.

    let r3 = &mut s; // muammo yo'q
    println!("{r3}");
```

`r1` va `r2` o'zgarmas referencelarining scopelari ular oxirgi marta ishlatilgan `println!` dan keyin, ya'ni `r3` o'zgaruvchan referencei yaratilishidan oldin tugaydi. Bu scopelar ustma-ust tushmaydi, shuning uchun bu kodga ruxsat beriladi: kompilyator scope tugashidan oldingi nuqtadayoq reference endi ishlatilmayotganini ayta oladi.

Borrowing xatolari ba'zan asabga tegsa ham, yodda tuting: bu Rust kompilyatori ehtimoliy bugni erta (ishlash vaqtida emas, kompilyatsiya vaqtida) ko'rsatib, muammo aynan qayerda ekanini bildirayotgani. Shunda ma'lumotingiz nega siz o'ylagandek emasligini qidirib o'tirishingiz shart bo'lmaydi.

<a id="dangling-references"></a>

## Osilib qolgan (dangling) referencelar

Pointerlari bor tillarda xotirani bo'shatib, unga ko'rsatuvchi pointerni saqlab qolish orqali xato bilan *osilib qolgan pointer* (dangling pointer) yaratib qo'yish oson. Bu allaqachon boshqaga berilgan bo'lishi mumkin bo'lgan xotira joyiga ko'rsatadigan pointer. Rustda esa kompilyator referencelar hech qachon osilib qolmasligini kafolatlaydi: biror ma'lumotga referenceingiz bo'lsa, kompilyator ma'lumot unga bo'lgan referencedan oldin scopedan chiqib ketmasligini ta'minlaydi.

Rust kompilyatsiya xatosi bilan bularning oldini qanday olishini ko'rish uchun osilib qolgan reference yaratishga urinib ko'ramiz:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let reference_to_nothing = dangle();
}

fn dangle() -> &String {
    let s = String::from("hello");

    &s
}
```

Mana xato:

```console
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0106]: missing lifetime specifier
 --> src/main.rs:5:16
  |
5 | fn dangle() -> &String {
  |                ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
5 | fn dangle() -> &'static String {
  |                 +++++++
help: instead, you are more likely to want to return an owned value
  |
5 - fn dangle() -> &String {
5 + fn dangle() -> String {
  |

For more information about this error, try `rustc --explain E0106`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

Bu xato xabari hali ko'rib chiqmagan imkoniyatni, ya'ni lifetimelarni tilga oladi. Lifetimelarni 10-bobda batafsil muhokama qilamiz. Lekin lifetimelar haqidagi qismlarini hisobga olmasangiz, xabarda bu kod nega muammo ekanining kaliti bor:

```text
this function's return type contains a borrowed value, but there is no value
for it to be borrowed from
```

`dangle` kodimizning har bir bosqichida aynan nima sodir bo'layotganiga yaqinroqdan qaraymiz:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn dangle() -> &String { // dangle Stringga reference qaytaradi

    let s = String::from("hello"); // s yangi String

    &s // String bo'lgan s ga reference qaytaramiz
} // Bu yerda s scopedan chiqadi va drop qilinadi, demak, uning xotirasi yo'qoladi.
  // Xavfli!
```

`s` `dangle` ichida yaratilgani uchun `dangle` kodi tugaganda `s` bo'shatiladi. Lekin biz unga reference qaytarishga urindik. Demak, bu reference yaroqsiz `String` ga ko'rsatib qoladi. Bu yaxshi emas! Rust bunga yo'l qo'ymaydi.

Bu yerda yechim `String` ni to'g'ridan-to'g'ri qaytarish:

```rust
fn no_dangle() -> String {
    let s = String::from("hello");

    s
}
```

Bu hech qanday muammosiz ishlaydi. Ownership tashqariga ko'chiriladi va hech narsa bo'shatilmaydi.

## Reference qoidalari

Referencelar haqida muhokama qilganlarimizni takrorlaymiz:

- Istalgan paytda sizda *yoki* bitta o'zgaruvchan reference, *yoki* istalgancha o'zgarmas referencelar bo'lishi mumkin.
- Referencelar har doim yaroqli bo'lishi kerak.

Keyin referencening boshqa turini, ya'ni slicelarni ko'rib chiqamiz.

---

[← 4.1. Ownership nima?](ch04-01-what-is-ownership.md) | [Mundarija](README.md) | [4.3. Slice turi →](ch04-03-slices.md)
