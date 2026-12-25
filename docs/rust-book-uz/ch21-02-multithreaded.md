# 21.2. Bitta threadli serverdan ko'p threadli serverga

Hozir server har bir so'rovni navbat bilan qayta ishlaydi, ya'ni birinchi ulanishni qayta ishlash tugamaguncha ikkinchi ulanishga o'tmaydi. Serverga keladigan so'rovlar ko'paygan sari, bunday ketma-ket bajarish tobora samarasiz bo'lib boradi. Serverga qayta ishlash uzoq vaqt oladigan so'rov kelsa, yangi so'rovlarni tez qayta ishlash mumkin bo'lsa ham, keyingi so'rovlar uzoq so'rov tugaguncha kutishi kerak bo'ladi. Buni tuzatishimiz kerak, lekin avval muammoni amalda ko'ramiz.

## Sekin so'rovga taqlid qilish

Sekin qayta ishlanadigan so'rov hozirgi server implementatsiyamizga yuborilgan boshqa so'rovlarga qanday ta'sir qilishini ko'rib chiqamiz. 21-10-listingda */sleep* ga so'rovni qayta ishlash implement qilingan, unda sekin javobga taqlid qilish uchun server javob berishdan oldin besh soniya uxlaydi.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::{
    fs,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};
// --snip--

fn handle_connection(mut stream: TcpStream) {
    // --snip--

    let (status_line, filename) = match &request_line[..] {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "hello.html"),
        "GET /sleep HTTP/1.1" => {
            thread::sleep(Duration::from_secs(5));
            ("HTTP/1.1 200 OK", "hello.html")
        }
        _ => ("HTTP/1.1 404 NOT FOUND", "404.html"),
    };

    // --snip--
}
```

*21-10-listing: Besh soniya uxlash orqali sekin so'rovga taqlid qilish*

Endi uchta holatimiz bo'lgani uchun `if` dan `match` ga o'tdik. String literal qiymatlarga pattern bo'yicha solishtirish uchun `request_line` ning sliceiga ochiq match qilishimiz kerak; `match` tenglik metodi kabi avtomatik reference olmaydi va dereference qilmaydi.

Birinchi tarmoq 21-9-listingdagi `if` bloki bilan bir xil. Ikkinchi tarmoq */sleep* ga so'rovga mos keladi. Bunday so'rov kelganda server muvaffaqiyatli HTML sahifani qaytarishdan oldin besh soniya uxlaydi. Uchinchi tarmoq 21-9-listingdagi `else` bloki bilan bir xil.

Serverimiz qanchalik sodda ekanini ko'ryapsiz: haqiqiy kutubxonalar bir nechta so'rovni tanib olishni ancha qisqaroq yo'l bilan bajargan bo'lardi!

Serverni `cargo run` bilan ishga tushiring. Keyin ikkita brauzer oynasini oching: biri *http://127.0.0.1:7878*, ikkinchisi *http://127.0.0.1:7878/sleep* uchun. Avvalgidek */* URIsini bir necha marta kiritsangiz, u tez javob berishini ko'rasiz. Lekin */sleep* ni kiritib, keyin */* ni ochsangiz, */* ochilishdan oldin `sleep` o'zining besh soniyasini to'liq uxlab bo'lguncha kutishini ko'rasiz.

So'rovlar sekin so'rov ortida to'planib qolmasligi uchun foydalanishimiz mumkin bo'lgan bir nechta usul bor, jumladan 17-bobdagi kabi asyncdan foydalanish; biz implement qiladiganimiz esa thread pool.

## Thread pool bilan o'tkazuvchanlikni oshirish

*Thread pool* vazifani bajarishga tayyor bo'lib kutib turgan, oldindan yaratilgan threadlar guruhi. Dasturga yangi vazifa kelganda u pooldagi threadlardan birini shu vazifaga tayinlaydi va shu thread vazifani bajaradi. Birinchi thread ishlayotgan paytda pooldagi qolgan threadlar kelgan boshqa vazifalarni bajarishga tayyor turadi. Birinchi thread vazifasini tugatgach, u yangi vazifani bajarishga tayyor holda bo'sh threadlar pooliga qaytariladi. Thread pool ulanishlarni concurrent qayta ishlash imkonini berib, serveringizning o'tkazuvchanligini oshiradi.

DoS hujumlaridan himoyalanish uchun pooldagi threadlar sonini kichik son bilan cheklaymiz; dasturimiz kelgan har bir so'rov uchun yangi thread yaratganida, kimdir serverimizga 10 million so'rov yuborib, serverimizning hamma resurslarini sarflab yuborishi va so'rovlarni qayta ishlashni butunlay to'xtatib qo'yishi mumkin edi.

Shunday qilib, cheksiz threadlar yaratish o'rniga, poolda kutib turadigan belgilangan sondagi threadlarimiz bo'ladi. Kelgan so'rovlar qayta ishlash uchun poolga yuboriladi. Pool kiruvchi so'rovlar navbatini saqlaydi. Pooldagi har bir thread shu navbatdan bitta so'rov oladi, uni qayta ishlaydi va keyin navbatdan yana so'rov so'raydi. Bunday dizayn bilan bir vaqtda *`N`* tagacha so'rovni concurrent qayta ishlay olamiz, bu yerda *`N`* threadlar soni. Har bir thread uzoq davom etadigan so'rovga javob berayotgan bo'lsa, keyingi so'rovlar baribir navbatda to'planib qolishi mumkin, lekin shu holatga yetguncha qayta ishlay oladigan uzoq so'rovlarimiz sonini oshirdik.

Bu usul veb-serverning o'tkazuvchanligini oshirishning ko'p usullaridan faqat biri. Ko'rib chiqishingiz mumkin bo'lgan boshqa variantlar: fork/join modeli, bitta threadli async I/O modeli va ko'p threadli async I/O modeli. Bu mavzu sizni qiziqtirsa, boshqa yechimlar haqida ko'proq o'qib, ularni implement qilib ko'rishingiz mumkin; Rust kabi past darajadagi tilda bu variantlarning hammasi amalga oshadi.

Thread poolni implement qilishni boshlashdan oldin, pooldan foydalanish qanday ko'rinishi kerakligi haqida gaplashamiz. Kodni loyihalashga harakat qilganda avval klient interfeysini yozish dizayningizga yo'l ko'rsatishi mumkin. Kodning APIsini uni qanday chaqirmoqchi bo'lsangiz, shunday tuzilishda yozing; keyin avval funksionallikni implement qilib, so'ng public APIni loyihalash o'rniga, funksionallikni shu tuzilma ichida implement qiling.

12-bobdagi loyihada testga asoslangan dasturlashdan foydalanganimiz kabi, bu yerda kompilyator ko'rsatmalariga asoslangan dasturlashdan (compiler-driven development) foydalanamiz. Biz xohlagan funksiyalarni chaqiradigan kodni yozamiz, keyin kod ishlashi uchun navbatda nimani o'zgartirish kerakligini aniqlash uchun kompilyator xatolariga qaraymiz. Biroq buni qilishdan oldin, biz foydalanmaydigan usulni boshlang'ich nuqta sifatida ko'rib chiqamiz.

### Har bir so'rov uchun thread yaratish

Avval kodimiz har bir ulanish uchun yangi thread yaratganida qanday ko'rinishini ko'rib chiqamiz. Avvalroq aytilganidek, cheksiz sondagi threadlar yaratib yuborish muammosi tufayli bu yakuniy rejamiz emas, lekin bu avval ishlaydigan ko'p threadli server olish uchun boshlang'ich nuqta. Keyin yaxshilanish sifatida thread poolni qo'shamiz va ikki yechimni taqqoslash osonroq bo'ladi.

21-11-listingda `for` siklida har bir streamni qayta ishlash uchun yangi thread yaratish maqsadida `main` ga kiritiladigan o'zgartirishlar ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        thread::spawn(|| {
            handle_connection(stream);
        });
    }
}
```

