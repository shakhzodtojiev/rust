# Kirish

> Eslatma: kitobning bu nashri [No Starch Press][nsp] nashriyoti qog'oz va elektron kitob shaklida chiqargan [The Rust Programming Language][nsprust] bilan bir xil.

Rust haqidagi kirish kitobi bo'lgan *Rust dasturlash tili* ga xush kelibsiz. Rust dasturlash tili tezroq va ishonchliroq dasturlar yozishga yordam beradi. Dasturlash tillarini loyihalashda yuqori darajadagi qulaylik va past darajadagi nazorat ko'pincha bir-biriga zid keladi. Rust ana shu ziddiyatga qarshi chiqadi. Kuchli texnik imkoniyatlar va dasturchi uchun ajoyib qulaylikni muvozanatda ushlab, Rust past darajadagi tafsilotlarni (masalan, xotira ishlatilishini) bunday nazorat bilan odatda birga keladigan ovoragarchiliksiz boshqarish imkonini beradi.

## Rust kimlar uchun

Rust turli sabablarga ko'ra ko'pchilikka juda mos keladi. Eng muhim guruhlarning bir nechtasini ko'rib chiqamiz.

### Dasturchilar jamoalari

Rust tizimli dasturlash bilimi har xil bo'lgan katta dasturchilar jamoalarida hamkorlik qilish uchun samarali vosita ekanini isbotlamoqda. Past darajadagi kodda ko'zga tashlanmaydigan turli buglar ko'p uchraydi. Aksariyat boshqa tillarda ularni faqat keng qamrovli testlar va tajribali dasturchilarning sinchkov kod tekshiruvi (code review) orqali ushlash mumkin. Rustda esa kompilyator darvozabon vazifasini bajaradi: u bunday tutqich bermas buglari bor kodni, jumladan concurrency buglari bor kodni ham kompilyatsiya qilishdan bosh tortadi. Kompilyator bilan yonma-yon ishlagan jamoa vaqtini bug quvishga emas, dastur logikasiga sarflay oladi.

Rust tizimli dasturlash dunyosiga zamonaviy dasturchi vositalarini ham olib keladi:

- Rust bilan birga keladigan bog'liqliklar menejeri va yig'ish vositasi Cargo bog'liqliklarni qo'shish, kompilyatsiya qilish va boshqarishni butun Rust ekotizimida oson va bir xil qiladi.
- `rustfmt` formatlash vositasi hamma dasturchilarda kod yozish uslubi bir xil bo'lishini ta'minlaydi.
- Rust Language Server integratsiyalashgan dasturlash muhitlarida (IDE) kodni avtomatik to'ldirish va xato xabarlarini kodning o'zida ko'rsatishni ta'minlaydi.

Bu va Rust ekotizimidagi boshqa vositalar yordamida dasturchilar tizim darajasidagi kodni ham unumli yoza oladi.

### Talabalar

Rust talabalar va tizim tushunchalarini o'rganishga qiziquvchilar uchun mo'ljallangan. Ko'p odamlar Rust yordamida operatsion tizimlar ishlab chiqish kabi mavzularni o'rgangan. Hamjamiyat juda mehmondo'st va talabalarning savollariga mamnuniyat bilan javob beradi. Rust jamoalari shu kitob kabi harakatlar orqali tizim tushunchalarini ko'proq odamlarga, ayniqsa dasturlashga endi kirib kelayotganlarga tushunarliroq qilmoqchi.

### Kompaniyalar

Yuzlab katta-kichik kompaniyalar Rustni ishlab chiqarishda turli vazifalar uchun ishlatadi. Bular orasida buyruqlar qatori vositalari, veb-xizmatlar, DevOps vositalari, o'rnatilgan (embedded) qurilmalar, audio va video tahlili hamda transkodlash, kriptovalyutalar, bioinformatika, qidiruv tizimlari, buyumlar interneti (IoT) ilovalari, mashinaviy o'qitish va hatto Firefox veb-brauzerining katta qismlari bor.

### Ochiq kodli loyiha dasturchilari

Rust Rust dasturlash tilini, hamjamiyatini, dasturchi vositalari va kutubxonalarini rivojlantirmoqchi bo'lganlar uchun ham. Rust tiliga hissa qo'shsangiz, juda xursand bo'lamiz.

### Tezlik va barqarorlikni qadrlaydiganlar

