# 17.2. Concurrencyni async bilan qo'llash

Bu bo'limda asyncni 16-bobda threadlar bilan hal qilgan concurrency masalalarimizning ba'zilariga qo'llaymiz. U yerda asosiy g'oyalarning ko'pi haqida gaplashganimiz uchun, bu bo'limda threadlar va futurelar orasidagi farqlarga e'tibor qaratamiz.

Ko'p hollarda async yordamida concurrency bilan ishlash uchun APIlar threadlardan foydalanish uchun APIlarga juda o'xshash. Boshqa hollarda ular ancha farq qiladi. Threadlar va async uchun APIlar o'xshash *ko'rinsa* ham, ular ko'pincha o'zini boshqacha tutadi va tezlikka oid xususiyatlari deyarli har doim har xil bo'ladi.

## `spawn_task` bilan yangi task yaratish

16-bobning [“`spawn` bilan yangi thread yaratish”][thread-spawn] bo'limida bajargan birinchi amalimiz ikkita alohida threadda sanash edi. Xuddi shuni async yordamida qilamiz. `trpl` cratei `thread::spawn` APIsiga juda o'xshash `spawn_task` funksiyasini va `thread::sleep` APIsining async versiyasi bo'lgan `sleep` funksiyasini taqdim etadi. 17-6-listingda ko'rsatilganidek, sanash misolini yozish uchun ulardan birga foydalana olamiz.

**Fayl nomi: src/main.rs**

```rust
use std::time::Duration;

fn main() {
    trpl::block_on(async {
        trpl::spawn_task(async {
            for i in 1..10 {
                println!("hi number {i} from the first task!");
                trpl::sleep(Duration::from_millis(500)).await;
            }
        });

        for i in 1..5 {
            println!("hi number {i} from the second task!");
            trpl::sleep(Duration::from_millis(500)).await;
        }
    });
}
```

*17-6-listing: Asosiy task boshqa narsa chiqarayotganda bir narsani chiqarish uchun yangi task yaratish*

Boshlanish nuqtasi sifatida `main` funksiyamizni `trpl::block_on` bilan sozlaymiz, shunda yuqori darajadagi funksiyamiz async bo'la oladi.

> Eslatma: shu yerdan boshlab bobdagi har bir misolda `main` da `trpl::block_on` bilan xuddi shu o'rovchi kod bo'ladi, shuning uchun uni ko'pincha `main` ning o'zi kabi tushirib qoldiramiz. Uni kodingizga qo'shishni unutmang!

Keyin shu blok ichida ikkita sikl yozamiz, ularning har birida keyingi xabarni yuborishdan oldin yarim soniya (500 millisoniya) kutadigan `trpl::sleep` chaqiruvi bor. Bitta siklni `trpl::spawn_task` tanasiga, ikkinchisini yuqori darajadagi `for` sikliga joylaymiz. `sleep` chaqiruvlaridan keyin `await` ham qo'shamiz.

Bu kod threadga asoslangan implementatsiyaga o'xshab ishlaydi, jumladan, uni ishga tushirganingizda xabarlar terminalingizda boshqa tartibda chiqishini ko'rishingiz mumkin:

```text
hi number 1 from the second task!
hi number 1 from the first task!
hi number 2 from the first task!
hi number 2 from the second task!
hi number 3 from the first task!
hi number 3 from the second task!
hi number 4 from the first task!
hi number 4 from the second task!
hi number 5 from the first task!
```

Bu versiya asosiy async blok tanasidagi `for` sikli tugashi bilan to'xtaydi, chunki `main` funksiyasi tugaganda `spawn_task` yaratgan task to'xtatiladi. U task oxirigacha ishlashini istasangiz, birinchi task tugashini kutish uchun join handledan foydalanishingiz kerak bo'ladi. Threadlarda thread ishini tugatguncha “bloklash” uchun `join` metodidan foydalangan edik. 17-7-listingda xuddi shu narsani qilish uchun `await` dan foydalana olamiz, chunki task handlening o'zi future. Uning `Output` turi `Result`, shuning uchun uni await qilgandan keyin unwrap ham qilamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
        let handle = trpl::spawn_task(async {
            for i in 1..10 {
                println!("hi number {i} from the first task!");
                trpl::sleep(Duration::from_millis(500)).await;
            }
        });

        for i in 1..5 {
            println!("hi number {i} from the second task!");
            trpl::sleep(Duration::from_millis(500)).await;
        }

        handle.await.unwrap();
