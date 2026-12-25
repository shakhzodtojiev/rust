# 9.2. `Result` va tuzatib bo'ladigan xatolar

Aksariyat xatolar dasturni butunlay to'xtatishni talab qiladigan darajada jiddiy emas. Ba'zan funksiya muvaffaqiyatsiz tugasa, buning sababini osongina tushunib, unga javob qaytara olasiz. Masalan, faylni ochmoqchi bo'lsangiz va fayl mavjud bo'lmagani uchun bu amal muvaffaqiyatsiz tugasa, jarayonni tugatish o'rniga faylni yaratmoqchi bo'lishingiz mumkin.

2-bobning [“Ehtimoliy xatoni `Result` bilan qayta ishlash”][handle_failure] bo'limidan `Result` enumi quyidagicha ikkita variant, `Ok` va `Err` bilan aniqlanganini eslang:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`T` va `E` generic tur parametrlari: genericlarni 10-bobda batafsilroq muhokama qilamiz. Hozir bilishingiz kerak bo'lgani shuki, `T` muvaffaqiyatli holatda `Ok` varianti ichida qaytariladigan qiymat turini, `E` esa muvaffaqiyatsiz holatda `Err` varianti ichida qaytariladigan xato turini ifodalaydi. `Result` da shu generic tur parametrlari bo'lgani uchun, `Result` turidan va unda aniqlangan funksiyalardan qaytarmoqchi bo'lgan muvaffaqiyat qiymati va xato qiymati turlicha bo'lgan ko'p vaziyatlarda foydalanishimiz mumkin.

Muvaffaqiyatsiz tugashi mumkin bo'lgani uchun `Result` qiymatini qaytaradigan funksiyani chaqiramiz. 9-3-listingda faylni ochishga urinamiz.

**Fayl nomi: src/main.rs**

```rust
use std::fs::File;

fn main() {
    let greeting_file_result = File::open("hello.txt");
}
```

*9-3-listing: Faylni ochish*

`File::open` ning qaytarish turi `Result<T, E>`. `T` generic parametri `File::open` implementatsiyasi tomonidan muvaffaqiyat qiymatining turi `std::fs::File`, ya'ni fayl handlei bilan to'ldirilgan. Xato qiymatida ishlatilgan `E` ning turi `std::io::Error`. Bu qaytarish turi `File::open` chaqiruvi muvaffaqiyatli tugab, o'qish yoki yozish mumkin bo'lgan fayl handleini qaytarishi mumkinligini bildiradi. Funksiya chaqiruvi muvaffaqiyatsiz tugashi ham mumkin: masalan, fayl mavjud bo'lmasligi yoki faylga kirish huquqimiz bo'lmasligi mumkin. `File::open` funksiyasida bizga muvaffaqiyatli yoki muvaffaqiyatsiz tugaganini aytish va shu bilan birga yo fayl handleini, yo xato haqidagi ma'lumotni berish usuli bo'lishi kerak. `Result` enumi aynan shu ma'lumotni yetkazadi.

`File::open` muvaffaqiyatli tugagan holda `greeting_file_result` o'zgaruvchisidagi qiymat fayl handlei bor `Ok` instancei bo'ladi. Muvaffaqiyatsiz tugagan holda `greeting_file_result` dagi qiymat yuz bergan xatoning turi haqida ko'proq ma'lumot saqlaydigan `Err` instancei bo'ladi.

`File::open` qaytargan qiymatga qarab turli amallar bajarish uchun 9-3-listingdagi kodga qo'shimcha qilishimiz kerak. 9-4-listing `Result` ni oddiy vosita, ya'ni 6-bobda muhokama qilgan `match` ifodasi yordamida qayta ishlashning bir usulini ko'rsatadi.

**Fayl nomi: src/main.rs**

```rust
use std::fs::File;

fn main() {
    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => panic!("Problem opening the file: {error:?}"),
    };
}
```

*9-4-listing: Qaytarilishi mumkin bo'lgan `Result` variantlarini qayta ishlash uchun `match` ifodasidan foydalanish*

