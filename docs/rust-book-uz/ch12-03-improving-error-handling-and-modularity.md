# 12.3. Modullilik va xatolar bilan ishlashni yaxshilash uchun refaktoring

Dasturimizni yaxshilash uchun uning tuzilmasi va yuz berishi mumkin bo'lgan xatolarni qanday qayta ishlashiga bog'liq to'rtta muammoni tuzatamiz. Birinchidan, `main` funksiyamiz hozir ikkita vazifani bajaradi: argumentlarni parse qiladi va fayllarni o'qiydi. Dasturimiz o'sgani sari `main` funksiyasi bajaradigan alohida vazifalar soni ko'payadi. Funksiya ko'proq vazifa olgani sari uni tushunish, testlash va qismlaridan birini buzmasdan o'zgartirish qiyinlashadi. Eng yaxshisi har bir funksiya bitta vazifa uchun javobgar bo'lishi uchun funksionallikni ajratish.

Bu masala ikkinchi muammoga ham bog'liq: `query` va `file_path` dasturimizning konfiguratsiya o'zgaruvchilari bo'lsa ham, `contents` kabi o'zgaruvchilar dastur mantig'ini bajarish uchun ishlatiladi. `main` qancha uzaysa, shuncha ko'p o'zgaruvchini scopega olib kirishimiz kerak bo'ladi. Scopeda o'zgaruvchilar qancha ko'p bo'lsa, har birining maqsadini kuzatib borish shuncha qiyin bo'ladi. Eng yaxshisi maqsadini aniq ko'rsatish uchun konfiguratsiya o'zgaruvchilarini bitta tuzilmaga guruhlash.

Uchinchi muammo shuki, faylni o'qish muvaffaqiyatsiz tugaganda xato xabarini chiqarish uchun `expect` dan foydalandik, lekin xato xabari faqat `Should have been able to read the file` ni chiqaradi. Faylni o'qish bir necha xil sabab bilan muvaffaqiyatsiz tugashi mumkin: masalan, fayl bo'lmasligi yoki uni ochishga ruxsatimiz bo'lmasligi mumkin. Hozir vaziyat qanday bo'lishidan qat'i nazar, hammasi uchun bir xil xato xabarini chiqaramiz, bu esa foydalanuvchiga hech qanday ma'lumot bermaydi!

To'rtinchidan, xatoni qayta ishlash uchun `expect` dan foydalanamiz va foydalanuvchi dasturimizni yetarlicha argument ko'rsatmasdan ishga tushirsa, Rustdan muammoni aniq tushuntirmaydigan `index out of bounds` xatosini oladi. Xatolarni qayta ishlaydigan hamma kod bitta joyda bo'lsa, eng yaxshi bo'lardi, shunda xatolarni qayta ishlash mantig'ini o'zgartirish kerak bo'lganda, kodni keyin qo'llab-quvvatlaydiganlar faqat bitta joyga qarashi kifoya qiladi. Xatolarni qayta ishlaydigan hamma kod bitta joyda bo'lishi oxirgi foydalanuvchilarimizga tushunarli xabarlar chiqarishimizni ham ta'minlaydi.

Loyihamizni refaktoring qilib, shu to'rtta muammoni hal qilamiz.

<a id="separation-of-concerns-for-binary-projects"></a>

## Binary loyihalarda vazifalarni ajratish

Bir nechta vazifa uchun javobgarlikni `main` funksiyasiga yuklash bilan bog'liq tashkiliy muammo ko'plab binary loyihalarga xos. Shu sababli ko'p Rust dasturchilari `main` funksiyasi kattalasha boshlaganda binary dasturning alohida vazifalarini ajratishni foydali deb biladi. Bu jarayon quyidagi qadamlardan iborat:

- Dasturingizni *main.rs* va *lib.rs* fayllariga ajrating va dastur mantig'ini *lib.rs* ga ko'chiring.
- Buyruqlar qatorini parse qilish mantig'i kichik ekan, u `main` funksiyasida qolishi mumkin.
- Buyruqlar qatorini parse qilish mantig'i murakkablasha boshlaganda, uni `main` funksiyasidan boshqa funksiyalar yoki turlarga ajratib oling.

