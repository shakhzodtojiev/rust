# 17-bob. Asinxron dasturlash asoslari: async, await, futurelar va streamlar

Kompyuterdan bajarishni so'raydigan ko'p amallarimiz tugashi uchun ancha vaqt ketishi mumkin. Shu uzoq ishlaydigan jarayonlar tugashini kutayotganda boshqa biror ish qila olsak, yaxshi bo'lardi. Zamonaviy kompyuterlar bir vaqtda bittadan ko'p amal ustida ishlash uchun ikkita usulni taklif qiladi: parallelizm va concurrency. Dasturlarimiz mantig'i esa asosan chiziqli tarzda yoziladi. Har bir kod bo'lagi aynan qanday tartibda va qanday tarzda ishlashi kerakligini oldindan belgilamasdan, dastur bajarishi kerak bo'lgan amallarni va funksiya to'xtab turib, uning o'rniga dasturning boshqa qismi ishlay oladigan nuqtalarni ko'rsata olishni xohlaymiz. *Asinxron dasturlash* (asynchronous programming) kodimizni ehtimoliy to'xtash nuqtalari va keyinroq keladigan natijalar orqali ifodalash imkonini beradigan va muvofiqlashtirish tafsilotlarini o'z zimmasiga oladigan abstraksiya.

Bu bob 16-bobda parallelizm va concurrency uchun threadlardan foydalanishimizga tayanib, kod yozishning muqobil yondashuvini tanishtiradi: Rustning futurelari, streamlari, amallar qanday asinxron bo'lishi mumkinligini ifodalash imkonini beradigan `async` va `await` sintaksisi hamda asinxron runtimelarni, ya'ni asinxron amallar bajarilishini boshqaradigan va muvofiqlashtiradigan kodni implement qiladigan uchinchi tomon cratelari.

Misolni ko'rib chiqamiz. Oilaviy bayram haqida tayyorlagan videongizni eksport qilyapsiz deylik, bu amal bir necha daqiqadan bir necha soatgacha davom etishi mumkin. Video eksporti CPU va GPU quvvatidan imkon qadar ko'p foydalanadi. Sizda faqat bitta CPU yadrosi bo'lganida va operatsion tizimingiz eksport tugaguncha uni to'xtatib turmaganida, ya'ni eksportni *sinxron* bajarganida, shu vazifa ishlayotganda kompyuteringizda boshqa hech narsa qila olmasdingiz. Bu ancha asabiylashtiradigan holat bo'lardi. Yaxshiyamki, kompyuteringizning operatsion tizimi bir vaqtda boshqa ishlarni ham bajarishingizga imkon berish uchun eksportni bilintirmasdan yetarlicha tez-tez to'xtatib tura oladi va shunday qiladi ham.

Endi boshqa birov bo'lishgan videoni yuklab olyapsiz deylik, bu ham ancha vaqt olishi mumkin, lekin CPU vaqtini unchalik ko'p band qilmaydi. Bu holda CPU tarmoqdan ma'lumot kelishini kutishi kerak. Ma'lumot kela boshlashi bilan uni o'qishni boshlashingiz mumkin bo'lsa ham, uning hammasi yetib kelishi uchun biroz vaqt ketishi mumkin. Ma'lumotning hammasi kelgandan keyin ham, video juda katta bo'lsa, uni to'liq yuklash uchun kamida bir-ikki soniya ketishi mumkin. Bu ko'p emasdek tuyulishi mumkin, lekin har soniyada milliardlab amal bajara oladigan zamonaviy protsessor uchun bu juda uzoq vaqt. Bu yerda ham operatsion tizimingiz tarmoq chaqiruvi tugashini kutayotganda CPU boshqa ish bajarishiga imkon berish uchun dasturingizni bilintirmasdan to'xtatib turadi.

Video eksporti *CPU bilan cheklangan* (CPU-bound) yoki *hisoblash bilan cheklangan* (compute-bound) amalga misol. U kompyuterning CPU yoki GPU ichida ma'lumotni qayta ishlash tezligi va shu tezlikning qancha qismini amalga ajrata olishi bilan cheklangan. Videoni yuklab olish esa *I/O bilan cheklangan* (I/O-bound) amalga misol, chunki u kompyuterning *kiritish va chiqarish* (input and output) tezligi bilan cheklangan: u ma'lumot tarmoq orqali qanchalik tez yuborilsa, shunchalik tez bo'la oladi.