E'tibor bering, `Option` enumi kabi, `Result` enumi va uning variantlari ham prelude orqali scopega olib kirilgan, shuning uchun `match` tarmoqlarida `Ok` va `Err` variantlari oldiga `Result::` yozishimiz shart emas.

Natija `Ok` bo'lsa, bu kod `Ok` varianti ichidagi `file` qiymatini qaytaradi va biz bu fayl handlei qiymatini `greeting_file` o'zgaruvchisiga beramiz. `match` dan keyin fayl handleidan o'qish yoki yozish uchun foydalanishimiz mumkin.

`match` ning boshqa tarmog'i `File::open` dan `Err` qiymatini olgan holatni qayta ishlaydi. Bu misolda `panic!` makrosini chaqirishni tanladik. Joriy papkamizda *hello.txt* nomli fayl bo'lmasa va bu kodni ishga tushirsak, `panic!` makrosidan quyidagi natijani ko'ramiz:

```console
$ cargo run
   Compiling error-handling v0.1.0 (file:///projects/error-handling)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.73s
     Running `target/debug/error-handling`

thread 'main' (6018048) panicked at src/main.rs:8:23:
Problem opening the file: Os { code: 2, kind: NotFound, message: "No such file or directory" }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Odatdagidek, bu natija aynan nima noto'g'ri ketganini aytadi.

## Har xil xatolarni match bilan ajratish

9-4-listingdagi kod `File::open` nima sababdan muvaffaqiyatsiz tugaganidan qat'i nazar `panic!` qiladi. Biroq biz turli sabablar uchun turli amallar bajarmoqchimiz. `File::open` fayl mavjud bo'lmagani uchun muvaffaqiyatsiz tugagan bo'lsa, faylni yaratib, yangi faylning handleini qaytarmoqchimiz. `File::open` boshqa istalgan sabab bilan, masalan, faylni ochishga ruxsatimiz bo'lmagani uchun muvaffaqiyatsiz tugagan bo'lsa, kod baribir 9-4-listingdagi kabi `panic!` qilishini xohlaymiz. Buning uchun 9-5-listingda ko'rsatilgan ichki `match` ifodasini qo'shamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {e:?}"),
            },
            _ => {
                panic!("Problem opening the file: {error:?}");
            }
        },
    };
}
```

*9-5-listing: Turli xil xatolarni turli usulda qayta ishlash*

`File::open` `Err` varianti ichida qaytaradigan qiymatning turi `io::Error`, bu standart kutubxona taqdim etgan struct. Bu structda `kind` metodi bor, uni chaqirib `io::ErrorKind` qiymatini olishimiz mumkin. `io::ErrorKind` enumini standart kutubxona taqdim etadi va uning variantlari `io` amali natijasida yuzaga kelishi mumkin bo'lgan turli xil xatolarni ifodalaydi. Biz ishlatmoqchi bo'lgan variant `ErrorKind::NotFound`, u ochmoqchi bo'lgan faylimiz hali mavjud emasligini bildiradi. Shunday qilib, `greeting_file_result` ni match qilamiz, lekin ichida `error.kind()` ning ham ichki matchi bor.

Ichki matchda tekshirmoqchi bo'lgan shartimiz `error.kind()` qaytargan qiymat `ErrorKind` enumining `NotFound` varianti ekani. Shunday bo'lsa, faylni `File::create` bilan yaratishga urinamiz. Biroq `File::create` ham muvaffaqiyatsiz tugashi mumkin bo'lgani uchun ichki `match` ifodasida ikkinchi tarmoq kerak. Faylni yaratib bo'lmasa, boshqa xato xabari chiqariladi. Tashqi `match` ning ikkinchi tarmog'i o'zgarmaydi, shuning uchun dastur fayl yo'qligi xatosidan boshqa istalgan xatoda panic qiladi.

