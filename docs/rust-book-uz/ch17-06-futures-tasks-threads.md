# 17.6. Hammasini birlashtiramiz: futurelar, tasklar va threadlar

[16-bobda][ch16] ko'rganimizdek, threadlar concurrencyga bitta yondashuvni beradi. Bu bobda boshqa yondashuvni ko'rdik: asyncdan futurelar va streamlar bilan foydalanish. Qaysi usulni qachon tanlash kerakligini o'ylayotgan bo'lsangiz, javob: vaziyatga bog'liq! Ko'p hollarda tanlov threadlar *yoki* async emas, balki threadlar *va* async.

Ko'p operatsion tizimlar o'nlab yillardan beri threadga asoslangan concurrency modellarini taqdim etib keladi va natijada ko'p dasturlash tillari ularni qo'llab-quvvatlaydi. Biroq bu modellarning kamchiliklari ham bor. Ko'p operatsion tizimlarda ular har bir thread uchun anchagina xotira ishlatadi. Bundan tashqari, threadlardan faqat operatsion tizimingiz va uskunangiz ularni qo'llab-quvvatlasagina foydalana olasiz. Odatdagi stol kompyuterlari va mobil qurilmalardan farqli ravishda, ba'zi embedded tizimlarda umuman OT yo'q, shuning uchun ularda threadlar ham yo'q.

Async modelning yutuq va kamchiliklari boshqacha, oxir-oqibat bu ikki model bir-birini to'ldiradi. Async modelda concurrent amallar o'z threadlarini talab qilmaydi. Buning o'rniga ular tasklarda ishlay oladi, xuddi streamlar bo'limida sinxron funksiyadan ishni boshlash uchun `trpl::spawn_task` dan foydalanganimizdagi kabi. Task threadga o'xshaydi, lekin uni operatsion tizim emas, kutubxona darajasidagi kod, ya'ni runtime boshqaradi.

Threadlar yaratish va tasklar yaratish APIlari bunchalik o'xshashligining sababi bor. Threadlar sinxron amallar to'plamlari uchun chegara vazifasini bajaradi; concurrency threadlar *orasida* mumkin. Tasklar *asinxron* amallar to'plamlari uchun chegara vazifasini bajaradi; concurrency tasklar *orasida* ham, ularning *ichida* ham mumkin, chunki task o'z tanasidagi futurelar orasida almashina oladi. Nihoyat, futurelar Rustning eng mayda concurrency birligi va har bir future boshqa futurelar daraxtini ifodalashi mumkin. Runtime, aniqrog'i, uning executori tasklarni, tasklar esa futurelarni boshqaradi. Shu jihatdan, tasklar runtime boshqaradigan yengil threadlarga o'xshaydi va ularni operatsion tizim o'rniga runtime boshqargani uchun qo'shimcha imkoniyatlarga ega.

Bu async tasklar har doim threadlardan yaxshiroq (yoki aksincha) degani emas. Threadlar bilan concurrency ba'zi jihatlardan `async` bilan concurrencydan soddaroq dasturlash modeli. Bu kuchli yoki zaif tomon bo'lishi mumkin. Threadlar qaysidir ma'noda “ishga tushir va unut” tamoyilida ishlaydi; ularda futurening bevosita ekvivalenti yo'q, shuning uchun ular operatsion tizimning o'zidan boshqa hech narsa to'xtatmasdan oxirigacha ishlaydi.

Ma'lum bo'lishicha, threadlar va tasklar ko'pincha birga juda yaxshi ishlaydi, chunki tasklarni (kamida ba'zi runtimelarda) threadlar orasida ko'chirish mumkin. Aslida, biz foydalanib kelgan runtime, jumladan `spawn_blocking` va `spawn_task` funksiyalari, ichkarida standart holatda ko'p threadli! Ko'p runtimelar tizimning umumiy tezligini yaxshilash uchun *work stealing* (ish o'g'irlash) deb ataladigan yondashuvdan foydalanadi: threadlar hozir qanchalik band ekaniga qarab, tasklarni threadlar orasida sezdirmasdan ko'chirib turadi. Bu yondashuvga aslida threadlar *va* tasklar, demak, futurelar ham kerak.