```

*17-7-listing: Taskni oxirigacha ishga tushirish uchun join handle bilan `await` dan foydalanish*

Yangilangan bu versiya *ikkala* sikl ham tugaguncha ishlaydi:

```text
hi number 1 from the second task!
hi number 1 from the first task!
hi number 2 from the first task!
hi number 2 from the second task!
hi number 3 from the first task!
hi number 3 from the second task!
hi number 4 from the first task!
hi number 4 from the second task!
hi number 5 from the first task!
hi number 6 from the first task!
hi number 7 from the first task!
hi number 8 from the first task!
hi number 9 from the first task!
```

Shu paytgacha async va threadlar bizga o'xshash natijalarni faqat boshqa sintaksis bilan berayotgandek ko'rinadi: join handleda `join` ni chaqirish o'rniga `await` dan foydalanamiz va `sleep` chaqiruvlarini await qilamiz.

Kattaroq farq shuki, buni qilish uchun operatsion tizimning yana bir threadini yaratishimiz kerak bo'lmadi. Aslida, bu yerda hatto task yaratishimiz ham shart emas. Async bloklar nomsiz futurelarga kompilyatsiya bo'lgani uchun, har bir siklni async blokka qo'yishimiz va runtime `trpl::join` funksiyasi yordamida ikkalasini ham oxirigacha ishga tushirishini ta'minlashimiz mumkin.

16-bobning [“Hamma thread tugashini kutish”][join-handles] bo'limida `std::thread::spawn` ni chaqirganda qaytariladigan `JoinHandle` turida `join` metodidan qanday foydalanishni ko'rsatgan edik. `trpl::join` funksiyasi shunga o'xshash, lekin futurelar uchun. Unga ikkita future bersangiz, u bitta yangi future hosil qiladi, uning natijasi *ikkala* future ham tugagach, siz bergan har bir futurening natijasi bor tuple bo'ladi. Shunday qilib, 17-8-listingda `fut1` va `fut2` ning ikkalasi ham tugashini kutish uchun `trpl::join` dan foydalanamiz. `fut1` va `fut2` ni await *qilmaymiz*, buning o'rniga `trpl::join` hosil qilgan yangi futureni await qilamiz. Natijani e'tiborsiz qoldiramiz, chunki u shunchaki ikkita unit qiymati bor tuple.

**Fayl nomi: src/main.rs**

```rust,ignore
        let fut1 = async {
            for i in 1..10 {
                println!("hi number {i} from the first task!");
                trpl::sleep(Duration::from_millis(500)).await;
            }
        };

        let fut2 = async {
            for i in 1..5 {
                println!("hi number {i} from the second task!");
                trpl::sleep(Duration::from_millis(500)).await;
            }
        };

        trpl::join(fut1, fut2).await;