> ### `Result<T, E>` bilan `match` ishlatishning muqobillari
>
> `match` juda ko'payib ketdi! `match` ifodasi juda foydali, lekin ayni paytda juda sodda, past darajali vosita. 13-bobda closurelar haqida bilib olasiz, ular `Result<T, E>` da aniqlangan ko'plab metodlar bilan ishlatiladi. Kodingizda `Result<T, E>` qiymatlarini qayta ishlaganda bu metodlar `match` dan ko'ra ixchamroq bo'lishi mumkin.
>
> Masalan, 9-5-listingda ko'rsatilgan mantiqni yozishning yana bir usuli bor, bu safar closurelar va `unwrap_or_else` metodi yordamida:
>
> ```rust,ignore
> use std::fs::File;
> use std::io::ErrorKind;
>
> fn main() {
>     let greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
>         if error.kind() == ErrorKind::NotFound {
>             File::create("hello.txt").unwrap_or_else(|error| {
>                 panic!("Problem creating the file: {error:?}");
>             })
>         } else {
>             panic!("Problem opening the file: {error:?}");
>         }
>     });
> }
> ```
>
> Bu kodning xatti-harakati 9-5-listing bilan bir xil bo'lsa ham, unda birorta `match` ifodasi yo'q va uni o'qish osonroq. 13-bobni o'qigandan keyin bu misolga qayting va standart kutubxona hujjatlaridan `unwrap_or_else` metodini qidirib ko'ring. Xatolar bilan ishlaganda bunday metodlarning yana ko'pi katta, ichma-ich `match` ifodalarini tozalashga yordam beradi.

### Xato bo'lganda panic qilishning qisqa yo'llari

`match` dan foydalanish yetarlicha yaxshi ishlaydi, lekin u biroz ko'p so'zli bo'lishi mumkin va maqsadni har doim ham yaxshi ifodalamaydi. `Result<T, E>` turida turli, aniqroq vazifalarni bajaradigan ko'plab yordamchi metodlar aniqlangan. `unwrap` metodi xuddi 9-4-listingda yozgan `match` ifodamiz kabi implement qilingan qisqa yo'l. `Result` qiymati `Ok` varianti bo'lsa, `unwrap` `Ok` ichidagi qiymatni qaytaradi. `Result` `Err` varianti bo'lsa, `unwrap` biz uchun `panic!` makrosini chaqiradi. `unwrap` ning amaldagi misoli:

**Fayl nomi: src/main.rs**

```rust
use std::fs::File;

fn main() {
    let greeting_file = File::open("hello.txt").unwrap();
}
```

Bu kodni *hello.txt* faylisiz ishga tushirsak, `unwrap` metodi qilgan `panic!` chaqiruvining xato xabarini ko'ramiz:

```text
thread 'main' panicked at src/main.rs:4:49:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Xuddi shunga o'xshab, `expect` metodi `panic!` xato xabarini o'zimiz tanlash imkonini ham beradi. `unwrap` o'rniga `expect` ishlatib, yaxshi xato xabarlarini yozish maqsadingizni bildiradi va panic manbasini topishni osonlashtiradi. `expect` ning sintaksisi quyidagicha:

**Fayl nomi: src/main.rs**

```rust
use std::fs::File;

fn main() {
    let greeting_file = File::open("hello.txt")
        .expect("hello.txt should be included in this project");
}
```

`expect` dan `unwrap` bilan bir xil maqsadda foydalanamiz: fayl handleini qaytarish yoki `panic!` makrosini chaqirish uchun. `expect` `panic!` ni chaqirganda ishlatadigan xato xabari `unwrap` ishlatadigan standart `panic!` xabari emas, biz `expect` ga bergan parametr bo'ladi. U quyidagicha ko'rinadi:

```text
thread 'main' panicked at src/main.rs:5:10:
hello.txt should be included in this project: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Production darajasidagi kodda aksariyat Rustaceanlar `unwrap` emas, `expect` ni tanlaydi va amal nega har doim muvaffaqiyatli bo'lishi kutilayotgani haqida ko'proq kontekst beradi. Shunda taxminlaringiz qachondir noto'g'ri chiqsa, debug qilishda ishlatish uchun ko'proq ma'lumotingiz bo'ladi.

## Xatolarni yuqoriga uzatish

