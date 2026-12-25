# 15.1. Heapdagi ma'lumotga `Box<T>` bilan ishora qilish

Eng sodda smart pointer box, uning turi `Box<T>` deb yoziladi. *Boxlar* ma'lumotni stackda emas, heapda saqlash imkonini beradi. Stackda heapdagi ma'lumotga pointer qoladi. Stack va heap orasidagi farqni takrorlash uchun 4-bobga qarang.

Boxlarning ma'lumotini stack o'rniga heapda saqlashdan boshqa tezlikka oid qo'shimcha xarajati yo'q. Lekin ularning ko'p qo'shimcha imkoniyatlari ham yo'q. Ulardan ko'pincha quyidagi vaziyatlarda foydalanasiz:

- O'lchamini kompilyatsiya vaqtida bilib bo'lmaydigan turingiz bo'lsa va shu turdagi qiymatni aniq o'lcham talab qiladigan kontekstda ishlatmoqchi bo'lsangiz
- Katta hajmdagi ma'lumotingiz bo'lsa va uning ownershipini o'tkazmoqchi bo'lib, bunda ma'lumot nusxalanmasligini ta'minlamoqchi bo'lsangiz
- Qiymatga egalik qilmoqchi bo'lsangiz va siz uchun uning ma'lum turda bo'lishi emas, faqat ma'lum traitni implement qiladigan tur bo'lishi muhim bo'lsa

