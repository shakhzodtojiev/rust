# 16.1. Kodni bir vaqtda bajarish uchun threadlardan foydalanish

Hozirgi operatsion tizimlarning ko'pchiligida bajarilayotgan dasturning kodi *jarayonda* (process) ishga tushiriladi va operatsion tizim bir vaqtda bir nechta jarayonni boshqaradi. Dastur ichida ham bir vaqtda ishlaydigan mustaqil qismlaringiz bo'lishi mumkin. Bu mustaqil qismlarni ishga tushiradigan imkoniyatlar *threadlar* deb ataladi. Masalan, veb-serverda bir vaqtda bittadan ko'p so'rovga javob bera olishi uchun bir nechta thread bo'lishi mumkin.

Bir vaqtda bir nechta vazifani bajarish uchun dasturingizdagi hisoblashni bir nechta threadga bo'lish tezlikni oshirishi mumkin, lekin u murakkablik ham qo'shadi. Threadlar bir vaqtda ishlay olgani uchun, kodingizning har xil threadlardagi qismlari qanday tartibda ishlashi haqida o'z-o'zidan kafolat yo'q. Bu mana bunday muammolarga olib kelishi mumkin:

- Race conditionlar: threadlar ma'lumot yoki resurslarga nomuvofiq tartibda murojaat qiladi
- Deadlocklar: ikki thread bir-birini kutib qoladi va ikkalasi ham davom eta olmaydi
- Faqat ma'lum vaziyatlarda yuz beradigan, qayta hosil qilish va ishonchli tuzatish qiyin bo'lgan buglar

Rust threadlardan foydalanishning salbiy ta'sirlarini kamaytirishga harakat qiladi, lekin ko'p threadli kontekstda dasturlash baribir puxta o'ylashni va bitta threadda ishlaydigan dasturlarnikidan farq qiladigan kod tuzilmasini talab qiladi.

Dasturlash tillari threadlarni bir necha xil usulda implement qiladi va ko'p operatsion tizimlar yangi threadlarni yaratish uchun dasturlash tili chaqira oladigan APIni taqdim etadi. Rust standart kutubxonasi thread implementatsiyasining *1:1* modelidan foydalanadi, unda dastur tilning bitta threadi uchun operatsion tizimning bitta threadidan foydalanadi. Boshqa thread modellarini implement qiladigan cratelar ham bor, ularning yutuq va kamchiliklari 1:1 modelinikidan farq qiladi. (Keyingi bobda ko'radigan Rustning async tizimi ham concurrencyga yana bir yondashuvni beradi.)

<a id="creating-a-new-thread-with-spawn"></a>

## `spawn` bilan yangi thread yaratish

Yangi thread yaratish uchun `thread::spawn` funksiyasini chaqiramiz va unga yangi threadda ishga tushirmoqchi bo'lgan kodimiz bor closureni beramiz (closurelar haqida 13-bobda gaplashgan edik). 16-1-listingdagi misol asosiy threaddan bir matnni, yangi threaddan boshqa matnni chiqaradi.

**Fayl nomi: src/main.rs**

```rust
use std::thread;
use std::time::Duration;

fn main() {
    thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {i} from the spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }
}
```

*16-1-listing: Asosiy thread boshqa narsa chiqarayotganda bir narsani chiqarish uchun yangi thread yaratish*

E'tibor bering, Rust dasturining asosiy threadi tugaganda, ishini tugatgan-tugatmaganidan qat'i nazar, hamma yaratilgan threadlar to'xtatiladi. Bu dasturning natijasi har safar biroz boshqacha bo'lishi mumkin, lekin u quyidagiga o'xshaydi:

```text
hi number 1 from the main thread!
hi number 1 from the spawned thread!
hi number 2 from the main thread!
hi number 2 from the spawned thread!
hi number 3 from the main thread!
hi number 3 from the spawned thread!
hi number 4 from the main thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
```