Funksiya implementatsiyasi muvaffaqiyatsiz tugashi mumkin bo'lgan narsani chaqirganda, xatoni funksiyaning o'zida qayta ishlash o'rniga, nima qilishni hal qilsin deb xatoni chaqiruvchi kodga qaytarishingiz mumkin. Bu xatoni *yuqoriga uzatish* (propagating) deb ataladi va chaqiruvchi kodga ko'proq nazorat beradi, chunki u yerda xatoni qanday qayta ishlash kerakligini belgilaydigan ma'lumot yoki mantiq sizning kodingiz kontekstidagidan ko'proq bo'lishi mumkin.

Masalan, 9-6-listingda fayldan foydalanuvchi nomini o'qiydigan funksiya ko'rsatilgan. Fayl mavjud bo'lmasa yoki uni o'qib bo'lmasa, bu funksiya o'sha xatolarni funksiyani chaqirgan kodga qaytaradi.

**Fayl nomi: src/main.rs**

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let username_file_result = File::open("hello.txt");

    let mut username_file = match username_file_result {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut username = String::new();

    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}
```

*9-6-listing: `match` yordamida xatolarni chaqiruvchi kodga qaytaradigan funksiya*

Bu funksiyani ancha qisqaroq yozish mumkin, lekin xatolar bilan ishlashni o'rganish uchun avval ko'p qismini qo'lda bajaramiz, oxirida qisqaroq usulini ko'rsatamiz. Avval funksiyaning qaytarish turiga qaraylik: `Result<String, io::Error>`. Bu funksiya `Result<T, E>` turidagi qiymatni qaytarishini, bunda `T` generic parametri aniq `String` turi bilan, `E` generic turi esa aniq `io::Error` turi bilan to'ldirilganini bildiradi.

Bu funksiya hech qanday muammosiz muvaffaqiyatli tugasa, uni chaqirgan kod `String` saqlaydigan `Ok` qiymatini oladi, bu shu funksiya fayldan o'qigan `username`. Bu funksiya biror muammoga duch kelsa, chaqiruvchi kod muammolar nima bo'lgani haqida ko'proq ma'lumot saqlaydigan `io::Error` instancei bor `Err` qiymatini oladi. Bu funksiyaning qaytarish turi sifatida `io::Error` ni tanladik, chunki funksiya tanasida chaqirayotgan va muvaffaqiyatsiz tugashi mumkin bo'lgan ikkala amal, ya'ni `File::open` funksiyasi va `read_to_string` metodi aynan shu turdagi xato qiymatini qaytaradi.

Funksiya tanasi `File::open` funksiyasini chaqirishdan boshlanadi. Keyin `Result` qiymatini 9-4-listingdagi `match` ga o'xshash `match` bilan qayta ishlaymiz. `File::open` muvaffaqiyatli tugasa, `file` pattern o'zgaruvchisidagi fayl handlei `username_file` o'zgaruvchan o'zgaruvchisidagi qiymatga aylanadi va funksiya davom etadi. `Err` holatida `panic!` ni chaqirish o'rniga, `return` kalit so'zi yordamida funksiyadan butunlay erta qaytamiz va `File::open` dan kelgan, endi `e` pattern o'zgaruvchisida turgan xato qiymatini shu funksiyaning xato qiymati sifatida chaqiruvchi kodga qaytaramiz.

Demak, `username_file` da fayl handlei bo'lsa, funksiya `username` o'zgaruvchisida yangi `String` yaratadi va fayl tarkibini `username` ga o'qish uchun `username_file` dagi fayl handleining `read_to_string` metodini chaqiradi. `read_to_string` metodi ham `Result` qaytaradi, chunki `File::open` muvaffaqiyatli bo'lsa ham, u muvaffaqiyatsiz tugashi mumkin. Shuning uchun bu `Result` ni qayta ishlashga yana bitta `match` kerak: `read_to_string` muvaffaqiyatli tugasa, funksiyamiz ham muvaffaqiyatli tugagan bo'ladi va endi `username` da turgan, fayldan o'qilgan foydalanuvchi nomini `Ok` ga o'rab qaytaramiz. `read_to_string` muvaffaqiyatsiz tugasa, xato qiymatini `File::open` qaytargan qiymatni qayta ishlagan `match` da qaytarganimizdek qaytaramiz. Biroq bu yerda ochiq `return` yozishimiz shart emas, chunki bu funksiyadagi oxirgi ifoda.

Keyin bu kodni chaqirgan kod foydalanuvchi nomi bor `Ok` qiymatini yoki `io::Error` bor `Err` qiymatini qayta ishlaydi. Bu qiymatlar bilan nima qilish chaqiruvchi kodning ixtiyorida. Masalan, chaqiruvchi kod `Err` qiymatini olsa, `panic!` ni chaqirib dasturni to'xtatishi, standart foydalanuvchi nomini ishlatishi yoki foydalanuvchi nomini fayldan emas, boshqa joydan qidirishi mumkin. Chaqiruvchi kod aslida nima qilmoqchi ekani haqida yetarlicha ma'lumotimiz yo'q, shuning uchun u to'g'ri qayta ishlashi uchun muvaffaqiyat yoki xato haqidagi hamma ma'lumotni yuqoriga uzatamiz.

Xatolarni yuqoriga uzatishning bu patterni Rustda shunchalik keng tarqalganki, buni osonlashtirish uchun Rust so'roq belgisi operatori `?` ni taqdim etadi.

<a id="a-shortcut-for-propagating-errors-the--operator"></a>

### Qisqa yo'l: `?` operatori

9-7-listingda `read_username_from_file` ning 9-6-listingdagi bilan bir xil ishlaydigan implementatsiyasi ko'rsatilgan, lekin bu implementatsiya `?` operatoridan foydalanadi.

**Fayl nomi: src/main.rs**

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username_file = File::open("hello.txt")?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}
```

