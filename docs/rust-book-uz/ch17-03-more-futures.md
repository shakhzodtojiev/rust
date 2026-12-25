# 17.3. Boshqaruvni runtimega berish

[“Birinchi async dasturimiz”][async-program] bo'limidan eslang, har bir await nuqtasida, await qilinayotgan future tayyor bo'lmasa, Rust runtimega taskni to'xtatib turib, boshqasiga o'tish imkonini beradi. Teskarisi ham to'g'ri: Rust async bloklarni *faqat* await nuqtasida to'xtatib turadi va boshqaruvni runtimega qaytaradi. Await nuqtalari orasidagi hamma narsa sinxron.

Demak, async blokda await nuqtasisiz ko'p ish qilsangiz, shu future boshqa hamma futurelarning oldinga siljishini bloklaydi. Buni ba'zan bir future boshqa futurelarni *och qoldiradi* (starving) deb atashlarini eshitishingiz mumkin. Ba'zi hollarda bu katta muammo bo'lmasligi mumkin. Biroq qimmatga tushadigan sozlash yoki uzoq davom etadigan ish bajarayotgan bo'lsangiz yoki biror vazifani cheksiz davom ettiradigan futureingiz bo'lsa, boshqaruvni runtimega qachon va qayerda qaytarishni o'ylashingiz kerak bo'ladi.

Och qoldirish muammosini ko'rsatish uchun uzoq davom etadigan amalni simulyatsiya qilamiz va keyin uni qanday hal qilishni o'rganamiz. 17-14-listing `slow` funksiyasini tanishtiradi.

**Fayl nomi: src/main.rs**

```rust,ignore
fn slow(name: &str, ms: u64) {
    thread::sleep(Duration::from_millis(ms));
    println!("'{name}' ran for {ms}ms");
}
```

*17-14-listing: Sekin amallarni simulyatsiya qilish uchun `thread::sleep` dan foydalanish*

Bu kod `trpl::sleep` o'rniga `std::thread::sleep` dan foydalanadi, shunda `slow` ni chaqirish joriy threadni bir necha millisoniyaga bloklaydi. Ham uzoq davom etadigan, ham bloklovchi haqiqiy amallar o'rniga `slow` dan foydalana olamiz.

17-15-listingda ikkita futureda CPU bilan cheklangan shunday ishni bajarishga taqlid qilish uchun `slow` dan foydalanamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
        let a = async {
            println!("'a' started.");
            slow("a", 30);
            slow("a", 10);
            slow("a", 20);
            trpl::sleep(Duration::from_millis(50)).await;
            println!("'a' finished.");
        };

        let b = async {
            println!("'b' started.");
            slow("b", 75);
            slow("b", 10);
            slow("b", 15);
            slow("b", 350);
            trpl::sleep(Duration::from_millis(50)).await;
            println!("'b' finished.");
        };

        trpl::select(a, b).await;
