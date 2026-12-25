# 16.2. Threadlar orasida ma'lumotni xabar uzatish bilan yuborish

Xavfsiz concurrencyni ta'minlashning tobora ommalashib borayotgan yondashuvlaridan biri xabar uzatish (message passing), unda threadlar yoki aktorlar bir-biriga ma'lumot bor xabarlar yuborib muloqot qiladi. Bu g'oya [Go tilining hujjatlaridagi](https://golang.org/doc/effective_go.html#concurrency) shiorda shunday ifodalangan: “Xotirani bo'lishish orqali muloqot qilmang, aksincha, muloqot qilish orqali xotirani bo'lishing”.

Xabar yuborishga asoslangan concurrency uchun Rustning standart kutubxonasi kanallarning implementatsiyasini beradi. *Kanal* (channel) ma'lumot bir threaddan boshqasiga yuboriladigan umumiy dasturlash tushunchasi.

Dasturlashdagi kanalni soy yoki daryo kabi bir tomonga oqadigan suv o'zaniga o'xshatish mumkin. Daryoga rezina o'rdakka o'xshash narsani tashlasangiz, u oqim bo'ylab suv yo'lining oxirigacha suzib boradi.

Kanalning ikki yarmi bor: uzatuvchi va qabul qiluvchi. Uzatuvchi yarmi daryoga rezina o'rdakni tashlaydigan yuqori oqimdagi joy, qabul qiluvchi yarmi esa rezina o'rdak pastki oqimda yetib boradigan joy. Kodingizning bir qismi yubormoqchi bo'lgan ma'lumotingiz bilan uzatuvchida metodlarni chaqiradi, boshqa qismi esa qabul qiluvchi uchida kelgan xabarlarni tekshiradi. Uzatuvchi yoki qabul qiluvchi yarmi drop qilinsa, kanal *yopilgan* deyiladi.

Bu yerda qiymatlar hosil qilib, ularni kanal bo'ylab yuboradigan bitta threadi va qiymatlarni qabul qilib, ularni chiqaradigan boshqa threadi bor dasturga bosqichma-bosqich boramiz. Imkoniyatni ko'rsatish uchun kanal yordamida threadlar orasida oddiy qiymatlar yuboramiz. Bu usul bilan tanishganingizdan keyin, kanallardan bir-biri bilan muloqot qilishi kerak bo'lgan istalgan threadlar uchun, masalan, chat tizimi yoki ko'p threadlar hisoblashning qismlarini bajarib, bu qismlarni natijalarni jamlaydigan bitta threadga yuboradigan tizim uchun foydalanishingiz mumkin.

Avval 16-6-listingda kanal yaratamiz, lekin u bilan hech narsa qilmaymiz. E'tibor bering, bu hali kompilyatsiya bo'lmaydi, chunki Rust kanal orqali qanday turdagi qiymatlar yubormoqchi ekanimizni bila olmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
}
```

*16-6-listing: Kanal yaratish va uning ikki yarmini `tx` va `rx` ga berish*

Yangi kanalni `mpsc::channel` funksiyasi yordamida yaratamiz, `mpsc` *multiple producer, single consumer* (ko'p yuboruvchi, bitta qabul qiluvchi) degani. Qisqasi, Rust standart kutubxonasi kanallarni shunday implement qiladiki, kanalning qiymatlar hosil qiladigan bir nechta *yuboruvchi* uchi, lekin bu qiymatlarni iste'mol qiladigan faqat bitta *qabul qiluvchi* uchi bo'lishi mumkin. Bir nechta soy qo'shilib bitta katta daryoga aylanishini tasavvur qiling: istalgan soydan yuborilgan hamma narsa oxirida bitta daryoga tushadi. Hozircha bitta yuboruvchi bilan boshlaymiz, lekin bu misolni ishlaydigan holatga keltirganimizda bir nechta yuboruvchi qo'shamiz.

`mpsc::channel` funksiyasi tuple qaytaradi, uning birinchi elementi yuboruvchi uch, ya'ni uzatuvchi, ikkinchi elementi esa qabul qiluvchi uch, ya'ni qabul qiluvchi. `tx` va `rx` qisqartmalari ko'p sohalarda an'anaga ko'ra mos ravishda *transmitter* (uzatuvchi) va *receiver* (qabul qiluvchi) uchun ishlatiladi, shuning uchun har bir uchni bildirish uchun o'zgaruvchilarimizni shunday nomlaymiz. Tupleni qismlarga ajratadigan pattern bilan `let` statementidan foydalanyapmiz. `let` statementlarida patternlardan foydalanishni va qismlarga ajratishni 19-bobda muhokama qilamiz. Hozircha `let` statementidan bu tarzda foydalanish `mpsc::channel` qaytargan tuplening qismlarini ajratib olishning qulay usuli ekanini bilib qo'ying.

16-7-listingda ko'rsatilganidek, yaratilgan thread asosiy thread bilan muloqot qilishi uchun uzatuvchi uchni yaratilgan threadga ko'chiramiz va undan bitta string yuboramiz. Bu yuqori oqimda daryoga rezina o'rdak tashlash yoki bir threaddan boshqasiga chat xabari yuborishga o'xshaydi.

**Fayl nomi: src/main.rs**

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
    });
}
```