*21-11-listing: Har bir stream uchun yangi thread yaratish*

16-bobda o'rganganingizdek, `thread::spawn` yangi thread yaratadi va keyin closuredagi kodni yangi threadda ishga tushiradi. Bu kodni ishga tushirib, brauzeringizda */sleep* ni, keyin yana ikkita brauzer yorlig'ida */* ni ochsangiz, */* ga so'rovlar */sleep* tugashini kutishi shart emasligini ko'rasiz. Biroq, aytganimizdek, bu oxir-oqibat tizimni haddan tashqari yuklab qo'yadi, chunki yangi threadlarni hech qanday cheklovsiz yaratayotgan bo'lasiz.

17-bobdan eslayotgan bo'lsangiz kerak, aynan bunday vaziyatda async va await o'zini ko'rsatadi! Thread poolni yaratayotganimizda buni yodda tuting va async bilan nimalar boshqacha yoki bir xil bo'lishi haqida o'ylab ko'ring.

<a id="creating-a-finite-number-of-threads"></a>

### Cheklangan sonda thread yaratish

Thread poolimiz o'xshash, tanish usulda ishlashini xohlaymiz, shunda threadlardan thread poolga o'tish APImizdan foydalanadigan kodda katta o'zgarishlarni talab qilmaydi. 21-12-listingda `thread::spawn` o'rniga foydalanmoqchi bo'lgan `ThreadPool` structimizning faraziy interfeysi ko'rsatilgan.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        pool.execute(|| {
            handle_connection(stream);
        });
    }
}
```

*21-12-listing: Bizning ideal `ThreadPool` interfeysimiz*

Threadlar sonini sozlash mumkin bo'lgan, bu holda to'rtta threadli yangi thread pool yaratish uchun `ThreadPool::new` dan foydalanamiz. Keyin `for` siklidagi `pool.execute` ning interfeysi `thread::spawn` nikiga o'xshaydi: u pool har bir stream uchun ishga tushirishi kerak bo'lgan closureni oladi. `pool.execute` ni closureni olib, uni ishga tushirish uchun pooldagi threadga beradigan qilib implement qilishimiz kerak. Bu kod hali kompilyatsiya bo'lmaydi, lekin uni qanday tuzatish bo'yicha kompilyator bizga yo'l ko'rsatishi uchun harakat qilib ko'ramiz.

### `ThreadPool` ni kompilyator ko'rsatmalari asosida yaratish

*src/main.rs* ga 21-12-listingdagi o'zgartirishlarni kiriting va keyin ishimizni `cargo check` dan keladigan kompilyator xatolari asosida davom ettiramiz. Mana birinchi oladigan xatomiz:

```console
$ cargo check
    Checking hello v0.1.0 (file:///projects/hello)
error[E0433]: cannot find type `ThreadPool` in this scope
  --> src/main.rs:11:16
   |
11 |     let pool = ThreadPool::new(4);
   |                ^^^^^^^^^^ use of undeclared type `ThreadPool`

For more information about this error, try `rustc --explain E0433`.
error: could not compile `hello` (bin "hello") due to 1 previous error
```

Ajoyib! Bu xato bizga `ThreadPool` turi yoki moduli kerakligini aytyapti, shuning uchun endi uni yaratamiz. `ThreadPool` implementatsiyamiz veb-serverimiz bajarayotgan ishning turiga bog'liq bo'lmaydi. Shuning uchun `ThreadPool` implementatsiyamizni saqlash uchun `hello` crateini binary cratedan kutubxona crateiga o'zgartiramiz. Kutubxona crateiga o'tganimizdan keyin alohida thread pool kutubxonasidan faqat veb-so'rovlarga xizmat ko'rsatish uchun emas, thread pool bilan bajarmoqchi bo'lgan istalgan ishimiz uchun foydalanishimiz ham mumkin.

Ichida mana bu kod bor *src/lib.rs* faylini yarating, bu hozircha bizda bo'lishi mumkin bo'lgan `ThreadPool` structining eng sodda ta'rifi:

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct ThreadPool;
```

Keyin *src/main.rs* ning boshiga mana bu kodni qo'shib, kutubxona crateidan `ThreadPool` ni scopega olib kirish uchun *main.rs* faylini tahrirlang:

**Fayl nomi: src/main.rs**

```rust,ignore
use hello::ThreadPool;
```

Bu kod hali ham ishlamaydi, lekin hal qilishimiz kerak bo'lgan keyingi xatoni olish uchun uni yana tekshiramiz:

```console
$ cargo check
    Checking hello v0.1.0 (file:///projects/hello)
error[E0599]: no associated function or constant named `new` found for struct `ThreadPool` in the current scope
  --> src/main.rs:12:28
   |
12 |     let pool = ThreadPool::new(4);
   |                            ^^^ associated function or constant not found in `ThreadPool`

For more information about this error, try `rustc --explain E0599`.
error: could not compile `hello` (bin "hello") due to 1 previous error
```

Bu xato keyin `ThreadPool` uchun `new` nomli bog'langan funksiya yaratishimiz kerakligini bildiradi. `new` ning argument sifatida `4` ni qabul qila oladigan bitta parametri bo'lishi va u `ThreadPool` instanceini qaytarishi kerakligini ham bilamiz. Shu xususiyatlarga ega bo'lgan eng sodda `new` funksiyasini implement qilamiz:

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct ThreadPool;

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        ThreadPool
    }
}
```

`size` parametrining turi sifatida `usize` ni tanladik, chunki threadlarning manfiy soni hech qanday ma'noga ega emasligini bilamiz. Bu `4` dan threadlar to'plamidagi elementlar soni sifatida foydalanishimizni ham bilamiz, `usize` turi esa aynan shuning uchun mo'ljallangan, bu 3-bobning [“Butun son turlari”][integer-types] bo'limida muhokama qilingan.

Kodni yana tekshiramiz:

```console
$ cargo check
    Checking hello v0.1.0 (file:///projects/hello)
error[E0599]: no method named `execute` found for struct `ThreadPool` in the current scope
  --> src/main.rs:17:14
   |
17 |         pool.execute(|| {
   |         -----^^^^^^^ method not found in `ThreadPool`

For more information about this error, try `rustc --explain E0599`.
error: could not compile `hello` (bin "hello") due to 1 previous error
```

Endi xato `ThreadPool` da `execute` metodi bo'lmagani uchun yuz beradi. [“Cheklangan sonda thread yaratish”](#creating-a-finite-number-of-threads) bo'limidan eslang, thread poolimizning interfeysi `thread::spawn` ga o'xshash bo'lishi kerak deb qaror qilgan edik. Bundan tashqari, `execute` funksiyasini unga berilgan closureni olib, ishga tushirish uchun pooldagi bo'sh threadga beradigan qilib implement qilamiz.

`ThreadPool` da `execute` metodini parametr sifatida closure oladigan qilib aniqlaymiz. 13-bobning [“Ushlangan qiymatlarni closuredan tashqariga ko'chirish”][moving-out-of-closures] bo'limidan eslang, closurelarni uch xil trait bilan parametr sifatida qabul qila olamiz: `Fn`, `FnMut` va `FnOnce`. Bu yerda qaysi turdagi closuredan foydalanishni hal qilishimiz kerak. Oxirida standart kutubxonadagi `thread::spawn` implementatsiyasiga o'xshash narsa qilishimizni bilamiz, shuning uchun `thread::spawn` signaturasi o'z parametriga qanday boundlar qo'yishiga qarashimiz mumkin. Hujjatlar bizga mana buni ko'rsatadi:

```rust,ignore
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
    where
        F: FnOnce() -> T,
        F: Send + 'static,
        T: Send + 'static,
```

Bu yerda bizni `F` tur parametri qiziqtiradi; `T` tur parametri qaytariladigan qiymat bilan bog'liq va u bizni qiziqtirmaydi. `spawn` dagi `F` ning trait boundi `FnOnce` ekanini ko'ramiz. Ehtimol, bizga ham shu kerak, chunki oxir-oqibat `execute` da oladigan argumentimizni `spawn` ga beramiz. Bizga aynan `FnOnce` traiti kerakligiga yana bir dalil bor: so'rovni bajaradigan thread shu so'rovning closureini faqat bir marta bajaradi, bu esa `FnOnce` dagi `Once` (bir marta) so'ziga mos keladi.

`F` tur parametrida `Send` trait boundi va `'static` lifetime boundi ham bor, ular bizning vaziyatimizda foydali: closureni bir threaddan boshqasiga o'tkazish uchun `Send` kerak, thread ishini qancha vaqtda tugatishini bilmaganimiz uchun esa `'static` kerak. `ThreadPool` da shu boundlarga ega `F` turidagi generic parametr oladigan `execute` metodini yaratamiz:

**Fayl nomi: src/lib.rs**

```rust,ignore
impl ThreadPool {
    // --snip--
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
    }
}
```

`FnOnce` dan keyin baribir `()` dan foydalanamiz, chunki bu `FnOnce` hech qanday parametr olmaydigan va `()` unit turini qaytaradigan closureni ifodalaydi. Funksiya ta'riflaridagi kabi, signaturada qaytarish turini tushirib qoldirish mumkin, lekin parametrlarimiz bo'lmasa ham, qavslar baribir kerak.

Bu ham `execute` metodining eng sodda implementatsiyasi: u hech narsa qilmaydi, lekin biz faqat kodimizni kompilyatsiya bo'ladigan qilishga harakat qilyapmiz. Uni yana tekshiramiz:

```console
$ cargo check
    Checking hello v0.1.0 (file:///projects/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.24s
```

Kompilyatsiya bo'ldi! Lekin e'tibor bering, `cargo run` ni ishga tushirib, brauzerda so'rov yuborsangiz, brauzerda bob boshida ko'rgan xatolarni ko'rasiz. Kutubxonamiz `execute` ga berilgan closureni hali chaqirmayapti!

> Eslatma: Haskell va Rust kabi kompilyatori qattiqqo'l tillar haqida “Kod kompilyatsiya bo'lsa, u ishlaydi” degan gapni eshitishingiz mumkin. Lekin bu gap har doim ham to'g'ri emas. Loyihamiz kompilyatsiya bo'ladi, lekin u mutlaqo hech narsa qilmaydi! Haqiqiy, to'liq loyiha yaratayotgan bo'lganimizda, kod kompilyatsiya bo'lishini *va* biz xohlagan xatti-harakatga ega ekanini tekshirish uchun unit testlar yozishni boshlashning ayni vaqti shu bo'lardi.

O'ylab ko'ring: closure o'rniga future bajarmoqchi bo'lganimizda, bu yerda nima boshqacha bo'lardi?

### `new` da threadlar sonini tekshirish

`new` va `execute` ning parametrlari bilan hali hech narsa qilmayapmiz. Bu funksiyalarning tanalarini o'zimiz xohlagan xatti-harakat bilan implement qilamiz. Avval `new` haqida o'ylab ko'ramiz. Avvalroq `size` parametri uchun ishorasiz turni tanladik, chunki manfiy sondagi threadlari bor poolning ma'nosi yo'q. Biroq nolta threadi bor poolning ham ma'nosi yo'q, lekin nol mutlaqo yaroqli `usize`. `ThreadPool` instanceini qaytarishdan oldin `size` noldan katta ekanini tekshiradigan kod qo'shamiz va 21-13-listingda ko'rsatilganidek, dastur nol olsa, `assert!` makrosi yordamida panic qiladigan qilamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
impl ThreadPool {
    /// Yangi ThreadPool yaratadi.
    ///
    /// size pooldagi threadlar soni.
    ///
    /// # Panics
    ///
    /// size nol bo'lsa, `new` funksiyasi panic qiladi.
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        ThreadPool
    }

    // --snip--
}
```

*21-13-listing: `size` nol bo'lsa, panic qiladigan qilib `ThreadPool::new` ni implement qilish*

Hujjat izohlari bilan `ThreadPool` imizga biroz hujjat ham qo'shdik. E'tibor bering, 14-bobda muhokama qilinganidek, funksiyamiz panic qilishi mumkin bo'lgan vaziyatlarni ko'rsatadigan bo'lim qo'shib, hujjatlashtirishning yaxshi odatlariga amal qildik. `cargo doc --open` ni ishga tushirib, `ThreadPool` structini bosing va `new` uchun hosil qilingan hujjatlar qanday ko'rinishini ko'ring!

Bu yerda qilganimizdek `assert!` makrosini qo'shish o'rniga, `new` ni `build` ga o'zgartirib, 12-9-listingdagi I/O loyihasida `Config::build` bilan qilganimiz kabi `Result` qaytarishimiz mumkin edi. Lekin bu holda hech qanday threadsiz thread pool yaratishga urinish tuzatib bo'lmaydigan xato bo'lishi kerak deb qaror qildik. Kuchingizni sinab ko'rmoqchi bo'lsangiz, `new` funksiyasi bilan taqqoslash uchun mana bu signaturali `build` nomli funksiyani yozib ko'ring:

```rust,ignore
pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError> {
```

### Threadlarni saqlash uchun joy yaratish

Poolda saqlanadigan threadlar soni yaroqli ekanini bilishning yo'li borligi uchun, endi shu threadlarni yaratib, structni qaytarishdan oldin ularni `ThreadPool` structida saqlay olamiz. Lekin threadni qanday “saqlaymiz”? `thread::spawn` signaturasiga yana bir marta qaraymiz:

```rust,ignore
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
    where
        F: FnOnce() -> T,
        F: Send + 'static,
        T: Send + 'static,
```

`spawn` funksiyasi `JoinHandle<T>` qaytaradi, bu yerda `T` closure qaytaradigan tur. Biz ham `JoinHandle` dan foydalanib, nima bo'lishini ko'ramiz. Bizning holatda thread poolga berayotgan closurelarimiz ulanishni qayta ishlaydi va hech narsa qaytarmaydi, shuning uchun `T` unit turi `()` bo'ladi.

21-14-listingdagi kod kompilyatsiya bo'ladi, lekin u hali hech qanday thread yaratmaydi. `ThreadPool` ta'rifini `thread::JoinHandle<()>` instancelari vectorini saqlaydigan qilib o'zgartirdik, vectorni `size` sig'imi bilan initsializatsiya qildik, threadlarni yaratish uchun biror kodni ishga tushiradigan `for` siklini tayyorladik va ularni o'z ichiga olgan `ThreadPool` instanceini qaytardik.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/not-desired-behavior.svg" width="50" alt="Ferris"> *Bu kod kutilgan natijani bermaydi.*

```rust,ignore
use std::thread;

pub struct ThreadPool {
    threads: Vec<thread::JoinHandle<()>>,
}

impl ThreadPool {
    // --snip--
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let mut threads = Vec::with_capacity(size);

        for _ in 0..size {
            // bir nechta thread yaratib, ularni vectorga saqlaymiz
        }

        ThreadPool { threads }
    }
    // --snip--
}
```

*21-14-listing: `ThreadPool` threadlarni saqlashi uchun vector yaratish*

Kutubxona crateida `std::thread` ni scopega olib kirdik, chunki `ThreadPool` dagi vector elementlarining turi sifatida `thread::JoinHandle` dan foydalanyapmiz.

Yaroqli o'lcham olingach, `ThreadPool` imiz `size` ta elementni saqlay oladigan yangi vector yaratadi. `with_capacity` funksiyasi `Vec::new` bilan bir xil vazifani bajaradi, lekin bitta muhim farqi bor: u vectorda joyni oldindan ajratadi. Vectorda `size` ta element saqlashimiz kerakligini bilganimiz uchun, joyni boshidayoq ajratish elementlar qo'shilgan sari o'z o'lchamini o'zgartiradigan `Vec::new` dan foydalanishdan biroz samaraliroq.

`cargo check` ni yana ishga tushirsangiz, u muvaffaqiyatli tugashi kerak.

### Kodni `ThreadPool` dan threadga yuborish

21-14-listingdagi `for` siklida threadlar yaratish haqida izoh qoldirgan edik. Bu yerda threadlarni aslida qanday yaratishni ko'rib chiqamiz. Standart kutubxona threadlar yaratish usuli sifatida `thread::spawn` ni taqdim etadi va `thread::spawn` thread yaratilgan zahoti ishga tushirishi kerak bo'lgan kodni olishni kutadi. Biroq bizning holatda threadlarni yaratib, ular keyinroq yuboradigan kodimizni *kutib turishini* xohlaymiz. Standart kutubxonadagi threadlar implementatsiyasida buni qilishning hech qanday usuli yo'q; uni qo'lda implement qilishimiz kerak.

Bu xatti-harakatni `ThreadPool` va threadlar orasiga shu yangi xatti-harakatni boshqaradigan yangi ma'lumot tuzilmasini kiritib implement qilamiz. Bu ma'lumot tuzilmasini *Worker* (ishchi) deb ataymiz, bu pool implementatsiyalarida keng tarqalgan atama. `Worker` ishga tushirilishi kerak bo'lgan kodni oladi va uni o'z threadida ishga tushiradi.

Restoran oshxonasida ishlaydigan odamlarni tasavvur qiling: ishchilar mijozlardan buyurtma kelguncha kutadi, keyin esa shu buyurtmalarni olib, bajarishga mas'ul bo'ladi.

Thread poolda `JoinHandle<()>` instancelari vectorini saqlash o'rniga, `Worker` structining instancelarini saqlaymiz. Har bir `Worker` bitta `JoinHandle<()>` instanceini saqlaydi. Keyin `Worker` da ishga tushiriladigan kod bor closureni olib, uni bajarish uchun allaqachon ishlayotgan threadga yuboradigan metodni implement qilamiz. Log yozish yoki debug qilish paytida pooldagi har xil `Worker` instancelarini farqlay olishimiz uchun har bir `Worker` ga `id` ham beramiz.

`ThreadPool` yaratganimizda sodir bo'ladigan yangi jarayon mana bunday. `Worker` ni shu tarzda sozlab bo'lgach, closureni threadga yuboradigan kodni implement qilamiz:

1. `id` va `JoinHandle<()>` saqlaydigan `Worker` structini aniqlang.
2. `ThreadPool` ni `Worker` instancelari vectorini saqlaydigan qilib o'zgartiring.
3. `id` raqamini oladigan va shu `id` ni hamda bo'sh closure bilan yaratilgan threadni saqlaydigan `Worker` instanceini qaytaradigan `Worker::new` funksiyasini aniqlang.
4. `ThreadPool::new` da `id` hosil qilish uchun `for` siklining hisoblagichidan foydalaning, shu `id` bilan yangi `Worker` yarating va `Worker` ni vectorga saqlang.

O'zingizni sinab ko'rmoqchi bo'lsangiz, 21-15-listingdagi kodga qarashdan oldin bu o'zgartirishlarni mustaqil implement qilib ko'ring.

Tayyormisiz? Mana 21-15-listing, unda yuqoridagi o'zgartirishlarni kiritishning bir usuli ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::thread;

pub struct ThreadPool {
    workers: Vec<Worker>,
}

impl ThreadPool {
    // --snip--
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id));
        }

        ThreadPool { workers }
    }
    // --snip--
}

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    fn new(id: usize) -> Worker {
        let thread = thread::spawn(|| {});

        Worker { id, thread }
    }
}
```

*21-15-listing: `ThreadPool` ni threadlarni to'g'ridan-to'g'ri saqlash o'rniga `Worker` instancelarini saqlaydigan qilib o'zgartirish*

`ThreadPool` dagi maydon nomini `threads` dan `workers` ga o'zgartirdik, chunki endi u `JoinHandle<()>` instancelari o'rniga `Worker` instancelarini saqlaydi. `for` siklidagi hisoblagichdan `Worker::new` ga argument sifatida foydalanamiz va har bir yangi `Worker` ni `workers` nomli vectorga saqlaymiz.

Tashqi kod (masalan, *src/main.rs* dagi serverimiz) `ThreadPool` ichida `Worker` structidan foydalanishga oid implementatsiya tafsilotlarini bilishi shart emas, shuning uchun `Worker` structini va uning `new` funksiyasini private qilamiz. `Worker::new` funksiyasi biz bergan `id` dan foydalanadi va bo'sh closure bilan yangi thread yaratib olingan `JoinHandle<()>` instanceini saqlaydi.

> Eslatma: tizim resurslari yetarli bo'lmagani uchun operatsion tizim thread yarata olmasa, `thread::spawn` panic qiladi. Ba'zi threadlarni yaratish muvaffaqiyatli bo'lishi mumkin bo'lsa ham, bu butun serverimizning panic qilishiga sabab bo'ladi. Soddalik uchun bunday xatti-harakat yetarli, lekin production thread pool implementatsiyasida ehtimol buning o'rniga [`std::thread::Builder`][builder] va uning `Result` qaytaradigan [`spawn`][builder-spawn] metodidan foydalangan bo'lardingiz.

Bu kod kompilyatsiya bo'ladi va `ThreadPool::new` ga argument sifatida ko'rsatgan sondagi `Worker` instancelarini saqlaydi. Lekin `execute` da oladigan closureimizni *hali ham* qayta ishlamayapmiz. Buni qanday qilishni ko'rib chiqamiz.

### So'rovlarni threadlarga kanallar orqali yuborish

Keyingi hal qiladigan muammomiz shuki, `thread::spawn` ga berilgan closurelar mutlaqo hech narsa qilmaydi. Hozir bajarmoqchi bo'lgan closureimizni `execute` metodida olamiz. Lekin `ThreadPool` yaratish paytida har bir `Worker` ni yaratganimizda `thread::spawn` ga ishga tushiriladigan closure berishimiz kerak.

Hozirgina yaratgan `Worker` structlarimiz ishga tushiriladigan kodni `ThreadPool` da saqlanadigan navbatdan olishini va shu kodni ishga tushirish uchun o'z threadiga yuborishini xohlaymiz.

16-bobda o'rgangan kanallarimiz, ya'ni ikki thread orasida muloqot qilishning sodda usuli, bu foydalanish holati uchun juda mos bo'lardi. Ishlar navbati vazifasini bajarishi uchun kanaldan foydalanamiz va `execute` ishni `ThreadPool` dan `Worker` instancelariga yuboradi, ular esa ishni o'z threadiga yuboradi. Reja mana bunday:

1. `ThreadPool` kanal yaratadi va uzatuvchini (sender) o'zida saqlaydi.
2. Har bir `Worker` qabul qiluvchini (receiver) o'zida saqlaydi.
3. Kanal orqali yubormoqchi bo'lgan closurelarni saqlaydigan yangi `Job` structini yaratamiz.
4. `execute` metodi bajarmoqchi bo'lgan ishni uzatuvchi orqali yuboradi.
5. `Worker` o'z threadida sikl ichida qabul qiluvchisidan ishlarni oladi va olgan har bir ishining closureini bajaradi.

Avval 21-16-listingda ko'rsatilganidek, `ThreadPool::new` da kanal yaratib, uzatuvchini `ThreadPool` instanceida saqlashdan boshlaymiz. `Job` structi hozircha hech narsa saqlamaydi, lekin u kanal orqali yuboradigan elementlarimizning turi bo'ladi.

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::{sync::mpsc, thread};

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

struct Job;

impl ThreadPool {
    // --snip--
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id));
        }

        ThreadPool { workers, sender }
    }
    // --snip--
}
```

*21-16-listing: `ThreadPool` ni `Job` instancelarini uzatadigan kanalning uzatuvchisini saqlaydigan qilib o'zgartirish*

`ThreadPool::new` da yangi kanalimizni yaratamiz va uzatuvchini poolda saqlaymiz. Bu muvaffaqiyatli kompilyatsiya bo'ladi.

Thread pool kanalni yaratganda har bir `Worker` ga kanalning qabul qiluvchisini berib ko'ramiz. Qabul qiluvchidan `Worker` instancelari yaratadigan threadda foydalanmoqchi ekanimizni bilamiz, shuning uchun closureda `receiver` parametriga ishora qilamiz. 21-17-listingdagi kod hali to'liq kompilyatsiya bo'lmaydi.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
impl ThreadPool {
    // --snip--
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, receiver));
        }

        ThreadPool { workers, sender }
    }
    // --snip--
}

// --snip--

impl Worker {
    fn new(id: usize, receiver: mpsc::Receiver<Job>) -> Worker {
        let thread = thread::spawn(|| {
            receiver;
        });

        Worker { id, thread }
    }
}
```