Bu jarayondan keyin `main` funksiyasida qoladigan vazifalar quyidagilar bilan cheklanishi kerak:

- Buyruqlar qatorini parse qilish mantig'ini argument qiymatlari bilan chaqirish
- Boshqa konfiguratsiyalarni sozlash
- *lib.rs* dagi `run` funksiyasini chaqirish
- `run` xato qaytarsa, xatoni qayta ishlash

Bu usul vazifalarni ajratish haqida: *main.rs* dasturni ishga tushirish bilan, *lib.rs* esa bajarilayotgan vazifaning butun mantig'i bilan shug'ullanadi. `main` funksiyasini to'g'ridan-to'g'ri testlay olmasligingiz sababli, bu tuzilma dasturingizning butun mantig'ini `main` funksiyasidan tashqariga ko'chirib, uni testlash imkonini beradi. `main` funksiyasida qoladigan kod shunchalik kichik bo'ladiki, uning to'g'riligini o'qib chiqib tekshirish mumkin. Shu jarayonga amal qilib, dasturimizni qayta ishlab chiqamiz.

### Argument parserini ajratib olish

Argumentlarni parse qilish funksionalligini `main` chaqiradigan funksiyaga ajratamiz. 12-5-listingda `main` funksiyasining yangi boshlanishi ko'rsatilgan, u *src/main.rs* da aniqlaydigan yangi `parse_config` funksiyamizni chaqiradi.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let args: Vec<String> = env::args().collect();

    let (query, file_path) = parse_config(&args);

    // --snip--
}

fn parse_config(args: &[String]) -> (&str, &str) {
    let query = &args[1];
    let file_path = &args[2];

    (query, file_path)
}
```

*12-5-listing: `parse_config` funksiyasini `main` dan ajratib olish*

Buyruqlar qatori argumentlarini hali ham vectorga yig'amiz, lekin `main` funksiyasi ichida 1-indeksdagi argument qiymatini `query` o'zgaruvchisiga va 2-indeksdagi argument qiymatini `file_path` o'zgaruvchisiga berish o'rniga, butun vectorni `parse_config` funksiyasiga beramiz. Qaysi argument qaysi o'zgaruvchiga tegishli ekanini aniqlaydigan mantiq endi `parse_config` funksiyasida bo'ladi va u qiymatlarni `main` ga qaytaradi. `query` va `file_path` o'zgaruvchilarini hali ham `main` da yaratamiz, lekin buyruqlar qatori argumentlari va o'zgaruvchilar qanday mos kelishini aniqlash endi `main` ning vazifasi emas.

Bu qayta ishlash kichik dasturimiz uchun ortiqchadek tuyulishi mumkin, lekin biz refaktoringni kichik, bosqichma-bosqich qadamlar bilan qilyapmiz. Bu o'zgartirishdan keyin argumentlarni parse qilish hali ham ishlashini tekshirish uchun dasturni yana ishga tushiring. Muammo yuz berganda uning sababini aniqlash oson bo'lishi uchun natijangizni tez-tez tekshirib turish yaxshi.

### Konfiguratsiya qiymatlarini guruhlash

`parse_config` funksiyasini yanada yaxshilash uchun yana bir kichik qadam tashlashimiz mumkin. Hozir tuple qaytaryapmiz, lekin keyin darhol bu tupleni yana alohida qismlarga ajratyapmiz. Bu hali to'g'ri abstraksiyamiz yo'qligining belgisi bo'lishi mumkin.

Yaxshilash imkoni borligini ko'rsatadigan yana bir belgi `parse_config` ning `config` qismi: u biz qaytaradigan ikkita qiymat o'zaro bog'langanini va ikkalasi ham bitta konfiguratsiya qiymatining qismi ekanini anglatadi. Hozir ma'lumot tuzilmasida bu ma'noni ikkita qiymatni tuplega guruhlashdan boshqa hech narsa bilan bildirmayapmiz. Buning o'rniga ikkita qiymatni bitta structga joylaymiz va har bir struct maydoniga ma'noli nom beramiz. Shunda bu kodni kelajakda qo'llab-quvvatlaydiganlar turli qiymatlar bir-biri bilan qanday bog'langanini va ularning maqsadi nima ekanini osonroq tushunadi.

12-6-listingda `parse_config` funksiyasidagi yaxshilanishlar ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let args: Vec<String> = env::args().collect();

    let config = parse_config(&args);

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    let contents = fs::read_to_string(config.file_path)
        .expect("Should have been able to read the file");

    // --snip--
}

struct Config {
    query: String,
    file_path: String,
}

fn parse_config(args: &[String]) -> Config {
    let query = args[1].clone();
    let file_path = args[2].clone();

    Config { query, file_path }
}
```

