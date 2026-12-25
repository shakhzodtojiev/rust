# 12.4. Test asosida ishlab chiqish (TDD) bilan imkoniyat qo'shish

Endi qidiruv mantig'i `main` funksiyasidan alohida, *src/lib.rs* da turgani uchun kodimizning asosiy funksionalligi uchun testlar yozish ancha oson. Funksiyalarni turli argumentlar bilan to'g'ridan-to'g'ri chaqirib, binary faylimizni buyruqlar qatoridan chaqirmasdan qaytariladigan qiymatlarni tekshira olamiz.

Bu bo'limda `minigrep` dasturiga qidiruv mantig'ini test asosida ishlab chiqish (TDD, test-driven development) jarayoni bilan qo'shamiz. U quyidagi qadamlardan iborat:

1. Yiqiladigan test yozing va u siz kutgan sabab bilan yiqilishiga ishonch hosil qilish uchun uni ishga tushiring.
2. Yangi test o'tishi uchun faqat yetarli miqdorda kod yozing yoki o'zgartiring.
3. Hozirgina qo'shgan yoki o'zgartirgan kodingizni refaktoring qiling va testlar o'tishda davom etishiga ishonch hosil qiling.
4. 1-qadamdan takrorlang!

TDD dastur yozishning ko'p usullaridan biri bo'lsa ham, u kod dizaynini yo'naltirishga yordam beradi. Testni o'tkazadigan kodni yozishdan oldin testni yozish butun jarayon davomida testlar qamrovini yuqori saqlashga yordam beradi.

Fayl tarkibidan qidiruv stringini haqiqatda qidiradigan va qidiruvga mos qatorlar ro'yxatini beradigan funksionallikni test asosida yozamiz. Bu funksionallikni `search` nomli funksiyaga qo'shamiz.

## Yiqiladigan test yozish

[11-bobda][ch11-anatomy] qilganimizdek, *src/lib.rs* ga test funksiyasi bor `tests` modulini qo'shamiz. Test funksiyasi `search` funksiyasida bo'lishini xohlagan xatti-harakatni belgilaydi: u qidiruv stringi va qidiriladigan matnni oladi va matndan faqat qidiruv stringi bor qatorlarni qaytaradi. 12-15-listingda shu test ko'rsatilgan.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
// --snip--

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }
}
```

*12-15-listing: Bizga kerakli funksionallik uchun `search` funksiyasining yiqiladigan testini yaratish*

Bu test `"duct"` stringini qidiradi. Qidirayotgan matnimiz uch qatordan iborat va ulardan faqat bittasida `"duct"` bor (e'tibor bering, boshlovchi qo'shtirnoqdan keyingi teskari chiziq Rustga bu string literal boshiga yangi qator belgisini qo'ymaslikni aytadi). `search` funksiyasidan qaytarilgan qiymatda faqat biz kutgan qator borligini tasdiqlaymiz.

Bu testni ishga tushirsak, u hozircha yiqiladi, chunki `unimplemented!` makrosi “not implemented” xabari bilan panic qiladi. TDD tamoyillariga amal qilib, kichik qadam tashlaymiz: 12-16-listingda ko'rsatilganidek, `search` funksiyasini har doim bo'sh vector qaytaradigan qilib aniqlab, funksiya chaqirilganda test panic qilmasligi uchun faqat yetarli kodni qo'shamiz. Shunda test kompilyatsiya bo'lishi va yiqilishi kerak, chunki bo'sh vector `"safe, fast, productive."` qatori bor vectorga mos kelmaydi.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    vec![]
}
```

*12-16-listing: `search` funksiyasini faqat uni chaqirish panic qilmaydigan darajada aniqlash*

Endi nega `search` signaturasida ochiq `'a` lifetimeini aniqlashimiz va bu lifetimeni `contents` argumenti hamda qaytariladigan qiymat bilan ishlatishimiz kerakligini muhokama qilamiz. [10-bobdan][ch10-lifetimes] eslang, lifetime parametrlari qaysi argumentning lifetimei qaytariladigan qiymatning lifetimei bilan bog'langanini ko'rsatadi. Bu holda qaytarilgan vectorda (`query` argumentiga emas) `contents` argumentining slicelariga ishora qiladigan string slicelar bo'lishi kerakligini ko'rsatamiz.