*21-17-listing: Qabul qiluvchini har bir `Worker` ga berish*

Kichik va tushunarli o'zgartirishlar kiritdik: qabul qiluvchini `Worker::new` ga beramiz va keyin undan closure ichida foydalanamiz.

Bu kodni tekshirishga harakat qilsak, mana bu xatoni olamiz:

```console
$ cargo check
    Checking hello v0.1.0 (file:///projects/hello)
error[E0382]: use of moved value: `receiver`
  --> src/lib.rs:26:42
   |
21 |         let (sender, receiver) = mpsc::channel();
   |                      -------- move occurs because `receiver` has type `std::sync::mpsc::Receiver<Job>`, which does not implement the `Copy` trait
...
25 |         for id in 0..size {
   |         ----------------- inside of this loop
26 |             workers.push(Worker::new(id, receiver));
   |                                          ^^^^^^^^ value moved here, in previous iteration of loop
   |
note: consider changing this parameter type in method `new` to borrow instead if owning the value isn't necessary
  --> src/lib.rs:47:33
   |
47 |     fn new(id: usize, receiver: mpsc::Receiver<Job>) -> Worker {
   |        --- in this method       ^^^^^^^^^^^^^^^^^^^ this parameter takes ownership of the value

For more information about this error, try `rustc --explain E0382`.
error: could not compile `hello` (lib) due to 1 previous error
```

