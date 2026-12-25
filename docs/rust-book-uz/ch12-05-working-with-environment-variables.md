# 12.5. Muhit o'zgaruvchilari bilan ishlash

`minigrep` binary faylini qo'shimcha imkoniyat bilan yaxshilaymiz: foydalanuvchi muhit o'zgaruvchisi orqali yoqa oladigan, harf katta-kichikligini farqlamaydigan qidiruv opsiyasi. Bu imkoniyatni buyruqlar qatori opsiyasi qilib, foydalanuvchilardan uni qo'llamoqchi bo'lgan har safar yozishni talab qilishimiz mumkin edi. Lekin buning o'rniga uni muhit o'zgaruvchisi qilsak, foydalanuvchilarimiz muhit o'zgaruvchisini bir marta o'rnatib, shu terminal sessiyasidagi hamma qidiruvlarini harf katta-kichikligini farqlamaydigan qila oladi.

## Katta-kichik harfni farqlamaydigan qidiruv uchun yiqiladigan test yozish

Avval `minigrep` kutubxonasiga muhit o'zgaruvchisining qiymati bor bo'lganda chaqiriladigan yangi `search_case_insensitive` funksiyasini qo'shamiz. TDD jarayoniga amal qilishda davom etamiz, shuning uchun birinchi qadam yana yiqiladigan test yozish. 12-20-listingda ko'rsatilganidek, yangi `search_case_insensitive` funksiyasi uchun yangi test qo'shamiz va ikkita test orasidagi farqni aniqroq ko'rsatish uchun eski testimiz nomini `one_result` dan `case_sensitive` ga o'zgartiramiz.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}
```

*12-20-listing: Endi qo'shmoqchi bo'lgan, harf katta-kichikligini farqlamaydigan funksiya uchun yangi yiqiladigan test qo'shish*

E'tibor bering, eski testning `contents` ini ham tahrirladik. Harf katta-kichikligini farqlab qidirganimizda `"duct"` qidiruviga mos kelmasligi kerak bo'lgan, katta *D* harfi bor `"Duct tape."` matnli yangi qator qo'shdik. Eski testni shunday o'zgartirish allaqachon yozgan, harf katta-kichikligini farqlaydigan qidiruv funksionalligini tasodifan buzib qo'ymasligimizni ta'minlashga yordam beradi. Bu test hozir o'tishi va biz harf katta-kichikligini farqlamaydigan qidiruv ustida ishlayotganda ham o'tishda davom etishi kerak.

Harf katta-kichikligini *farqlamaydigan* qidiruv uchun yangi test qidiruv sifatida `"rUsT"` dan foydalanadi. Endi qo'shadigan `search_case_insensitive` funksiyamizda `"rUsT"` qidiruvi katta *R* harfi bor `"Rust:"` qatoriga mos kelishi va harflarining katta-kichikligi qidiruvnikidan farq qilsa ham `"Trust me."` qatoriga mos kelishi kerak. Bu yiqiladigan testimiz va u kompilyatsiya bo'lmaydi, chunki `search_case_insensitive` funksiyasini hali aniqlamaganmiz. Test kompilyatsiya bo'lib, yiqilishini ko'rish uchun 12-16-listingda `search` funksiyasi bilan qilganimizga o'xshab, har doim bo'sh vector qaytaradigan qoralama implementatsiyani bemalol qo'shishingiz mumkin.

## `search_case_insensitive` funksiyasini yozish

12-21-listingda ko'rsatilgan `search_case_insensitive` funksiyasi `search` funksiyasi bilan deyarli bir xil bo'ladi. Yagona farqi shuki, `query` ni va har bir `line` ni kichik harflarga o'tkazamiz, shunda kirish argumentlarining harflari qanday bo'lishidan qat'i nazar, qatorda qidiruv stringi borligini tekshirganimizda harflar bir xil bo'ladi.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn search_case_insensitive<'a>(
    query: &str,
    contents: &'a str,
) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }

    results
}
```

*12-21-listing: Qidiruv stringi va qatorni solishtirishdan oldin kichik harflarga o'tkazadigan `search_case_insensitive` funksiyasini aniqlash*

