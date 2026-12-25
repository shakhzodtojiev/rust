# 17.1. Futurelar va async sintaksisi

Rustda asinxron dasturlashning asosiy elementlari *futurelar* va Rustning `async` va `await` kalit so'zlari.

*Future* hozir tayyor bo'lmasligi mumkin, lekin kelajakda qachondir tayyor bo'ladigan qiymat. (Aynan shu tushuncha ko'p tillarda uchraydi, ba'zan *task* yoki *promise* kabi boshqa nomlar bilan.) Rust `Future` traitini qurilish bloki sifatida taqdim etadi, shunda har xil async amallarni har xil ma'lumot tuzilmalari bilan, lekin umumiy interfeys bilan implement qilish mumkin. Rustda futurelar `Future` traitini implement qiladigan turlar. Har bir future ish qayergacha yetgani va “tayyor” nimani anglatishi haqidagi o'z ma'lumotini saqlaydi.

`async` kalit so'zini bloklar va funksiyalarga qo'llab, ularni to'xtatib turish va davom ettirish mumkinligini ko'rsatishingiz mumkin. Async blok yoki async funksiya ichida `await` kalit so'zidan *futureni await qilish* (ya'ni uning tayyor bo'lishini kutish) uchun foydalana olasiz. Async blok yoki funksiya ichida futureni await qiladigan har bir nuqta shu blok yoki funksiya to'xtab turishi va davom etishi mumkin bo'lgan joy. Futuredan qiymati tayyor bo'lgan-bo'lmaganini tekshirish jarayoni *polling* deb ataladi.

C# va JavaScript kabi ba'zi boshqa tillar ham async dasturlash uchun `async` va `await` kalit so'zlaridan foydalanadi. Bu tillar bilan tanish bo'lsangiz, Rust bu sintaksis bilan ishlashida sezilarli farqlarni payqashingiz mumkin. Buning yaxshi sababi bor, buni ko'ramiz!

Async Rust yozganda ko'pincha `async` va `await` kalit so'zlaridan foydalanamiz. Rust `for` sikllarini `Iterator` traitidan foydalanadigan ekvivalent kodga kompilyatsiya qilgani kabi, ularni `Future` traitidan foydalanadigan ekvivalent kodga kompilyatsiya qiladi. Lekin Rust `Future` traitini taqdim etgani uchun, kerak bo'lganda uni o'z ma'lumot turlaringiz uchun ham implement qilishingiz mumkin. Bu bob davomida ko'radigan ko'p funksiyalarimiz `Future` ning o'z implementatsiyasi bor turlarni qaytaradi. Trait ta'rifiga bob oxirida qaytamiz va u qanday ishlashini chuqurroq o'rganamiz, lekin oldinga harakatlanish uchun shuncha tafsilot yetarli.

Bularning hammasi biroz mavhum tuyulishi mumkin, shuning uchun birinchi async dasturimizni yozamiz: kichik veb-skreyper. Buyruqlar qatoridan ikkita URL beramiz, ikkalasini ham concurrent yuklab olamiz va qaysi biri birinchi tugasa, o'shaning natijasini qaytaramiz. Bu misolda ancha yangi sintaksis bo'ladi, lekin xavotir olmang: yo'l-yo'lakay bilishingiz kerak bo'lgan hamma narsani tushuntiramiz.

<a id="our-first-async-program"></a>

## Birinchi async dasturimiz

Bu bobda ekotizim qismlari bilan ovora bo'lish o'rniga asyncni o'rganishga e'tibor qaratish uchun `trpl` crateini yaratdik (`trpl` “The Rust Programming Language” ning qisqartmasi). U sizga kerak bo'ladigan hamma turlar, traitlar va funksiyalarni, asosan [`futures`][futures-crate] va [`tokio`][tokio] cratelaridan qayta eksport qiladi. `futures` cratei Rustning async kod bo'yicha tajribalari uchun rasmiy uy va `Future` traiti aslida aynan shu yerda yaratilgan. Tokio bugun Rustda, ayniqsa veb-ilovalar uchun, eng ko'p ishlatiladigan async runtime. Boshqa ajoyib runtimelar ham bor va ular maqsadlaringizga ko'proq mos kelishi mumkin. `trpl` ning ichida `tokio` crateidan foydalanamiz, chunki u yaxshi testlangan va keng qo'llaniladi.