Kod `receiver` ni bir nechta `Worker` instanceiga berishga harakat qilyapti. 16-bobdan eslaganingizdek, bu ishlamaydi: Rust taqdim etadigan kanal implementatsiyasida *yuboruvchi* ko'p, *iste'molchi* esa bitta bo'ladi. Demak, bu kodni tuzatish uchun kanalning iste'mol qiluvchi tomonini shunchaki klonlay olmaymiz. Xabarni bir nechta iste'molchiga bir necha marta yuborishni ham xohlamaymiz; bizga bir nechta `Worker` instancei bor bitta xabarlar ro'yxati kerak, unda har bir xabar bir marta qayta ishlanadi.

Bundan tashqari, kanal navbatidan ishni olish `receiver` ni o'zgartirishni talab qiladi, shuning uchun threadlarga `receiver` ni birga ishlatish va o'zgartirishning xavfsiz usuli kerak; aks holda race conditionlar yuzaga kelishi mumkin (16-bobda ko'rib chiqilganidek).

16-bobda muhokama qilingan threadlar uchun xavfsiz smart pointerlarni eslang: ownershipni bir nechta thread orasida bo'lishish va threadlarga qiymatni o'zgartirish imkonini berish uchun `Arc<Mutex<T>>` dan foydalanishimiz kerak. `Arc` turi bir nechta `Worker` instanceiga qabul qiluvchining egasi bo'lish imkonini beradi, `Mutex` esa bir vaqtda qabul qiluvchidan faqat bitta `Worker` ish olishini ta'minlaydi. 21-18-listingda kiritishimiz kerak bo'lgan o'zgartirishlar ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};
// --snip--