*16-7-listing: `tx` ni yaratilgan threadga ko'chirish va `"hi"` ni yuborish*

Yangi thread yaratish uchun yana `thread::spawn` dan, keyin esa yaratilgan thread `tx` ga egalik qilishi uchun `tx` ni closurega ko'chirishda `move` dan foydalanyapmiz. Kanal orqali xabarlar yubora olishi uchun yaratilgan thread uzatuvchiga egalik qilishi kerak.

Uzatuvchida yubormoqchi bo'lgan qiymatimizni oladigan `send` metodi bor. `send` metodi `Result<T, E>` turini qaytaradi, shuning uchun qabul qiluvchi allaqachon drop qilingan bo'lsa va qiymatni yuboradigan joy bo'lmasa, yuborish amali xato qaytaradi. Bu misolda xato bo'lganda panic qilish uchun `unwrap` ni chaqiryapmiz. Lekin haqiqiy ilovada uni to'g'ri qayta ishlagan bo'lardik: xatolarni to'g'ri qayta ishlash strategiyalarini takrorlash uchun 9-bobga qayting.

16-8-listingda asosiy threaddagi qabul qiluvchidan qiymatni olamiz. Bu daryo oxirida rezina o'rdakni suvdan olish yoki chat xabarini qabul qilishga o'xshaydi.

**Fayl nomi: src/main.rs**

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
    });

    let received = rx.recv().unwrap();
    println!("Got: {received}");
}
```

*16-8-listing: Asosiy threadda `"hi"` qiymatini qabul qilish va uni chiqarish*

Qabul qiluvchida ikkita foydali metod bor: `recv` va `try_recv`. Biz *receive* so'zining qisqartmasi bo'lgan `recv` dan foydalanyapmiz, u asosiy thread bajarilishini bloklaydi va kanal orqali qiymat yuborilguncha kutadi. Qiymat yuborilgach, `recv` uni `Result<T, E>` ichida qaytaradi. Uzatuvchi yopilganda, `recv` boshqa qiymat kelmasligini bildirish uchun xato qaytaradi.

`try_recv` metodi bloklamaydi, buning o'rniga darhol `Result<T, E>` qaytaradi: xabar bo'lsa, uni saqlaydigan `Ok` qiymatini, bu safar xabar bo'lmasa, `Err` qiymatini. `try_recv` dan foydalanish bu threadning xabarlarni kutayotganda qiladigan boshqa ishi bo'lsa foydali: vaqti-vaqti bilan `try_recv` ni chaqiradigan, xabar bo'lsa uni qayta ishlaydigan, aks holda esa yana tekshirguncha biroz vaqt boshqa ish qiladigan sikl yozishimiz mumkin.

Bu misolda soddalik uchun `recv` dan foydalandik. Asosiy threadning xabarlarni kutishdan boshqa qiladigan ishi yo'q, shuning uchun asosiy threadni bloklash o'rinli.

16-8-listingdagi kodni ishga tushirsak, asosiy threaddan chiqarilgan qiymatni ko'ramiz:

```text
Got: hi
```

Ajoyib!

## Ownershipni kanallar orqali uzatish

Ownership qoidalari xabar yuborishda hal qiluvchi rol o'ynaydi, chunki ular xavfsiz concurrent kod yozishga yordam beradi. Concurrent dasturlashda xatolarning oldini olish Rust dasturlaringizda doim ownership haqida o'ylashning afzalligi. Kanallar va ownership muammolarning oldini olish uchun birga qanday ishlashini ko'rsatadigan tajriba o'tkazamiz: yaratilgan threadda `val` qiymatidan uni kanal orqali yuborganimizdan *keyin* foydalanishga urinamiz. Bu kodga nega ruxsat yo'qligini ko'rish uchun 16-9-listingdagi kodni kompilyatsiya qilib ko'ring.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
        println!("val is {val}");
    });

    let received = rx.recv().unwrap();
    println!("Got: {received}");
}
```

*16-9-listing: `val` ni kanal orqali yuborganimizdan keyin undan foydalanishga urinish*

Bu yerda `val` ni `tx.send` yordamida kanal orqali yuborganimizdan keyin chiqarishga urinyapmiz. Bunga ruxsat berish yomon g'oya bo'lardi: qiymat boshqa threadga yuborilgach, biz undan yana foydalanishga urinishimizdan oldin o'sha thread uni o'zgartirishi yoki drop qilishi mumkin. Boshqa threadning o'zgartirishlari nomuvofiq yoki mavjud bo'lmagan ma'lumot tufayli xatolarga yoki kutilmagan natijalarga olib kelishi mumkin. Biroq 16-9-listingdagi kodni kompilyatsiya qilishga urinsak, Rust bizga xato beradi:

```console
$ cargo run
   Compiling message-passing v0.1.0 (file:///projects/message-passing)
error[E0382]: borrow of moved value: `val`
  --> src/main.rs:10:27
   |
 8 |         let val = String::from("hi");
   |             --- move occurs because `val` has type `String`, which does not implement the `Copy` trait
 9 |         tx.send(val).unwrap();
   |                 --- value moved here
10 |         println!("val is {val}");
   |                           ^^^ value borrowed here after move

For more information about this error, try `rustc --explain E0382`.
error: could not compile `message-passing` (bin "message-passing") due to 1 previous error
```

Concurrencydagi xatomiz kompilyatsiya vaqtidagi xatoga olib keldi. `send` funksiyasi o'z parametrining ownershipini oladi va qiymat ko'chirilganda uning ownershipini qabul qiluvchi oladi. Bu qiymatni yuborganimizdan keyin undan tasodifan yana foydalanishimizning oldini oladi, ownership tizimi hamma narsa joyida ekanini tekshiradi.

## Bir nechta qiymat yuborish

16-8-listingdagi kod kompilyatsiya bo'ldi va ishladi, lekin u ikkita alohida thread kanal orqali bir-biri bilan gaplashayotganini aniq ko'rsatmadi.

16-10-listingda 16-8-listingdagi kod concurrent ishlayotganini isbotlaydigan ba'zi o'zgartirishlar qildik: yaratilgan thread endi bir nechta xabar yuboradi va har bir xabar orasida bir soniya to'xtab turadi.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    for received in rx {
        println!("Got: {received}");
    }
}
```

*16-10-listing: Bir nechta xabar yuborish va ularning orasida to'xtab turish*

Bu safar yaratilgan threadda asosiy threadga yubormoqchi bo'lgan stringlarimiz vectori bor. Ularni aylanib chiqib, har birini alohida yuboramiz va `thread::sleep` funksiyasini bir soniyalik `Duration` qiymati bilan chaqirib, ularning orasida to'xtab turamiz.

Asosiy threadda `recv` funksiyasini endi ochiq chaqirmayapmiz: buning o'rniga `rx` dan iterator sifatida foydalanyapmiz. Qabul qilingan har bir qiymatni chiqaryapmiz. Kanal yopilganda, aylanib chiqish tugaydi.

16-10-listingdagi kodni ishga tushirganda, har bir qator orasida bir soniyalik to'xtash bilan quyidagi natijani ko'rishingiz kerak:

```text
Got: hi
Got: from
Got: the
Got: thread
```

Asosiy threaddagi `for` siklida to'xtatib turadigan yoki kechiktiradigan hech qanday kod bo'lmagani uchun, asosiy thread yaratilgan threaddan qiymatlar kelishini kutayotganini bila olamiz.

## Bir nechta yuboruvchi (producer) yaratish

Avvalroq `mpsc` *multiple producer, single consumer* qisqartmasi ekanini aytgan edik. `mpsc` ni amalda ishlatamiz va hammasi bitta qabul qiluvchiga qiymat yuboradigan bir nechta thread yaratish uchun 16-10-listingdagi kodni kengaytiramiz. Buni 16-11-listingda ko'rsatilganidek, uzatuvchini klonlab qilishimiz mumkin.

**Fayl nomi: src/main.rs**

```rust,ignore
    // --snip--

    let (tx, rx) = mpsc::channel();

    let tx1 = tx.clone();
    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];

        for val in vals {
            tx1.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    thread::spawn(move || {
        let vals = vec![
            String::from("more"),
            String::from("messages"),
            String::from("for"),
            String::from("you"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    for received in rx {
        println!("Got: {received}");
    }

    // --snip--
```

*16-11-listing: Bir nechta yuboruvchidan bir nechta xabar yuborish*

Bu safar birinchi yaratilgan threadni yaratishdan oldin uzatuvchida `clone` ni chaqiramiz. Bu bizga birinchi yaratilgan threadga bera oladigan yangi uzatuvchini beradi. Asl uzatuvchini ikkinchi yaratilgan threadga beramiz. Shunda bizda bitta qabul qiluvchiga har biri har xil xabarlar yuboradigan ikkita thread bo'ladi.

Kodni ishga tushirganda natijangiz quyidagiga o'xshash bo'lishi kerak:

```text
Got: hi
Got: more
Got: from
Got: messages
Got: for
Got: the
Got: thread
Got: you
```

Tizimingizga qarab, qiymatlarni boshqa tartibda ko'rishingiz mumkin. Concurrencyni qiziqarli va shu bilan birga qiyin qiladigan narsa ham shu. `thread::sleep` bilan tajriba qilib, har xil threadlarda unga turli qiymatlar bersangiz, har bir ishga tushirish yanada nodeterministik bo'ladi va har safar har xil natija beradi.

Endi kanallar qanday ishlashini ko'rib chiqqanimizdan keyin, concurrencyning boshqa usulini ko'ramiz.

---

[← 16.1. Kodni bir vaqtda bajarish uchun threadlardan foydalanish](ch16-01-threads.md) | [Mundarija](README.md) | [16.3. Umumiy holatli concurrency →](ch16-03-shared-state.md)