Ba'zi hollarda, e'tiboringiz bu bobga tegishli tafsilotlarda qolishi uchun `trpl` asl APIlarning nomini o'zgartiradi yoki ularni o'raydi. Crate nima qilishini tushunmoqchi bo'lsangiz, [uning manba kodini][crate-source] ko'rib chiqishni tavsiya qilamiz. Har bir qayta eksport qaysi cratedan kelganini ko'ra olasiz, crate nima qilishini tushuntiradigan batafsil izohlar ham qoldirganmiz.

`hello-async` nomli yangi binary loyiha yarating va `trpl` crateini bog'liqlik sifatida qo'shing:

```console
$ cargo new hello-async
$ cd hello-async
$ cargo add trpl
```

Endi birinchi async dasturimizni yozish uchun `trpl` taqdim etadigan turli qismlardan foydalana olamiz. Ikkita veb-sahifani yuklab olib, har biridan `<title>` elementini ajratib oladigan va shu butun jarayonni qaysi sahifa birinchi tugatsa, o'shaning sarlavhasini chiqaradigan kichik buyruqlar qatori vositasini yaratamiz.

### page_title funksiyasini aniqlash

Parametr sifatida bitta sahifa URLini oladigan, unga so'rov yuboradigan va `<title>` elementining matnini qaytaradigan funksiya yozishdan boshlaymiz (17-1-listingga qarang).

**Fayl nomi: src/main.rs**

```rust
use trpl::Html;

async fn page_title(url: &str) -> Option<String> {
    let response = trpl::get(url).await;
    let response_text = response.text().await;
    Html::parse(&response_text)
        .select_first("title")
        .map(|title| title.inner_html())
}
```

*17-1-listing: HTML sahifadan title elementini olish uchun async funksiyani aniqlash*

Avval `page_title` nomli funksiyani aniqlaymiz va uni `async` kalit so'zi bilan belgilaymiz. Keyin berilgan URLni yuklab olish uchun `trpl::get` funksiyasidan foydalanamiz va javobni await qilish uchun `await` kalit so'zini qo'shamiz. `response` ning matnini olish uchun uning `text` metodini chaqiramiz va uni yana `await` kalit so'zi bilan await qilamiz. Bu ikkala qadam ham asinxron. `get` funksiyasida server o'z javobining birinchi qismini qaytarishini kutishimiz kerak, bu qismda HTTP headerlari, cookielar va hokazolar bo'ladi va u javob tanasidan alohida yetkazilishi mumkin. Ayniqsa tana juda katta bo'lsa, uning hammasi yetib kelishi uchun biroz vaqt ketishi mumkin. Javob *to'liq* yetib kelishini kutishimiz kerak bo'lgani uchun, `text` metodi ham async.

Bu ikkala futureni ochiq await qilishimiz shart, chunki Rustda futurelar *dangasa*: ulardan `await` kalit so'zi bilan so'ramaguningizcha ular hech narsa qilmaydi. (Aslida, futuredan foydalanmasangiz, Rust kompilyator ogohlantirishini ko'rsatadi.) Bu sizga 13-bobning [“Elementlar ketma-ketligini iteratorlar bilan qayta ishlash”][iterators-lazy] bo'limidagi iteratorlar muhokamasini eslatishi mumkin. Iteratorlar `next` metodini chaqirmaguningizcha hech narsa qilmaydi: uni to'g'ridan-to'g'ri chaqirasizmi yoki ichkarida `next` dan foydalanadigan `for` sikllari yoki `map` kabi metodlar orqalimi, farqi yo'q. Xuddi shunday, futurelar ham siz ochiq so'ramaguningizcha hech narsa qilmaydi. Bu dangasalik Rustga async kodni u chindan kerak bo'lmaguncha ishga tushirmaslik imkonini beradi.

> Eslatma: bu 16-bobning [“spawn bilan yangi thread yaratish”][thread-spawn] bo'limida `thread::spawn` dan foydalanganda ko'rgan xatti-harakatimizdan farq qiladi: u yerda boshqa threadga bergan closuremiz darhol ishlay boshlagan edi. Bu ko'p boshqa tillarning asyncga yondashuvidan ham farq qiladi. Lekin iteratorlardagi kabi, Rust tezlik bo'yicha kafolatlarini bera olishi uchun bu muhim.

`response_text` ni olgach, uni `Html::parse` yordamida `Html` turining instanceiga parse qila olamiz. Endi bizda oddiy string o'rniga HTML bilan boyroq ma'lumot tuzilmasi sifatida ishlash uchun foydalana oladigan ma'lumot turi bor. Xususan, berilgan CSS selektorga mos birinchi elementni topish uchun `select_first` metodidan foydalana olamiz. `"title"` stringini berib, hujjatdagi birinchi `<title>` elementini, agar u bo'lsa, olamiz. Mos element bo'lmasligi mumkinligi uchun `select_first` `Option<ElementRef>` qaytaradi. Nihoyat, `Option::map` metodidan foydalanamiz, u `Option` ichida element bo'lsa, u bilan ishlash, bo'lmasa, hech narsa qilmaslik imkonini beradi. (Bu yerda `match` ifodasidan ham foydalanishimiz mumkin edi, lekin `map` Rust uslubiga ko'proq mos.) `map` ga beradigan funksiyamiz tanasida `title` ning tarkibini olish uchun unda `inner_html` ni chaqiramiz, tarkib esa `String`. Oxir-oqibat bizda `Option<String>` bo'ladi.