```

*17-8-listing: Ikkita nomsiz futureni await qilish uchun `trpl::join` dan foydalanish*

Buni ishga tushirsak, ikkala future ham oxirigacha ishlaganini ko'ramiz:

```text
hi number 1 from the first task!
hi number 1 from the second task!
hi number 2 from the first task!
hi number 2 from the second task!
hi number 3 from the first task!
hi number 3 from the second task!
hi number 4 from the first task!
hi number 4 from the second task!
hi number 5 from the first task!
hi number 6 from the first task!
hi number 7 from the first task!
hi number 8 from the first task!
hi number 9 from the first task!
```

Endi har safar aynan bir xil tartibni ko'rasiz, bu threadlarda va 17-7-listingda `trpl::spawn_task` bilan ko'rganimizdan juda farq qiladi. Buning sababi, `trpl::join` funksiyasi *adolatli* (fair), ya'ni u har bir futureni bir xil tez-tez tekshiradi, ular orasida navbatma-navbat almashadi va ikkinchisi tayyor bo'lsa, birinchisining oldinga o'tib ketishiga hech qachon yo'l qo'ymaydi. Threadlarda qaysi threadni tekshirish va unga qancha vaqt ishlashga ruxsat berishni operatsion tizim hal qiladi. Async Rustda qaysi taskni tekshirishni runtime hal qiladi. (Amalda tafsilotlar murakkablashadi, chunki async runtime concurrencyni boshqarish usulining qismi sifatida ichkarida operatsion tizim threadlaridan foydalanishi mumkin, shuning uchun adolatni kafolatlash runtimega ko'proq ish bo'lishi mumkin, lekin bu baribir mumkin!) Runtimelar har bir amal uchun adolatni kafolatlashi shart emas va ular ko'pincha adolatni xohlaysizmi yoki yo'qmi, tanlashingiz uchun har xil APIlarni taklif qiladi.

Futurelarni await qilishning mana bu variantlaridan ba'zilarini sinab, ular nima qilishini ko'ring:

- Sikllarning biri yoki ikkalasi atrofidagi async blokni olib tashlang.
- Har bir async blokni uni aniqlagandan keyin darhol await qiling.
- Faqat birinchi siklni async blokka o'rang va natijadagi futureni ikkinchi sikl tanasidan keyin await qiling.

Qo'shimcha sinov sifatida, kodni ishga tushirishdan *oldin* har bir holatda natija qanday bo'lishini aniqlay olasizmi, ko'ring!

<a id="message-passing"></a>

<a id="sending-data-between-two-tasks-using-message-passing"></a>

## Ikki task orasida ma'lumotni xabar uzatish bilan yuborish

Futurelar orasida ma'lumot bo'lishish ham tanish bo'ladi: yana xabar uzatishdan foydalanamiz, lekin bu safar turlar va funksiyalarning async versiyalari bilan. Threadlarga asoslangan va futurelarga asoslangan concurrency orasidagi ba'zi asosiy farqlarni ko'rsatish uchun 16-bobning [“Threadlar orasida ma'lumotni xabar uzatish bilan yuborish”][message-passing-threads] bo'limidagidan biroz boshqacha yo'l tutamiz. 17-9-listingda faqat bitta async blok bilan boshlaymiz, alohida thread yaratganimiz kabi alohida task *yaratmaymiz*.

**Fayl nomi: src/main.rs**

```rust,ignore
        let (tx, mut rx) = trpl::channel();

        let val = String::from("hi");
        tx.send(val).unwrap();

        let received = rx.recv().await.unwrap();
        println!("received '{received}'");
```

*17-9-listing: Async kanal yaratish va uning ikki yarmini `tx` va `rx` ga berish*

Bu yerda `trpl::channel` dan foydalanamiz, u 16-bobda threadlar bilan ishlatgan ko'p yuboruvchi, bitta qabul qiluvchili kanal APIsining async versiyasi. APIning async versiyasi threadga asoslangan versiyasidan biroz farq qiladi: u o'zgarmas emas, o'zgaruvchan `rx` qabul qiluvchisidan foydalanadi va uning `recv` metodi qiymatni to'g'ridan-to'g'ri hosil qilish o'rniga, await qilishimiz kerak bo'lgan futureni hosil qiladi. Endi yuboruvchidan qabul qiluvchiga xabarlar yubora olamiz. E'tibor bering, alohida thread yoki hatto task yaratishimiz shart emas, shunchaki `rx.recv` chaqiruvini await qilishimiz kerak.

`std::mpsc::channel` dagi sinxron `Receiver::recv` metodi xabar qabul qilguncha bloklaydi. `trpl::Receiver::recv` metodi esa bloklamaydi, chunki u async. Bloklash o'rniga u xabar qabul qilinguncha yoki kanalning yuboruvchi tomoni yopilguncha boshqaruvni runtimega qaytaradi. `send` chaqiruvini esa await qilmaymiz, chunki u bloklamaydi. Bunga ehtiyoj ham yo'q, chunki biz xabar yuborayotgan kanal cheklanmagan (unbounded).

> Eslatma: bu async kodning hammasi `trpl::block_on` chaqiruvidagi async blokda ishlagani uchun, uning ichidagi hamma narsa bloklashdan qochishi mumkin. Biroq undan *tashqaridagi* kod `block_on` funksiyasi qaytguncha bloklanadi. `trpl::block_on` funksiyasining butun ma'nosi ham shunda: u biror async kodda qayerda bloklashni va demak, sinxron va async kod orasida qayerda o'tishni *tanlash* imkonini beradi.

Bu misolda ikki narsaga e'tibor bering. Birinchidan, xabar darhol yetib keladi. Ikkinchidan, bu yerda futuredan foydalansak ham, hali concurrency yo'q. Listingdagi hamma narsa futurelar qatnashmagandagidek, ketma-ket yuz beradi.

Birinchi qismini hal qilish uchun 17-10-listingda ko'rsatilganidek, bir qator xabarlar yuboramiz va ularning orasida kutib turamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
        let (tx, mut rx) = trpl::channel();

        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("future"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            trpl::sleep(Duration::from_millis(500)).await;
        }

        while let Some(value) = rx.recv().await {
            println!("received '{value}'");
        }
```