Boshqacha aytganda, Rustga `search` funksiyasi qaytargan ma'lumot `search` funksiyasiga `contents` argumentida berilgan ma'lumot qancha yashasa, shuncha yashashini aytamiz. Bu muhim! Reference yaroqli bo'lishi uchun slice *ishora qiladigan* ma'lumot yaroqli bo'lishi kerak. Kompilyator biz `contents` ning emas, `query` ning string slicelarini yaratyapmiz deb hisoblasa, xavfsizlik tekshiruvini noto'g'ri bajaradi.

Lifetime annotatsiyalarini unutib, bu funksiyani kompilyatsiya qilishga urinsak, mana bu xatoni olamiz:

```console
$ cargo build
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
error[E0106]: missing lifetime specifier
 --> src/lib.rs:1:51
  |
1 | pub fn search(query: &str, contents: &str) -> Vec<&str> {
  |                      ----            ----         ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `query` or `contents`
help: consider introducing a named lifetime parameter
  |
1 | pub fn search<'a>(query: &'a str, contents: &'a str) -> Vec<&'a str> {
  |              ++++         ++                 ++              ++

For more information about this error, try `rustc --explain E0106`.
error: could not compile `minigrep` (lib) due to 1 previous error
```

Rust natija uchun ikkita parametrdan qaysi biri kerakligini bila olmaydi, shuning uchun uni ochiq aytishimiz kerak. E'tibor bering, yordam matni hamma parametrlar va natija turi uchun bir xil lifetime parametrini ko'rsatishni taklif qiladi, bu esa noto'g'ri! `contents` butun matnimiz bor parametr bo'lgani va biz shu matnning mos keladigan qismlarini qaytarmoqchi bo'lganimiz uchun, lifetime sintaksisi yordamida qaytariladigan qiymatga bog'lanishi kerak bo'lgan yagona parametr `contents` ekanini bilamiz.

Boshqa dasturlash tillari signaturada argumentlarni qaytariladigan qiymatlar bilan bog'lashni talab qilmaydi, lekin vaqt o'tishi bilan bunga ko'nikasiz. Bu misolni 10-bobning [“Referencelarni lifetimelar bilan tekshirish”][validating-references-with-lifetimes] bo'limidagi misollar bilan solishtirishni xohlashingiz mumkin.

## Testdan o'tadigan kod yozish

Hozir testimiz yiqilyapti, chunki har doim bo'sh vector qaytaryapmiz. Buni tuzatish va `search` ni yozish uchun dasturimiz quyidagi qadamlarni bajarishi kerak:

1. Matnning har bir qatorini aylanib chiqish.
2. Qatorda qidiruv stringimiz bor-yo'qligini tekshirish.
3. Bor bo'lsa, uni qaytaradigan qiymatlarimiz ro'yxatiga qo'shish.
4. Bo'lmasa, hech narsa qilmaslik.
5. Mos kelgan natijalar ro'yxatini qaytarish.

Qatorlarni aylanib chiqishdan boshlab, har bir qadamni bajaramiz.

### Qatorlarni `lines` metodi bilan aylanib chiqish

Rustda stringlarni qatorma-qator aylanib chiqish uchun foydali metod bor, u qulay qilib `lines` deb nomlangan va 12-17-listingda ko'rsatilganidek ishlaydi. E'tibor bering, bu hali kompilyatsiya bo'lmaydi.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    for line in contents.lines() {
        // line bilan biror ish qilamiz
    }
}
```

*12-17-listing: `contents` dagi har bir qatorni aylanib chiqish*

`lines` metodi iterator qaytaradi. Iteratorlar haqida [13-bobda][ch13-iterators] chuqur gaplashamiz. Lekin eslang, iteratordan bunday foydalanishni [3-5-listingda][ch3-iter] ko'rgansiz, unda to'plamdagi har bir element ustida biror kodni bajarish uchun iterator bilan `for` siklidan foydalangan edik.

### Har bir qatordan so'rovni qidirish

Keyin joriy qatorda qidiruv stringimiz bor-yo'qligini tekshiramiz. Yaxshiyamki, stringlarda buni biz uchun qiladigan `contains` nomli foydali metod bor! 12-18-listingda ko'rsatilganidek, `search` funksiyasiga `contains` metodi chaqiruvini qo'shing. E'tibor bering, bu hali ham kompilyatsiya bo'lmaydi.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    for line in contents.lines() {
        if line.contains(query) {
            // line bilan biror ish qilamiz
        }
    }
}
```