Qaysi usulni qachon ishlatish haqida o'ylaganda, mana bu amaliy qoidalarni hisobga oling:

- Ish *juda yaxshi parallellashsa* (ya'ni CPU bilan cheklangan bo'lsa), masalan, har bir qismini alohida qayta ishlash mumkin bo'lgan ko'p ma'lumotni qayta ishlashda, threadlar yaxshiroq tanlov.
- Ish *juda concurrent* bo'lsa (ya'ni I/O bilan cheklangan bo'lsa), masalan, har xil oraliqlar yoki har xil tezlikda kelishi mumkin bo'lgan ko'p turli manbalardan xabarlarni qayta ishlashda, async yaxshiroq tanlov.

Sizga ham parallellik, ham concurrency kerak bo'lsa, threadlar va async orasida tanlashingiz shart emas. Ulardan birga bemalol foydalanib, har biriga o'zi eng yaxshi bajaradigan vazifani berishingiz mumkin. Masalan, 17-25-listingda amaldagi Rust kodida bunday aralashuvning ancha keng tarqalgan misoli ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::{thread, time::Duration};

fn main() {
    let (tx, mut rx) = trpl::channel();

    thread::spawn(move || {
        for i in 1..11 {
            tx.send(i).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    trpl::block_on(async {
        while let Some(message) = rx.recv().await {
            println!("{message}");
        }
    });
}
```

*17-25-listing: Threadda bloklovchi kod bilan xabarlar yuborish va async blokda xabarlarni await qilish*

Async kanal yaratishdan boshlaymiz, keyin `move` kalit so'zi yordamida kanal yuboruvchi tomonining ownershipini oladigan thread yaratamiz. Thread ichida har birining orasida bir soniya kutib, 1 dan 10 gacha sonlarni yuboramiz. Nihoyat, bob davomida qilganimizdek, `trpl::block_on` ga berilgan async blok bilan yaratilgan futureni ishga tushiramiz. Shu futureda, ko'rgan boshqa xabar uzatish misollarimizdagi kabi, shu xabarlarni await qilamiz.

Bobni boshlagan ssenariyga qaytsak, video kodlash vazifalari to'plamini alohida ajratilgan threadda ishga tushirishni (chunki video kodlash hisoblash bilan cheklangan), lekin UIga bu amallar tugaganini async kanal orqali bildirishni tasavvur qiling. Amaldagi foydalanish holatlarida bunday birikmalarning misollari son-sanoqsiz.

## Xulosa

Bu kitobda concurrencyga yana qaytamiz. [21-bobdagi][ch21] loyiha bu tushunchalarni bu yerda muhokama qilingan soddaroq misollardan ko'ra realroq vaziyatda qo'llaydi va muammolarni threadlar bilan hamda tasklar va futurelar bilan hal qilishni bevosita taqqoslaydi.

Bu yondashuvlarning qaysi birini tanlasangiz ham, Rust sizga xavfsiz, tez, concurrent kod yozish uchun kerakli vositalarni beradi, xoh u o'tkazish qobiliyati yuqori veb-server, xoh embedded operatsion tizim uchun bo'lsin.

Keyin Rust dasturlaringiz kattalashgani sari muammolarni modellashtirish va yechimlarni tuzishning Rustda qabul qilingan usullari haqida gaplashamiz. Bundan tashqari, Rustda qabul qilingan usullar obyektga yo'naltirilgan dasturlashdan sizga tanish bo'lishi mumkin bo'lgan usullar bilan qanday bog'lanishini muhokama qilamiz.

[ch16]: ch16-00-concurrency.md
[combining-futures]: ch17-03-more-futures.md#building-our-own-async-abstractions
[streams]: ch17-04-streams.md
[ch21]: ch21-00-final-project-a-web-server.md

---

[← 17.5. Async traitlariga yaqinroqdan nazar](ch17-05-traits-for-async.md) | [Mundarija](README.md) | [18-bob. Obyektga yo'naltirilgan dasturlash imkoniyatlari →](ch18-00-oop.md)