```

*17-15-listing: Sekin amallarni simulyatsiya qilish uchun `slow` funksiyasini chaqirish*

Har bir future boshqaruvni runtimega faqat bir qancha sekin amalni bajarib bo'lgandan *keyin* qaytaradi. Bu kodni ishga tushirsangiz, mana bu natijani ko'rasiz:

```text
'a' started.
'a' ran for 30ms
'a' ran for 10ms
'a' ran for 20ms
'b' started.
'b' ran for 75ms
'b' ran for 10ms
'b' ran for 15ms
'b' ran for 350ms
'a' finished.
```

Ikkita URLni yuklab oladigan futurelarni poyga qildirish uchun `trpl::select` dan foydalangan 17-5-listingdagi kabi, `select` hali ham `a` tugashi bilan tugaydi. Lekin ikki futuredagi `slow` chaqiruvlari bir-biri bilan aralashmaydi. `a` futurei `trpl::sleep` chaqiruvi await qilinguncha o'zining hamma ishini bajaradi, keyin `b` futurei o'zining `trpl::sleep` chaqiruvi await qilinguncha hamma ishini bajaradi va nihoyat `a` futurei tugaydi. Ikkala future ham sekin vazifalari orasida oldinga siljishi uchun boshqaruvni runtimega qaytaradigan await nuqtalari kerak. Demak, bizga await qila oladigan biror narsa kerak!

Boshqaruvning bunday topshirilishini 17-15-listingda allaqachon ko'rishimiz mumkin: `a` futurei oxiridagi `trpl::sleep` ni olib tashlasak, u `b` futurei *umuman* ishlamasdan tugardi. 17-16-listingda ko'rsatilganidek, amallar navbatma-navbat oldinga siljishi uchun boshlang'ich nuqta sifatida `trpl::sleep` funksiyasidan foydalanib ko'ramiz.

**Fayl nomi: src/main.rs**

```rust,ignore
        let one_ms = Duration::from_millis(1);

        let a = async {
            println!("'a' started.");
            slow("a", 30);
            trpl::sleep(one_ms).await;
            slow("a", 10);
            trpl::sleep(one_ms).await;
            slow("a", 20);
            trpl::sleep(one_ms).await;
            println!("'a' finished.");
        };

        let b = async {
            println!("'b' started.");
            slow("b", 75);
            trpl::sleep(one_ms).await;
            slow("b", 10);
            trpl::sleep(one_ms).await;
            slow("b", 15);
            trpl::sleep(one_ms).await;
            slow("b", 350);
            trpl::sleep(one_ms).await;
            println!("'b' finished.");
        };
```

*17-16-listing: Amallar navbatma-navbat oldinga siljishi uchun `trpl::sleep` dan foydalanish*

Har bir `slow` chaqiruvi orasiga await nuqtalari bor `trpl::sleep` chaqiruvlarini qo'shdik. Endi ikki futurening ishi aralashib boradi:

```text
'a' started.
'a' ran for 30ms
'b' started.
'b' ran for 75ms
'a' ran for 10ms
'b' ran for 10ms
'a' ran for 20ms
'b' ran for 15ms
'a' finished.
```

`a` futurei boshqaruvni `b` ga topshirishdan oldin baribir biroz ishlaydi, chunki u `trpl::sleep` ni chaqirishidan oldin `slow` ni chaqiradi, lekin shundan keyin futurelardan biri await nuqtasiga yetgan har safar ular almashib turadi. Bu holda buni `slow` ning har bir chaqiruvidan keyin qildik, lekin ishni o'zimizga eng mantiqli tuyulgan har qanday usulda bo'lishimiz mumkin.

Lekin bu yerda aslida *kutib turishni* xohlamaymiz: imkon qadar tez oldinga siljishni xohlaymiz. Bizga faqat boshqaruvni runtimega qaytarish kerak. Buni `trpl::yield_now` funksiyasi yordamida to'g'ridan-to'g'ri qila olamiz. 17-17-listingda shu `trpl::sleep` chaqiruvlarining hammasini `trpl::yield_now` bilan almashtiramiz.

**Fayl nomi: src/main.rs**

```rust,ignore
        let a = async {
            println!("'a' started.");
            slow("a", 30);
            trpl::yield_now().await;
            slow("a", 10);
            trpl::yield_now().await;
            slow("a", 20);
            trpl::yield_now().await;
            println!("'a' finished.");
        };

        let b = async {
            println!("'b' started.");
            slow("b", 75);
            trpl::yield_now().await;
            slow("b", 10);
            trpl::yield_now().await;
            slow("b", 15);
            trpl::yield_now().await;
            slow("b", 350);
            trpl::yield_now().await;
            println!("'b' finished.");
        };