Birinchi vaziyatni [“Boxlar yordamida rekursiv turlar yaratish”](#enabling-recursive-types-with-boxes) bo'limida ko'rsatamiz. Ikkinchi holatda katta hajmdagi ma'lumotning ownershipini o'tkazish uzoq vaqt olishi mumkin, chunki ma'lumot stackda nusxalanadi. Bu vaziyatda tezlikni oshirish uchun katta hajmdagi ma'lumotni boxda heapda saqlashimiz mumkin. Shunda stackda faqat kichik hajmdagi pointer ma'lumoti nusxalanadi, u ishora qilayotgan ma'lumot esa heapda bir joyda qoladi. Uchinchi holat *trait object* deb ataladi va 18-bobning [“Umumiy xatti-harakatni trait objectlar bilan abstraksiyalash”][trait-objects] bo'limi shu mavzuga bag'ishlangan. Demak, bu yerda o'rganganingizni o'sha bo'limda yana qo'llaysiz!

## Ma'lumotni heapda saqlash

`Box<T>` ning heapda saqlash uchun ishlatilishini muhokama qilishdan oldin, sintaksisni va `Box<T>` ichida saqlangan qiymatlar bilan qanday ishlashni ko'rib chiqamiz.

15-1-listingda `i32` qiymatini heapda saqlash uchun boxdan qanday foydalanish ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let b = Box::new(5);
    println!("b = {b}");
}
```

*15-1-listing: Box yordamida `i32` qiymatini heapda saqlash*

`b` o'zgaruvchisini heapda joylashgan `5` qiymatini ko'rsatadigan `Box` qiymatiga ega qilib aniqlaymiz. Bu dastur `b = 5` ni chiqaradi. Bu holda boxdagi ma'lumotga xuddi u stackda bo'lgandagidek murojaat qila olamiz. O'z ma'lumotiga egalik qiladigan har qanday qiymat kabi, `b` `main` oxirida scopedan chiqqani kabi, box scopedan chiqqanda uning xotirasi bo'shatiladi. Ham boxning (stackda saqlangan), ham u ko'rsatadigan ma'lumotning (heapda saqlangan) xotirasi bo'shatiladi.

Bitta qiymatni heapga joylash unchalik foydali emas, shuning uchun boxlarning o'zidan bu tarzda ko'p foydalanmaysiz. Bitta `i32` kabi qiymatlarni standart holatda saqlanadigan joyida, stackda saqlash ko'pchilik vaziyatlarda mosroq. Boxlar bo'lmaganda aniqlashimizga ruxsat berilmaydigan turlarni boxlar yordamida aniqlash mumkin bo'lgan holatni ko'rib chiqamiz.

<a id="enabling-recursive-types-with-boxes"></a>

## Boxlar yordamida rekursiv turlar yaratish

*Rekursiv tur* (recursive type) qiymatining qismi sifatida xuddi shu turdagi boshqa qiymat bo'lishi mumkin. Rekursiv turlar muammo tug'diradi, chunki Rust tur qancha joy egallashini kompilyatsiya vaqtida bilishi kerak. Biroq rekursiv turlar qiymatlarining ichma-ich joylashishi nazariy jihatdan cheksiz davom etishi mumkin, shuning uchun Rust qiymatga qancha joy kerakligini bila olmaydi. Boxlarning o'lchami ma'lum bo'lgani uchun, rekursiv tur ta'rifiga box qo'yib, rekursiv turlarni yaratishimiz mumkin.

Rekursiv turga misol sifatida cons listni o'rganamiz. Bu funksional dasturlash tillarida ko'p uchraydigan ma'lumot turi. Biz aniqlaydigan cons list turi rekursiyasini hisobga olmaganda sodda, shuning uchun biz ishlaydigan misoldagi tushunchalar rekursiv turlar bilan bog'liq murakkabroq vaziyatlarga duch kelganingizda har doim foydali bo'ladi.

### Cons listni tushunish

*Cons list* Lisp dasturlash tili va uning lahjalaridan kelib chiqqan ma'lumot tuzilmasi, ichma-ich juftliklardan iborat va bog'langan ro'yxatning (linked list) Lispdagi versiyasi. Uning nomi Lispdagi `cons` funksiyasidan (*construct function* so'zlarining qisqartmasi) kelib chiqqan, bu funksiya o'zining ikki argumentidan yangi juftlik tuzadi. Qiymat va boshqa juftlikdan iborat juftlikda `cons` ni chaqirib, rekursiv juftliklardan iborat cons listlarni tuza olamiz.

Masalan, `1, 2, 3` ro'yxati bor cons listning har bir juftligi qavslar ichida yozilgan psevdokod ko'rinishi:

```text
(1, (2, (3, Nil)))
```

Cons listdagi har bir elementda ikkita narsa bor: joriy elementning qiymati va keyingi element. Ro'yxatning oxirgi elementida faqat `Nil` deb ataladigan qiymat bor va keyingi element yo'q. Cons list `cons` funksiyasini rekursiv chaqirish orqali hosil qilinadi. Rekursiyaning asosiy holatini bildiradigan qabul qilingan nom `Nil`. E'tibor bering, bu 6-bobda muhokama qilingan, yaroqsiz yoki yo'q qiymat bo'lgan “null” yoki “nil” tushunchasi bilan bir xil emas.

Cons list Rustda ko'p ishlatiladigan ma'lumot tuzilmasi emas. Rustda elementlar ro'yxatingiz bo'lsa, ko'pincha `Vec<T>` yaxshiroq tanlov. Boshqa, murakkabroq rekursiv ma'lumot turlari esa turli vaziyatlarda *foydali*, lekin bu bobda cons listdan boshlab, boxlar rekursiv ma'lumot turini aniqlashga qanday imkon berishini ko'p chalg'imasdan o'rganishimiz mumkin.

15-2-listingda cons list uchun enum ta'rifi bor. E'tibor bering, bu kod hali kompilyatsiya bo'lmaydi, chunki `List` turining o'lchami ma'lum emas, buni ko'rsatamiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
enum List {
    Cons(i32, List),
    Nil,
}
```

*15-2-listing: `i32` qiymatlarining cons list ma'lumot tuzilmasini ifodalaydigan enumni aniqlashga birinchi urinish*

> Eslatma: bu misol uchun faqat `i32` qiymatlarini saqlaydigan cons list yozyapmiz. 10-bobda muhokama qilganimizdek, istalgan turdagi qiymatlarni saqlay oladigan cons list turini aniqlash uchun uni genericlar yordamida yozishimiz ham mumkin edi.

`1, 2, 3` ro'yxatini saqlash uchun `List` turidan foydalanish 15-3-listingdagi kodga o'xshaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
// --snip--

use crate::List::{Cons, Nil};