*12-6-listing: `parse_config` ni `Config` structi instanceini qaytaradigan qilib refaktoring qilish*

`query` va `file_path` nomli maydonlari bor `Config` nomli structni qo'shdik. `parse_config` signaturasi endi u `Config` qiymatini qaytarishini bildiradi. Avval `args` dagi `String` qiymatlariga ishora qiladigan string slicelar qaytargan `parse_config` tanasida endi `Config` ni o'z ma'lumotiga egalik qiladigan `String` qiymatlarini saqlaydigan qilib aniqlaymiz. `main` dagi `args` o'zgaruvchisi argument qiymatlarining egasi va `parse_config` funksiyasiga ularni faqat borrow qilishga ruxsat beradi, ya'ni `Config` `args` dagi qiymatlarning ownershipini olishga urinsa, Rustning borrowing qoidalarini buzgan bo'lardik.

`String` ma'lumotini boshqarishning bir nechta usuli bor. Eng oson, garchi biroz samarasiz bo'lsa ham, yo'l qiymatlarda `clone` metodini chaqirish. Bu `Config` instancei egalik qilishi uchun ma'lumotning to'liq nusxasini yaratadi, buning uchun string ma'lumotiga referenceni saqlashdan ko'ra ko'proq vaqt va xotira ketadi. Biroq ma'lumotni klonlash kodimizni juda sodda ham qiladi, chunki referencelarning lifetimelarini boshqarishimiz shart emas. Bu vaziyatda soddalik uchun ozgina tezlikdan voz kechish arziydigan murosa.

> ## `clone` ishlatishning yaxshi va yomon tomonlari
>
> Ko'p Rustaceanlarda ishlash vaqtidagi xarajati tufayli ownership muammolarini tuzatish uchun `clone` dan foydalanmaslikka moyillik bor. [13-bobda][ch13] bunday vaziyatda samaraliroq metodlardan qanday foydalanishni o'rganasiz. Lekin hozircha ishni davom ettirish uchun bir nechta stringni nusxalasangiz bo'ladi, chunki bu nusxalarni faqat bir marta yaratasiz va fayl yo'lingiz hamda qidiruv stringingiz juda kichik. Birinchi urinishdayoq kodni haddan tashqari optimallashtirishga harakat qilgandan ko'ra, biroz samarasiz bo'lsa ham ishlaydigan dasturga ega bo'lish yaxshiroq. Rustda tajribangiz oshgani sari eng samarali yechimdan boshlash osonlashadi, lekin hozircha `clone` ni chaqirish butunlay maqbul.

`main` ni `parse_config` qaytargan `Config` instanceini `config` nomli o'zgaruvchiga joylaydigan qilib yangiladik va avval alohida `query` va `file_path` o'zgaruvchilaridan foydalangan kodni endi `Config` structining maydonlaridan foydalanadigan qilib yangiladik.

Endi kodimiz `query` va `file_path` o'zaro bog'langanini va ularning maqsadi dastur qanday ishlashini sozlash ekanini aniqroq bildiradi. Bu qiymatlardan foydalanadigan har qanday kod ularni `config` instanceidan, maqsadiga qarab nomlangan maydonlardan topishni biladi.

### `Config` uchun konstruktor yaratish

Shu paytgacha buyruqlar qatori argumentlarini parse qilish uchun javobgar mantiqni `main` dan ajratib olib, `parse_config` funksiyasiga joyladik. Bu bizga `query` va `file_path` qiymatlari o'zaro bog'langanini va kodimizda bu bog'liqlikni ko'rsatish kerakligini ko'rishga yordam berdi. Keyin `query` va `file_path` ning bog'langan maqsadini nomlash va qiymat nomlarini `parse_config` funksiyasidan struct maydonlari nomlari sifatida qaytara olish uchun `Config` structini qo'shdik.