`thread::sleep` chaqiruvlari threadni bajarilishini qisqa muddatga to'xtatishga majbur qilib, boshqa thread ishlashiga imkon beradi. Threadlar, ehtimol, navbatma-navbat ishlaydi, lekin bu kafolatlanmagan: bu operatsion tizimingiz threadlarni qanday rejalashtirishiga bog'liq. Bu ishga tushirishda, yaratilgan threaddagi chiqarish statementi kodda birinchi turgan bo'lsa ham, asosiy thread birinchi chiqardi. Va yaratilgan threadga `i` `9` bo'lguncha chiqarishni aytgan bo'lsak ham, asosiy thread to'xtashidan oldin u faqat `5` gacha yetib bordi.

Bu kodni ishga tushirib, faqat asosiy threadning natijasini ko'rsangiz yoki natijalar aralashganini ko'rmasangiz, operatsion tizimga threadlar orasida almashish uchun ko'proq imkoniyat yaratish maqsadida oraliqlardagi sonlarni oshirib ko'ring.

<a id="waiting-for-all-threads-to-finish"></a>

## Hamma thread tugashini kutish

16-1-listingdagi kod asosiy thread tugagani sababli yaratilgan threadni ko'pincha muddatidan oldin to'xtatadi. Bundan tashqari, threadlar qanday tartibda ishlashi haqida kafolat bo'lmagani uchun, yaratilgan thread umuman ishga tushishini ham kafolatlay olmaymiz!

Yaratilgan threadning ishlamasligi yoki muddatidan oldin tugashi muammosini `thread::spawn` qaytaradigan qiymatni o'zgaruvchiga saqlab tuzatishimiz mumkin. `thread::spawn` ning qaytarish turi `JoinHandle<T>`. `JoinHandle<T>` o'z ma'lumotiga egalik qiladigan qiymat, unda `join` metodini chaqirsak, u threadi tugashini kutadi. 16-2-listingda 16-1-listingda yaratgan threadimizning `JoinHandle<T>` idan qanday foydalanish va `main` chiqib ketishidan oldin yaratilgan thread tugashini ta'minlash uchun `join` ni qanday chaqirish ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {i} from the spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }

    handle.join().unwrap();
}
```

*16-2-listing: Thread oxirigacha ishlashini kafolatlash uchun `thread::spawn` dan `JoinHandle<T>` ni saqlash*

Handleda `join` ni chaqirish handle ifodalaydigan thread tugaguncha hozir ishlayotgan threadni bloklaydi. Threadni *bloklash* bu threadga ish bajarish yoki chiqib ketishga yo'l qo'yilmasligini bildiradi. `join` chaqiruvini asosiy threadning `for` siklidan keyin qo'yganimiz uchun, 16-2-listingni ishga tushirish quyidagiga o'xshash natija berishi kerak:

```text
hi number 1 from the main thread!
hi number 2 from the main thread!
hi number 1 from the spawned thread!
hi number 3 from the main thread!
hi number 2 from the spawned thread!
hi number 4 from the main thread!
hi number 3 from the spawned thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
hi number 6 from the spawned thread!
hi number 7 from the spawned thread!
hi number 8 from the spawned thread!
hi number 9 from the spawned thread!
```

Ikki thread navbatma-navbat ishlashda davom etadi, lekin asosiy thread `handle.join()` chaqiruvi sababli kutadi va yaratilgan thread tugamaguncha tugamaydi.

Endi buning o'rniga `handle.join()` ni `main` dagi `for` siklidan oldinga ko'chirsak nima bo'lishini ko'ramiz, mana bunday:

**Fayl nomi: src/main.rs**

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {i} from the spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    });

    handle.join().unwrap();

    for i in 1..5 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }
}
```

Asosiy thread yaratilgan thread tugashini kutadi va keyin `for` siklini ishga tushiradi, shuning uchun bu yerda ko'rsatilganidek, natijalar endi aralashib ketmaydi:

```text
hi number 1 from the spawned thread!
hi number 2 from the spawned thread!
hi number 3 from the spawned thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
hi number 6 from the spawned thread!
hi number 7 from the spawned thread!
hi number 8 from the spawned thread!
hi number 9 from the spawned thread!
hi number 1 from the main thread!
hi number 2 from the main thread!
hi number 3 from the main thread!
hi number 4 from the main thread!
```