```

*17-17-listing: Amallar navbatma-navbat oldinga siljishi uchun `yield_now` dan foydalanish*

Bu kod asl niyatni aniqroq bildiradi va `sleep` dan foydalanishdan sezilarli tezroq bo'lishi mumkin, chunki `sleep` ishlatadigan taymer kabi taymerlarning qanchalik mayda vaqtni o'lchay olishida ko'pincha cheklovlar bor. Masalan, biz foydalanayotgan `sleep` versiyasi, unga bir nanosoniyalik `Duration` bersak ham, har doim kamida bir millisoniya kutadi. Yana bir bor aytamiz, zamonaviy kompyuterlar *tez*: ular bir millisoniyada juda ko'p narsa qila oladi!

Bu dasturingiz yana nima qilayotganiga qarab, async hatto hisoblash bilan cheklangan vazifalar uchun ham foydali bo'lishi mumkinligini bildiradi, chunki u dasturning har xil qismlari orasidagi munosabatlarni tuzish uchun foydali vositani beradi (lekin async holat mashinasining qo'shimcha xarajati evaziga). Bu *kooperativ ko'p vazifalilikning* (cooperative multitasking) bir shakli, unda har bir future await nuqtalari orqali boshqaruvni qachon topshirishini o'zi belgilay oladi. Shuning uchun har bir future juda uzoq bloklashdan saqlanish mas'uliyatiga ham ega. Rustga asoslangan ba'zi o'rnatilgan (embedded) operatsion tizimlarda bu ko'p vazifalilikning *yagona* turi!

Albatta, haqiqiy kodda odatda har bir qatorda funksiya chaqiruvlarini await nuqtalari bilan almashtirib turmaysiz. Boshqaruvni bu tarzda topshirish nisbatan arzon bo'lsa ham, tekin emas. Ko'p hollarda hisoblash bilan cheklangan vazifani bo'laklashga urinish uni ancha sekinlashtirishi mumkin, shuning uchun ba'zan *umumiy* tezlik uchun amalning qisqa muddat bloklashiga yo'l qo'yish yaxshiroq. Kodingizni aslida nima sekinlashtirayotganini bilish uchun har doim o'lchang. Lekin concurrent bajarilishini kutgan ko'p ishingiz ketma-ket bajarilayotganini *ko'rsangiz*, shu asosiy qonuniyatni yodda tutish muhim!

<a id="building-our-own-async-abstractions"></a>

## O'z async abstraksiyalarimizni yaratish

Yangi patternlar yaratish uchun futurelarni birlashtirishimiz ham mumkin. Masalan, bizda bor async qurilish bloklaridan `timeout` funksiyasini yarata olamiz. Tugatganimizda, natija yanada ko'proq async abstraksiyalar yaratish uchun foydalana oladigan yana bir qurilish bloki bo'ladi.

17-18-listingda bu `timeout` sekin future bilan qanday ishlashini kutishimiz ko'rsatilgan.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
        let slow = async {
            trpl::sleep(Duration::from_secs(5)).await;
            "Finally finished"
        };

        match timeout(slow, Duration::from_secs(2)).await {
            Ok(message) => println!("Succeeded with '{message}'"),
            Err(duration) => {
                println!("Failed after {} seconds", duration.as_secs())
            }
        }
```

*17-18-listing: Sekin amalni vaqt chegarasi bilan ishga tushirish uchun tasavvurimizdagi `timeout` dan foydalanish*

Buni yozamiz! Boshlash uchun `timeout` APIsi haqida o'ylab ko'ramiz:

- Uni await qila olishimiz uchun uning o'zi async funksiya bo'lishi kerak.
- Uning birinchi parametri ishga tushiriladigan future bo'lishi kerak. U istalgan future bilan ishlay olishi uchun uni generic qilishimiz mumkin.
- Uning ikkinchi parametri maksimal kutish vaqti bo'ladi. `Duration` dan foydalansak, uni `trpl::sleep` ga uzatish oson bo'ladi.
- U `Result` qaytarishi kerak. Future muvaffaqiyatli tugasa, `Result` future hosil qilgan qiymat bor `Ok` bo'ladi. Vaqt chegarasi avval tugasa, `Result` timeout kutgan davomiylik bor `Err` bo'ladi.

