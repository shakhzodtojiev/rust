# 17.5. Async traitlariga yaqinroqdan nazar

Bu bob davomida `Future`, `Stream` va `StreamExt` traitlaridan turli usullarda foydalandik. Lekin shu paytgacha ular qanday ishlashi yoki bir-biri bilan qanday bog'lanishi tafsilotlariga juda chuqur kirmadik, kundalik Rust ishingizda ko'pincha shuning o'zi yetarli. Ammo ba'zan bu traitlarning, shuningdek, `Pin` turi va `Unpin` traitining yana bir nechta tafsilotini tushunishingiz kerak bo'ladigan vaziyatlarga duch kelasiz. Bu bo'limda shunday vaziyatlarda yordam berish uchun yetarli darajada chuqurroq kiramiz, *chindan ham* chuqur o'rganishni esa boshqa hujjatlarga qoldiramiz.

## `Future` traiti

Avval `Future` traiti qanday ishlashini batafsilroq ko'rib chiqamiz. Rust uni mana bunday aniqlaydi:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

Bu trait ta'rifida bir qancha yangi turlar va avval ko'rmagan sintaksisimiz ham bor, shuning uchun ta'rifni qismma-qism ko'rib chiqamiz.

Birinchidan, `Future` ning bog'langan turi `Output` futurening natijasi nima bo'lishini bildiradi. Bu `Iterator` traitining `Item` bog'langan turiga o'xshaydi. Ikkinchidan, `Future` da `poll` metodi bor, u `self` parametri uchun maxsus `Pin` referenceini va `Context` turiga o'zgaruvchan referenceni oladi va `Poll<Self::Output>` qaytaradi. `Pin` va `Context` haqida birozdan keyin ko'proq gaplashamiz. Hozircha metod qaytaradigan `Poll` turiga e'tibor qaratamiz:

```rust
pub enum Poll<T> {
    Ready(T),
    Pending,
}
```

Bu `Poll` turi `Option` ga o'xshaydi. Uning qiymati bor bitta varianti, `Ready(T)`, va qiymati yo'q bitta varianti, `Pending`, bor. Lekin `Poll` ning ma'nosi `Option` nikidan ancha farq qiladi! `Pending` varianti futurening hali qiladigan ishi borligini, shuning uchun chaqiruvchi keyinroq yana tekshirishi kerakligini bildiradi. `Ready` varianti `Future` o'z ishini tugatganini va `T` qiymati tayyorligini bildiradi.

> Eslatma: `poll` ni to'g'ridan-to'g'ri chaqirish kamdan-kam kerak bo'ladi, lekin kerak bo'lsa, yodda tuting: ko'pchilik futurelarda future `Ready` qaytargandan keyin chaqiruvchi `poll` ni qayta chaqirmasligi kerak. Ko'p futurelar tayyor bo'lgandan keyin yana poll qilinsa, panic qiladi. Qayta poll qilish xavfsiz bo'lgan futurelar buni o'z hujjatida ochiq aytadi. Bu `Iterator::next` ning ishlashiga o'xshaydi.