*12-18-listing: Qatorda `query` dagi string bor-yo'qligini tekshirish funksionalligini qo'shish*

Hozir funksionallikni bosqichma-bosqich qo'shyapmiz. Kod kompilyatsiya bo'lishi uchun, funksiya signaturasida ko'rsatganimizdek, tanadan qiymat qaytarishimiz kerak.

### Mos kelgan qatorlarni saqlash

Bu funksiyani tugatish uchun qaytarmoqchi bo'lgan mos qatorlarni saqlash usuli kerak. Buning uchun `for` siklidan oldin o'zgaruvchan vector yaratib, `line` ni vectorga saqlash uchun `push` metodini chaqirishimiz mumkin. 12-19-listingda ko'rsatilganidek, `for` siklidan keyin vectorni qaytaramiz.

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

*12-19-listing: Mos keladigan qatorlarni qaytara olishimiz uchun saqlash*

Endi `search` funksiyasi faqat `query` bor qatorlarni qaytarishi va testimiz o'tishi kerak. Testni ishga tushiramiz:

```console
$ cargo test
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.22s
     Running unittests src/lib.rs (target/debug/deps/minigrep-9cd200e5fac0fc94)

running 1 test
test tests::one_result ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running unittests src/main.rs (target/debug/deps/minigrep-9cd200e5fac0fc94)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests minigrep

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Testimiz o'tdi, demak, u ishlashini bilamiz!

Shu paytda, bir xil funksionallikni saqlash uchun testlar o'tishini ta'minlab turib, qidiruv funksiyasining implementatsiyasini refaktoring qilish imkoniyatlarini ko'rib chiqishimiz mumkin. Qidiruv funksiyasidagi kod unchalik yomon emas, lekin u iteratorlarning ba'zi foydali imkoniyatlaridan foydalanmaydi. Bu misolga [13-bobda][ch13-iterators] qaytamiz, u yerda iteratorlarni batafsil o'rganamiz va uni qanday yaxshilashni ko'rib chiqamiz.

Endi butun dastur ishlashi kerak! Avval uni Emily Dickinson she'ridan aynan bitta qator qaytarishi kerak bo'lgan so'z bilan sinab ko'ramiz: *frog*.

```console
$ cargo run -- frog poem.txt
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.38s
     Running `target/debug/minigrep frog poem.txt`
How public, like a frog
```

Zo'r! Endi bir nechta qatorga mos keladigan so'zni, masalan, *body* ni sinab ko'ramiz:

```console
$ cargo run -- body poem.txt
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.0s
     Running `target/debug/minigrep body poem.txt`
I'm nobody! Who are you?
Are you nobody, too?
How dreary to be somebody!
```

Va nihoyat, she'rning hech qayerida yo'q so'zni, masalan, *monomorphization* ni qidirganimizda hech qanday qator olmasligimizga ishonch hosil qilamiz:

```console
$ cargo run -- monomorphization poem.txt
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.0s
     Running `target/debug/minigrep monomorphization poem.txt`
```

Ajoyib! Klassik vositaning o'z kichik versiyamizni yaratdik va ilovalarni qanday tuzish haqida ko'p narsa o'rgandik. Fayl kirishi va chiqishi, lifetimelar, testlash va buyruqlar qatorini parse qilish haqida ham biroz o'rgandik.

Bu loyihani yakunlash uchun muhit o'zgaruvchilari bilan qanday ishlashni va standart xato oqimiga qanday chiqarishni qisqacha ko'rsatamiz, ikkalasi ham buyruqlar qatori dasturlarini yozganda foydali.

[validating-references-with-lifetimes]: ch10-03-lifetime-syntax.md#validating-references-with-lifetimes
[ch11-anatomy]: ch11-01-writing-tests.md#the-anatomy-of-a-test-function
[ch10-lifetimes]: ch10-03-lifetime-syntax.md
[ch3-iter]: ch03-05-control-flow.md#looping-through-a-collection-with-for
[ch13-iterators]: ch13-02-iterators.md

---

[← 12.3. Modullilik va xatolar bilan ishlashni yaxshilash uchun refaktoring](ch12-03-improving-error-handling-and-modularity.md) | [Mundarija](README.md) | [12.5. Muhit o'zgaruvchilari bilan ishlash →](ch12-05-working-with-environment-variables.md)