Rust tilda tezlik va barqarorlikni istaydiganlar uchun. Tezlik deganda biz Rust kodi qanchalik tez ishlashini ham, Rust dastur yozishni qanchalik tezlashtirishini ham nazarda tutamiz. Rust kompilyatorining tekshiruvlari yangi imkoniyat qo'shish va refaktoring paytida barqarorlikni ta'minlaydi. Bunday tekshiruvlari yo'q tillardagi mo'rt eski kodni esa dasturchilar ko'pincha o'zgartirishga qo'rqadi. Rust nol xarajatli abstraksiyalarga, ya'ni qo'lda yozilgan koddek tez ishlaydigan past darajadagi kodga kompilyatsiya qilinadigan yuqori darajadagi imkoniyatlarga intiladi. Shu orqali u xavfsiz kodni bir vaqtning o'zida tez kodga ham aylantirishga harakat qiladi.

Rust tili boshqa ko'plab foydalanuvchilarni ham qo'llab-quvvatlashga umid qiladi. Bu yerda tilga olinganlar eng katta manfaatdor tomonlardan ba'zilari, xolos. Umuman olganda, Rustning eng katta maqsadi dasturchilar o'n yillar davomida ko'nikib kelgan murosalarni yo'qotish: xavfsizlik *va* unumdorlikni, tezlik *va* qulaylikni birga berish. Rustni sinab ko'ring va uning yechimlari sizga mos keladimi, o'zingiz bilib oling.

## Bu kitob kimlar uchun

Bu kitob siz boshqa dasturlash tilida kod yozganingizni nazarda tutadi, lekin aynan qaysi tilda ekani muhim emas. Biz materialni turli dasturlash tajribasiga ega odamlar uchun tushunarli qilishga harakat qildik. Dasturlash o'zi *nima* ekani yoki u haqda qanday fikrlash kerakligi ustida ko'p to'xtalmaymiz. Agar dasturlashga butunlay yangi bo'lsangiz, sizga dasturlashga kirishni maxsus o'rgatadigan kitob ko'proq foyda beradi.

## Bu kitobdan qanday foydalaniladi

Umuman olganda, bu kitob boshidan oxirigacha ketma-ket o'qiladi deb hisoblanadi. Keyingi boblar oldingi boblardagi tushunchalarga tayanadi. Oldingi boblar biror mavzuning tafsilotlariga kirmasligi mumkin, lekin keyingi boblarda o'sha mavzuga qaytiladi.

Bu kitobda ikki xil bob bor: tushuncha boblari va loyiha boblari. Tushuncha boblarida Rustning biror jihatini o'rganasiz. Loyiha boblarida esa shu paytgacha o'rganganlaringizni qo'llab, birgalikda kichik dasturlar yaratamiz. 2-bob, 12-bob va 21-bob loyiha boblari, qolganlari tushuncha boblari.

**1-bob** Rustni qanday o'rnatish, “Hello, world!” dasturini qanday yozish hamda Rustning paket menejeri va yig'ish vositasi Cargodan qanday foydalanishni tushuntiradi. **2-bob** Rustda dastur yozishga amaliy kirish: unda son topish o'yinini yaratasiz. Bu yerda tushunchalarni umumiy darajada ko'rib chiqamiz, keyingi boblar esa qo'shimcha tafsilotlarni beradi. Darhol amaliyotga kirishmoqchi bo'lsangiz, 2-bob aynan shuning uchun. Agar keyingisiga o'tishdan oldin har bir tafsilotni o'rganishni yoqtiradigan juda sinchkov o'quvchi bo'lsangiz, 2-bobni o'tkazib yuborib, to'g'ri Rustning boshqa dasturlash tillariga o'xshash imkoniyatlarini yorituvchi **3-bobga** o'tishingiz mumkin. Keyin o'rgangan tafsilotlaringizni loyihada qo'llamoqchi bo'lganda 2-bobga qaytasiz.

**4-bobda** Rustning ownership tizimini o'rganasiz. **5-bob** structlar va metodlarni muhokama qiladi. **6-bob** enumlar, `match` ifodalari hamda `if let` va `let...else` boshqaruv konstruksiyalarini yoritadi. Struct va enumlardan o'z turlaringizni yaratish uchun foydalanasiz.

**7-bobda** Rustning modul tizimi hamda kodingiz va uning ochiq dasturlash interfeysini (API) tartibga solish uchun maxfiylik qoidalari haqida bilib olasiz. **8-bob** standart kutubxona taqdim etadigan keng tarqalgan to'plam (collection) ma'lumot tuzilmalarini muhokama qiladi: vectorlar, stringlar va hash maplar. **9-bob** Rustning xatolar bilan ishlash falsafasi va usullarini o'rganadi.

**10-bob** bir nechta turga mos keladigan kod yozish kuchini beruvchi genericlar, traitlar va lifetimelarni chuqur o'rganadi. **11-bob** boshdan-oyoq testlar haqida. Rustning xavfsizlik kafolatlari bo'lsa ham, dastur logikasi to'g'riligiga ishonch hosil qilish uchun testlar kerak. **12-bobda** fayllar ichidan matn qidiradigan `grep` buyruqlar qatori vositasining bir qism imkoniyatlarini o'zimiz yozib chiqamiz. Buning uchun oldingi boblarda muhokama qilgan ko'plab tushunchalardan foydalanamiz.

