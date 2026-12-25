# 16.3. Umumiy holatli concurrency

Xabar uzatish concurrencyni boshqarishning yaxshi usuli, lekin yagona usuli emas. Boshqa usul bir nechta threadning bir umumiy ma'lumotga murojaat qilishi. Go tilining hujjatlaridagi shiorning mana bu qismini yana bir bor o'ylab ko'ring: “Xotirani bo'lishish orqali muloqot qilmang.”

Xotirani bo'lishish orqali muloqot qilish qanday ko'rinishda bo'lardi? Bundan tashqari, xabar uzatish tarafdorlari nega xotirani bo'lishishdan ehtiyot bo'lishni maslahat beradi?

Qaysidir ma'noda, har qanday dasturlash tilidagi kanallar yagona ownershipga o'xshaydi, chunki qiymatni kanal orqali uzatganingizdan keyin, undan endi foydalanmasligingiz kerak. Umumiy xotiraga asoslangan concurrency esa bir nechta egaga o'xshaydi: bir nechta thread bir vaqtda xotiraning bir joyiga murojaat qila oladi. Smart pointerlar bir nechta egaga imkon bergan 15-bobda ko'rganingizdek, bir nechta ega murakkablik qo'shishi mumkin, chunki bu har xil egalarni boshqarish kerak. Rustning turlar tizimi va ownership qoidalari bu boshqaruvni to'g'ri bajarishga katta yordam beradi. Misol sifatida, umumiy xotira uchun ko'p ishlatiladigan concurrency primitivlaridan biri bo'lgan mutexlarni ko'rib chiqamiz.

## Kirishni mutexlar bilan boshqarish

*Mutex* *mutual exclusion* (o'zaro istisno) so'zlarining qisqartmasi, ya'ni mutex istalgan paytda biror ma'lumotga faqat bitta threadning murojaat qilishiga ruxsat beradi. Mutexdagi ma'lumotga murojaat qilish uchun thread avval mutexning qulfini olishni so'rab, murojaat qilmoqchi ekanini bildirishi shart. *Qulf* (lock) hozir ma'lumotga kim yakka murojaatga ega ekanini kuzatib boradigan, mutexning qismi bo'lgan ma'lumot tuzilmasi. Shuning uchun mutex o'zi saqlaydigan ma'lumotni qulflash tizimi orqali *qo'riqlaydi* deyiladi.

Mutexlardan foydalanish qiyin degan gap bor, chunki ikkita qoidani yodda tutishingiz kerak:

1. Ma'lumotdan foydalanishdan oldin qulfni olishga harakat qilishingiz shart.
2. Mutex qo'riqlaydigan ma'lumot bilan ishingizni tugatganingizda, boshqa threadlar qulfni ola olishi uchun ma'lumotni qulfdan chiqarishingiz shart.

Mutexga hayotiy o'xshatish sifatida konferensiyadagi faqat bitta mikrofoni bor panel muhokamasini tasavvur qiling. Panel ishtirokchisi gapirishdan oldin mikrofondan foydalanmoqchi ekanini so'rashi yoki bildirishi kerak. Mikrofonni olgach, u xohlagancha gapirishi va keyin mikrofonni gapirishni so'ragan keyingi ishtirokchiga berishi mumkin. Ishtirokchi gapini tugatgandan keyin mikrofonni berishni unutsa, boshqa hech kim gapira olmaydi. Umumiy mikrofonni boshqarishda xato bo'lsa, panel rejalashtirilgandek ishlamaydi!

Mutexlarni to'g'ri boshqarish nihoyatda nozik ish bo'lishi mumkin, shuning uchun juda ko'p odamlar kanallarni yoqtiradi. Biroq Rustning turlar tizimi va ownership qoidalari tufayli qulflash va qulfdan chiqarishda xato qila olmaysiz.

### `Mutex<T>` ning APIsi

Mutexdan qanday foydalanishga misol sifatida, 16-12-listingda ko'rsatilganidek, mutexdan bitta threadli kontekstda foydalanishdan boshlaymiz.

**Fayl nomi: src/main.rs**

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(5);

    {
        let mut num = m.lock().unwrap();
        *num = 6;
    }

    println!("m = {m:?}");
}
```

*16-12-listing: Soddalik uchun `Mutex<T>` APIsini bitta threadli kontekstda o'rganish*

Ko'p turlardagi kabi, `Mutex<T>` ni bog'langan `new` funksiyasi yordamida yaratamiz. Mutex ichidagi ma'lumotga murojaat qilish uchun, qulfni olishda `lock` metodidan foydalanamiz. Bu chaqiruv joriy threadni bloklaydi, shunda qulfni olish navbatimiz kelguncha u hech qanday ish qila olmaydi.

Qulfni ushlab turgan boshqa thread panic qilgan bo'lsa, `lock` chaqiruvi muvaffaqiyatsiz tugardi. Bunday holatda qulfni hech kim hech qachon ola olmaydi, shuning uchun shu vaziyatga tushsak, `unwrap` qilib, bu threadni panic qildirishni tanladik.

Qulfni olganimizdan keyin, qaytarilgan va bu holda `num` deb nomlangan qiymatdan ichidagi ma'lumotga o'zgaruvchan reference sifatida foydalana olamiz. Turlar tizimi `m` dagi qiymatdan foydalanishdan oldin qulfni olishimizni ta'minlaydi. `m` ning turi `i32` emas, `Mutex<i32>`, shuning uchun `i32` qiymatidan foydalana olish uchun `lock` ni chaqirishimiz *shart*. Buni unuta olmaymiz, aks holda turlar tizimi ichki `i32` ga murojaat qilishimizga yo'l qo'ymaydi.

`lock` chaqiruvi `MutexGuard` deb ataladigan turni qaytaradi, u biz `unwrap` chaqiruvi bilan qayta ishlagan `LockResult` ga o'ralgan. `MutexGuard` turi ichki ma'lumotimizni ko'rsatish uchun `Deref` ni implement qiladi. Bu turda `MutexGuard` scopedan chiqqanda qulfni avtomatik bo'shatadigan `Drop` implementatsiyasi ham bor, bu ichki scope oxirida yuz beradi. Natijada qulfni bo'shatishni unutib, mutexdan boshqa threadlar foydalanishini bloklab qo'yish xavfi yo'q, chunki qulf avtomatik bo'shatiladi.

Qulfni drop qilganimizdan keyin mutex qiymatini chiqarishimiz va ichki `i32` ni `6` ga o'zgartira olganimizni ko'rishimiz mumkin.

<a id="shared-access-to-mutext"></a>

### `Mutex<T>` ga umumiy kirish

Endi `Mutex<T>` yordamida qiymatni bir nechta thread orasida bo'lishishga harakat qilamiz. 10 ta thread ishga tushiramiz va ularning har biri hisoblagich qiymatini 1 ga oshiradi, shunda hisoblagich 0 dan 10 gacha boradi. 16-13-listingdagi misol kompilyator xatosi beradi va bu xatodan `Mutex<T>` dan foydalanish haqida va Rust undan to'g'ri foydalanishimizga qanday yordam berishi haqida ko'proq o'rganish uchun foydalanamiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use std::sync::Mutex;
use std::thread;

fn main() {
    let counter = Mutex::new(0);
    let mut handles = vec![];

    for _ in 0..10 {
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();

            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
```