impl ThreadPool {
    // --snip--
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();

        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool { workers, sender }
    }

    // --snip--
}

// --snip--

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        // --snip--
    }
}
```

*21-18-listing: `Arc` va `Mutex` yordamida qabul qiluvchini `Worker` instancelari orasida birga ishlatish*

`ThreadPool::new` da qabul qiluvchini `Arc` va `Mutex` ichiga joylaymiz. Har bir yangi `Worker` uchun referencelar sonini oshirish maqsadida `Arc` ni klonlaymiz, shunda `Worker` instancelari qabul qiluvchining ownershipini birga bo'lisha oladi.

Shu o'zgartirishlar bilan kod kompilyatsiya bo'ladi! Maqsadga yaqinlashyapmiz!

### `execute` metodini yozish

Nihoyat, `ThreadPool` da `execute` metodini implement qilamiz. `Job` ni ham structdan `execute` oladigan closure turini saqlaydigan trait objectning tur taxallusiga o'zgartiramiz. 20-bobning [“Tur sinonimlari va tur taxalluslari (type aliases)”][type-aliases] bo'limida muhokama qilinganidek, tur taxalluslari foydalanish oson bo'lishi uchun uzun turlarni qisqartirish imkonini beradi. 21-19-listingga qarang.

**Fayl nomi: src/lib.rs**

```rust,ignore
// --snip--