Endi `parse_config` funksiyasining maqsadi `Config` instanceini yaratish bo'lgani uchun, `parse_config` ni oddiy funksiyadan `Config` structi bilan bog'langan `new` nomli funksiyaga o'zgartirishimiz mumkin. Bu o'zgartirish kodni Rust uslubiga moslashtiradi. `String` kabi standart kutubxona turlarining instancelarini `String::new` ni chaqirib yarata olamiz. Xuddi shunga o'xshab, `parse_config` ni `Config` bilan bog'langan `new` funksiyasiga o'zgartirsak, `Config` instancelarini `Config::new` ni chaqirib yarata olamiz. 12-7-listingda qilishimiz kerak bo'lgan o'zgartirishlar ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::new(&args);

    // --snip--
}

// --snip--

impl Config {
    fn new(args: &[String]) -> Config {
        let query = args[1].clone();
        let file_path = args[2].clone();

        Config { query, file_path }
    }
}
```

*12-7-listing: `parse_config` ni `Config::new` ga o'zgartirish*

`main` da `parse_config` ni chaqirgan joyimizni `Config::new` ni chaqiradigan qilib yangiladik. `parse_config` nomini `new` ga o'zgartirdik va uni `new` funksiyasini `Config` bilan bog'laydigan `impl` bloki ichiga ko'chirdik. Ishlashiga ishonch hosil qilish uchun bu kodni yana kompilyatsiya qilib ko'ring.

## Xatolar bilan ishlashni tuzatish

Endi xatolarni qayta ishlashni tuzatamiz. Eslang, vectorda uchtadan kam element bo'lsa, `args` vectoridagi 1-indeks yoki 2-indeksdagi qiymatlarga murojaat qilishga urinish dasturning panic qilishiga olib keladi. Dasturni hech qanday argumentsiz ishga tushirib ko'ring, u quyidagicha ko'rinadi:

```console
$ cargo run
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.0s
     Running `target/debug/minigrep`

thread 'main' (6023615) panicked at src/main.rs:27:21:
index out of bounds: the len is 1 but the index is 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

`index out of bounds: the len is 1 but the index is 1` qatori dasturchilar uchun mo'ljallangan xato xabari. U oxirgi foydalanuvchilarimizga buning o'rniga nima qilish kerakligini tushunishga yordam bermaydi. Hozir buni tuzatamiz.

### Xato xabarini yaxshilash

12-8-listingda `new` funksiyasiga 1-indeks va 2-indeksga murojaat qilishdan oldin slice yetarlicha uzun ekanini tekshiradigan shartni qo'shamiz. Slice yetarlicha uzun bo'lmasa, dastur panic qiladi va yaxshiroq xato xabarini ko'rsatadi.

**Fayl nomi: src/main.rs**

```rust,ignore
    // --snip--
    fn new(args: &[String]) -> Config {
        if args.len() < 3 {
            panic!("not enough arguments");
        }
        // --snip--
```

*12-8-listing: Argumentlar sonini tekshirishni qo'shish*

Bu kod [9-13-listingda yozgan `Guess::new` funksiyamizga][ch9-custom-types] o'xshaydi, unda `value` argumenti yaroqli qiymatlar oralig'idan tashqarida bo'lganda `panic!` ni chaqirgan edik. Bu yerda qiymatlar oralig'ini tekshirish o'rniga `args` uzunligi kamida `3` ekanini tekshiramiz va funksiyaning qolgan qismi shu shart bajarilgan deb ishlay oladi. `args` da uchtadan kam element bo'lsa, bu shart `true` bo'ladi va dasturni darhol tugatish uchun `panic!` makrosini chaqiramiz.

`new` ga shu bir necha qator kodni qo'shib, endi xato qanday ko'rinishini ko'rish uchun dasturni yana hech qanday argumentsiz ishga tushiramiz:

```console
$ cargo run
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.0s
     Running `target/debug/minigrep`

thread 'main' (6023776) panicked at src/main.rs:26:13:
not enough arguments
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Bu natija yaxshiroq: endi tushunarli xato xabarimiz bor. Biroq unda foydalanuvchilarimizga bermoqchi bo'lmagan ortiqcha ma'lumot ham bor. Ehtimol, 9-13-listingda ishlatgan usulimiz bu yerda eng yaxshisi emas: [9-bobda muhokama qilinganidek][ch9-error-guidelines], `panic!` ni chaqirish foydalanishdagi muammodan ko'ra dasturlashdagi muammo uchun mosroq. Buning o'rniga 9-bobda o'rgangan boshqa usulingizdan foydalanamiz: muvaffaqiyat yoki xatoni bildiradigan [`Result` ni qaytaramiz][ch9-result].

### `panic!` chaqirish o'rniga `Result` qaytarish

Buning o'rniga muvaffaqiyatli holatda `Config` instancei bor, xato holatida esa muammoni tasvirlaydigan `Result` qiymatini qaytarishimiz mumkin. Funksiya nomini ham `new` dan `build` ga o'zgartiramiz, chunki ko'p dasturchilar `new` funksiyalari hech qachon muvaffaqiyatsiz tugamasligini kutadi. `Config::build` `main` bilan aloqa qilganda, muammo borligini bildirish uchun `Result` turidan foydalanishimiz mumkin. Keyin `main` ni `Err` variantini foydalanuvchilarimiz uchun qulayroq xatoga aylantiradigan qilib o'zgartira olamiz, unda `panic!` chaqiruvi keltirib chiqaradigan `thread 'main'` va `RUST_BACKTRACE` haqidagi matn bo'lmaydi.

12-9-listingda endi `Config::build` deb ataladigan funksiyaning qaytariladigan qiymatida va `Result` qaytarishi uchun funksiya tanasida qilishimiz kerak bo'lgan o'zgartirishlar ko'rsatilgan. E'tibor bering, `main` ni ham yangilamagunimizcha bu kompilyatsiya bo'lmaydi, buni keyingi listingda qilamiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config { query, file_path })
    }
}
```

*12-9-listing: `Config::build` dan `Result` qaytarish*

`build` funksiyamiz muvaffaqiyatli holatda `Config` instancei bor, xato holatida esa string literal bor `Result` qaytaradi. Xato qiymatlarimiz har doim `'static` lifetimei bor string literallar bo'ladi.

Funksiya tanasida ikkita o'zgartirish qildik: foydalanuvchi yetarlicha argument bermaganda `panic!` ni chaqirish o'rniga endi `Err` qiymatini qaytaramiz va qaytariladigan `Config` qiymatini `Ok` ga o'radik. Bu o'zgartirishlar funksiyani yangi tur signaturasiga moslashtiradi.

`Config::build` dan `Err` qiymatini qaytarish `main` funksiyasiga `build` funksiyasidan qaytarilgan `Result` qiymatini qayta ishlash va xato holatida jarayondan tozaroq chiqish imkonini beradi.

### `Config::build` ni chaqirish va xatolarni qayta ishlash

Xato holatini qayta ishlash va foydalanuvchiga tushunarli xabar chiqarish uchun, 12-10-listingda ko'rsatilganidek, `main` ni `Config::build` qaytaradigan `Result` ni qayta ishlaydigan qilib yangilashimiz kerak. Buyruqlar qatori vositasidan noldan farqli xato kodi bilan chiqish vazifasini ham `panic!` dan olib, qo'lda yozamiz. Noldan farqli chiqish holati dasturimizni chaqirgan jarayonga dastur xato holati bilan tugaganini bildiradigan kelishuv.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    // --snip--
```

*12-10-listing: `Config` ni yaratish muvaffaqiyatsiz tugasa, xato kodi bilan chiqish*

Bu listingda hali batafsil ko'rib chiqmagan metodimizdan foydalandik: standart kutubxona `Result<T, E>` da aniqlagan `unwrap_or_else`. `unwrap_or_else` dan foydalanish `panic!` ishlatmaydigan o'zimizning xatolarni qayta ishlash kodimizni aniqlash imkonini beradi. `Result` `Ok` qiymati bo'lsa, bu metodning xatti-harakati `unwrap` ga o'xshaydi: u `Ok` ichidagi qiymatni qaytaradi. Biroq qiymat `Err` qiymati bo'lsa, bu metod closuredagi kodni chaqiradi, closure biz aniqlaydigan va `unwrap_or_else` ga argument sifatida beradigan anonim funksiya. Closurelarni [13-bobda][ch13] batafsilroq ko'rib chiqamiz. Hozircha shuni bilishingiz kifoya: `unwrap_or_else` `Err` ning ichki qiymatini, bu holda 12-9-listingda qo'shgan `"not enough arguments"` statik stringini, closureimizga vertikal chiziqlar orasidagi `err` argumentida beradi. Closuredagi kod ishlaganda `err` qiymatidan foydalana oladi.

Standart kutubxonadan `process` ni scopega olib kirish uchun yangi `use` qatorini qo'shdik. Xato holatida ishlaydigan closuredagi kod atigi ikki qator: `err` qiymatini chiqaramiz va keyin `process::exit` ni chaqiramiz. `process::exit` funksiyasi dasturni darhol to'xtatadi va chiqish holati kodi sifatida berilgan sonni qaytaradi. Bu 12-8-listingda ishlatgan `panic!` ga asoslangan qayta ishlashga o'xshaydi, lekin endi ortiqcha matnni olmaymiz. Sinab ko'ramiz:

```console
$ cargo run
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.48s
     Running `target/debug/minigrep`