E'tibor bering, Rustning `await` kalit so'zi siz await qilayotgan ifodadan oldin emas, *keyin* keladi. Ya'ni u *postfiks* kalit so'z. Boshqa tillarda `async` dan foydalangan bo'lsangiz, bu siz o'rgangandan farq qilishi mumkin, lekin Rustda bu metodlar zanjiri bilan ishlashni ancha qulay qiladi. Natijada, 17-2-listingda ko'rsatilganidek, `page_title` tanasini `trpl::get` va `text` funksiya chaqiruvlari orasiga `await` qo'yib, ularni zanjir qilib ulaydigan qilib o'zgartirishimiz mumkin.

**Fayl nomi: src/main.rs**

```rust,ignore
    let response_text = trpl::get(url).await.text().await;
```

*17-2-listing: `await` kalit so'zi bilan zanjir qilib ulash*

Shu bilan birinchi async funksiyamizni muvaffaqiyatli yozdik! Uni chaqirish uchun `main` ga kod qo'shishdan oldin, yozgan narsamiz va uning ma'nosi haqida biroz ko'proq gaplashamiz.

Rust `async` kalit so'zi bilan belgilangan *blokni* ko'rganda, uni `Future` traitini implement qiladigan noyob, nomsiz ma'lumot turiga kompilyatsiya qiladi. Rust `async` bilan belgilangan *funksiyani* ko'rganda, uni tanasi async blok bo'lgan async bo'lmagan funksiyaga kompilyatsiya qiladi. Async funksiyaning qaytarish turi kompilyator shu async blok uchun yaratadigan nomsiz ma'lumot turi bo'ladi.

Shunday qilib, `async fn` yozish qaytarish turining *futureini* qaytaradigan funksiya yozishga teng. Kompilyator uchun 17-1-listingdagi `async fn page_title` kabi funksiya ta'rifi taxminan mana bunday aniqlangan async bo'lmagan funksiyaga teng:

```rust
use std::future::Future;
use trpl::Html;

fn page_title(url: &str) -> impl Future<Output = Option<String>> {
    async move {
        let text = trpl::get(url).await.text().await;
        Html::parse(&text)
            .select_first("title")
            .map(|title| title.inner_html())
    }
}
```

O'zgartirilgan versiyaning har bir qismini ko'rib chiqamiz:

- U 10-bobning [“Traitlardan parametr sifatida foydalanish”][impl-trait] bo'limida muhokama qilgan `impl Trait` sintaksisimizdan foydalanadi.
- Qaytariladigan qiymat bog'langan turi `Output` bo'lgan `Future` traitini implement qiladi. E'tibor bering, `Output` turi `Option<String>`, bu `page_title` ning `async fn` versiyasidagi asl qaytarish turi bilan bir xil.
- Asl funksiya tanasida chaqirilgan hamma kod `async move` blokiga o'ralgan. Eslang, bloklar ifoda. Butun shu blok funksiyadan qaytariladigan ifoda.
- Hozirgina tasvirlanganidek, bu async blok `Option<String>` turidagi qiymat hosil qiladi. Bu qiymat qaytarish turidagi `Output` turiga mos keladi. Bu siz ko'rgan boshqa bloklardagi kabi.
- Yangi funksiya tanasi `url` parametridan foydalanish usuli sababli `async move` bloki. (`async` va `async move` orasidagi farq haqida bobda keyinroq ancha ko'proq gaplashamiz.)

Endi `main` da `page_title` ni chaqira olamiz.

### Async funksiyani runtime bilan bajarish

Boshlanishiga 17-3-listingda ko'rsatilganidek, bitta sahifaning sarlavhasini olamiz. Afsuski, bu kod hali kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let url = &args[1];
    match page_title(url).await {
        Some(title) => println!("The title for {url} was {title}"),
        None => println!("{url} had no title"),
    }
}
```

*17-3-listing: `main` dan `page_title` funksiyasini foydalanuvchi bergan argument bilan chaqirish*

Buyruqlar qatori argumentlarini olish uchun 12-bobning [“Buyruqlar qatori argumentlarini qabul qilish”][cli-args] bo'limida ishlatgan usulimizdan foydalanamiz. Keyin URL argumentini `page_title` ga beramiz va natijani await qilamiz. Future hosil qilgan qiymat `Option<String>` bo'lgani uchun, sahifada `<title>` bor-yo'qligini hisobga olib har xil xabar chiqarish uchun `match` ifodasidan foydalanamiz.

`await` kalit so'zidan foydalana oladigan yagona joy async funksiyalar yoki bloklar va Rust maxsus `main` funksiyasini `async` deb belgilashimizga yo'l qo'ymaydi.

```text
error[E0752]: `main` function is not allowed to be `async`
 --> src/main.rs:6:1
  |