*16-13-listing: Har biri `Mutex<T>` qo'riqlaydigan hisoblagichni oshiradigan o'nta thread*

16-12-listingda qilganimizdek, `Mutex<T>` ichida `i32` ni saqlash uchun `counter` o'zgaruvchisini yaratamiz. Keyin sonlar oralig'ini aylanib chiqib, 10 ta thread yaratamiz. `thread::spawn` dan foydalanamiz va hamma threadlarga bir xil closure beramiz: u hisoblagichni threadga ko'chiradi, `lock` metodini chaqirib `Mutex<T>` ning qulfini oladi va keyin mutexdagi qiymatga 1 ni qo'shadi. Thread o'z closureini bajarib bo'lganda, `num` scopedan chiqadi va boshqa thread qulfni ola olishi uchun uni bo'shatadi.

Asosiy threadda hamma join handlelarni yig'amiz. Keyin, 16-2-listingda qilganimizdek, hamma threadlar tugashini ta'minlash uchun har bir handleda `join` ni chaqiramiz. Shu paytda asosiy thread qulfni oladi va bu dasturning natijasini chiqaradi.

Bu misol kompilyatsiya bo'lmasligiga ishora qilgan edik. Endi nega ekanini bilib olamiz!

```console
$ cargo run
   Compiling shared-state v0.1.0 (file:///projects/shared-state)
error[E0382]: borrow of moved value: `counter`
  --> src/main.rs:21:29
   |
 5 |     let counter = Mutex::new(0);
   |         ------- move occurs because `counter` has type `std::sync::Mutex<i32>`, which does not implement the `Copy` trait
...
 8 |     for _ in 0..10 {
   |     -------------- inside of this loop
 9 |         let handle = thread::spawn(move || {
   |                                    ------- value moved into closure here, in previous iteration of loop
...
21 |     println!("Result: {}", *counter.lock().unwrap());
   |                             ^^^^^^^ value borrowed here after move

For more information about this error, try `rustc --explain E0382`.
error: could not compile `shared-state` (bin "shared-state") due to 1 previous error
```