Problem parsing arguments: not enough arguments
```

Ajoyib! Bu natija foydalanuvchilarimiz uchun ancha tushunarli.

## Logikani `main` dan ajratib olish

Konfiguratsiyani parse qilishni refaktoring qilib bo'lganimizdan keyin, dastur mantig'iga o'tamiz. [“Binary loyihalarda vazifalarni ajratish”](#separation-of-concerns-for-binary-projects) bo'limida aytganimizdek, hozir `main` funksiyasida turgan, konfiguratsiyani sozlash yoki xatolarni qayta ishlashga aloqador bo'lmagan butun mantiqni saqlaydigan `run` nomli funksiyani ajratib olamiz. Tugatganimizda, `main` funksiyasi ixcham va ko'zdan kechirib tekshirish oson bo'ladi, qolgan hamma mantiq uchun esa testlar yoza olamiz.

12-11-listingda `run` funksiyasini ajratib olishdan iborat kichik, bosqichma-bosqich yaxshilanish ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    // --snip--

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    run(config);
}

fn run(config: Config) {
    let contents = fs::read_to_string(config.file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}

// --snip--
```

*12-11-listing: Dastur mantig'ining qolgan qismi bor `run` funksiyasini ajratib olish*

Endi `run` funksiyasida faylni o'qishdan boshlab, `main` dan qolgan hamma mantiq bor. `run` funksiyasi argument sifatida `Config` instanceini oladi.

### `run` dan xato qaytarish

Dasturning qolgan mantig'i `run` funksiyasiga ajratilgani bilan, 12-9-listingda `Config::build` bilan qilganimizdek, xatolarni qayta ishlashni yaxshilashimiz mumkin. `expect` ni chaqirib dasturning panic qilishiga yo'l qo'yish o'rniga, biror narsa noto'g'ri ketganda `run` funksiyasi `Result<T, E>` qaytaradi. Bu xatolarni qayta ishlash mantig'ini foydalanuvchiga qulay tarzda `main` ga yanada jamlash imkonini beradi. 12-12-listingda `run` ning signaturasi va tanasida qilishimiz kerak bo'lgan o'zgartirishlar ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::error::Error;