fn main() {
    let list = Cons(1, Cons(2, Cons(3, Nil)));
}
```

*15-3-listing: `1, 2, 3` ro'yxatini saqlash uchun `List` enumidan foydalanish*

Birinchi `Cons` qiymati `1` ni va boshqa `List` qiymatini saqlaydi. Bu `List` qiymati `2` ni va boshqa `List` qiymatini saqlaydigan yana bir `Cons` qiymati. Bu `List` qiymati `3` ni va `List` qiymatini saqlaydigan yana bitta `Cons` qiymati, uning ichidagi oxirgi qiymat esa ro'yxat tugaganini bildiradigan, rekursiv bo'lmagan `Nil` varianti.

15-3-listingdagi kodni kompilyatsiya qilishga urinsak, 15-4-listingda ko'rsatilgan xatoni olamiz.

```console
$ cargo run
   Compiling cons-list v0.1.0 (file:///projects/cons-list)
error[E0072]: recursive type `List` has infinite size
 --> src/main.rs:1:1
  |
1 | enum List {
  | ^^^^^^^^^
2 |     Cons(i32, List),
  |               ---- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Cons(i32, Box<List>),
  |               ++++    +

For more information about this error, try `rustc --explain E0072`.
error: could not compile `cons-list` (bin "cons-list") due to 1 previous error
```

*15-4-listing: Rekursiv enumni aniqlashga uringanda oladigan xatomiz*

Xato bu turning “has infinite size” (cheksiz o'lchami bor) ekanini ko'rsatadi. Sababi, `List` ni rekursiv varianti bor qilib aniqladik: u bevosita o'z turidagi boshqa qiymatni saqlaydi. Natijada Rust `List` qiymatini saqlash uchun qancha joy kerakligini aniqlay olmaydi. Nega bu xatoni olishimizni bosqichma-bosqich ko'rib chiqamiz. Avval Rust rekursiv bo'lmagan turdagi qiymatni saqlash uchun qancha joy kerakligini qanday aniqlashini ko'ramiz.

### Rekursiv bo'lmagan turning o'lchamini hisoblash

6-bobda enum ta'riflarini muhokama qilganimizda 6-2-listingda aniqlagan `Message` enumimizni eslang:

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}
```

`Message` qiymati uchun qancha joy ajratishni aniqlashda Rust qaysi variantga eng ko'p joy kerakligini bilish uchun variantlarning har birini ko'rib chiqadi. Rust `Message::Quit` ga hech qanday joy kerak emasligini, `Message::Move` ga ikkita `i32` qiymatini saqlash uchun yetarli joy kerakligini va hokazolarni ko'radi. Faqat bitta variant ishlatilgani uchun, `Message` qiymatiga kerak bo'ladigan eng ko'p joy uning variantlaridan eng kattasini saqlash uchun ketadigan joy.

Buni Rust 15-2-listingdagi `List` enumi kabi rekursiv turga qancha joy kerakligini aniqlashga uringanda nima bo'lishi bilan taqqoslang. Kompilyator `i32` turidagi qiymatni va `List` turidagi qiymatni saqlaydigan `Cons` variantini ko'rib chiqishdan boshlaydi. Demak, `Cons` ga `i32` o'lchami bilan `List` o'lchamining yig'indisiga teng joy kerak. `List` turiga qancha xotira kerakligini aniqlash uchun kompilyator `Cons` variantidan boshlab, variantlarni ko'rib chiqadi. `Cons` varianti `i32` turidagi qiymatni va `List` turidagi qiymatni saqlaydi va 15-1-rasmda ko'rsatilganidek, bu jarayon cheksiz davom etadi.

<img src="img/trpl15-01.svg" width="50%" alt="Cheksiz Cons list: “Cons” deb belgilangan to'rtburchak ikkita kichikroq to'rtburchakka bo'lingan. Birinchi kichik to'rtburchakda “i32” yozuvi, ikkinchisida “Cons” yozuvi va tashqi “Cons” to'rtburchagining kichikroq nusxasi bor. “Cons” to'rtburchaklari o'zining tobora kichikroq nusxalarini saqlashda davom etadi, eng kichik qulay o'lchamdagi to'rtburchakda esa bu takrorlanish abadiy davom etishini bildiradigan cheksizlik belgisi bor.">

*15-1-rasm: Cheksiz `Cons` variantlaridan iborat cheksiz `List`*

### O'lchami ma'lum rekursiv turga erishish

Rust rekursiv aniqlangan turlar uchun qancha joy ajratishni aniqlay olmagani uchun, kompilyator mana bu foydali taklif bilan xato beradi:

```text
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Cons(i32, Box<List>),
  |               ++++    +
```

Bu taklifda *indirection* (bilvosita murojaat) qiymatni to'g'ridan-to'g'ri saqlash o'rniga, ma'lumot tuzilmasini qiymatga pointer saqlab, qiymatni bilvosita saqlaydigan qilib o'zgartirishimiz kerakligini bildiradi.

`Box<T>` pointer bo'lgani uchun, Rust `Box<T>` ga qancha joy kerakligini har doim biladi: pointer o'lchami u ko'rsatayotgan ma'lumot miqdoriga qarab o'zgarmaydi. Demak, `Cons` varianti ichiga to'g'ridan-to'g'ri boshqa `List` qiymatini qo'yish o'rniga `Box<T>` qo'yishimiz mumkin. `Box<T>` `Cons` varianti ichida emas, heapda bo'ladigan keyingi `List` qiymatini ko'rsatadi. Tushuncha jihatidan bizda hali ham boshqa ro'yxatlarni saqlaydigan ro'yxatlardan tuzilgan ro'yxat bor, lekin bu implementatsiya endi elementlarni bir-birining ichiga emas, yonma-yon joylashga ko'proq o'xshaydi.

15-2-listingdagi `List` enumi ta'rifini va 15-3-listingdagi `List` ning ishlatilishini 15-5-listingdagi kodga o'zgartirishimiz mumkin, u kompilyatsiya bo'ladi.

**Fayl nomi: src/main.rs**

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use crate::List::{Cons, Nil};

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
}
```

*15-5-listing: O'lchami ma'lum bo'lishi uchun `Box<T>` dan foydalanadigan `List` ta'rifi*

`Cons` variantiga `i32` o'lchami va boxning pointer ma'lumotini saqlash uchun joy kerak. `Nil` varianti hech qanday qiymat saqlamaydi, shuning uchun unga stackda `Cons` variantidan kamroq joy kerak. Endi bilamizki, istalgan `List` qiymati `i32` o'lchami va boxning pointer ma'lumoti o'lchamicha joy egallaydi. Boxdan foydalanib, cheksiz rekursiv zanjirni uzdik, shuning uchun kompilyator `List` qiymatini saqlash uchun kerakli o'lchamni aniqlay oladi. 15-2-rasmda `Cons` varianti endi qanday ko'rinishi ko'rsatilgan.

![“Cons” deb belgilangan to'rtburchak ikkita kichikroq to'rtburchakka bo'lingan. Birinchi kichik to'rtburchakda “i32” yozuvi, ikkinchisida “Box” yozuvi va uning ichida box pointerining chekli o'lchamini ifodalaydigan “usize” yozuvi bor bitta ichki to'rtburchak bor.](img/trpl15-02.svg)

*15-2-rasm: `Cons` `Box` saqlagani uchun cheksiz o'lchamda bo'lmagan `List`*

Boxlar faqat bilvosita murojaat va heapda xotira ajratishni beradi. Ularda boshqa smart pointer turlarida ko'radiganimiz kabi boshqa maxsus imkoniyatlar yo'q. Ularda bu maxsus imkoniyatlar keltirib chiqaradigan tezlikka oid qo'shimcha xarajat ham yo'q, shuning uchun ular cons list kabi bizga faqat bilvosita murojaat kerak bo'lgan hollarda foydali bo'lishi mumkin. Boxlarning yana boshqa ishlatilishlarini 18-bobda ko'rib chiqamiz.

`Box<T>` turi smart pointer, chunki u `Box<T>` qiymatlari bilan referencelar kabi ishlash imkonini beradigan `Deref` traitini implement qiladi. `Box<T>` qiymati scopedan chiqqanda, `Drop` traiti implementatsiyasi tufayli box ko'rsatayotgan heapdagi ma'lumot ham tozalanadi. Bu ikki trait shu bobning qolgan qismida muhokama qiladigan boshqa smart pointer turlari beradigan funksionallik uchun yanada muhimroq bo'ladi. Shu ikki traitni batafsilroq o'rganamiz.

[trait-objects]: ch18-02-trait-objects.md#using-trait-objects-to-abstract-over-shared-behavior

---

[← 15-bob. Smart pointerlar](ch15-00-smart-pointers.md) | [Mundarija](README.md) | [15.2. Smart pointerlardan oddiy reference kabi foydalanish →](ch15-02-deref.md)