type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    // --snip--

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        self.sender.send(job).unwrap();
    }
}

// --snip--
```

*21-19-listing: Har bir closureni saqlaydigan `Box` uchun `Job` tur taxallusini yaratish va keyin ishni kanal orqali yuborish*

`execute` da olgan closureimizdan foydalanib yangi `Job` instanceini yaratgach, shu ishni kanalning uzatuvchi tomoni orqali yuboramiz. Yuborish muvaffaqiyatsiz bo'lgan holat uchun `send` da `unwrap` ni chaqiryapmiz. Bu, masalan, hamma threadlarimizning ishini to'xtatsak, ya'ni qabul qiluvchi tomon yangi xabarlarni qabul qilishni to'xtatgan bo'lsa, yuz berishi mumkin. Hozircha threadlarimizning ishini to'xtata olmaymiz: pool mavjud ekan, threadlarimiz ishlashda davom etadi. `unwrap` dan foydalanishimizning sababi shuki, muvaffaqiyatsizlik holati yuz bermasligini bilamiz, lekin kompilyator buni bilmaydi.

Lekin hali to'liq tugatmadik! `Worker` da `thread::spawn` ga berilayotgan closureimiz hali ham kanalning qabul qiluvchi tomoniga faqat *reference saqlaydi*. Buning o'rniga closure cheksiz aylanib, kanalning qabul qiluvchi tomonidan ish so'rashi va ish olganda uni bajarishi kerak. `Worker::new` ga 21-20-listingda ko'rsatilgan o'zgartirishni kiritamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
// --snip--

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                let job = receiver.lock().unwrap().recv().unwrap();

                println!("Worker {id} got a job; executing.");

                job();
            }
        });

        Worker { id, thread }
    }
}
```