// --snip--

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    println!("With text:\n{contents}");

    Ok(())
}
```

*12-12-listing: `run` funksiyasini `Result` qaytaradigan qilib o'zgartirish*

Bu yerda uchta muhim o'zgartirish qildik. Birinchidan, `run` funksiyasining qaytarish turini `Result<(), Box<dyn Error>>` ga o'zgartirdik. Bu funksiya avval unit turini, ya'ni `()` ni qaytarardi va biz uni `Ok` holatida qaytariladigan qiymat sifatida saqlab qoldik.

Xato turi uchun `Box<dyn Error>` trait objectidan foydalandik (va boshida `use` statementi bilan `std::error::Error` ni scopega olib kirdik). Trait objectlarni [18-bobda][ch18] ko'rib chiqamiz. Hozircha shuni bilib qo'ying: `Box<dyn Error>` funksiya `Error` traitini implement qiladigan turni qaytarishini bildiradi, lekin qaytariladigan qiymatning aynan qanday tur bo'lishini ko'rsatishimiz shart emas. Bu bizga turli xato holatlarida har xil turda bo'lishi mumkin bo'lgan xato qiymatlarini qaytarish erkinligini beradi. `dyn` kalit so'zi *dynamic* (dinamik) so'zining qisqartmasi.

Ikkinchidan, [9-bobda][ch9-question-mark] gaplashganimizdek, `expect` chaqiruvini olib tashlab, `?` operatoridan foydalandik. Xatoda `panic!` qilish o'rniga, `?` chaqiruvchi qayta ishlashi uchun joriy funksiyadan xato qiymatini qaytaradi.

Uchinchidan, `run` funksiyasi endi muvaffaqiyatli holatda `Ok` qiymatini qaytaradi. Signaturada `run` funksiyasining muvaffaqiyat turini `()` deb e'lon qildik, demak, unit turidagi qiymatni `Ok` qiymatiga o'rashimiz kerak. Bu `Ok(())` sintaksisi boshida biroz g'alati ko'rinishi mumkin. Lekin `()` ni shunday ishlatish `run` ni faqat uning yon ta'sirlari uchun chaqirayotganimizni bildirishning Rustda qabul qilingan usuli: u bizga kerakli qiymatni qaytarmaydi.

Bu kodni ishga tushirsangiz, u kompilyatsiya bo'ladi, lekin ogohlantirish ko'rsatadi:

```console
$ cargo run -- the poem.txt
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
warning: unused `Result` that must be used
  --> src/main.rs:19:5
   |
19 |     run(config);
   |     ^^^^^^^^^^^
   |
   = note: this `Result` may be an `Err` variant, which should be handled
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
   |
19 |     let _ = run(config);
   |     +++++++

warning: `minigrep` (bin "minigrep") generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.71s
     Running `target/debug/minigrep the poem.txt`
Searching for the
In file poem.txt
With text:
I'm nobody! Who are you?
Are you nobody, too?
Then there's a pair of us - don't tell!
They'd banish us, you know.

How dreary to be somebody!
How public, like a frog
To tell your name the livelong day
To an admiring bog!
```

Rust kodimiz `Result` qiymatini e'tiborsiz qoldirganini va `Result` qiymati xato yuz berganini bildirishi mumkinligini aytadi. Lekin biz xato bo'lgan-bo'lmaganini tekshirmayapmiz va kompilyator bu yerda xatolarni qayta ishlaydigan kod yozmoqchi bo'lgandirsiz, deb eslatadi! Hozir bu muammoni tuzatamiz.

### `run` qaytargan xatolarni `main` da qayta ishlash

Xatolarni 12-10-listingda `Config::build` bilan ishlatgan usulimizga o'xshash, lekin biroz farqli usul bilan tekshiramiz va qayta ishlaymiz:

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    // --snip--

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    if let Err(e) = run(config) {
        println!("Application error: {e}");
        process::exit(1);
    }
}
```

`run` `Err` qiymatini qaytarganini tekshirish va qaytargan bo'lsa `process::exit(1)` ni chaqirish uchun `unwrap_or_else` emas, `if let` dan foydalanamiz. `Config::build` `Config` instanceini qaytargani kabi, `run` funksiyasi `unwrap` qilmoqchi bo'lgan qiymatimizni qaytarmaydi. `run` muvaffaqiyatli holatda `()` qaytargani uchun, bizni faqat xatoni aniqlash qiziqtiradi, shuning uchun faqat `()` bo'ladigan ichki qiymatni qaytaradigan `unwrap_or_else` kerak emas.

Ikkala holatda ham `if let` va `unwrap_or_else` funksiyalarining tanasi bir xil: xatoni chiqaramiz va dasturdan chiqamiz.

## Kodni kutubxona cratega ajratish

`minigrep` loyihamiz hozircha yaxshi ko'rinyapti! Endi *src/main.rs* faylini bo'lib, kodning bir qismini *src/lib.rs* fayliga joylaymiz. Shunda kodni testlay olamiz va *src/main.rs* faylimizda kamroq vazifa qoladi.