**13-bob** Rustga funksional dasturlash tillaridan kelgan imkoniyatlarni, ya'ni closurelar va iteratorlarni o'rganadi. **14-bobda** Cargoni chuqurroq ko'rib chiqamiz va kutubxonalaringizni boshqalar bilan bo'lishishning eng yaxshi usullari haqida gaplashamiz. **15-bob** standart kutubxona taqdim etadigan smart pointerlar va ularning ishlashini ta'minlaydigan traitlarni muhokama qiladi.

**16-bobda** concurrent dasturlashning turli modellarini ko'rib chiqamiz va Rust bir nechta threadda qo'rqmasdan dasturlashga qanday yordam berishi haqida gaplashamiz. **17-bobda** buni davom ettirib, Rustning async va await sintaksisini, shuningdek tasklar, futurelar va streamlarni hamda ular beradigan yengil concurrency modelini o'rganamiz.

**18-bob** Rust idiomalarini sizga tanish bo'lishi mumkin bo'lgan obyektga yo'naltirilgan dasturlash tamoyillari bilan solishtiradi. **19-bob** patternlar va pattern matching bo'yicha ma'lumotnoma. Ular Rust dasturlarida fikrni ifodalashning kuchli usullari. **20-bobda** har xil qiziqarli ilg'or mavzular jamlangan, jumladan unsafe Rust, makrolar hamda lifetimelar, traitlar, turlar, funksiyalar va closurelar haqida qo'shimcha ma'lumotlar.

**21-bobda** past darajadagi ko'p threadli veb-server yaratadigan loyihani bajaramiz!

Nihoyat, ilovalarda til haqida foydali ma'lumotlar ma'lumotnoma shaklida berilgan. **A ilova** Rustning kalit so'zlarini, **B ilova** Rustning operatorlari va belgilarini, **C ilova** standart kutubxona taqdim etadigan derive qilinadigan traitlarni, **D ilova** foydali dasturlash vositalarini, **E ilova** esa Rust editionlarini yoritadi. **F ilovada** kitobning tarjimalarini topasiz, **G ilovada** esa Rust qanday yaratilishi va nightly Rust nima ekani haqida gaplashamiz.

Bu kitobni o'qishning noto'g'ri usuli yo'q: oldinga o'tib ketmoqchi bo'lsangiz, bemalol! Biror narsa tushunarsiz bo'lsa, oldingi boblarga qaytishingizga to'g'ri kelishi mumkin. O'zingizga qulay bo'lganini qiling.

Rustni o'rganishning muhim qismi kompilyator ko'rsatadigan xato xabarlarini o'qishni o'rganishdir: ular sizni ishlaydigan kodga yetaklaydi. Shuning uchun kompilyatsiya bo'lmaydigan ko'plab misollarni, har bir vaziyatda kompilyator ko'rsatadigan xato xabari bilan birga beramiz. Bilib qo'ying: istalgan misolni olib, yozib ishga tushirsangiz, u kompilyatsiya bo'lmasligi mumkin! Ishga tushirmoqchi bo'lgan misolingiz ataylab xato beradigan misolmi yoki yo'qligini bilish uchun atrofidagi matnni albatta o'qing. Ko'pincha biz sizni kompilyatsiya bo'lmaydigan kodning to'g'ri versiyasiga olib boramiz. Ishlashi mo'ljallanmagan kodni ajratishda sizga Ferris ham yordam beradi:

| Ferris                                                                                                           | Ma'nosi                                          |
| ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| <img src="img/ferris/does-not-compile.svg" width="50" alt="So'roq belgisi bilan turgan Ferris"/> | Bu kod kompilyatsiya bo'lmaydi! |
| <img src="img/ferris/panics.svg" width="50" alt="Qo'llarini baland ko'targan Ferris"/> | Bu kod panic qiladi! |
| <img src="img/ferris/not-desired-behavior.svg" width="50" alt="Bitta qisqichini ko'tarib, yelka qisayotgan Ferris"/> | Bu kod kutilgan natijani bermaydi. |

Ko'pincha biz sizni kompilyatsiya bo'lmaydigan har qanday kodning to'g'ri versiyasiga olib boramiz.

## Manba kod

Bu kitob yig'iladigan manba fayllarni [GitHubda][book] topish mumkin.

[nsprust]: https://nostarch.com/rust-programming-language-3rd-edition
[nsp]: https://nostarch.com/
[book]: https://github.com/rust-lang/book/tree/main/src

---

[← So'zboshi](foreword.md) | [Mundarija](README.md) | [1-bob. Ishni boshlash →](ch01-00-getting-started.md)