`join` qayerda chaqirilishi kabi kichik tafsilotlar threadlaringiz bir vaqtda ishlash-ishlamasligiga ta'sir qilishi mumkin.

<a id="using-move-closures-with-threads"></a>

## Threadlar bilan `move` closurelardan foydalanish

`thread::spawn` ga beriladigan closurelar bilan `move` kalit so'zidan ko'p foydalanamiz, chunki shunda closure muhitdan ishlatadigan qiymatlarining ownershipini oladi va shu bilan bu qiymatlarning ownershipini bir threaddan boshqasiga o'tkazadi. 13-bobning [“Referenceni ushlash yoki ownershipni ko'chirish”][capture] bo'limida `move` ni closurelar kontekstida muhokama qilgan edik. Endi `move` va `thread::spawn` ning o'zaro ta'siriga ko'proq e'tibor qaratamiz.

16-1-listingda e'tibor bering, `thread::spawn` ga beradigan closuremiz hech qanday argument olmaydi: yaratilgan threadning kodida asosiy threaddagi hech qanday ma'lumotdan foydalanmayapmiz. Asosiy threaddagi ma'lumotdan yaratilgan threadda foydalanish uchun yaratilgan threadning closurei kerakli qiymatlarni ushlab olishi shart. 16-3-listingda asosiy threadda vector yaratib, undan yaratilgan threadda foydalanishga urinish ko'rsatilgan. Biroq, hozir ko'rasizki, bu hali ishlamaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(|| {
        println!("Here's a vector: {v:?}");
    });

    handle.join().unwrap();
}
```

*16-3-listing: Asosiy thread yaratgan vectordan boshqa threadda foydalanishga urinish*

Closure `v` dan foydalanadi, shuning uchun u `v` ni ushlab oladi va uni closure muhitining qismiga aylantiradi. `thread::spawn` bu closureni yangi threadda ishga tushirgani uchun, shu yangi thread ichida `v` ga murojaat qila olishimiz kerak. Lekin bu misolni kompilyatsiya qilsak, quyidagi xatoni olamiz:

```console
$ cargo run
   Compiling threads v0.1.0 (file:///projects/threads)
error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function
 --> src/main.rs:6:32
  |
6 |     let handle = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `v`
7 |         println!("Here's a vector: {v:?}");
  |                                     - `v` is borrowed here
  |
note: function requires argument type to outlive `'static`
 --> src/main.rs:6:18
  |
6 |       let handle = thread::spawn(|| {
  |  __________________^
7 | |         println!("Here's a vector: {v:?}");
8 | |     });
  | |______^
help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
  |
6 |     let handle = thread::spawn(move || {
  |                                ++++

For more information about this error, try `rustc --explain E0373`.
error: could not compile `threads` (bin "threads") due to 1 previous error
```

Rust `v` ni qanday ushlashni o'zi *aniqlaydi* va `println!` ga `v` ga faqat reference kerak bo'lgani uchun, closure `v` ni borrow qilishga harakat qiladi. Biroq muammo bor: Rust yaratilgan thread qancha vaqt ishlashini ayta olmaydi, shuning uchun `v` ga reference har doim yaroqli bo'ladimi yoki yo'qmi, bilmaydi.

16-4-listingda `v` ga reference yaroqsiz bo'lib qolishi ehtimoli ko'proq bo'lgan holat berilgan.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(|| {
        println!("Here's a vector: {v:?}");
    });

    drop(v); // voy!

    handle.join().unwrap();
}
```

*16-4-listing: `v` ni drop qiladigan asosiy threaddan `v` ga referenceni ushlab olishga urinadigan closurei bor thread*

Rust bu kodni ishga tushirishga ruxsat berganida, yaratilgan thread umuman ishlamasdan darhol fonga qo'yilishi mumkin edi. Yaratilgan threadning ichida `v` ga reference bor, lekin asosiy thread 15-bobda muhokama qilgan `drop` funksiyamizdan foydalanib, `v` ni darhol drop qiladi. Keyin yaratilgan thread bajarila boshlaganda `v` endi yaroqli emas, shuning uchun unga reference ham yaroqsiz. Eh, yomon bo'ldi!

16-3-listingdagi kompilyator xatosini tuzatish uchun xato xabarining maslahatidan foydalanishimiz mumkin:

```text
help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
  |
6 |     let handle = thread::spawn(move || {
  |                                ++++
```

Closure oldiga `move` kalit so'zini qo'shib, Rust qiymatlarni borrow qilish kerak deb o'zi xulosa chiqarishiga yo'l qo'yish o'rniga, closureni ishlatayotgan qiymatlarining ownershipini olishga majbur qilamiz. 16-3-listingning 16-5-listingda ko'rsatilgan o'zgartirilgan ko'rinishi biz istagandek kompilyatsiya bo'ladi va ishlaydi.

**Fayl nomi: src/main.rs**

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        println!("Here's a vector: {v:?}");
    });

    handle.join().unwrap();
}
```

*16-5-listing: Closureni ishlatadigan qiymatlarining ownershipini olishga majbur qilish uchun `move` kalit so'zidan foydalanish*

Asosiy thread `drop` ni chaqirgan 16-4-listingdagi kodni tuzatish uchun ham xuddi shu narsani, ya'ni `move` closuredan foydalanishni sinab ko'rgimiz kelishi mumkin. Biroq bu tuzatish ishlamaydi, chunki 16-4-listing qilmoqchi bo'lgan narsaga boshqa sabab bilan ruxsat yo'q. Closurega `move` ni qo'shsak, `v` ni closure muhitiga ko'chirgan bo'lardik va asosiy threadda unda `drop` ni endi chaqira olmasdik. Buning o'rniga mana bu kompilyator xatosini olardik:

```console
$ cargo run
   Compiling threads v0.1.0 (file:///projects/threads)
error[E0382]: use of moved value: `v`
  --> src/main.rs:10:10
   |
 4 |     let v = vec![1, 2, 3];
   |         - move occurs because `v` has type `Vec<i32>`, which does not implement the `Copy` trait
 5 |
 6 |     let handle = thread::spawn(move || {
   |                                ------- value moved into closure here
 7 |         println!("Here's a vector: {v:?}");
   |                                     - variable moved due to use in closure
...
10 |     drop(v); // voy!
   |          ^ value used here after move
   |
help: consider cloning the value before moving it into the closure
   |
 6 ~     let value = v.clone();
 7 ~     let handle = thread::spawn(move || {
 8 ~         println!("Here's a vector: {value:?}");
   |

For more information about this error, try `rustc --explain E0382`.
error: could not compile `threads` (bin "threads") due to 1 previous error
```

Rustning ownership qoidalari bizni yana qutqardi! 16-3-listingdagi kodda xato oldik, chunki Rust ehtiyotkorlik qilib, thread uchun `v` ni faqat borrow qilgan edi, bu esa asosiy thread nazariy jihatdan yaratilgan threadning referenceini yaroqsiz qilib qo'yishi mumkinligini bildirardi. Rustga `v` ning ownershipini yaratilgan threadga ko'chirishni aytib, asosiy thread `v` dan endi foydalanmasligini Rustga kafolatlaymiz. 16-4-listingni xuddi shunday o'zgartirsak, asosiy threadda `v` dan foydalanmoqchi bo'lganimizda ownership qoidalarini buzgan bo'lamiz. `move` kalit so'zi Rustning borrow qilishdan iborat ehtiyotkor standart xatti-harakatini bekor qiladi, lekin ownership qoidalarini buzishimizga yo'l qo'ymaydi.

Endi threadlar nima ekanini va thread APIsi taqdim etadigan metodlarni ko'rib chiqqanimizdan keyin, threadlardan foydalana oladigan ba'zi vaziyatlarni ko'ramiz.

[capture]: ch13-01-closures.md#capturing-references-or-moving-ownership

---

[← 16-bob. Qo'rquvsiz concurrency](ch16-00-concurrency.md) | [Mundarija](README.md) | [16.2. Threadlar orasida ma'lumotni xabar uzatish bilan yuborish →](ch16-02-message-passing.md)