*9-7-listing: `?` operatori yordamida xatolarni chaqiruvchi kodga qaytaradigan funksiya*

`Result` qiymatidan keyin qo'yilgan `?` 9-6-listingda `Result` qiymatlarini qayta ishlash uchun yozgan `match` ifodalarimiz bilan deyarli bir xil ishlaydigan qilib aniqlangan. `Result` qiymati `Ok` bo'lsa, `Ok` ichidagi qiymat shu ifodadan qaytadi va dastur davom etadi. Qiymat `Err` bo'lsa, xuddi `return` kalit so'zini ishlatganimizdek, `Err` butun funksiyadan qaytariladi, shunda xato qiymati chaqiruvchi kodga uzatiladi.

9-6-listingdagi `match` ifodasi qiladigan ish bilan `?` operatori qiladigan ish orasida farq bor: `?` operatori chaqirilgan xato qiymatlari standart kutubxonadagi `From` traitida aniqlangan `from` funksiyasidan o'tadi, bu funksiya qiymatlarni bir turdan boshqasiga aylantirish uchun ishlatiladi. `?` operatori `from` funksiyasini chaqirganda, olingan xato turi joriy funksiyaning qaytarish turida aniqlangan xato turiga aylantiriladi. Bu funksiya muvaffaqiyatsiz tugashining hamma yo'llarini ifodalash uchun bitta xato turini qaytarganda foydali, garchi uning qismlari ko'p xil sabablarga ko'ra muvaffaqiyatsiz tugashi mumkin bo'lsa ham.

Masalan, 9-7-listingdagi `read_username_from_file` funksiyasini o'zimiz aniqlagan `OurError` nomli maxsus xato turini qaytaradigan qilib o'zgartirishimiz mumkin. `io::Error` dan `OurError` instanceini yaratish uchun `impl From<io::Error> for OurError` ni ham aniqlasak, `read_username_from_file` tanasidagi `?` operatori chaqiruvlari `from` ni chaqiradi va funksiyaga boshqa kod qo'shmasdan xato turlarini aylantiradi.

9-7-listing kontekstida `File::open` chaqiruvi oxiridagi `?` `Ok` ichidagi qiymatni `username_file` o'zgaruvchisiga qaytaradi. Xato yuz bersa, `?` operatori butun funksiyadan erta qaytadi va istalgan `Err` qiymatini chaqiruvchi kodga beradi. `read_to_string` chaqiruvi oxiridagi `?` uchun ham xuddi shu gap o'rinli.

