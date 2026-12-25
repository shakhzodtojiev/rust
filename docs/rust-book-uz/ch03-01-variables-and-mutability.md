<a id="variables-and-mutability"></a>

# 3.1. O'zgaruvchilar va o'zgaruvchanlik

[“Qiymatlarni o'zgaruvchilarda saqlash”][storing-values-with-variables] bo'limida aytilganidek, standart holatda o'zgaruvchilar o'zgarmas (immutable) bo'ladi. Bu Rustning sizni kodni u taqdim etadigan xavfsizlik va oson concurrencydan foydalanadigan tarzda yozishga undaydigan ko'plab turtkilaridan biri. Shunday bo'lsa-da, o'zgaruvchilaringizni o'zgaruvchan (mutable) qilish imkoniyati ham bor. Rust nega va qanday qilib o'zgarmaslikni afzal ko'rishga undashini hamda nega ba'zan bundan voz kechishingiz mumkinligini ko'rib chiqamiz.

O'zgaruvchi o'zgarmas bo'lsa, nomga qiymat bog'langach, o'sha qiymatni o'zgartirib bo'lmaydi. Buni ko'rsatish uchun `cargo new variables` buyrug'i bilan *projects* papkangizda *variables* nomli yangi loyiha yarating.

Keyin yangi *variables* papkasidagi *src/main.rs* faylini oching va undagi kodni quyidagi, hozircha kompilyatsiya bo'lmaydigan kodga almashtiring:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}
```

Faylni saqlang va dasturni `cargo run` bilan ishga tushiring. Quyidagi natijada ko'rsatilganidek, o'zgarmaslik bilan bog'liq xato xabarini olishingiz kerak:

```console
$ cargo run
   Compiling variables v0.1.0 (file:///projects/variables)
error[E0384]: cannot assign twice to immutable variable `x`
 --> src/main.rs:4:5
  |
2 |     let x = 5;
  |         - first assignment to `x`
3 |     println!("The value of x is: {x}");
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut x = 5;
  |         +++

For more information about this error, try `rustc --explain E0384`.
error: could not compile `variables` (bin "variables") due to 1 previous error
```

Bu misol kompilyator dasturlaringizdagi xatolarni topishga qanday yordam berishini ko'rsatadi. Kompilyator xatolari asabga tegishi mumkin, lekin aslida ular faqat dasturingiz siz xohlagan ishni hali xavfsiz bajarmayotganini bildiradi. Ular siz yaxshi dasturchi emassiz degani *emas*! Tajribali Rustaceanlar ham kompilyator xatolarini olib turadi.

Siz `` cannot assign twice to immutable variable `x` `` (o'zgarmas o'zgaruvchiga ikki marta qiymat berib bo'lmaydi) degan xato xabarini oldingiz, chunki o'zgarmas `x` o'zgaruvchisiga ikkinchi qiymatni berishga urindingiz.

O'zgarmas deb belgilangan qiymatni o'zgartirmoqchi bo'lganimizda xatoni kompilyatsiya vaqtida olishimiz muhim, chunki aynan shu vaziyat buglarga olib kelishi mumkin. Agar kodimizning bir qismi qiymat hech qachon o'zgarmaydi deb hisoblab ishlasa, boshqa qismi esa o'sha qiymatni o'zgartirsa, birinchi qism mo'ljallangan ishini bajarmay qo'yishi mumkin. Bunday bugning sababini keyin topish qiyin bo'ladi, ayniqsa ikkinchi qism qiymatni faqat *ba'zan* o'zgartirsa. Rust kompilyatori kafolat beradi: qiymat o'zgarmaydi desangiz, u chindan ham o'zgarmaydi, shuning uchun buni o'zingiz kuzatib yurishingiz shart emas. Natijada kodingiz haqida mulohaza yuritish osonlashadi.

Lekin o'zgaruvchanlik juda foydali bo'lishi va kod yozishni qulaylashtirishi mumkin. O'zgaruvchilar standart holatda o'zgarmas bo'lsa ham, [2-bobda][storing-values-with-variables] qilganingizdek, nomi oldiga `mut` qo'shib ularni o'zgaruvchan qilish mumkin. `mut` qo'shish kodni keyin o'qiydiganlarga niyatingizni ham bildiradi: kodning boshqa qismlari bu o'zgaruvchining qiymatini o'zgartirishini ko'rsatadi.

Masalan, *src/main.rs* faylini quyidagicha o'zgartiramiz:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}
```

Endi dasturni ishga tushirsak, quyidagini olamiz:

```console
$ cargo run
   Compiling variables v0.1.0 (file:///projects/variables)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.30s
     Running `target/debug/variables`
The value of x is: 5
The value of x is: 6
```

`mut` ishlatilganda `x` ga bog'langan qiymatni `5` dan `6` ga o'zgartirishga ruxsat beriladi. Oxir-oqibat, o'zgaruvchanlikdan foydalanish yoki foydalanmaslikni o'zingiz hal qilasiz, bu aniq vaziyatda nimani tushunarliroq deb bilishingizga bog'liq.

<a id="declaring-constants"></a>

## Konstantalarni e'lon qilish

O'zgarmas o'zgaruvchilar kabi, *konstantalar* ham nomga bog'langan va o'zgartirib bo'lmaydigan qiymatlar, lekin konstantalar bilan o'zgaruvchilar orasida bir nechta farq bor.

Birinchidan, konstantalar bilan `mut` ishlatib bo'lmaydi. Konstantalar shunchaki standart holatda emas, balki har doim o'zgarmas. Konstantalar `let` kalit so'zi o'rniga `const` kalit so'zi bilan e'lon qilinadi va qiymatning turi *albatta* yozilishi kerak. Turlar va tur annotatsiyalarini keyingi [“Ma'lumot turlari”][data-types] bo'limida ko'rib chiqamiz, hozircha tafsilotlar haqida qayg'urmang. Turni har doim yozish kerakligini bilsangiz bas.

Konstantalarni istalgan scopeda, jumladan global scopeda ham e'lon qilish mumkin. Bu ularni kodning ko'p qismlari bilishi kerak bo'lgan qiymatlar uchun foydali qiladi.

Oxirgi farq shuki, konstantaga faqat konstanta ifodani berish mumkin, faqat ishlash vaqtida hisoblanadigan natijani esa berib bo'lmaydi.

Konstanta e'loniga misol:

```rust
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
```

Konstantaning nomi `THREE_HOURS_IN_SECONDS`, qiymati esa 60 ni (minutdagi sekundlar soni) 60 ga (soatdagi minutlar soni) va 3 ga (bu dasturda sanamoqchi bo'lgan soatlar soni) ko'paytirish natijasi. Rustda konstantalarni hamma harflarini katta qilib, so'zlar orasiga pastki chiziq qo'yib nomlash qabul qilingan. Kompilyator kompilyatsiya vaqtida cheklangan miqdordagi amallarni hisoblay oladi. Bu bizga konstantaga 10,800 qiymatini berish o'rniga, uni tushunish va tekshirish osonroq bo'lgan ko'rinishda yozish imkonini beradi. Konstantalarni e'lon qilishda qaysi amallardan foydalanish mumkinligi haqida [Rust Reference'ning konstantalarni hisoblash bo'limida][const-eval] batafsil o'qing.

Konstantalar o'zlari e'lon qilingan scope ichida, dastur ishlaydigan butun vaqt davomida yaroqli. Bu xususiyat konstantalarni dasturning bir nechta qismi bilishi kerak bo'lishi mumkin bo'lgan soha qiymatlari uchun foydali qiladi. Masalan, o'yinda istalgan o'yinchi to'plashi mumkin bo'lgan eng ko'p ochko soni yoki yorug'lik tezligi.

Dasturning hamma joyida ishlatiladigan qotirib yozilgan qiymatlarni konstanta sifatida nomlash kodni keyin qo'llab-quvvatlaydiganlarga o'sha qiymatning ma'nosini yetkazishga yordam beradi. Bundan tashqari, bu qiymatni kelajakda yangilash kerak bo'lsa, kodda faqat bitta joyni o'zgartirasiz.

<a id="shadowing"></a>

## Shadowing

[2-bobdagi][comparing-the-guess-to-the-secret-number] son topish o'yinida ko'rganingizdek, oldingi o'zgaruvchi bilan bir xil nomli yangi o'zgaruvchi e'lon qilish mumkin. Rustaceanlar birinchi o'zgaruvchi ikkinchisi tomonidan *shadow qilindi* (soyada qoldirildi) deydi. Ya'ni o'zgaruvchi nomini ishlatganingizda kompilyator ikkinchi o'zgaruvchini ko'radi. Amalda ikkinchi o'zgaruvchi birinchisini to'sib qo'yadi: uning o'zi ham shadow qilinmaguncha yoki scope tugamaguncha o'zgaruvchi nomining hamma ishlatilishi unga tegishli bo'ladi. O'zgaruvchini shadow qilish uchun xuddi shu nomni ishlatib, `let` kalit so'zini takrorlaymiz, mana bunday:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}
```

Bu dastur avval `x` ni `5` qiymatiga bog'laydi. Keyin `let x =` ni takrorlab, yangi `x` o'zgaruvchisini yaratadi: asl qiymatni olib, unga `1` ni qo'shadi, shunda `x` ning qiymati `6` bo'ladi. So'ng jingalak qavslar bilan yaratilgan ichki scopeda uchinchi `let` statementi ham `x` ni shadow qilib, yangi o'zgaruvchi yaratadi va oldingi qiymatni `2` ga ko'paytirib, `x` ga `12` qiymatini beradi. Bu scope tugagach, ichki shadowing ham tugaydi va `x` yana `6` ga qaytadi. Bu dasturni ishga tushirsak, u quyidagini chiqaradi:

```console
$ cargo run
   Compiling variables v0.1.0 (file:///projects/variables)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
     Running `target/debug/variables`
The value of x in the inner scope is: 12
The value of x is: 6
```

Shadowing o'zgaruvchini `mut` deb belgilashdan farq qiladi, chunki `let` kalit so'zisiz bu o'zgaruvchiga bexosdan qayta qiymat bermoqchi bo'lsak, kompilyatsiya xatosini olamiz. `let` yordamida qiymat ustida bir nechta o'zgartirish qilib, ular tugagandan keyin o'zgaruvchini o'zgarmas holda qoldira olamiz.

`mut` bilan shadowing orasidagi yana bir farq shuki, `let` kalit so'zini qayta ishlatganimizda amalda yangi o'zgaruvchi yaratamiz, shuning uchun o'sha nomni qayta ishlatib, qiymat turini o'zgartirishimiz mumkin. Masalan, dasturimiz foydalanuvchidan matn orasida nechta bo'sh joy xohlashini bo'sh joy belgilarini kiritib ko'rsatishni so'raydi, keyin biz bu kiritmani son sifatida saqlamoqchimiz deylik:

```rust
    let spaces = "   ";
    let spaces = spaces.len();
```

Birinchi `spaces` o'zgaruvchisi string turida, ikkinchi `spaces` o'zgaruvchisi esa son turida. Shunday qilib, shadowing bizni `spaces_str` va `spaces_num` kabi har xil nomlar o'ylab topishdan qutqaradi, ularning o'rniga soddaroq `spaces` nomini qayta ishlatamiz. Lekin buning uchun quyida ko'rsatilganidek `mut` ishlatmoqchi bo'lsak, kompilyatsiya xatosini olamiz:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let mut spaces = "   ";
    spaces = spaces.len();
```

Xato o'zgaruvchining turini o'zgartirishga ruxsat yo'qligini aytadi:

```console
$ cargo run
   Compiling variables v0.1.0 (file:///projects/variables)
error[E0308]: mismatched types
 --> src/main.rs:3:14
  |
2 |     let mut spaces = "   ";
  |                      ----- expected due to this value
3 |     spaces = spaces.len();
  |              ^^^^^^^^^^^^ expected `&str`, found `usize`

For more information about this error, try `rustc --explain E0308`.
error: could not compile `variables` (bin "variables") due to 1 previous error
```

O'zgaruvchilar qanday ishlashini ko'rib chiqdik, endi ular qanday ma'lumot turlariga ega bo'lishi mumkinligini ko'ramiz.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.md#comparing-the-guess-to-the-secret-number
[data-types]: ch03-02-data-types.md#data-types
[storing-values-with-variables]: ch02-00-guessing-game-tutorial.md#storing-values-with-variables
[const-eval]: https://doc.rust-lang.org/reference/const_eval.html

---

[← 3-bob. Dasturlashning umumiy tushunchalari](ch03-00-common-programming-concepts.md) | [Mundarija](README.md) | [3.2. Ma'lumot turlari →](ch03-02-data-types.md)