Avval `query` stringini kichik harflarga o'tkazamiz va uni asl `query` ni shadow qiladigan, nomi bir xil yangi o'zgaruvchiga saqlaymiz. Qidiruvda `to_lowercase` ni chaqirish zarur, shunda foydalanuvchining qidiruvi `"rust"`, `"RUST"`, `"Rust"` yoki `"rUsT"` bo'lishidan qat'i nazar, uni xuddi `"rust"` dek qabul qilamiz va harf katta-kichikligini farqlamaymiz. `to_lowercase` oddiy Unicode bilan ishlay olsa ham, u 100 foiz aniq bo'lmaydi. Haqiqiy ilova yozayotganimizda, bu yerda biroz ko'proq ishlagan bo'lardik, lekin bu bo'lim Unicode haqida emas, muhit o'zgaruvchilari haqida, shuning uchun shu yerda to'xtaymiz.

E'tibor bering, `query` endi string slice emas, `String`, chunki `to_lowercase` ni chaqirish mavjud ma'lumotga ishora qilish o'rniga yangi ma'lumot yaratadi. Misol uchun, qidiruv `"rUsT"` bo'lsin: bu string sliceda biz ishlatishimiz mumkin bo'lgan kichik `u` yoki `t` yo'q, shuning uchun `"rust"` saqlaydigan yangi `String` uchun xotira ajratishimiz kerak. Endi `query` ni `contains` metodiga argument sifatida berganimizda, ampersand qo'shishimiz kerak, chunki `contains` signaturasi string slice oladigan qilib aniqlangan.

Keyin hamma belgilarni kichik harflarga o'tkazish uchun har bir `line` da `to_lowercase` chaqiruvini qo'shamiz. Endi `line` va `query` ni kichik harflarga o'tkazganimiz uchun, qidiruvning harflari qanday bo'lishidan qat'i nazar moslarini topamiz.

Bu implementatsiya testlardan o'tadimi, ko'ramiz:

```console
$ cargo test
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.33s
     Running unittests src/lib.rs (target/debug/deps/minigrep-9cd200e5fac0fc94)

running 2 tests
test tests::case_insensitive ... ok
test tests::case_sensitive ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/minigrep-9cd200e5fac0fc94)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests minigrep

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Ajoyib! Ular o'tdi. Endi `run` funksiyasidan yangi `search_case_insensitive` funksiyasini chaqiramiz. Avval harf katta-kichikligini farqlaydigan va farqlamaydigan qidiruv orasida almashish uchun `Config` structiga konfiguratsiya opsiyasini qo'shamiz. Bu maydonni qo'shish kompilyatsiya xatolariga olib keladi, chunki bu maydonni hali hech qayerda initsializatsiya qilmayapmiz:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}
```

Mantiqiy qiymat saqlaydigan `ignore_case` maydonini qo'shdik. Keyin, 12-22-listingda ko'rsatilganidek, `run` funksiyasi `ignore_case` maydonining qiymatini tekshirishi va shunga qarab `search` funksiyasini yoki `search_case_insensitive` funksiyasini chaqirishni hal qilishi kerak. Bu hali ham kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use minigrep::{search, search_case_insensitive};