Matn qidirish uchun javobgar kodni *src/main.rs* da emas, *src/lib.rs* da aniqlaymiz. Bu bizga (yoki `minigrep` kutubxonamizdan foydalanadigan boshqa istalgan odamga) qidiruv funksiyasini `minigrep` binary faylimizdan tashqari boshqa joylarda ham chaqirish imkonini beradi.

Avval 12-13-listingda ko'rsatilganidek, *src/lib.rs* da tanasida `unimplemented!` makrosini chaqiradigan `search` funksiyasining signaturasini aniqlaymiz. Implementatsiyani to'ldirganimizda signaturani batafsilroq tushuntiramiz.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    unimplemented!();
}
```

*12-13-listing: _src/lib.rs_ da `search` funksiyasini aniqlash*

`search` ni kutubxona crateimizning public API qismi deb belgilash uchun funksiya ta'rifida `pub` kalit so'zidan foydalandik. Endi bizda binary cratemizdan foydalana oladigan va testlay oladigan kutubxona crate bor!

Endi 12-14-listingda ko'rsatilganidek, *src/lib.rs* da aniqlangan kodni *src/main.rs* dagi binary cratening scopeiga olib kirishimiz va uni chaqirishimiz kerak.

**Fayl nomi: src/main.rs**

```rust,ignore
// --snip--
use minigrep::search;

fn main() {
    // --snip--
}

// --snip--

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    for line in search(&config.query, &contents) {
        println!("{line}");
    }

    Ok(())
}
```

*12-14-listing: _src/main.rs_ da `minigrep` kutubxona crateining `search` funksiyasidan foydalanish*

`search` funksiyasini kutubxona cratedan binary cratening scopeiga olib kirish uchun `use minigrep::search` qatorini qo'shamiz. Keyin `run` funksiyasida fayl tarkibini chiqarish o'rniga, `search` funksiyasini chaqiramiz va argument sifatida `config.query` qiymatini hamda `contents` ni beramiz. So'ng `run` `search` dan qaytarilgan, qidiruvga mos kelgan har bir qatorni chiqarish uchun `for` siklidan foydalanadi. `main` funksiyasida qidiruv va fayl yo'lini ko'rsatgan `println!` chaqiruvlarini olib tashlash uchun ham qulay payt keldi, shunda dasturimiz faqat qidiruv natijalarini chiqaradi (xato yuz bermasa).

E'tibor bering, qidiruv funksiyasi hamma natijalarni biror narsa chiqarilishidan oldin o'zi qaytaradigan vectorga yig'adi. Katta fayllarda qidirganda bu implementatsiya natijalarni sekin ko'rsatishi mumkin, chunki natijalar topilishi bilan chiqarilmaydi. Buni iteratorlar yordamida tuzatishning mumkin bo'lgan usulini 13-bobda muhokama qilamiz.

Uh! Bu ko'p ish bo'ldi, lekin kelajakdagi muvaffaqiyatga zamin tayyorladik. Endi xatolarni qayta ishlash ancha oson va kodimizni modulliroq qildik. Bundan buyon deyarli hamma ishimiz *src/lib.rs* da bajariladi.

Bu yangi modullilikdan foydalanib, eski kod bilan qiyin bo'lgan, lekin yangi kod bilan oson bo'lgan ishni qilamiz: bir nechta test yozamiz!

[ch13]: ch13-00-functional-features.md
[ch9-custom-types]: ch09-03-to-panic-or-not-to-panic.md#creating-custom-types-for-validation
[ch9-error-guidelines]: ch09-03-to-panic-or-not-to-panic.md#guidelines-for-error-handling
[ch9-result]: ch09-02-recoverable-errors-with-result.md
[ch18]: ch18-00-oop.md
[ch9-question-mark]: ch09-02-recoverable-errors-with-result.md#a-shortcut-for-propagating-errors-the--operator

---

[← 12.2. Faylni o'qish](ch12-02-reading-a-file.md) | [Mundarija](README.md) | [12.4. Test asosida ishlab chiqish (TDD) bilan imkoniyat qo'shish →](ch12-04-testing-the-librarys-functionality.md)
