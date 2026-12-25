# 13.3. I/O loyihamizni yaxshilash

Iteratorlar haqidagi bu yangi bilim bilan 12-bobdagi I/O loyihasini yaxshilashimiz mumkin: iteratorlar yordamida koddagi ba'zi joylarni tushunarliroq va ixchamroq qilamiz. Iteratorlar `Config::build` funksiyasi va `search` funksiyasi implementatsiyamizni qanday yaxshilashini ko'rib chiqamiz.

## Iterator yordamida `clone` dan qutulish

12-6-listingda `String` qiymatlari sliceini oladigan va slicega indeks bilan murojaat qilib hamda qiymatlarni klonlab, `Config` structining instanceini yaratadigan kodni qo'shgan edik, bu `Config` structiga shu qiymatlarga egalik qilish imkonini berdi. 13-17-listingda `Config::build` funksiyasining implementatsiyasini 12-23-listingda qanday bo'lsa, shundayligicha takrorladik.

**Fayl nomi: src/main.rs**

```rust,ignore
impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}
```

*13-17-listing: 12-23-listingdagi `Config::build` funksiyasining takrori*

O'shanda samarasiz `clone` chaqiruvlaridan xavotir olmang, chunki ularni kelajakda olib tashlaymiz, deb aytgan edik. O'sha vaqt keldi!

Bu yerda `clone` kerak edi, chunki `args` parametrida `String` elementlari bor slice bor, lekin `build` funksiyasi `args` ga egalik qilmaydi. `Config` instanceining ownershipini qaytarish uchun `Config` ning `query` va `file_path` maydonlariga qo'yiladigan qiymatlarni klonlashimiz kerak edi, shunda `Config` instancei o'z qiymatlariga egalik qila oladi.

Iteratorlar haqidagi yangi bilimimiz bilan `build` funksiyasini slice borrow qilish o'rniga argument sifatida iteratorning ownershipini oladigan qilib o'zgartirishimiz mumkin. Slice uzunligini tekshiradigan va ma'lum joylarga indeks bilan murojaat qiladigan kod o'rniga iterator funksionalligidan foydalanamiz. Bu `Config::build` funksiyasi nima qilayotganini aniqroq ko'rsatadi, chunki qiymatlarga iterator murojaat qiladi.

`Config::build` iteratorning ownershipini olib, borrow qiladigan indeks amallaridan foydalanishni to'xtatgach, `clone` ni chaqirib yangi xotira ajratish o'rniga, `String` qiymatlarini iteratordan `Config` ga ko'chira olamiz.

### Qaytarilgan iteratordan to'g'ridan-to'g'ri foydalanish

I/O loyihangizning *src/main.rs* faylini oching, u quyidagicha ko'rinishi kerak:

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    // --snip--
}
```

Avval 12-24-listingdagi `main` funksiyasining boshini 13-18-listingdagi kodga o'zgartiramiz, bu safar u iteratordan foydalanadi. `Config::build` ni ham yangilamagunimizcha bu kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    // --snip--
}
```

*13-18-listing: `env::args` qaytargan qiymatni `Config::build` ga berish*

`env::args` funksiyasi iterator qaytaradi! Iterator qiymatlarini vectorga yig'ib, keyin `Config::build` ga slice berish o'rniga, endi `env::args` qaytargan iteratorning ownershipini to'g'ridan-to'g'ri `Config::build` ga beramiz.