Bu ikkala misolda operatsion tizimning bilinmaydigan to'xtatishlari concurrencyning bir shaklini beradi. Lekin bu concurrency faqat butun dastur darajasida yuz beradi: operatsion tizim boshqa dasturlar ish bajarishi uchun bitta dasturni to'xtatadi. Ko'p hollarda dasturlarimizni operatsion tizimga qaraganda ancha maydaroq darajada tushunganimiz uchun, operatsion tizim ko'ra olmaydigan concurrency imkoniyatlarini ko'ra olamiz.

Masalan, fayllarni yuklab olishni boshqaradigan vosita yaratayotgan bo'lsak, dasturimizni bitta yuklab olishni boshlash foydalanuvchi interfeysini (UI) qotirib qo'ymaydigan qilib yoza olishimiz va foydalanuvchilar bir vaqtda bir nechta yuklab olishni boshlay olishi kerak. Lekin tarmoq bilan ishlaydigan ko'p operatsion tizim APIlari *bloklovchi*, ya'ni ular qayta ishlayotgan ma'lumot to'liq tayyor bo'lguncha dasturning davom etishini bloklaydi.

> Eslatma: o'ylab ko'rsangiz, *ko'pchilik* funksiya chaqiruvlari shunday ishlaydi. Biroq *bloklovchi* atamasi odatda fayllar, tarmoq yoki kompyuterning boshqa resurslari bilan ishlaydigan funksiya chaqiruvlariga nisbatan ishlatiladi, chunki aynan shu hollarda amalning *bloklamaydigan* bo'lishi alohida dasturga foyda keltiradi.

Har bir faylni yuklab olish uchun alohida thread yaratib, asosiy threadimizni bloklashdan qochishimiz mumkin edi. Biroq bu threadlar ishlatadigan tizim resurslarining qo'shimcha xarajati oxir-oqibat muammoga aylanardi. Chaqiruv umuman bloklamasa va buning o'rniga dasturimiz bajarishini xohlaydigan bir nechta taskni belgilab, ularni ishga tushirishning eng yaxshi tartibi va usulini tanlashni runtimega topshira olsak, yaxshiroq bo'lardi.