*17-10-listing: Async kanal orqali bir nechta xabar yuborish va qabul qilish va har bir xabar orasida `await` bilan kutib turish*

Xabarlarni yuborishdan tashqari, ularni qabul qilishimiz ham kerak. Bu holda nechta xabar kelishini bilganimiz uchun, buni `rx.recv().await` ni to'rt marta chaqirib, qo'lda qilishimiz mumkin edi. Biroq amalda odatda soni *noma'lum* xabarlarni kutamiz, shuning uchun boshqa xabar yo'qligini aniqlaguncha kutishda davom etishimiz kerak.

16-10-listingda sinxron kanaldan qabul qilingan hamma elementlarni qayta ishlash uchun `for` siklidan foydalangan edik. Biroq Rustda *asinxron hosil qilinadigan* elementlar ketma-ketligi bilan `for` siklidan foydalanishning usuli hali yo'q, shuning uchun avval ko'rmagan siklimizdan foydalanishimiz kerak: `while let` shartli sikli. Bu 6-bobning [“`if let` va `let...else` bilan ixcham boshqaruv oqimi”][if-let] bo'limida ko'rgan `if let` konstruksiyasining sikl versiyasi. Sikl u ko'rsatgan pattern qiymatga mos kelishda davom etar ekan, bajarilishda davom etadi.

`rx.recv` chaqiruvi future hosil qiladi va biz uni await qilamiz. Runtime future tayyor bo'lguncha uni to'xtatib turadi. Xabar kelgan har safar futurening natijasi `Some(message)` bo'ladi. Kanal yopilganda esa, *birorta* xabar kelgan-kelmaganidan qat'i nazar, futurening natijasi `None` bo'ladi, bu boshqa qiymat yo'qligini va demak, polling qilishni, ya'ni await qilishni to'xtatishimiz kerakligini bildiradi.

`while let` sikli bularning hammasini birlashtiradi. `rx.recv().await` ni chaqirish natijasi `Some(message)` bo'lsa, xabarga murojaat qila olamiz va xuddi `if let` dagi kabi undan sikl tanasida foydalana olamiz. Natija `None` bo'lsa, sikl tugaydi. Sikl har safar bir aylanishni tugatganda, u yana await nuqtasiga yetib keladi, shuning uchun runtime uni boshqa xabar kelguncha yana to'xtatib turadi.

Kod endi hamma xabarlarni muvaffaqiyatli yuboradi va qabul qiladi. Afsuski, hali bir nechta muammo bor. Birinchidan, xabarlar yarim soniyalik oraliqlar bilan kelmaydi. Ular dasturni ishga tushirganimizdan 2 soniya (2000 millisoniya) keyin hammasi birdan keladi. Ikkinchidan, bu dastur hech qachon tugamaydi ham! U yangi xabarlarni abadiy kutadi. Uni <kbd>ctrl</kbd>-<kbd>C</kbd> yordamida to'xtatishingiz kerak bo'ladi.

### Bitta async blok ichidagi kod ketma-ket bajariladi

Avval nega xabarlar har birining orasidagi kechikish bilan emas, to'liq kechikishdan keyin hammasi birdan kelishini ko'rib chiqamiz. Berilgan async blok ichida `await` kalit so'zlari kodda qanday tartibda tursa, dastur ishlaganda ham shu tartibda bajariladi.

17-10-listingda faqat bitta async blok bor, shuning uchun undagi hamma narsa chiziqli ishlaydi. Hali ham concurrency yo'q. Hamma `tx.send` chaqiruvlari hamma `trpl::sleep` chaqiruvlari va ularning await nuqtalari bilan aralash holda bajariladi. Shundan keyingina `while let` sikli `recv` chaqiruvlaridagi `await` nuqtalaridan o'ta boshlaydi.