// --snip--

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
}
```

*12-22-listing: `config.ignore_case` qiymatiga qarab `search` yoki `search_case_insensitive` ni chaqirish*

Oxirida muhit o'zgaruvchisini tekshirishimiz kerak. Muhit o'zgaruvchilari bilan ishlash funksiyalari standart kutubxonaning `env` modulida, u *src/main.rs* boshida allaqachon scopega olib kirilgan. 12-23-listingda ko'rsatilganidek, `IGNORE_CASE` nomli muhit o'zgaruvchisiga biror qiymat o'rnatilgan-o'rnatilmaganini tekshirish uchun `env` modulining `var` funksiyasidan foydalanamiz.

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

*12-23-listing: `IGNORE_CASE` nomli muhit o'zgaruvchisida biror qiymat borligini tekshirish*

Bu yerda yangi `ignore_case` o'zgaruvchisini yaratamiz. Uning qiymatini belgilash uchun `env::var` funksiyasini chaqiramiz va unga `IGNORE_CASE` muhit o'zgaruvchisining nomini beramiz. `env::var` funksiyasi `Result` qaytaradi: muhit o'zgaruvchisiga biror qiymat o'rnatilgan bo'lsa, u muhit o'zgaruvchisining qiymati bor muvaffaqiyatli `Ok` varianti bo'ladi. Muhit o'zgaruvchisi o'rnatilmagan bo'lsa, u `Err` variantini qaytaradi.

Muhit o'zgaruvchisi o'rnatilganini tekshirish uchun `Result` da `is_ok` metodidan foydalanamiz. O'rnatilgan bo'lsa, dastur harf katta-kichikligini farqlamaydigan qidiruvni bajarishi kerak. `IGNORE_CASE` muhit o'zgaruvchisiga hech narsa o'rnatilmagan bo'lsa, `is_ok` `false` qaytaradi va dastur harf katta-kichikligini farqlaydigan qidiruvni bajaradi. Muhit o'zgaruvchisining *qiymati* bizni qiziqtirmaydi, faqat u o'rnatilganmi yoki yo'qmi, shu muhim, shuning uchun `unwrap`, `expect` yoki `Result` da ko'rgan boshqa metodlarimizdan emas, `is_ok` dan foydalanamiz.

`ignore_case` o'zgaruvchisidagi qiymatni `Config` instanceiga beramiz, shunda `run` funksiyasi bu qiymatni o'qib, 12-22-listingda yozganimizdek, `search_case_insensitive` ni yoki `search` ni chaqirishni hal qila oladi.

Sinab ko'ramiz! Avval dasturimizni muhit o'zgaruvchisini o'rnatmasdan va `to` qidiruvi bilan ishga tushiramiz, u hammasi kichik harflar bilan yozilgan *to* so'zi bor istalgan qatorga mos kelishi kerak:

```console
$ cargo run -- to poem.txt
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.0s
     Running `target/debug/minigrep to poem.txt`
Are you nobody, too?
How dreary to be somebody!
```

Hali ham ishlayotganga o'xshaydi! Endi dasturni `IGNORE_CASE` ni `1` ga o'rnatib, lekin xuddi shu `to` qidiruvi bilan ishga tushiramiz:

```console
$ IGNORE_CASE=1 cargo run -- to poem.txt
```

PowerShelldan foydalanayotgan bo'lsangiz, muhit o'zgaruvchisini o'rnatish va dasturni ishga tushirishni alohida buyruqlar bilan qilishingiz kerak:

```console
PS> $Env:IGNORE_CASE=1; cargo run -- to poem.txt
```

Bu `IGNORE_CASE` ni shell sessiyangizning oxirigacha saqlab qoladi. Uni `Remove-Item` cmdleti bilan olib tashlash mumkin:

```console
PS> Remove-Item Env:IGNORE_CASE
```

Katta harflari ham bo'lishi mumkin bo'lgan *to* bor qatorlarni olishimiz kerak:

```console
Are you nobody, too?
How dreary to be somebody!
To tell your name the livelong day
To an admiring bog!
```

Ajoyib, *To* bor qatorlarni ham oldik! Endi `minigrep` dasturimiz muhit o'zgaruvchisi bilan boshqariladigan, harf katta-kichikligini farqlamaydigan qidiruvni bajara oladi. Endi buyruqlar qatori argumentlari yoki muhit o'zgaruvchilari yordamida o'rnatilgan opsiyalarni qanday boshqarishni bilasiz.

Ba'zi dasturlar bitta konfiguratsiya uchun argumentlarga *ham*, muhit o'zgaruvchilariga *ham* ruxsat beradi. Bunday hollarda dasturlar ulardan biri ustun turishini hal qiladi. O'zingiz uchun yana bir mashq: harf katta-kichikligini farqlashni buyruqlar qatori argumenti yoki muhit o'zgaruvchisi orqali boshqarib ko'ring. Dastur biri harf katta-kichikligini farqlaydigan, ikkinchisi farqlamaydigan qilib o'rnatilgan holda ishga tushirilsa, buyruqlar qatori argumenti ustun turishi kerakmi yoki muhit o'zgaruvchisi, o'zingiz hal qiling.

`std::env` modulida muhit o'zgaruvchilari bilan ishlash uchun yana ko'plab foydali imkoniyatlar bor: nimalar mavjudligini ko'rish uchun uning hujjatlariga qarang.

---

[← 12.4. Test asosida ishlab chiqish (TDD) bilan imkoniyat qo'shish](ch12-04-testing-the-librarys-functionality.md) | [Mundarija](README.md) | [12.6. Xatolarni standart xato oqimiga yo'naltirish →](ch12-06-writing-to-stderr-instead-of-stdout.md)