Rustning *async* (*asynchronous* so'zining qisqartmasi) abstraksiyasi bizga aynan shuni beradi. Bu bobda quyidagi mavzularni ko'rib chiqib, async haqida hamma narsani o'rganasiz:

- Rustning `async` va `await` sintaksisidan qanday foydalanish va asinxron funksiyalarni runtime yordamida bajarish
- 16-bobda ko'rib chiqqan masalalardan ba'zilarini hal qilish uchun async modelidan qanday foydalanish
- Ko'p threadlilik va async ko'p hollarda birlashtirsa bo'ladigan, bir-birini to'ldiradigan yechimlarni qanday berishi

Lekin async amalda qanday ishlashini ko'rishdan oldin, parallelizm va concurrency orasidagi farqlarni muhokama qilish uchun biroz chetga chiqishimiz kerak.

## Parallelizm va concurrency

Shu paytgacha parallelizm va concurrencyni asosan bir-birining o'rnida ishlatsa bo'ladigan tushunchalar deb qaradik. Endi ularni aniqroq farqlashimiz kerak, chunki ishlay boshlaganimizda farqlar ko'rinadi.

Jamoa dasturiy loyihadagi ishni qanday har xil usullarda taqsimlashi mumkinligini o'ylab ko'ring. Bitta a'zoga bir nechta vazifa topshirishingiz, har bir a'zoga bittadan vazifa topshirishingiz yoki ikkala yondashuvni aralashtirishingiz mumkin.

Bitta odam bir nechta har xil vazifa ustida ularning birortasi tugamasdan oldin ishlasa, bu *concurrency*. Concurrencyni amalga oshirishning bir usuli kompyuteringizda ikkita har xil loyihani ochib qo'yib, bittasidan zerikkaningizda yoki unda tiqilib qolganingizda boshqasiga o'tishga o'xshaydi. Siz bitta odamsiz, shuning uchun ikkala vazifada aynan bir paytda oldinga siljiy olmaysiz, lekin ular orasida almashib, navbatma-navbat bittasida oldinga siljib, bir nechta vazifani birga olib bora olasiz (17-1-rasmga qarang).

![Ichida kichik vazifalarni ifodalaydigan romblar bor, Task A va Task B deb belgilangan ustma-ust qutilar diagrammasi. Strelkalar A1 dan B1 ga, B1 dan A2 ga, A2 dan B2 ga, B2 dan A3 ga, A3 dan A4 ga va A4 dan B3 ga yo'nalgan. Kichik vazifalar orasidagi strelkalar Task A va Task B qutilari orasini kesib o'tadi.](img/trpl17-01.svg)

*17-1-rasm: Task A va Task B vazifalari orasida almashib turadigan concurrent ish jarayoni*

Jamoa vazifalar guruhini har bir a'zo bitta vazifani olib, uning ustida yakka ishlaydigan qilib bo'lsa, bu *parallelizm*. Jamoadagi har bir odam aynan bir paytda oldinga siljiy oladi (17-2-rasmga qarang).

![Ichida kichik vazifalarni ifodalaydigan romblar bor, Task A va Task B deb belgilangan ustma-ust qutilar diagrammasi. Strelkalar A1 dan A2 ga, A2 dan A3 ga, A3 dan A4 ga, B1 dan B2 ga va B2 dan B3 ga yo'nalgan. Task A va Task B qutilari orasini hech bir strelka kesib o'tmaydi.](img/trpl17-02.svg)

*17-2-rasm: Ish Task A va Task B vazifalarida mustaqil bajariladigan parallel ish jarayoni*

Bu ikkala ish jarayonida ham har xil vazifalarni o'zaro muvofiqlashtirishingizga to'g'ri kelishi mumkin. Balki bir odamga topshirilgan vazifa boshqalarning ishidan butunlay mustaqil deb o'ylagandirsiz, lekin aslida u jamoadagi boshqa odam avval o'z vazifasini tugatishini talab qiladi. Ishning bir qismini parallel bajarish mumkin edi, lekin bir qismi aslida *ketma-ket* (serial) edi: u 17-3-rasmdagidek, faqat birin-ketin, bir vazifadan keyin boshqasi bo'lib bajarilishi mumkin edi.

![Ichida kichik vazifalarni ifodalaydigan romblar bor, Task A va Task B deb belgilangan ustma-ust qutilar diagrammasi. Task A da strelkalar A1 dan A2 ga, A2 dan “pauza” belgisiga o'xshash ikkita qalin vertikal chiziqqa va shu belgidan A3 ga yo'nalgan. Task B da strelkalar B1 dan B2 ga, B2 dan B3 ga, B3 dan A3 ga va B3 dan B4 ga yo'nalgan.](img/trpl17-03.svg)

*17-3-rasm: Qisman parallel ish jarayoni, unda ish Task A va Task B vazifalarida mustaqil bajariladi, lekin A3 vazifasi B3 vazifasining natijalarini kutib bloklanib qoladi.*

Xuddi shunday, o'z vazifalaringizdan biri boshqa vazifangizga bog'liq ekanini anglab qolishingiz mumkin. Endi concurrent ishingiz ham ketma-ket bo'lib qoldi.

Parallelizm va concurrency bir-biri bilan kesishishi ham mumkin. Siz vazifalaringizdan birini tugatmaguningizcha hamkasbingiz ishlay olmasligini bilsangiz, hamkasbingizni “blokdan chiqarish” uchun, ehtimol, butun kuchingizni shu vazifaga qaratasiz. Endi siz va hamkasbingiz parallel ishlay olmaysiz va siz o'z vazifalaringiz ustida concurrent ham ishlay olmaysiz.

Xuddi shu holatlar dasturiy ta'minot va apparatda ham uchraydi. Bitta CPU yadrosi bor mashinada CPU bir vaqtda faqat bitta amalni bajara oladi, lekin u baribir concurrent ishlay oladi. Threadlar, jarayonlar va async kabi vositalardan foydalanib, kompyuter bitta ishni to'xtatib turib, boshqalariga o'tishi va oxir-oqibat yana birinchi ishga qaytishi mumkin. Bir nechta CPU yadrosi bor mashinada u ishni parallel ham bajara oladi. Bitta yadro bir vazifani bajarayotganda, boshqa yadro unga umuman aloqasi yo'q vazifani bajarishi mumkin va bu amallar haqiqatan ham bir vaqtda yuz beradi.

Rustda async kodni ishga tushirish odatda concurrent bajariladi. Apparatga, operatsion tizimga va biz ishlatayotgan async runtimega qarab (async runtimelar haqida tez orada batafsilroq gaplashamiz), bu concurrency ichkarida parallelizmdan ham foydalanishi mumkin.

Endi Rustda async dasturlash aslida qanday ishlashini o'rganamiz.

---

[← 16.4. `Send` va `Sync` bilan kengaytiriladigan concurrency](ch16-04-extensible-concurrency-sync-and-send.md) | [Mundarija](README.md) | [17.1. Futurelar va async sintaksisi →](ch17-01-futures-and-syntax.md)