`?` operatori ko'p shablon kodni yo'qotadi va bu funksiya implementatsiyasini soddalashtiradi. 9-8-listingda ko'rsatilganidek, metod chaqiruvlarini `?` dan keyin darhol zanjir qilib ulab, bu kodni yanada qisqartirishimiz ham mumkin.

**Fayl nomi: src/main.rs**

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username = String::new();

    File::open("hello.txt")?.read_to_string(&mut username)?;

    Ok(username)
}
```

*9-8-listing: `?` operatoridan keyin metod chaqiruvlarini zanjir qilib ulash*

`username` dagi yangi `String` ni yaratishni funksiya boshiga ko'chirdik, bu qismi o'zgarmadi. `username_file` o'zgaruvchisini yaratish o'rniga, `read_to_string` chaqiruvini to'g'ridan-to'g'ri `File::open("hello.txt")?` natijasiga uladik. `read_to_string` chaqiruvi oxirida `?` hali ham bor va `File::open` ham, `read_to_string` ham muvaffaqiyatli bo'lganda, xato qaytarish o'rniga hali ham `username` bor `Ok` qiymatini qaytaramiz. Bajaradigan ishi yana 9-6-listing va 9-7-listingdagi bilan bir xil, bu shunchaki yozishning boshqacha, qulayroq usuli.

9-9-listing `fs::read_to_string` yordamida buni yanada qisqartirish usulini ko'rsatadi.

**Fayl nomi: src/main.rs**

```rust
use std::fs;
use std::io;

fn read_username_from_file() -> Result<String, io::Error> {
    fs::read_to_string("hello.txt")
}
```

*9-9-listing: Faylni ochib, keyin o'qish o'rniga `fs::read_to_string` dan foydalanish*

Faylni stringga o'qish ancha keng tarqalgan amal, shuning uchun standart kutubxona qulay `fs::read_to_string` funksiyasini taqdim etadi. U faylni ochadi, yangi `String` yaratadi, fayl tarkibini o'qiydi, tarkibni o'sha `String` ga joylaydi va uni qaytaradi. Albatta, `fs::read_to_string` dan foydalanish xatolar bilan ishlashning hammasini tushuntirishga imkon bermaydi, shuning uchun avval uzunroq yo'ldan bordik.

### `?` operatorini qayerda ishlatish mumkin

`?` operatoridan faqat qaytarish turi `?` ishlatilgan qiymatga mos keladigan funksiyalarda foydalanish mumkin. Buning sababi, `?` operatori 9-6-listingda yozgan `match` ifodamiz kabi, funksiyadan qiymatni erta qaytarishni bajaradigan qilib aniqlangan. 9-6-listingda `match` `Result` qiymatini ishlatgan va erta qaytish tarmog'i `Err(e)` qiymatini qaytargan edi. Shu `return` ga mos kelishi uchun funksiyaning qaytarish turi `Result` bo'lishi kerak.

9-10-listingda, qaytarish turi biz `?` ishlatayotgan qiymat turiga mos kelmaydigan `main` funksiyasida `?` operatorini ishlatsak, qanday xato olishimizni ko'ramiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use std::fs::File;

fn main() {
    let greeting_file = File::open("hello.txt")?;
}
```

*9-10-listing: `()` qaytaradigan `main` funksiyasida `?` dan foydalanishga urinish kompilyatsiya bo'lmaydi.*

Bu kod faylni ochadi, bu esa muvaffaqiyatsiz tugashi mumkin. `?` operatori `File::open` qaytargan `Result` qiymatidan keyin turibdi, lekin bu `main` funksiyasining qaytarish turi `Result` emas, `()`. Bu kodni kompilyatsiya qilganda quyidagi xato xabarini olamiz:

```console
$ cargo run
   Compiling error-handling v0.1.0 (file:///projects/error-handling)
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:4:48
  |
3 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
4 |     let greeting_file = File::open("hello.txt")?;
  |                                                ^ cannot use the `?` operator in a function that returns `()`
  |
help: consider adding return type
  |
3 ~ fn main() -> Result<(), Box<dyn std::error::Error>> {
4 |     let greeting_file = File::open("hello.txt")?;
5 +     Ok(())
  |

For more information about this error, try `rustc --explain E0277`.
error: could not compile `error-handling` (bin "error-handling") due to 1 previous error
```

Bu xato `?` operatoridan faqat `Result`, `Option` yoki `FromResidual` ni implement qiladigan boshqa turni qaytaradigan funksiyada foydalanish mumkinligini ko'rsatadi.

Xatoni tuzatishning ikki yo'li bor. Biri, bunga to'sqinlik qiladigan cheklovlar bo'lmasa, funksiyangizning qaytarish turini `?` operatorini ishlatayotgan qiymatga mos keladigan qilib o'zgartirish. Ikkinchisi, `Result<T, E>` ni mos keladigan usulda qayta ishlash uchun `match` yoki `Result<T, E>` metodlaridan birini ishlatish.

Xato xabarida `?` ni `Option<T>` qiymatlari bilan ham ishlatish mumkinligi aytilgan. `Result` da `?` ishlatgandagi kabi, `Option` da `?` ni faqat `Option` qaytaradigan funksiyada ishlatish mumkin. `Option<T>` da chaqirilgan `?` operatorining xatti-harakati `Result<T, E>` da chaqirilgandagiga o'xshaydi: qiymat `None` bo'lsa, `None` shu nuqtada funksiyadan erta qaytariladi. Qiymat `Some` bo'lsa, `Some` ichidagi qiymat ifodaning natijaviy qiymati bo'ladi va funksiya davom etadi. 9-11-listingda berilgan matn birinchi qatorining oxirgi belgisini topadigan funksiya misoli bor.

```rust
fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}
```

*9-11-listing: `Option<T>` qiymatida `?` operatoridan foydalanish*

Bu funksiya `Option<char>` qaytaradi, chunki u yerda belgi bo'lishi ham, bo'lmasligi ham mumkin. Bu kod `text` string slice argumentini oladi va uning `lines` metodini chaqiradi, u stringdagi qatorlar bo'yicha iterator qaytaradi. Bu funksiya birinchi qatorni tekshirmoqchi bo'lgani uchun, iteratordan birinchi qiymatni olish maqsadida unda `next` ni chaqiradi. `text` bo'sh string bo'lsa, bu `next` chaqiruvi `None` qaytaradi, bunday holda `?` yordamida to'xtab, `last_char_of_first_line` dan `None` qaytaramiz. `text` bo'sh string bo'lmasa, `next` `text` dagi birinchi qatorning string slicei bor `Some` qiymatini qaytaradi.

`?` string sliceni ajratib oladi va belgilari bo'yicha iterator olish uchun o'sha string sliceda `chars` ni chaqirishimiz mumkin. Bizni bu birinchi qatordagi oxirgi belgi qiziqtiradi, shuning uchun iteratordagi oxirgi elementni qaytarish uchun `last` ni chaqiramiz. Bu `Option`, chunki birinchi qator bo'sh string bo'lishi mumkin, masalan, `text` bo'sh qatordan boshlanib, boshqa qatorlarida belgilar bo'lsa, `"\nhi"` dagi kabi. Biroq birinchi qatorda oxirgi belgi bo'lsa, u `Some` variantida qaytariladi. O'rtadagi `?` operatori bu mantiqni ixcham ifodalash usulini beradi va funksiyani bitta qatorda yozishga imkon yaratadi. `Option` da `?` operatorini ishlata olmaganimizda, bu mantiqni ko'proq metod chaqiruvlari yoki `match` ifodasi yordamida yozishimiz kerak bo'lardi.

E'tibor bering, `Result` qaytaradigan funksiyada `Result` ga `?` operatorini, `Option` qaytaradigan funksiyada `Option` ga `?` operatorini ishlatish mumkin, lekin ularni aralashtirib bo'lmaydi. `?` operatori `Result` ni `Option` ga yoki aksincha avtomatik aylantirmaydi. Bunday hollarda aylantirishni ochiq bajarish uchun `Result` dagi `ok` metodi yoki `Option` dagi `ok_or` metodi kabi metodlardan foydalanishingiz mumkin.