Keyin `Config::build` ta'rifini yangilashimiz kerak. `Config::build` signaturasini 13-19-listingdagidek ko'rinadigan qilib o'zgartiramiz. Bu hali ham kompilyatsiya bo'lmaydi, chunki funksiya tanasini yangilashimiz kerak.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
impl Config {
    fn build(
        mut args: impl Iterator<Item = String>,
    ) -> Result<Config, &'static str> {
        // --snip--
```

*13-19-listing: `Config::build` signaturasini iterator kutadigan qilib yangilash*

Standart kutubxonaning `env::args` funksiyasi hujjatlarida u qaytaradigan iteratorning turi `std::env::Args` ekani hamda bu tur `Iterator` traitini implement qilishi va `String` qiymatlarini qaytarishi ko'rsatilgan.

`Config::build` funksiyasining signaturasini `args` parametri `&[String]` o'rniga `impl Iterator<Item = String>` trait boundlari bor generic turga ega bo'ladigan qilib yangiladik. 10-bobning [“Traitlardan parametr sifatida foydalanish”][impl-trait] bo'limida muhokama qilgan `impl Trait` sintaksisidan bunday foydalanish `args` `Iterator` traitini implement qiladigan va `String` elementlarini qaytaradigan istalgan tur bo'lishi mumkinligini bildiradi.

`args` ownershipini olganimiz va uni aylanib chiqib, `args` ni o'zgartirishimiz uchun, `args` parametrini o'zgaruvchan qilishda uning ta'rifiga `mut` kalit so'zini qo'shishimiz mumkin.

### `Iterator` traiti metodlaridan foydalanish

Keyin `Config::build` tanasini tuzatamiz. `args` `Iterator` traitini implement qilgani uchun, unda `next` metodini chaqira olishimizni bilamiz! 13-20-listing 12-23-listingdagi kodni `next` metodidan foydalanadigan qilib yangilaydi.

**Fayl nomi: src/main.rs**

```rust,ignore
impl Config {
    fn build(
        mut args: impl Iterator<Item = String>,
    ) -> Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}
```

*13-20-listing: `Config::build` tanasini iterator metodlaridan foydalanadigan qilib o'zgartirish*

Yodda tuting, `env::args` qaytargan qiymatdagi birinchi qiymat dastur nomi. Uni e'tiborsiz qoldirib, keyingi qiymatga o'tmoqchimiz, shuning uchun avval `next` ni chaqiramiz va qaytarilgan qiymat bilan hech narsa qilmaymiz. Keyin `Config` ning `query` maydoniga qo'ymoqchi bo'lgan qiymatimizni olish uchun `next` ni chaqiramiz. `next` `Some` qaytarsa, qiymatni ajratib olish uchun `match` dan foydalanamiz. U `None` qaytarsa, bu yetarlicha argument berilmaganini bildiradi va biz `Err` qiymati bilan erta qaytamiz. `file_path` qiymati uchun ham xuddi shunday qilamiz.

## Kodni iterator adapterlari bilan tushunarliroq qilish

I/O loyihamizning `search` funksiyasida ham iteratorlardan foydalanishimiz mumkin, u bu yerda 13-21-listingda 12-19-listingda qanday bo'lsa, shundayligicha takrorlangan.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}
```

*13-21-listing: 12-19-listingdagi `search` funksiyasining implementatsiyasi*

Iterator adapteri metodlari yordamida bu kodni ixchamroq yozishimiz mumkin. Bu o'zgaruvchan oraliq `results` vectoridan ham voz kechish imkonini beradi. Funksional dasturlash uslubi kodni tushunarliroq qilish uchun o'zgaruvchan holat miqdorini kamaytirishni afzal ko'radi. O'zgaruvchan holatni olib tashlash kelajakda qidiruvni parallel bajaradigan qilib yaxshilashga imkon berishi mumkin, chunki `results` vectoriga concurrent murojaatni boshqarishimiz shart bo'lmaydi. 13-22-listingda shu o'zgartirish ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}
```

*13-22-listing: `search` funksiyasi implementatsiyasida iterator adapteri metodlaridan foydalanish*

Eslang, `search` funksiyasining maqsadi `contents` dagi `query` bor hamma qatorlarni qaytarish. 13-16-listingdagi `filter` misoliga o'xshab, bu kod faqat `line.contains(query)` `true` qaytaradigan qatorlarni qoldirish uchun `filter` adapteridan foydalanadi. Keyin mos kelgan qatorlarni `collect` bilan boshqa vectorga yig'amiz. Ancha sodda! `search_case_insensitive` funksiyasida ham iterator metodlaridan foydalanish uchun xuddi shunday o'zgartirishni bemalol qilishingiz mumkin.

Yana yaxshilash uchun `collect` chaqiruvini olib tashlab va qaytarish turini `impl Iterator<Item = &'a str>` ga o'zgartirib, `search` funksiyasidan iterator qaytaring, shunda funksiya iterator adapteriga aylanadi. E'tibor bering, testlarni ham yangilashingiz kerak bo'ladi! Xatti-harakatdagi farqni kuzatish uchun bu o'zgartirishdan oldin va keyin `minigrep` vositangiz bilan katta fayldan qidirib ko'ring. Bu o'zgartirishdan oldin dastur hamma natijalarni yig'ib bo'lmaguncha hech qanday natija chiqarmaydi, lekin o'zgartirishdan keyin natijalar har bir mos qator topilishi bilan chiqariladi, chunki `run` funksiyasidagi `for` sikli iteratorning dangasaligidan foydalana oladi.

## Sikl va iterator orasida tanlash

Keyingi mantiqiy savol o'z kodingizda qaysi uslubni va nega tanlashingiz kerakligi: 13-21-listingdagi asl implementatsiyanimi yoki 13-22-listingdagi iteratorlardan foydalanadigan versiyanimi (iteratorni qaytarish o'rniga hamma natijalarni qaytarishdan oldin yig'yapmiz deb hisoblasak). Ko'pchilik Rust dasturchilari iterator uslubini afzal ko'radi. Boshida unga ko'nikish biroz qiyinroq, lekin turli iterator adapterlari va ular nima qilishini his qila boshlaganingizdan keyin iteratorlarni tushunish osonroq bo'lishi mumkin. Kod siklning turli mayda qismlari va yangi vectorlar yaratish bilan ovora bo'lish o'rniga, siklning yuqori darajadagi maqsadiga e'tibor qaratadi. Bu odatiy kodning bir qismini abstraksiya ortiga yashiradi, shunda iteratordagi har bir element o'tishi kerak bo'lgan filtrlash sharti kabi aynan shu kodga xos tushunchalarni ko'rish osonlashadi.

Lekin ikkita implementatsiya haqiqatan ham teng kuchlimi? Beixtiyor quyi darajali sikl tezroq bo'ladi deb o'ylash mumkin. Tezlik haqida gaplashamiz.

[impl-trait]: ch10-02-traits.md#traits-as-parameters

---

[← 13.2. Elementlar ketma-ketligini iteratorlar bilan qayta ishlash](ch13-02-iterators.md) | [Mundarija](README.md) | [13.4. Tezlik: sikllar va iteratorlar →](ch13-04-performance.md)