Kutish har bir xabar orasida bo'ladigan, biz xohlagan xatti-harakatga erishish uchun, 17-11-listingda ko'rsatilganidek, `tx` va `rx` amallarini o'z async bloklariga qo'yishimiz kerak. Shunda runtime xuddi 17-8-listingdagi kabi `trpl::join` yordamida ularning har birini alohida bajara oladi. Bu yerda ham alohida futurelarni emas, `trpl::join` ni chaqirish natijasini await qilamiz. Alohida futurelarni ketma-ket await qilsak, yana ketma-ket oqimga qaytib qolardik, biz esa aynan shunday *qilmaslikka* harakat qilyapmiz.

**Fayl nomi: src/main.rs**

```rust,ignore
        let tx_fut = async {
            let vals = vec![
                String::from("hi"),
                String::from("from"),
                String::from("the"),
                String::from("future"),
            ];

            for val in vals {
                tx.send(val).unwrap();
                trpl::sleep(Duration::from_millis(500)).await;
            }
        };

        let rx_fut = async {
            while let Some(value) = rx.recv().await {
                println!("received '{value}'");
            }
        };

        trpl::join(tx_fut, rx_fut).await;
```

*17-11-listing: `send` va `recv` ni o'z `async` bloklariga ajratish va shu bloklarning futurelarini await qilish*

17-11-listingdagi yangilangan kod bilan xabarlar 2 soniyadan keyin hammasi birdan emas, 500 millisoniyalik oraliqlar bilan chiqariladi.

### Ownershipni async blokka ko'chirish

Lekin `while let` sikli `trpl::join` bilan birga qanday ishlashi sababli dastur hali ham hech qachon tugamaydi:

- `trpl::join` qaytargan future faqat unga berilgan *ikkala* future ham tugagandagina tugaydi.
- `tx_fut` futurei `vals` dagi oxirgi xabarni yuborgandan keyingi kutishni tugatgach tugaydi.
- `rx_fut` futurei `while let` sikli tugamaguncha tugamaydi.
- `while let` sikli `rx.recv` ni await qilish `None` ni bermaguncha tugamaydi.
- `rx.recv` ni await qilish faqat kanalning boshqa uchi yopilgandagina `None` qaytaradi.
- Kanal faqat `rx.close` ni chaqirsak yoki yuboruvchi tomoni `tx` drop qilinsa yopiladi.
- Biz hech qayerda `rx.close` ni chaqirmaymiz va `trpl::block_on` ga berilgan eng tashqi async blok tugamaguncha `tx` drop qilinmaydi.
- Blok tugay olmaydi, chunki u `trpl::join` tugashini kutib bloklangan, bu esa bizni shu ro'yxatning boshiga qaytaradi.

Hozir xabarlarni yuboradigan async blokimiz `tx` ni faqat *borrow qiladi*, chunki xabar yuborish ownershipni talab qilmaydi, lekin `tx` ni shu async blokka *ko'chira* olsak, blok tugaganda u drop qilinardi. 13-bobning [“Referenceni ushlash yoki ownershipni ko'chirish”][capture-or-move] bo'limida `move` kalit so'zidan closurelar bilan qanday foydalanishni o'rgandingiz va 16-bobning [“Threadlar bilan `move` closurelardan foydalanish”][move-threads] bo'limida muhokama qilinganidek, threadlar bilan ishlaganda ma'lumotni ko'pincha closurelarga ko'chirishimiz kerak bo'ladi. Xuddi shu holatlar async bloklarga ham tegishli, shuning uchun `move` kalit so'zi async bloklar bilan ham closurelar bilan ishlagandek ishlaydi.

17-12-listingda xabarlarni yuborish uchun ishlatiladigan blokni `async` dan `async move` ga o'zgartiramiz.

**Fayl nomi: src/main.rs**

```rust,ignore
        let (tx, mut rx) = trpl::channel();

        let tx_fut = async move {
            // --snip--
```

*17-12-listing: 17-11-listingdagi kodning ishini tugatgach to'g'ri to'xtaydigan versiyasi*