Shu paytgacha ishlatgan hamma `main` funksiyalarimiz `()` qaytaradi. `main` funksiyasi maxsus, chunki u bajariladigan dasturning kirish va chiqish nuqtasi va dastur kutilgandek ishlashi uchun uning qaytarish turi qanday bo'lishi mumkinligiga cheklovlar bor.

Yaxshiyamki, `main` `Result<(), E>` ham qaytara oladi. 9-12-listingda 9-10-listingdagi kod bor, lekin `main` ning qaytarish turini `Result<(), Box<dyn Error>>` ga o'zgartirdik va oxiriga qaytariladigan qiymat `Ok(())` ni qo'shdik. Endi bu kod kompilyatsiya bo'ladi.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::error::Error;
use std::fs::File;

fn main() -> Result<(), Box<dyn Error>> {
    let greeting_file = File::open("hello.txt")?;

    Ok(())
}
```

*9-12-listing: `main` ni `Result<(), E>` qaytaradigan qilib o'zgartirish `Result` qiymatlarida `?` operatoridan foydalanish imkonini beradi.*

`Box<dyn Error>` turi trait object, bu haqda 18-bobning [“Umumiy xatti-harakatni trait objectlar bilan abstraksiyalash”][trait-objects] bo'limida gaplashamiz. Hozircha `Box<dyn Error>` ni “istalgan turdagi xato” deb o'qishingiz mumkin. Xato turi `Box<dyn Error>` bo'lgan `main` funksiyasida `Result` qiymatiga `?` ishlatishga ruxsat bor, chunki u istalgan `Err` qiymatini erta qaytarishga yo'l beradi. Bu `main` funksiyasining tanasi faqat `std::io::Error` turidagi xatolarni qaytarsa ham, `Box<dyn Error>` ko'rsatilgani uchun `main` tanasiga boshqa xatolarni qaytaradigan kod qo'shilsa ham bu signatura to'g'ri bo'lib qolaveradi.

`main` funksiyasi `Result<(), E>` qaytarganda, `main` `Ok(())` qaytarsa, bajariladigan fayl `0` qiymati bilan, `main` `Err` qiymatini qaytarsa, noldan farqli qiymat bilan tugaydi. C da yozilgan bajariladigan fayllar tugaganda butun sonlar qaytaradi: muvaffaqiyatli tugagan dasturlar `0` butun sonini, xato bilan tugagan dasturlar esa `0` dan boshqa butun sonni qaytaradi. Shu kelishuvga mos bo'lish uchun Rust ham bajariladigan fayllardan butun sonlar qaytaradi.

`main` funksiyasi [`std::process::Termination` traitini][termination] implement qiladigan istalgan turni qaytarishi mumkin. Bu traitda `ExitCode` qaytaradigan `report` funksiyasi bor. O'z turlaringiz uchun `Termination` traitini implement qilish haqida ko'proq ma'lumot olish uchun standart kutubxona hujjatlariga murojaat qiling.

Endi `panic!` ni chaqirish yoki `Result` qaytarish tafsilotlarini muhokama qilganimizdan keyin, qaysi holatda qaysi birini ishlatish mosligini qanday hal qilish mavzusiga qaytamiz.

[handle_failure]: ch02-00-guessing-game-tutorial.md#handling-potential-failure-with-result
[trait-objects]: ch18-02-trait-objects.md#using-trait-objects-to-abstract-over-shared-behavior
[termination]: https://doc.rust-lang.org/std/process/trait.Termination.html

---

[← 9.1. `panic!` va tuzatib bo'lmaydigan xatolar](ch09-01-unrecoverable-errors-with-panic.md) | [Mundarija](README.md) | [9.3. `panic!` qilish kerakmi yoki `panic!` qilmaslikmi? →](ch09-03-to-panic-or-not-to-panic.md)