6 | async fn main() {
  | ^^^^^^^^^^^^^^^ `main` function is not allowed to be `async`
```

`main` ni `async` deb belgilab bo'lmasligining sababi, async kodga *runtime*, ya'ni asinxron kodni bajarish tafsilotlarini boshqaradigan Rust cratei kerak. Dasturning `main` funksiyasi runtimeni *ishga tayyorlashi* mumkin, lekin uning *o'zi* runtime emas. (Nega shundayligini birozdan keyin ko'proq ko'ramiz.) Async kodni bajaradigan har bir Rust dasturida futurelarni bajaradigan runtimeni sozlaydigan kamida bitta joy bor.

Asyncni qo'llab-quvvatlaydigan ko'pchilik tillar runtimeni o'zi bilan birga beradi, lekin Rust bermaydi. Buning o'rniga ko'plab har xil async runtimelar mavjud va ularning har biri o'zi mo'ljallangan foydalanish holatiga mos murosalarni tanlaydi. Masalan, ko'p CPU yadrosi va katta hajmdagi RAMi bor, o'tkazish qobiliyati yuqori veb-serverning ehtiyojlari bitta yadrosi va oz RAMi bor, heapda xotira ajrata olmaydigan mikrokontrollernikidan juda farq qiladi. Bu runtimelarni taqdim etadigan cratelar ko'pincha fayl yoki tarmoq I/Osi kabi keng tarqalgan funksionallikning async versiyalarini ham beradi.

Bu yerda va bu bobning qolgan qismida `trpl` crateidagi `block_on` funksiyasidan foydalanamiz, u argument sifatida future oladi va shu future oxirigacha ishlaguncha joriy threadni bloklaydi. Ichkarida `block_on` ni chaqirish berilgan futureni ishga tushirish uchun `tokio` cratei yordamida runtimeni sozlaydi (`trpl` crateining `block_on` xatti-harakati boshqa runtime cratelarining `block_on` funksiyalariga o'xshash). Future tugagach, `block_on` future hosil qilgan qiymatni qaytaradi.

`page_title` qaytargan futureni to'g'ridan-to'g'ri `block_on` ga berishimiz va u tugagach, 17-3-listingda qilmoqchi bo'lganimizdek, natijadagi `Option<String>` ni patternlar bilan tekshirishimiz mumkin edi. Biroq bu bobdagi ko'pchilik misollarda (va amaldagi ko'pchilik async kodda) bittadan ko'p async funksiya chaqiruvi qilamiz, shuning uchun buning o'rniga 17-4-listingdagidek, `async` blokni beramiz va `page_title` chaqiruvining natijasini ochiq await qilamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let args: Vec<String> = std::env::args().collect();

    trpl::block_on(async {
        let url = &args[1];
        match page_title(url).await {
            Some(title) => println!("The title for {url} was {title}"),
            None => println!("{url} had no title"),
        }
    })
}
```

*17-4-listing: Async blokni `trpl::block_on` bilan await qilish*

Bu kodni ishga tushirsak, boshida kutgan natijamizni olamiz:

```console
$ cargo run -- "https://www.rust-lang.org"
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.05s
     Running `target/debug/async_await 'https://www.rust-lang.org'`
The title for https://www.rust-lang.org was
            Rust Programming Language
```

Uff, nihoyat ishlaydigan async kodimiz bor! Lekin ikkita saytni bir-biri bilan poyga qildiradigan kodni qo'shishdan oldin, e'tiborimizni qisqa muddatga yana futurelar qanday ishlashiga qaratamiz.

Har bir *await nuqtasi*, ya'ni kod `await` kalit so'zidan foydalanadigan har bir joy boshqaruv runtimega qaytariladigan joyni ifodalaydi. Bu ishlashi uchun Rust async blok bilan bog'liq holatni kuzatib borishi kerak, shunda runtime boshqa ishni boshlab yuborib, keyin birinchisini yana oldinga surishga tayyor bo'lganda qaytib kela oladi. Bu ko'rinmas holat mashinasi (state machine), go'yo har bir await nuqtasida joriy holatni saqlash uchun mana bunday enum yozganingizdek:

```rust
enum PageTitleFuture<'a> {
    Initial { url: &'a str },
    GetAwaitPoint { url: &'a str },
    TextAwaitPoint { response: trpl::Response },
}
```

Biroq holatlar orasida o'tish kodini qo'lda yozish zerikarli va xatolarga moyil bo'lardi, ayniqsa keyinroq kodga ko'proq funksionallik va ko'proq holatlar qo'shish kerak bo'lganda. Yaxshiyamki, Rust kompilyatori async kod uchun holat mashinasi ma'lumot tuzilmalarini avtomatik yaratadi va boshqaradi. Ma'lumot tuzilmalariga oid odatiy borrowing va ownership qoidalarining hammasi hali ham amal qiladi va quvonarlisi shuki, kompilyator ularni tekshirishni ham biz uchun bajaradi va foydali xato xabarlarini beradi. Bobda keyinroq ularning bir nechtasini ko'rib chiqamiz.

Oxir-oqibat bu holat mashinasini nimadir bajarishi kerak va bu nimadir runtime. (Shu sababli runtimelarni o'rganayotganda *executorlar* tilga olinganini uchratishingiz mumkin: executor runtimening async kodni bajarishga mas'ul qismi.)

Endi 17-3-listingda kompilyator nega `main` ning o'zini async funksiya qilishimizga yo'l qo'ymaganini tushunishingiz mumkin. `main` async funksiya bo'lganida, `main` qaytargan futurening holat mashinasini boshqa biror narsa boshqarishi kerak bo'lardi, lekin `main` dasturning boshlanish nuqtasi! Buning o'rniga runtimeni sozlash va `async` blok qaytargan futureni u tugaguncha ishga tushirish uchun `main` da `trpl::block_on` funksiyasini chaqirdik.

> Eslatma: ba'zi runtimelar async `main` funksiyasini yoza *olishingiz* uchun makrolarni taqdim etadi. Bu makrolar `async fn main() { ... }` ni oddiy `fn main` qilib qayta yozadi va u 17-4-listingda qo'lda qilgan ishimizning o'zini qiladi: `trpl::block_on` kabi futureni oxirigacha ishga tushiradigan funksiyani chaqiradi.

Endi bu qismlarni birlashtirib, concurrent kodni qanday yozishimiz mumkinligini ko'ramiz.

### Ikki URLni bir vaqtda poygaga qo'yish

17-5-listingda `page_title` ni buyruqlar qatoridan berilgan ikkita har xil URL bilan chaqiramiz va qaysi future birinchi tugasa, o'shani tanlab, ularni poyga qildiramiz.

**Fayl nomi: src/main.rs**

```rust,ignore
use trpl::{Either, Html};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    trpl::block_on(async {
        let title_fut_1 = page_title(&args[1]);
        let title_fut_2 = page_title(&args[2]);

        let (url, maybe_title) =
            match trpl::select(title_fut_1, title_fut_2).await {
                Either::Left(left) => left,
                Either::Right(right) => right,
            };

        println!("{url} returned first");
        match maybe_title {
            Some(title) => println!("Its page title was: '{title}'"),
            None => println!("It had no title."),
        }
    })
}

async fn page_title(url: &str) -> (&str, Option<String>) {
    let response_text = trpl::get(url).await.text().await;
    let title = Html::parse(&response_text)
        .select_first("title")
        .map(|title| title.inner_html());
    (url, title)
}
```

*17-5-listing: Qaysi biri birinchi qaytishini ko'rish uchun `page_title` ni ikkita URL uchun chaqirish*

`page_title` ni foydalanuvchi bergan URLlarning har biri uchun chaqirishdan boshlaymiz. Natijadagi futurelarni `title_fut_1` va `title_fut_2` ga saqlaymiz. Eslang, ular hali hech narsa qilmaydi, chunki futurelar dangasa va biz ularni hali await qilmadik. Keyin futurelarni `trpl::select` ga beramiz, u o'ziga berilgan futurelardan qaysi biri birinchi tugaganini bildiradigan qiymat qaytaradi.

> Eslatma: ichkarida `trpl::select` `futures` crateida aniqlangan umumiyroq `select` funksiyasi asosida qurilgan. `futures` crateining `select` funksiyasi `trpl::select` funksiyasi qila olmaydigan ko'p narsani qila oladi, lekin unda hozircha o'tkazib yuborsak bo'ladigan qo'shimcha murakkablik ham bor.

Istalgan future haqli ravishda “yutishi” mumkin, shuning uchun `Result` qaytarish mantiqsiz. Buning o'rniga `trpl::select` hali ko'rmagan turimizni, `trpl::Either` ni qaytaradi. `Either` turi ikkita holati borligi bilan `Result` ga biroz o'xshaydi. Lekin `Result` dan farqli ravishda, `Either` da muvaffaqiyat yoki muvaffaqiyatsizlik tushunchasi yo'q. Buning o'rniga u “biri yoki boshqasi” ni bildirish uchun `Left` va `Right` dan foydalanadi:

```rust
enum Either<A, B> {
    Left(A),
    Right(B),
}
```

Birinchi argument yutsa, `select` funksiyasi shu futurening natijasi bilan `Left` ni, *ikkinchisi* yutsa, ikkinchi future argumentining natijasi bilan `Right` ni qaytaradi. Bu funksiyani chaqirganda argumentlar kelish tartibiga mos: birinchi argument ikkinchisidan chapda turadi.

`page_title` ni ham berilgan URLning o'zini qaytaradigan qilib yangilaymiz. Shunda birinchi qaytgan sahifada biz aniqlay oladigan `<title>` bo'lmasa ham, baribir mazmunli xabar chiqara olamiz. Shu ma'lumot qo'lda bo'lgach, `println!` natijamizni qaysi URL birinchi tugaganini ham, shu URLdagi veb-sahifaning `<title>` i nima ekanini (agar u bo'lsa) ham ko'rsatadigan qilib yangilab, ishni yakunlaymiz.

Endi kichik, ishlaydigan veb-skreyper yaratdingiz! Bir-ikkita URL tanlab, buyruqlar qatori vositasini ishga tushirib ko'ring. Ba'zi saytlar boshqalardan doim tezroq ekanini, boshqa hollarda esa tezroq sayt har ishga tushirishda o'zgarib turishini ko'rishingiz mumkin. Eng muhimi, futurelar bilan ishlash asoslarini o'rgandingiz, shuning uchun endi async bilan nima qila olishimizni chuqurroq o'rganishimiz mumkin.

[impl-trait]: ch10-02-traits.md#traits-as-parameters
[iterators-lazy]: ch13-02-iterators.md
[thread-spawn]: ch16-01-threads.md#creating-a-new-thread-with-spawn
[cli-args]: ch12-01-accepting-command-line-arguments.md
[crate-source]: https://github.com/rust-lang/book/tree/main/packages/trpl
[futures-crate]: https://crates.io/crates/futures
[tokio]: https://tokio.rs

---

[← 17-bob. Asinxron dasturlash asoslari: async, await, futurelar va streamlar](ch17-00-async-await.md) | [Mundarija](README.md) | [17.2. Concurrencyni async bilan qo'llash →](ch17-02-concurrency-with-async.md)