Kodning *shu* versiyasini ishga tushirsak, u oxirgi xabar yuborilib, qabul qilingandan keyin ohista to'xtaydi. Keyin bittadan ko'p futuredan ma'lumot yuborish uchun nimani o'zgartirish kerakligini ko'ramiz.

### Bir nechta futureni `join!` makrosi bilan birlashtirish

Bu async kanal ham ko'p yuboruvchili kanal, shuning uchun 17-13-listingda ko'rsatilganidek, bir nechta futuredan xabar yubormoqchi bo'lsak, `tx` da `clone` ni chaqira olamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
        let (tx, mut rx) = trpl::channel();

        let tx1 = tx.clone();
        let tx1_fut = async move {
            let vals = vec![
                String::from("hi"),
                String::from("from"),
                String::from("the"),
                String::from("future"),
            ];

            for val in vals {
                tx1.send(val).unwrap();
                trpl::sleep(Duration::from_millis(500)).await;
            }
        };

        let rx_fut = async {
            while let Some(value) = rx.recv().await {
                println!("received '{value}'");
            }
        };

        let tx_fut = async move {
            let vals = vec![
                String::from("more"),
                String::from("messages"),
                String::from("for"),
                String::from("you"),
            ];

            for val in vals {
                tx.send(val).unwrap();
                trpl::sleep(Duration::from_millis(1500)).await;
            }
        };

        trpl::join!(tx1_fut, tx_fut, rx_fut);
```

*17-13-listing: Async bloklar bilan bir nechta yuboruvchidan foydalanish*

Avval `tx` ni klonlab, birinchi async blokdan tashqarida `tx1` ni yaratamiz. `tx1` ni avval `tx` bilan qilganimizdek, shu blokka ko'chiramiz. Keyinroq asl `tx` ni *yangi* async blokka ko'chiramiz, u yerda biroz sekinroq kechikish bilan yana xabarlar yuboramiz. Bu yangi async blokni xabarlarni qabul qiladigan async blokdan keyin qo'ydik, lekin u undan oldin ham turishi mumkin edi. Muhimi futurelar yaratilgan tartib emas, ular await qilinadigan tartib.

Ham `tx`, ham `tx1` shu bloklar tugaganda drop qilinishi uchun, xabar yuboradigan ikkala async blok ham `async move` bloki bo'lishi kerak. Aks holda yana boshida duch kelgan cheksiz siklimizga qaytib qolamiz.

Nihoyat, qo'shimcha futureni qayta ishlash uchun `trpl::join` dan `trpl::join!` ga o'tamiz: `join!` makrosi futurelar soni kompilyatsiya vaqtida ma'lum bo'lsa, istalgan sondagi futurelarni await qiladi. Soni noma'lum futurelar to'plamini await qilishni bu bobda keyinroq muhokama qilamiz.

Endi ikkala yuboruvchi futuredan kelgan hamma xabarlarni ko'ramiz va yuboruvchi futurelar yuborgandan keyin biroz har xil kechikishlardan foydalangani uchun, xabarlar ham shu har xil oraliqlar bilan qabul qilinadi:

```text
received 'hi'
received 'more'
received 'from'
received 'the'
received 'messages'
received 'future'
received 'for'
received 'you'
```

Futurelar orasida ma'lumot yuborish uchun xabar uzatishdan qanday foydalanishni, async blok ichidagi kod qanday ketma-ket ishlashini, ownershipni async blokka qanday ko'chirishni va bir nechta futureni qanday birlashtirishni o'rgandik. Keyin runtimega boshqa taskka o'tishi mumkinligini qanday va nega aytishni muhokama qilamiz.

[thread-spawn]: ch16-01-threads.md#creating-a-new-thread-with-spawn
[join-handles]: ch16-01-threads.md#waiting-for-all-threads-to-finish
[message-passing-threads]: ch16-02-message-passing.md
[if-let]: ch06-03-if-let.md
[capture-or-move]: ch13-01-closures.md#capturing-references-or-moving-ownership
[move-threads]: ch16-01-threads.md#using-move-closures-with-threads

---

[← 17.1. Futurelar va async sintaksisi](ch17-01-futures-and-syntax.md) | [Mundarija](README.md) | [17.3. Boshqaruvni runtimega berish →](ch17-03-more-futures.md)