`await` dan foydalanadigan kodni ko'rganingizda bilingki, Rust uni ichkarida `poll` ni chaqiradigan kodga kompilyatsiya qiladi. Bitta URL uchun sahifa sarlavhasini u tayyor bo'lgach chiqargan 17-4-listingga qaytsangiz, Rust uni taxminan mana bunday (aynan shunday bo'lmasa ham) kodga kompilyatsiya qiladi:

```rust,ignore
match page_title(url).poll() {
    Ready(page_title) => match page_title {
        Some(title) => println!("The title for {url} was {title}"),
        None => println!("{url} had no title"),
    }
    Pending => {
        // Lekin bu yerda nima bo'ladi?
    }
}
```

Future hali ham `Pending` bo'lsa, nima qilishimiz kerak? Future nihoyat tayyor bo'lguncha qayta, qayta va yana qayta urinishning biror usuli kerak. Boshqacha aytganda, bizga sikl kerak:

```rust,ignore
let mut page_title_fut = page_title(url);
loop {
    match page_title_fut.poll() {
        Ready(value) => match page_title {
            Some(title) => println!("The title for {url} was {title}"),
            None => println!("{url} had no title"),
        }
        Pending => {
            // davom etamiz
        }
    }
}
```

Lekin Rust uni aynan shunday kodga kompilyatsiya qilganida, har bir `await` bloklovchi bo'lardi, bu esa biz erishmoqchi bo'lgan narsaning aynan teskarisi! Buning o'rniga Rust sikl boshqaruvni shu future ustidagi ishni to'xtatib turib, boshqa futurelar ustida ishlay oladigan va keyinroq buni yana tekshira oladigan biror narsaga topshira olishini ta'minlaydi. Ko'rganimizdek, bu narsa async runtime, bunday rejalashtirish va muvofiqlashtirish esa uning asosiy ishlaridan biri.

[“Ikki task orasida ma'lumotni xabar uzatish bilan yuborish”][message-passing] bo'limida `rx.recv` ni kutishni tasvirlagan edik. `recv` chaqiruvi future qaytaradi va futureni await qilish uni poll qiladi. Runtime future `Some(message)` bilan yoki kanal yopilganda `None` bilan tayyor bo'lguncha uni to'xtatib turishini aytgan edik. `Future` traitini va xususan `Future::poll` ni chuqurroq tushunganimizdan keyin, bu qanday ishlashini ko'ra olamiz. Runtime future `Poll::Pending` qaytarganda uning tayyor emasligini biladi. Aksincha, `poll` metodi `Poll::Ready(Some(message))` yoki `Poll::Ready(None)` qaytarganda, runtime future tayyor *ekanini* biladi va uni oldinga suradi.

Runtime buni qanday qilishining aniq tafsilotlari bu kitob doirasidan tashqarida, lekin muhimi futurelarning asosiy mexanikasini ko'rish: runtime o'zi mas'ul bo'lgan har bir futureni *poll qiladi* va u hali tayyor bo'lmasa, uni yana uxlatib qo'yadi.

## `Pin` turi va `Unpin` traiti

17-13-listingda uchta futureni await qilish uchun `trpl::join!` makrosidan foydalangan edik. Biroq ko'pincha vector kabi to'plamda soni ishlash vaqtigacha noma'lum bo'lgan futurelar bo'ladi. 17-13-listingni 17-23-listingdagi kodga o'zgartiramiz: u uchta futureni vectorga joylaydi va makro o'rniga `trpl::join_all` funksiyasini chaqiradi. Bu kod hali kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
        let tx_fut = async move {
            // --snip--
        };

        let futures: Vec<Box<dyn Future<Output = ()>>> =
            vec![Box::new(tx1_fut), Box::new(rx_fut), Box::new(tx_fut)];

        trpl::join_all(futures).await;
```

*17-23-listing: To'plamdagi futurelarni await qilish*

12-bobning “`run` dan xato qaytarish” bo'limida qilganimizdek, har bir futureni *trait objectga* aylantirish uchun uni `Box` ichiga joylaymiz. (Trait objectlarni 18-bobda batafsil ko'rib chiqamiz.) Trait objectlardan foydalanish bu turlar hosil qilgan nomsiz futurelarning har biriga bir xil tur sifatida qarash imkonini beradi, chunki ularning hammasi `Future` traitini implement qiladi.

Bu hayratlanarli bo'lishi mumkin. Axir async bloklarning hech biri hech narsa qaytarmaydi, shuning uchun har biri `Future<Output = ()>` hosil qiladi. Lekin eslang, `Future` bu trait va natija turlari bir xil bo'lsa ham, kompilyator har bir async blok uchun noyob enum yaratadi. Qo'lda yozilgan ikkita har xil structni `Vec` ga joylay olmaganingiz kabi, kompilyator yaratgan enumlarni ham aralashtira olmaysiz.

Keyin futurelar to'plamini `trpl::join_all` funksiyasiga beramiz va natijani await qilamiz. Biroq bu kompilyatsiya bo'lmaydi, xato xabarlarining tegishli qismi mana bunday.

```text
error[E0277]: `dyn Future<Output = ()>` cannot be unpinned
  --> src/main.rs:48:33
   |
48 |         trpl::join_all(futures).await;
   |                                 ^^^^^ the trait `Unpin` is not implemented for `dyn Future<Output = ()>`
   |
   = note: consider using the `pin!` macro
           consider using `Box::pin` if you need to access the pinned value outside of the current scope
   = note: required for `Box<dyn Future<Output = ()>>` to implement `Future`
note: required by a bound in `futures_util::future::join_all::JoinAll`
  --> file:///home/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/futures-util-0.3.30/src/future/join_all.rs:29:8
   |
27 | pub struct JoinAll<F>
   |            ------- required by a bound in this struct
28 | where
29 |     F: Future,
   |        ^^^^^^ required by this bound in `JoinAll`
```

Bu xato xabaridagi eslatma qiymatlarni *pin qilish* (ya'ni joyiga mahkamlash) uchun `pin!` makrosidan foydalanishimiz kerakligini aytadi, bu ularni qiymatlar xotirada ko'chirilmasligini kafolatlaydigan `Pin` turi ichiga joylash degani. Xato xabariga ko'ra, pin qilish kerak, chunki `dyn Future<Output = ()>` `Unpin` traitini implement qilishi kerak, hozir esa u buni qilmaydi.

`trpl::join_all` funksiyasi `JoinAll` deb ataladigan structni qaytaradi. Bu struct `F` turi bo'yicha generic, bu tur esa `Future` traitini implement qilishi shart. Futureni `await` bilan to'g'ridan-to'g'ri await qilish uni yashirin tarzda pin qiladi. Shuning uchun futurelarni await qilmoqchi bo'lgan har joyda `pin!` dan foydalanishimiz shart emas.

Biroq bu yerda futureni to'g'ridan-to'g'ri await qilmayapmiz. Buning o'rniga `join_all` funksiyasiga futurelar to'plamini berib, yangi future, ya'ni JoinAll yaratamiz. `join_all` ning signaturasi to'plamdagi elementlarning turlari hammasi `Future` traitini implement qilishini talab qiladi, `Box<T>` esa `Future` ni faqat u o'ragan `T` `Unpin` traitini implement qiladigan future bo'lsagina implement qiladi.

Hazm qilish kerak bo'lgan narsa ko'p! Buni chindan tushunish uchun `Future` traiti aslida qanday ishlashiga, ayniqsa pin qilish bilan bog'liq tomoniga biroz chuqurroq kiramiz. `Future` traitining ta'rifiga yana qarang:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;

    // Majburiy metod
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

`cx` parametri va uning `Context` turi runtime dangasaligicha qolgan holda berilgan futureni qachon tekshirish kerakligini qanday bilishining kaliti. Bu yerda ham uning qanday ishlashi tafsilotlari bu bob doirasidan tashqarida va odatda bu haqda faqat o'z `Future` implementatsiyangizni yozganda o'ylashingiz kerak bo'ladi. Buning o'rniga `self` ning turiga e'tibor qaratamiz, chunki `self` da tur annotatsiyasi bor metodni birinchi marta ko'ryapmiz. `self` uchun tur annotatsiyasi boshqa funksiya parametrlarining tur annotatsiyalari kabi ishlaydi, lekin ikkita muhim farqi bor:

- U Rustga metodni chaqirish uchun `self` qanday turda bo'lishi shartligini aytadi.
- U istalgan tur bo'la olmaydi. U faqat metod implement qilingan tur, shu turga reference yoki smart pointer yoki shu turga referenceni o'raydigan `Pin` bo'lishi mumkin.

Bu sintaksis haqida [18-bobda][ch-18] ko'proq ko'ramiz. Hozircha shuni bilish yetarli: future `Pending` yoki `Ready(Output)` ekanini tekshirish uchun uni poll qilmoqchi bo'lsak, bizga shu turga `Pin` bilan o'ralgan o'zgaruvchan reference kerak.

`Pin` pointerga o'xshash turlar, masalan, `&`, `&mut`, `Box` va `Rc` uchun o'rovchi. (Texnik jihatdan `Pin` turi `Deref` yoki `DerefMut` traitlarini implement qiladigan turlar bilan ishlaydi, lekin bu amalda faqat referencelar va smart pointerlar bilan ishlashga teng.) `Pin` ning o'zi pointer emas va u `Rc` va `Arc` kabi referencelarni sanash singari o'ziga xos ish bajarmaydi; u faqat kompilyator pointerdan foydalanishga cheklovlar qo'yish uchun ishlata oladigan vosita.

`await` ichkarida `poll` chaqiruvlari orqali implement qilinganini eslash avval ko'rgan xato xabarimizni tushuntira boshlaydi, lekin u `Pin` haqida emas, `Unpin` haqida edi. Xo'sh, `Pin` aslida `Unpin` bilan qanday bog'liq va nega `Future` da `poll` ni chaqirish uchun `self` `Pin` turida bo'lishi kerak?

Bu bobda avvalroq ko'rganimizni eslang: futuredagi await nuqtalari ketma-ketligi holat mashinasiga kompilyatsiya qilinadi va kompilyator bu holat mashinasi Rustning xavfsizlikka oid hamma odatiy qoidalariga, jumladan borrowing va ownershipga amal qilishini ta'minlaydi. Bu ishlashi uchun Rust bir await nuqtasi bilan keyingi await nuqtasi yoki async blokning oxiri orasida qanday ma'lumot kerakligini ko'rib chiqadi. Keyin u kompilyatsiya qilingan holat mashinasida mos variant yaratadi. Har bir variant manba kodning shu qismida ishlatiladigan ma'lumotga kerakli murojaatni oladi: ma'lumotning ownershipini olib yoki unga o'zgaruvchan yoxud o'zgarmas reference olib.

Hozircha hammasi joyida: berilgan async blokda ownership yoki referencelar bo'yicha biror narsani noto'g'ri qilsak, borrow checker bizga aytadi. Shu blokka mos futureni boshqa joyga ko'chirmoqchi bo'lganimizda, masalan, uni `join_all` ga berish uchun `Vec` ga ko'chirganimizda, ish murakkablashadi.

Futureni ko'chirsak, uni `join_all` bilan iterator sifatida foydalanish uchun ma'lumot tuzilmasiga qo'shamizmi yoki funksiyadan qaytaramizmi, bu aslida Rust biz uchun yaratgan holat mashinasini ko'chirishni anglatadi. Rustdagi ko'pchilik boshqa turlardan farqli ravishda, Rust async bloklar uchun yaratadigan futurelarda istalgan variantning maydonlarida o'ziga referencelar bo'lib qolishi mumkin. Buni 17-4-rasmdagi soddalashtirilgan tasvirda ko'rasiz.

![fut1 nomli futureni ifodalaydigan, bitta ustunli, uch qatorli jadval: birinchi ikki qatorida 0 va 1 ma'lumot qiymatlari bor, uchinchi qatoridan ikkinchi qatoriga qaytib ko'rsatadigan strelka esa future ichidagi ichki referenceni ifodalaydi.](img/trpl17-04.svg)

*17-4-rasm: O'ziga reference saqlaydigan ma'lumot turi*

Lekin standart holatda o'ziga referencei bor istalgan obyektni ko'chirish xavfli, chunki referencelar har doim ular ishora qilgan narsaning haqiqiy xotira manzilini ko'rsatadi (17-5-rasmga qarang). Ma'lumot tuzilmasining o'zini ko'chirsangiz, bu ichki referencelar eski joyni ko'rsatib qoladi. Biroq xotiradagi bu joy endi yaroqsiz. Birinchidan, ma'lumot tuzilmasiga o'zgartirish kiritganingizda u yerdagi qiymat yangilanmaydi. Ikkinchidan, bu muhimroq, kompyuter endi bu xotiradan boshqa maqsadlarda bemalol qayta foydalanishi mumkin! Keyinroq butunlay aloqasi yo'q ma'lumotni o'qib qo'yishingiz mumkin.

![fut1 va fut2 nomli ikkita futureni tasvirlaydigan ikkita jadval, har birida bitta ustun va uchta qator bor, ular futureni fut1 dan fut2 ga ko'chirish natijasini ifodalaydi. Birinchisi, fut1, kulrang va har bir katagida noma'lum xotirani bildiradigan so'roq belgisi bor. Ikkinchisi, fut2, birinchi va ikkinchi qatorlarida 0 va 1 bor, uchinchi qatoridan fut1 ning ikkinchi qatoriga qaytib ko'rsatadigan strelka esa futurening ko'chirilishidan oldingi xotiradagi eski joyiga ishora qilayotgan pointerni ifodalaydi.](img/trpl17-05.svg)

*17-5-rasm: O'ziga reference saqlaydigan ma'lumot turini ko'chirishning xavfli natijasi*

Nazariy jihatdan, Rust kompilyatori obyekt ko'chirilgan har safar unga bo'lgan har bir referenceni yangilashga urinishi mumkin edi, lekin bu, ayniqsa referencelarning butun bir to'rini yangilash kerak bo'lsa, tezlikka katta qo'shimcha xarajat qo'shishi mumkin. Buning o'rniga shu ma'lumot tuzilmasi *xotirada ko'chmasligini* ta'minlay olsak, hech qanday referenceni yangilashimiz kerak bo'lmasdi. Rustning borrow checkeri aynan shuning uchun kerak: xavfsiz kodda u faol referencei bor istalgan elementni ko'chirishingizga yo'l qo'ymaydi.

`Pin` shu asosga tayanib, bizga aynan kerakli kafolatni beradi. Qiymatga pointerni `Pin` ga o'rab, qiymatni *pin qilsak*, u endi ko'cha olmaydi. Shunday qilib, sizda `Pin<Box<SomeType>>` bo'lsa, aslida `Box` pointerini *emas*, `SomeType` qiymatini pin qilasiz. 17-6-rasm bu jarayonni ko'rsatadi.

![Yonma-yon joylashgan uchta quti. Birinchisi “Pin”, ikkinchisi “b1”, uchinchisi “pinned” deb nomlangan. “pinned” ichida bitta ustunli, “fut” deb nomlangan jadval bor; u ma'lumot tuzilmasining har bir qismi uchun kataklari bor futureni ifodalaydi. Uning birinchi katagida “0” qiymati bor, ikkinchi katagidan to'rtinchi, oxirgi katakni ko'rsatadigan strelka chiqadi, u katakda “1” qiymati bor, uchinchi katakda esa ma'lumot tuzilmasining boshqa qismlari ham bo'lishi mumkinligini bildiradigan uzuq-uzuq chiziqlar va uch nuqta bor. Umuman olganda, “fut” jadvali o'ziga reference saqlaydigan futureni ifodalaydi. “Pin” deb nomlangan qutidan chiqqan strelka “b1” deb nomlangan quti orqali o'tib, “pinned” qutisi ichidagi “fut” jadvalida tugaydi.](img/trpl17-06.svg)

*17-6-rasm: O'ziga reference saqlaydigan future turini ko'rsatadigan `Box` ni pin qilish*

Aslida, `Box` pointeri baribir erkin ko'chib yura oladi. Eslang: bizga oxir-oqibat ishora qilinayotgan ma'lumot o'z joyida qolishi muhim. Pointer ko'chib yursa, *lekin u ko'rsatadigan ma'lumot* 17-7-rasmdagidek o'sha joyda tursa, hech qanday muammo bo'lmaydi. (Mustaqil mashq sifatida shu turlarning va `std::pin` modulining hujjatlarini ko'rib chiqing va buni `Box` ni o'raydigan `Pin` bilan qanday qilishni aniqlashga harakat qiling.) Muhimi, o'ziga reference saqlaydigan turning o'zi ko'cha olmaydi, chunki u hali ham pin qilingan.

![Taxminan uchta ustunga joylashtirilgan to'rtta quti, oldingi diagramma bilan bir xil, faqat ikkinchi ustun o'zgargan. Endi ikkinchi ustunda “b1” va “b2” deb nomlangan ikkita quti bor, “b1” kulrang va “Pin” dan chiqqan strelka “b1” o'rniga “b2” orqali o'tadi, bu pointer “b1” dan “b2” ga ko'chganini, lekin “pinned” dagi ma'lumot ko'chmaganini bildiradi.](img/trpl17-07.svg)

*17-7-rasm: O'ziga reference saqlaydigan future turini ko'rsatadigan `Box` ni ko'chirish*

Biroq ko'pchilik turlarni, hatto ular `Pin` pointeri ortida bo'lib qolsa ham, ko'chirish mutlaqo xavfsiz. Pin qilish haqida faqat elementlarda ichki referencelar bo'lgandagina o'ylashimiz kerak. Sonlar va mantiqiy qiymatlar kabi primitiv qiymatlar xavfsiz, chunki ularda ichki reference yo'qligi aniq. Rustda odatda ishlaydigan ko'pchilik turlaringizda ham ular yo'q. Masalan, `Vec` ni xavotirlanmasdan ko'chirib yurishingiz mumkin. Shu paytgacha ko'rganlarimizga ko'ra, sizda `Pin<Vec<String>>` bo'lsa, hamma narsani `Pin` taqdim etadigan xavfsiz, lekin cheklovchi APIlar orqali qilishingiz kerak bo'lardi, vaholanki `Vec<String>` ga boshqa reference bo'lmasa, uni ko'chirish har doim xavfsiz. Bizga bunday hollarda elementlarni ko'chirib yurish mumkinligini kompilyatorga aytadigan usul kerak va aynan shu yerda `Unpin` ish beradi.

`Unpin` 16-bobda ko'rgan `Send` va `Sync` traitlariga o'xshash marker trait, shuning uchun uning o'ziga xos funksionalligi yo'q. Marker traitlar faqat berilgan traitni implement qiladigan turdan ma'lum kontekstda foydalanish xavfsizligini kompilyatorga aytish uchun mavjud. `Unpin` kompilyatorga berilgan tur shu qiymatni xavfsiz ko'chirish mumkinligi haqida hech qanday kafolatni saqlashi shart *emasligini* bildiradi.

`Send` va `Sync` dagi kabi, kompilyator xavfsizligini isbotlay oladigan hamma turlar uchun `Unpin` ni avtomatik implement qiladi. Yana `Send` va `Sync` dagi kabi, maxsus holat ham bor: `Unpin` biror tur uchun implement *qilinmasligi* mumkin. U <code>impl !Unpin for <em>SomeType</em></code> deb yoziladi, bu yerda <code><em>SomeType</em></code> shu turga pointer `Pin` da ishlatilganda xavfsiz bo'lish uchun bu kafolatlarni *saqlashi kerak* bo'lgan turning nomi.

Boshqacha aytganda, `Pin` va `Unpin` orasidagi munosabat haqida ikki narsani yodda tutish kerak. Birinchidan, `Unpin` “odatiy” holat, `!Unpin` esa maxsus holat. Ikkinchidan, tur `Unpin` ni yoki `!Unpin` ni implement qilishi *faqat* shu turga <code>Pin<&mut <em>SomeType</em>></code> kabi pin qilingan pointerdan foydalanayotganingizda muhim.

Buni aniqroq tushunish uchun `String` haqida o'ylang: unda uzunlik va uni tashkil qiladigan Unicode belgilari bor. 17-8-rasmda ko'rsatilganidek, `String` ni `Pin` ga o'rashimiz mumkin. Biroq `String`, Rustdagi ko'pchilik boshqa turlar kabi, `Unpin` ni avtomatik implement qiladi.

![Chapda “Pin” deb nomlangan quti, undan o'ngdagi “String” deb nomlangan qutiga strelka boradi. “String” qutisida stringning uzunligini bildiradigan 5usize ma'lumoti va shu String instanceida saqlanadigan “hello” stringining belgilarini ifodalaydigan “h”, “e”, “l”, “l” va “o” harflari bor. Nuqtali to'rtburchak “String” qutisi va uning nomini o'rab turadi, “Pin” qutisini esa o'ramaydi.](img/trpl17-08.svg)

*17-8-rasm: `String` ni pin qilish; nuqtali chiziq `String` `Unpin` traitini implement qilishini va shuning uchun pin qilinmaganini bildiradi*

Natijada, `String` buning o'rniga `!Unpin` ni implement qilganida mumkin bo'lmaydigan narsalarni qila olamiz, masalan, 17-9-rasmdagidek, xotiradagi aynan o'sha joyda bir stringni boshqasi bilan almashtira olamiz. Bu `Pin` shartnomasini buzmaydi, chunki `String` da uni ko'chirishni xavfli qiladigan ichki referencelar yo'q. Aynan shu sababli u `!Unpin` ni emas, `Unpin` ni implement qiladi.

![Oldingi misoldagi o'sha “hello” string ma'lumoti, endi “s1” deb nomlangan va kulrang. Oldingi misoldagi “Pin” qutisi endi boshqa String instanceini ko'rsatadi, u “s2” deb nomlangan, yaroqli, uzunligi 7usize va unda “goodbye” stringining belgilari bor. s2 ni ham nuqtali to'rtburchak o'rab turadi, chunki u ham Unpin traitini implement qiladi.](img/trpl17-09.svg)

*17-9-rasm: Xotirada `String` ni butunlay boshqa `String` bilan almashtirish*

Endi 17-23-listingdagi `join_all` chaqiruvi uchun berilgan xatolarni tushunish uchun yetarlicha bilamiz. Boshida async bloklar hosil qilgan futurelarni `Vec<Box<dyn Future<Output = ()>>>` ga ko'chirishga harakat qildik, lekin ko'rganimizdek, bu futurelarda ichki referencelar bo'lishi mumkin, shuning uchun ular `Unpin` ni avtomatik implement qilmaydi. Ularni pin qilganimizdan keyin, futurelardagi asosiy ma'lumot *ko'chirilmasligiga* ishonib, natijadagi `Pin` turini `Vec` ga bera olamiz. 17-24-listingda uchta futurening har biri aniqlangan joyda `pin!` makrosini chaqirib va trait object turini moslab, kodni qanday tuzatish ko'rsatilgan.

```rust
use std::pin::{Pin, pin};

// --snip--

        let tx1_fut = pin!(async move {
            // --snip--
        });

        let rx_fut = pin!(async {
            // --snip--
        });

        let tx_fut = pin!(async move {
            // --snip--
        });

        let futures: Vec<Pin<&mut dyn Future<Output = ()>>> =
            vec![tx1_fut, rx_fut, tx_fut];
```

*17-24-listing: Futurelarni vectorga ko'chirish mumkin bo'lishi uchun ularni pin qilish*

Bu misol endi kompilyatsiya bo'ladi va ishlaydi, futurelarni ishlash vaqtida vectorga qo'sha olamiz yoki undan olib tashlay olamiz va ularning hammasini join qila olamiz.

`Pin` va `Unpin` kundalik Rust kodi uchun emas, asosan pastroq darajadagi kutubxonalar yoki runtimening o'zini yaratayotganda muhim. Lekin bu traitlarni xato xabarlarida ko'rganingizda, endi kodingizni qanday tuzatishni yaxshiroq tushunasiz!

> Eslatma: `Pin` va `Unpin` ning bu birikmasi Rustda murakkab turlarning butun bir sinfini xavfsiz implement qilish imkonini beradi; ular o'ziga reference saqlagani uchun busiz bu qiyin bo'lardi. `Pin` ni talab qiladigan turlar bugun ko'pincha async Rustda uchraydi, lekin vaqti-vaqti bilan ularni boshqa kontekstlarda ham ko'rishingiz mumkin.
>
> `Pin` va `Unpin` qanday ishlashi va ular saqlashi shart bo'lgan qoidalarning aniq tafsilotlari `std::pin` ning API hujjatlarida batafsil yoritilgan, shuning uchun ko'proq o'rganishga qiziqsangiz, u yer ajoyib boshlanish nuqtasi.
>
> Ichkarida hammasi qanday ishlashini yanada batafsilroq tushunmoqchi bo'lsangiz, [*Asynchronous Programming in Rust*][async-book] kitobining [2-][under-the-hood] va [4-boblariga][pinning] qarang.

## `Stream` traiti

Endi `Future`, `Pin` va `Unpin` traitlarini chuqurroq tushunganingizdan keyin, e'tiborimizni `Stream` traitiga qaratishimiz mumkin. Bobda avvalroq o'rganganingizdek, streamlar asinxron iteratorlarga o'xshaydi. Biroq `Iterator` va `Future` dan farqli ravishda, bu kitob yozilayotgan paytda `Stream` ning standart kutubxonada ta'rifi yo'q, lekin butun ekotizimda ishlatiladigan `futures` crateida juda keng tarqalgan ta'rif *bor*.

`Stream` traiti ularni qanday birlashtirishi mumkinligini ko'rishdan oldin `Iterator` va `Future` traitlarining ta'riflarini takrorlaymiz. `Iterator` dan bizda ketma-ketlik g'oyasi bor: uning `next` metodi `Option<Self::Item>` beradi. `Future` dan bizda vaqt davomida tayyor bo'lish g'oyasi bor: uning `poll` metodi `Poll<Self::Output>` beradi. Vaqt davomida tayyor bo'ladigan elementlar ketma-ketligini ifodalash uchun shu xususiyatlarni birlashtiradigan `Stream` traitini aniqlaymiz:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

trait Stream {
    type Item;

    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>
    ) -> Poll<Option<Self::Item>>;
}
```

`Stream` traiti stream hosil qiladigan elementlarning turi uchun `Item` deb ataladigan bog'langan turni aniqlaydi. Bu nol yoki ko'p element bo'lishi mumkin bo'lgan `Iterator` ga o'xshaydi va har doim, hatto u `()` unit turi bo'lsa ham, bitta `Output` bo'ladigan `Future` dan farq qiladi.

`Stream` shu elementlarni olish uchun metod ham aniqlaydi. U xuddi `Future::poll` kabi poll qilishini va xuddi `Iterator::next` kabi elementlar ketma-ketligini hosil qilishini aniq ko'rsatish uchun uni `poll_next` deb ataymiz. Uning qaytarish turi `Poll` ni `Option` bilan birlashtiradi. Tashqi tur `Poll`, chunki xuddi futuredagi kabi uning tayyorligini tekshirish kerak. Ichki tur `Option`, chunki xuddi iteratordagi kabi u yana xabarlar bor-yo'qligini bildirishi kerak.

Shu ta'rifga juda o'xshash narsa oxir-oqibat Rust standart kutubxonasining qismi bo'lishi ehtimoli katta. Hozircha esa u ko'pchilik runtimelar vositalarining qismi, shuning uchun unga tayanishingiz mumkin va keyin ko'rib chiqadigan hamma narsamiz umuman olganda amal qilishi kerak!

Lekin [“Streamlar: ketma-ket keladigan futurelar”][streams] bo'limida ko'rgan misollarimizda na `poll_next` dan, *na* `Stream` dan foydalandik, buning o'rniga `next` va `StreamExt` dan foydalandik. Albatta, o'zimizning `Stream` holat mashinalarimizni qo'lda yozib, to'g'ridan-to'g'ri `poll_next` APIsi bilan *ishlashimiz mumkin edi*, xuddi futurelar bilan ularning `poll` metodi orqali to'g'ridan-to'g'ri *ishlashimiz mumkin bo'lgani* kabi. Lekin `await` dan foydalanish ancha qulayroq va `StreamExt` traiti aynan shunday qilishimiz uchun `next` metodini taqdim etadi:

```rust,ignore
trait StreamExt: Stream {
    async fn next(&mut self) -> Option<Self::Item>
    where
        Self: Unpin;

    // boshqa metodlar...
}
```

> Eslatma: bobda avvalroq ishlatgan haqiqiy ta'rifimiz bundan biroz boshqacha ko'rinadi, chunki u Rustning traitlarda async funksiyalardan foydalanishni hali qo'llab-quvvatlamagan versiyalari bilan ham ishlaydi. Natijada u mana bunday ko'rinadi:
>
> ```rust,ignore
> fn next(&mut self) -> Next<'_, Self> where Self: Unpin;
> ```
>
> Bu `Next` turi `Future` ni implement qiladigan `struct` va u `self` ga referencening lifetimeini `Next<'_, Self>` bilan nomlash imkonini beradi, shunda `await` bu metod bilan ishlay oladi.

Streamlar bilan ishlatish mumkin bo'lgan hamma qiziqarli metodlar ham `StreamExt` traitida joylashgan. `StreamExt` har bir `Stream` ni implement qiladigan tur uchun avtomatik implement qilinadi, lekin hamjamiyat asosiy traitga ta'sir qilmasdan qulaylik APIlarini rivojlantira olishi uchun bu traitlar alohida aniqlangan.

`trpl` crateida ishlatiladigan `StreamExt` versiyasida trait nafaqat `next` metodini aniqlaydi, balki `Stream::poll_next` ni chaqirish tafsilotlarini to'g'ri bajaradigan `next` ning standart implementatsiyasini ham taqdim etadi. Demak, o'z stream ma'lumot turingizni yozishingiz kerak bo'lganda ham, *faqat* `Stream` ni implement qilishingiz kerak, keyin ma'lumot turingizdan foydalanadigan har kim u bilan `StreamExt` va uning metodlaridan avtomatik foydalana oladi.

Bu traitlarning pastroq darajadagi tafsilotlari bo'yicha ko'rib chiqadiganlarimiz shu. Yakunlash uchun futurelar (streamlar bilan birga), tasklar va threadlar bir-biriga qanday mos kelishini ko'rib chiqamiz!

[message-passing]: ch17-02-concurrency-with-async.md#sending-data-between-two-tasks-using-message-passing
[ch-18]: ch18-00-oop.md
[async-book]: https://rust-lang.github.io/async-book/
[under-the-hood]: https://rust-lang.github.io/async-book/02_execution/01_chapter.html
[pinning]: https://rust-lang.github.io/async-book/04_pinning/01_chapter.html
[first-async]: ch17-01-futures-and-syntax.md#our-first-async-program
[any-number-futures]: ch17-03-more-futures.md
[streams]: ch17-04-streams.md

---

[← 17.4. Streamlar: ketma-ket keladigan futurelar](ch17-04-streams.md) | [Mundarija](README.md) | [17.6. Hammasini birlashtiramiz: futurelar, tasklar va threadlar →](ch17-06-futures-tasks-threads.md)