*21-20-listing: `Worker` instanceining threadida ishlarni qabul qilish va bajarish*

Bu yerda avval mutexni olish uchun `receiver` da `lock` ni chaqiramiz, keyin har qanday xatoda panic qilish uchun `unwrap` ni chaqiramiz. Mutex *zaharlangan* (poisoned) holatda bo'lsa, qulfni olish muvaffaqiyatsiz bo'lishi mumkin, bu boshqa biror thread qulfni bo'shatmasdan, uni ushlab turgan holda panic qilsa yuz beradi. Bunday vaziyatda bu thread panic qilishi uchun `unwrap` ni chaqirish to'g'ri harakat. Xohlasangiz, bu `unwrap` ni siz uchun ma'noli xato xabari bor `expect` ga o'zgartirishingiz mumkin.

Mutex qulfini olsak, kanaldan `Job` olish uchun `recv` ni chaqiramiz. Oxirgi `unwrap` bu yerda ham xatolarda panic qiladi. Uzatuvchini ushlab turgan thread to'xtagan bo'lsa, xato yuz berishi mumkin, bu qabul qiluvchi to'xtasa, `send` metodi `Err` qaytarishiga o'xshaydi.

`recv` chaqiruvi bloklaydi, shuning uchun hali ish bo'lmasa, joriy thread ish paydo bo'lguncha kutadi. `Mutex<T>` bir vaqtda faqat bitta `Worker` threadi ish so'rashga harakat qilishini ta'minlaydi.