17-19-listingda bu e'lon ko'rsatilgan.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
async fn timeout<F: Future>(
    future_to_try: F,
    max_time: Duration,
) -> Result<F::Output, Duration> {
    // Implementatsiyamiz shu yerda bo'ladi!
}
```

*17-19-listing: `timeout` signaturasini aniqlash*

Bu turlar bo'yicha maqsadlarimizga mos keladi. Endi bizga kerakli *xatti-harakat* haqida o'ylaymiz: berilgan futureni davomiylik bilan poyga qildirmoqchimiz. Davomiylikdan taymer futurei yaratish uchun `trpl::sleep` dan, shu taymerni chaqiruvchi beradigan future bilan birga ishga tushirish uchun `trpl::select` dan foydalana olamiz.

17-20-listingda `trpl::select` ni await qilish natijasini patternlar bilan tekshirib, `timeout` ni yozamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
use trpl::Either;

// --snip--

async fn timeout<F: Future>(
    future_to_try: F,
    max_time: Duration,
) -> Result<F::Output, Duration> {
    match trpl::select(future_to_try, trpl::sleep(max_time)).await {
        Either::Left(output) => Ok(output),
        Either::Right(_) => Err(max_time),
    }
}
```

*17-20-listing: `timeout` ni `select` va `sleep` bilan aniqlash*

`trpl::select` implementatsiyasi adolatli emas: u argumentlarni har doim ular berilgan tartibda poll qiladi (boshqa `select` implementatsiyalari birinchi bo'lib qaysi argumentni poll qilishni tasodifiy tanlaydi). Shuning uchun, `max_time` juda qisqa davomiylik bo'lsa ham, `future_to_try` tugash imkoniga ega bo'lishi uchun uni `select` ga birinchi qilib beramiz. `future_to_try` birinchi tugasa, `select` `future_to_try` ning natijasi bilan `Left` qaytaradi. `timer` birinchi tugasa, `select` taymerning `()` natijasi bilan `Right` qaytaradi.

`future_to_try` muvaffaqiyatli tugab, `Left(output)` olsak, `Ok(output)` qaytaramiz. Buning o'rniga kutish taymeri tugab, `Right(())` olsak, `()` ni `_` bilan e'tiborsiz qoldiramiz va `Err(max_time)` qaytaramiz.

Shu bilan bizda ikkita boshqa async yordamchidan yaratilgan ishlaydigan `timeout` bor. Kodimizni ishga tushirsak, u vaqt chegarasi tugagandan keyin muvaffaqiyatsizlik holatini chiqaradi:

```text
Failed after 2 seconds
```

Futurelar boshqa futurelar bilan birlasha olgani uchun, kichikroq async qurilish bloklaridan foydalanib, juda kuchli vositalar yaratishingiz mumkin. Masalan, xuddi shu yondashuvdan timeoutlarni qayta urinishlar bilan birlashtirish uchun foydalanib, ularni o'z navbatida tarmoq chaqiruvlari (17-5-listingdagilar kabi) kabi amallar bilan ishlatishingiz mumkin.

Amalda odatda bevosita `async` va `await` bilan, ikkinchi navbatda esa eng tashqi futurelar qanday bajarilishini boshqarish uchun `select` kabi funksiyalar va `join!` makrosi kabi makrolar bilan ishlaysiz.

Shu bilan bir vaqtda bir nechta future bilan ishlashning bir qancha usullarini ko'rdik. Keyin *streamlar* yordamida vaqt davomida ketma-ket keladigan bir nechta future bilan qanday ishlashimiz mumkinligini ko'ramiz.

[async-program]: ch17-01-futures-and-syntax.md#our-first-async-program

---

[← 17.2. Concurrencyni async bilan qo'llash](ch17-02-concurrency-with-async.md) | [Mundarija](README.md) | [17.4. Streamlar: ketma-ket keladigan futurelar →](ch17-04-streams.md)