Xato xabari `counter` qiymati siklning oldingi iteratsiyasida ko'chirilganini aytadi. Rust bizga `counter` qulfining ownershipini bir nechta threadga ko'chira olmasligimizni aytyapti. Kompilyator xatosini 15-bobda muhokama qilgan bir nechta ega usulimiz bilan tuzatamiz.

### Bir nechta thread va bir nechta ega

15-bobda referencelari sanaladigan qiymat yaratish uchun `Rc<T>` smart pointeridan foydalanib, qiymatga bir nechta ega bergan edik. Bu yerda ham shunday qilamiz va nima bo'lishini ko'ramiz. 16-14-listingda `Mutex<T>` ni `Rc<T>` ga o'raymiz va ownershipni threadga ko'chirishdan oldin `Rc<T>` ni klonlaymiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use std::rc::Rc;
use std::sync::Mutex;
use std::thread;

fn main() {
    let counter = Rc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Rc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();

            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
```

*16-14-listing: Bir nechta thread `Mutex<T>` ga egalik qilishiga ruxsat berish uchun `Rc<T>` dan foydalanishga urinish*

Yana kompilyatsiya qilamiz va... boshqa xatolarni olamiz! Kompilyator bizga ko'p narsa o'rgatyapti:

```console
$ cargo run
   Compiling shared-state v0.1.0 (file:///projects/shared-state)
error[E0277]: `Rc<std::sync::Mutex<i32>>` cannot be sent between threads safely
  --> src/main.rs:11:36
   |
11 |           let handle = thread::spawn(move || {
   |                        ------------- ^------
   |                        |             |
   |  ______________________|_____________within this `{closure@src/main.rs:11:36: 11:43}`
   | |                      |
   | |                      required by a bound introduced by this call
12 | |             let mut num = counter.lock().unwrap();
13 | |
14 | |             *num += 1;
15 | |         });
   | |_________^ `Rc<std::sync::Mutex<i32>>` cannot be sent between threads safely
   |
   = help: within `{closure@src/main.rs:11:36: 11:43}`, the trait `Send` is not implemented for `Rc<std::sync::Mutex<i32>>`
note: required because it's used within this closure
  --> src/main.rs:11:36
   |
11 |         let handle = thread::spawn(move || {
   |                                    ^^^^^^^
note: required by a bound in `spawn`
  --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/std/src/thread/functions.rs:125:0

For more information about this error, try `rustc --explain E0277`.
error: could not compile `shared-state` (bin "shared-state") due to 1 previous error
```

Voy, bu xato xabari juda uzun! E'tibor qaratish kerak bo'lgan muhim qismi mana bu: `` `Rc<Mutex<i32>>` cannot be sent between threads safely ``. Kompilyator buning sababini ham aytyapti: `` the trait `Send` is not implemented for `Rc<Mutex<i32>>` ``. `Send` haqida keyingi bo'limda gaplashamiz: u threadlar bilan ishlatadigan turlarimiz concurrent vaziyatlarda foydalanish uchun mo'ljallanganini ta'minlaydigan traitlardan biri.

Afsuski, `Rc<T>` ni threadlar orasida bo'lishish xavfsiz emas. `Rc<T>` referencelar hisobini boshqarganda, `clone` ning har bir chaqiruvi uchun hisobga qo'shadi va har bir klon drop qilinganda hisobdan ayiradi. Lekin u hisobni o'zgartirishga boshqa thread aralasha olmasligini ta'minlash uchun hech qanday concurrency primitivlaridan foydalanmaydi. Bu noto'g'ri hisoblarga olib kelishi mumkin: bunday sezilmas buglar o'z navbatida xotira sizishiga yoki qiymat u bilan ishimizni tugatmasimizdan oldin drop qilinishiga sabab bo'lishi mumkin. Bizga `Rc<T>` ga aynan o'xshaydigan, lekin referencelar hisobini threadlar uchun xavfsiz usulda o'zgartiradigan tur kerak.

### `Arc<T>` bilan referencelarni atomar sanash

Yaxshiyamki, `Arc<T>` *aynan* `Rc<T>` ga o'xshash, lekin concurrent vaziyatlarda foydalanish xavfsiz bo'lgan tur. Nomdagi *a* harfi *atomic* (atomar) degani, ya'ni u *referencelari atomar sanaladigan* tur. Atomar turlar (atomics) concurrency primitivlarining bu yerda batafsil ko'rib chiqmaydigan yana bir turi: batafsilroq ma'lumot uchun standart kutubxonaning [`std::sync::atomic`][atomic] hujjatlariga qarang. Hozircha atomar turlar primitiv turlar kabi ishlashini, lekin ularni threadlar orasida bo'lishish xavfsiz ekanini bilishingiz kifoya.

Unda nega hamma primitiv turlar atomar emas va nega standart kutubxona turlari standart holatda `Arc<T>` dan foydalanadigan qilib yozilmagan, deb o'ylashingiz mumkin. Sababi, thread xavfsizligi tezlikka oid xarajat bilan birga keladi va uni faqat chindan kerak bo'lganda to'lashni xohlaysiz. Faqat bitta thread ichidagi qiymatlar ustida amallar bajarayotgan bo'lsangiz, kodingiz atomar turlar beradigan kafolatlarni ta'minlashi shart bo'lmagani uchun tezroq ishlay oladi.

Misolimizga qaytamiz: `Arc<T>` va `Rc<T>` ning APIsi bir xil, shuning uchun dasturimizni `use` qatorini, `new` chaqiruvini va `clone` chaqiruvini o'zgartirib tuzatamiz. 16-15-listingdagi kod nihoyat kompilyatsiya bo'ladi va ishlaydi.

**Fayl nomi: src/main.rs**

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();

            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
```

*16-15-listing: Ownershipni bir nechta thread orasida bo'lishish uchun `Mutex<T>` ni `Arc<T>` ga o'rash*

Bu kod quyidagini chiqaradi:

```text
Result: 10
```

Uddaladik! 0 dan 10 gacha sanadik, bu unchalik katta ish bo'lib ko'rinmasligi mumkin, lekin u bizga `Mutex<T>` va thread xavfsizligi haqida ko'p narsa o'rgatdi. Bu dastur tuzilmasidan shunchaki hisoblagichni oshirishdan murakkabroq amallar uchun ham foydalanishingiz mumkin. Bu strategiya yordamida hisoblashni mustaqil qismlarga bo'lib, shu qismlarni threadlarga taqsimlab, keyin har bir thread yakuniy natijani o'z qismi bilan yangilashi uchun `Mutex<T>` dan foydalana olasiz.

E'tibor bering, oddiy sonli amallar bajarayotgan bo'lsangiz, [standart kutubxonaning `std::sync::atomic` moduli][atomic] taqdim etadigan, `Mutex<T>` turlaridan soddaroq turlar bor. Bu turlar primitiv turlarga xavfsiz, concurrent, atomar murojaat beradi. Bu misolda `Mutex<T>` qanday ishlashiga e'tibor qarata olishimiz uchun primitiv tur bilan `Mutex<T>` dan foydalanishni tanladik.

## `RefCell<T>`/`Rc<T>` va `Mutex<T>`/`Arc<T>` ni solishtirish

`counter` o'zgarmas ekanini, lekin uning ichidagi qiymatga o'zgaruvchan reference ola olganimizni payqagan bo'lishingiz mumkin. Bu `Mutex<T>` `Cell` oilasi kabi ichki o'zgaruvchanlik berishini bildiradi. 15-bobda `Rc<T>` ichidagi tarkibni o'zgartira olish uchun `RefCell<T>` dan foydalanganimiz kabi, `Arc<T>` ichidagi tarkibni o'zgartirish uchun `Mutex<T>` dan foydalanamiz.

E'tibor berish kerak bo'lgan yana bir tafsilot shuki, `Mutex<T>` dan foydalanganda Rust sizni hamma turdagi mantiqiy xatolardan himoya qila olmaydi. 15-bobdan eslang, `Rc<T>` dan foydalanish reference halqalarini yaratish xavfi bilan birga kelardi, ularda ikkita `Rc<T>` qiymati bir-biriga ishora qilib, xotira sizishiga sabab bo'ladi. Shunga o'xshab, `Mutex<T>` *deadlocklar* yaratish xavfi bilan birga keladi. Ular amal ikkita resursni qulflashi kerak bo'lib, ikki threadning har biri qulflardan bittasini olganda va ular bir-birini abadiy kutib qolganda yuz beradi. Deadlocklar sizni qiziqtirsa, deadlocki bor Rust dasturini yaratib ko'ring. Keyin istalgan tilda mutexlar uchun deadlockni bartaraf etish strategiyalarini o'rganib, ularni Rustda yozib ko'ring. Standart kutubxonaning `Mutex<T>` va `MutexGuard` uchun API hujjatlarida foydali ma'lumot bor.

Bu bobni `Send` va `Sync` traitlari va ulardan maxsus turlar bilan qanday foydalanish haqida gaplashib yakunlaymiz.

[atomic]: https://doc.rust-lang.org/std/sync/atomic/index.html

---

[← 16.2. Threadlar orasida ma'lumotni xabar uzatish bilan yuborish](ch16-02-message-passing.md) | [Mundarija](README.md) | [16.4. `Send` va `Sync` bilan kengaytiriladigan concurrency →](ch16-04-extensible-concurrency-sync-and-send.md)