Thread poolimiz endi ishlaydigan holatda! `cargo run` ni ishga tushiring va bir nechta so'rov yuboring:

```console
$ cargo run
   Compiling hello v0.1.0 (file:///projects/hello)
warning: field `workers` is never read
 --> src/lib.rs:7:5
  |
6 | pub struct ThreadPool {
  |            ---------- field in this struct
7 |     workers: Vec<Worker>,
  |     ^^^^^^^
  |
  = note: `#[warn(dead_code)]` on by default

warning: fields `id` and `thread` are never read
  --> src/lib.rs:48:5
   |
47 | struct Worker {
   |        ------ fields in this struct
48 |     id: usize,
   |     ^^
49 |     thread: thread::JoinHandle<()>,
   |     ^^^^^^

warning: `hello` (lib) generated 2 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.91s
     Running `target/debug/hello`
Worker 0 got a job; executing.
Worker 2 got a job; executing.
Worker 1 got a job; executing.
Worker 3 got a job; executing.
Worker 0 got a job; executing.
Worker 2 got a job; executing.
Worker 1 got a job; executing.
Worker 3 got a job; executing.
Worker 0 got a job; executing.
Worker 2 got a job; executing.
```

Muvaffaqiyat! Endi bizda ulanishlarni asinxron bajaradigan thread pool bor. Hech qachon to'rttadan ko'p thread yaratilmaydi, shuning uchun serverga ko'p so'rov kelsa ham, tizimimiz haddan tashqari yuklanib qolmaydi. */sleep* ga so'rov yuborsak, server boshqa so'rovlarni boshqa threadga bajartirib, ularga xizmat ko'rsata oladi.

> Eslatma: */sleep* ni bir vaqtda bir nechta brauzer oynasida ochsangiz, ular besh soniyalik oraliq bilan bittalab ochilishi mumkin. Ba'zi veb-brauzerlar keshlash sababli bir xil so'rovning bir nechta nusxasini ketma-ket bajaradi. Bu cheklovga veb-serverimiz sabab emas.

Shu yerda to'xtab, bajariladigan ish uchun closure o'rniga futurelardan foydalanganimizda 21-18, 21-19 va 21-20-listinglardagi kod qanday farq qilishini o'ylab ko'rishning ayni vaqti. Qaysi turlar o'zgarardi? Metodlarning signaturalari qanday farq qilardi, umuman farq qilarmidi? Kodning qaysi qismlari o'zgarmay qolardi?

17-bob va 19-bobda `while let` sikli haqida o'rgangach, nega `Worker` threadi kodini 21-21-listingda ko'rsatilganidek yozmaganimizga hayron bo'lishingiz mumkin.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/not-desired-behavior.svg" width="50" alt="Ferris"> *Bu kod kutilgan natijani bermaydi.*

```rust,ignore
// --snip--

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            while let Ok(job) = receiver.lock().unwrap().recv() {
                println!("Worker {id} got a job; executing.");

                job();
            }
        });

        Worker { id, thread }
    }
}
```

*21-21-listing: `Worker::new` ning `while let` dan foydalanadigan muqobil implementatsiyasi*

Bu kod kompilyatsiya bo'ladi va ishlaydi, lekin threadlarning biz xohlagan xatti-harakatini bermaydi: sekin so'rov baribir boshqa so'rovlarni kutishga majbur qiladi. Sababi biroz nozik: `Mutex` structida public `unlock` metodi yo'q, chunki qulfning ownershipi `lock` metodi qaytaradigan `LockResult<MutexGuard<T>>` ichidagi `MutexGuard<T>` ning lifetimeiga asoslangan. Shunda kompilyatsiya vaqtida borrow checker `Mutex` qo'riqlaydigan resursga qulfni ushlab turmasdan murojaat qilib bo'lmaydi degan qoidani majburiy qila oladi. Biroq `MutexGuard<T>` ning lifetimeiga e'tiborli bo'lmasak, bu implementatsiya qulf mo'ljallanganidan uzoqroq ushlab turilishiga ham olib kelishi mumkin.

21-20-listingdagi `let job = receiver.lock().unwrap().recv().unwrap();` ishlatilgan kod ishlaydi, chunki `let` bilan tenglik belgisining o'ng tomonidagi ifodada ishlatilgan har qanday vaqtinchalik qiymatlar `let` statementi tugashi bilan darhol drop qilinadi. Biroq `while let` (shuningdek, `if let` va `match`) vaqtinchalik qiymatlarni tegishli blok tugaguncha drop qilmaydi. 21-21-listingda qulf `job()` chaqiruvi davomida ushlab turiladi, demak, boshqa `Worker` instancelari ish ola olmaydi.

[type-aliases]: ch20-03-advanced-types.md#type-synonyms-and-type-aliases
[integer-types]: ch03-02-data-types.md#integer-types
[moving-out-of-closures]: ch13-01-closures.md#moving-captured-values-out-of-closures
[builder]: https://doc.rust-lang.org/std/thread/struct.Builder.html
[builder-spawn]: https://doc.rust-lang.org/std/thread/struct.Builder.html#method.spawn

---

[← 21.1. Bitta threadli veb-server yaratish](ch21-01-single-threaded.md) | [Mundarija](README.md) | [21.3. Ohista to'xtatish (graceful shutdown) va tozalash →](ch21-03-graceful-shutdown-and-cleanup.md)
