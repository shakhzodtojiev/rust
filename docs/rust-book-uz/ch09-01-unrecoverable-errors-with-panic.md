# 9.1. `panic!` va tuzatib bo'lmaydigan xatolar

Ba'zan kodingizda yomon narsalar yuz beradi va bu haqda hech narsa qilolmaysiz. Bunday hollar uchun Rustda `panic!` makrosi bor. Amalda panicni ikki yo'l bilan keltirib chiqarish mumkin: kodimizni panic qildiradigan amal bajarish (masalan, massivga oxiridan keyingi joydan murojaat qilish) yoki `panic!` makrosini ochiq chaqirish. Ikkala holda ham dasturimizda panic yuz beradi. Standart holatda bu paniclar xato xabarini chiqaradi, stackni ortga o'raydi (unwind), tozalaydi va dasturni tugatadi. Muhit o'zgaruvchisi yordamida, panic manbasini topish osonroq bo'lishi uchun, panic yuz berganda Rust chaqiruvlar stackini ko'rsatadigan qilishingiz ham mumkin.

> ## Panicga javoban stackni yechish (unwinding) yoki darhol to'xtash (aborting)
>
> Standart holatda panic yuz berganda dastur *unwinding* (stackni ortga o'rash) ni boshlaydi, ya'ni Rust stack bo'ylab orqaga yurib, uchragan har bir funksiyaning ma'lumotini tozalaydi. Biroq orqaga yurish va tozalash ko'p ish. Shuning uchun Rust muqobilini, ya'ni tozalamasdan dasturni darhol tugatadigan *aborting* (birdan to'xtatish) ni tanlash imkonini beradi.
>
> Dastur ishlatayotgan xotirani keyin operatsion tizim tozalashi kerak bo'ladi. Loyihangizda natijaviy binary faylni imkon qadar kichik qilish kerak bo'lsa, *Cargo.toml* faylingizdagi tegishli `[profile]` bo'limlariga `panic = 'abort'` ni qo'shib, panic yuz berganda unwinding o'rniga abortingga o'tishingiz mumkin. Masalan, release rejimida panic bo'lganda abort qilmoqchi bo'lsangiz, buni qo'shing:
>
> ```toml
> [profile.release]
> panic = 'abort'
> ```

Oddiy dasturda `panic!` ni chaqirib ko'ramiz:

**Fayl nomi: src/main.rs**

<img src="img/ferris/panics.svg" width="50" alt="Ferris"> *Bu kod panic qiladi!*

```rust
fn main() {
    panic!("crash and burn");
}
```

Dasturni ishga tushirsangiz, taxminan quyidagini ko'rasiz:

```console
$ cargo run
   Compiling panic v0.1.0 (file:///projects/panic)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s
     Running `target/debug/panic`

thread 'main' (6018279) panicked at src/main.rs:2:5:
crash and burn
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

`panic!` chaqiruvi oxirgi ikki qatordagi xato xabarini keltirib chiqaradi. Birinchi qator panic xabarimizni va manba kodimizda panic yuz bergan joyni ko'rsatadi: *src/main.rs:2:5* bu *src/main.rs* faylimizning ikkinchi qatori, beshinchi belgisi ekanini bildiradi.

Bu holda ko'rsatilgan qator bizning kodimizga tegishli va o'sha qatorga borsak, `panic!` makrosining chaqiruvini ko'ramiz. Boshqa hollarda `panic!` chaqiruvi bizning kodimiz chaqiradigan kodda bo'lishi mumkin. Bunda xato xabaridagi fayl nomi va qator raqami bizning kodimizning oxir-oqibat `panic!` chaqiruviga olib kelgan qatori emas, `panic!` makrosi chaqirilgan boshqa birovning kodi bo'ladi.

Kodimizning qaysi qismi muammoni keltirib chiqarayotganini aniqlash uchun `panic!` chaqiruvi kelib chiqqan funksiyalarning backtraceidan foydalanishimiz mumkin. `panic!` backtraceidan qanday foydalanishni tushunish uchun boshqa misolni ko'rib chiqamiz va `panic!` chaqiruvi kodimiz makrosni bevosita chaqirgani uchun emas, kodimizdagi bug tufayli kutubxonadan kelganda qanday bo'lishini ko'ramiz. 9-1-listingda vectorda yaroqli indekslar oralig'idan tashqaridagi indeksga murojaat qilishga urinadigan kod bor.

**Fayl nomi: src/main.rs**

<img src="img/ferris/panics.svg" width="50" alt="Ferris"> *Bu kod panic qiladi!*

```rust
fn main() {
    let v = vec![1, 2, 3];

    v[99];
}
```

*9-1-listing: Vector oxiridan keyingi elementga murojaat qilishga urinish, bu `panic!` chaqiruvini keltirib chiqaradi*

Bu yerda vectorimizning 100-elementiga murojaat qilishga urinyapmiz (u 99-indeksda turadi, chunki indekslash noldan boshlanadi), lekin vectorda faqat uchta element bor. Bunday vaziyatda Rust panic qiladi. `[]` element qaytarishi kerak, lekin yaroqsiz indeks bersangiz, Rust bu yerda qaytara oladigan to'g'ri element yo'q.

C da ma'lumot tuzilmasi oxiridan keyingi joyni o'qishga urinish aniqlanmagan xatti-harakat. Ma'lumot tuzilmasida o'sha elementga to'g'ri keladigan xotira joyida nima bo'lsa, shuni olishingiz mumkin, garchi bu xotira o'sha tuzilmaga tegishli bo'lmasa ham. Bu *buferdan ortiqcha o'qish* (buffer overread) deb ataladi va hujumchi indeksni boshqarib, ma'lumot tuzilmasidan keyin saqlangan, o'qishiga ruxsat berilmasligi kerak bo'lgan ma'lumotni o'qiy olsa, xavfsizlik zaifliklariga olib kelishi mumkin.

Dasturingizni bunday zaifliklardan himoya qilish uchun, mavjud bo'lmagan indeksdagi elementni o'qimoqchi bo'lsangiz, Rust bajarilishni to'xtatadi va davom etishdan bosh tortadi. Sinab ko'ramiz:

```console
$ cargo run
   Compiling panic v0.1.0 (file:///projects/panic)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s
     Running `target/debug/panic`

thread 'main' (6017887) panicked at src/main.rs:4:6:
index out of bounds: the len is 3 but the index is 99
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Bu xato *main.rs* ning 4-qatorini ko'rsatadi, u yerda `v` dagi vectorning 99-indeksiga murojaat qilishga urinyapmiz.

`note:` qatori xatoni aynan nima keltirib chiqarganining backtraceini olish uchun `RUST_BACKTRACE` muhit o'zgaruvchisini o'rnatish mumkinligini aytadi. *Backtrace* shu nuqtaga yetguncha chaqirilgan hamma funksiyalar ro'yxati. Rustda backtracelar boshqa tillardagidek ishlaydi: backtraceni o'qishning kaliti tepadan boshlab, o'zingiz yozgan fayllarni ko'rguningizcha o'qish. Muammo aynan o'sha joyda paydo bo'lgan. O'sha joydan yuqoridagi qatorlar kodingiz chaqirgan kod, pastdagi qatorlar esa kodingizni chaqirgan kod. Bu oldingi va keyingi qatorlarda Rustning asosiy kodi, standart kutubxona kodi yoki siz ishlatayotgan cratelar bo'lishi mumkin. `RUST_BACKTRACE` muhit o'zgaruvchisiga `0` dan boshqa istalgan qiymatni berib, backtrace olib ko'ramiz. 9-2-listingda siz ko'radiganga o'xshash natija berilgan.

```console
$ RUST_BACKTRACE=1 cargo run
thread 'main' panicked at src/main.rs:4:6:
index out of bounds: the len is 3 but the index is 99
stack backtrace:
   0: rust_begin_unwind
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/std/src/panicking.rs:692:5
   1: core::panicking::panic_fmt
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:75:14
   2: core::panicking::panic_bounds_check
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:273:5
   3: <usize as core::slice::index::SliceIndex<[T]>>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:274:10
   4: core::slice::index::<impl core::ops::index::Index<I> for [T]>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:16:9
   5: <alloc::vec::Vec<T,A> as core::ops::index::Index<I>>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:3361:9
   6: panic::main
             at ./src/main.rs:4:6
   7: core::ops::function::FnOnce::call_once
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
```

*9-2-listing: `RUST_BACKTRACE` muhit o'zgaruvchisi o'rnatilganda ko'rsatiladigan, `panic!` chaqiruvi hosil qilgan backtrace*

Natija ancha uzun! Siz ko'radigan aniq natija operatsion tizimingiz va Rust versiyangizga qarab farq qilishi mumkin. Bu ma'lumotli backtracelarni olish uchun debug belgilari (debug symbols) yoqilgan bo'lishi shart. `cargo build` yoki `cargo run` ni bu yerdagidek `--release` flagisiz ishlatganda debug belgilari standart holatda yoqilgan.

9-2-listingdagi natijada backtracening 6-qatori loyihamizda muammoni keltirib chiqarayotgan qatorni ko'rsatadi: *src/main.rs* ning 4-qatori. Dasturimiz panic qilishini xohlamasak, tekshiruvni biz yozgan fayl tilga olingan birinchi qator ko'rsatayotgan joydan boshlashimiz kerak. Panic qiladigan kodni ataylab yozgan 9-1-listingda panicni tuzatish yo'li vector indekslari oralig'idan tashqaridagi elementni so'ramaslik. Kelajakda kodingiz panic qilsa, panicni keltirib chiqargan kod qanday qiymatlar bilan qanday amal bajarayotganini va buning o'rniga nima qilishi kerakligini aniqlashingiz kerak bo'ladi.

`panic!` ga hamda xato holatlarida `panic!` ni qachon ishlatish va qachon ishlatmaslik kerakligiga shu bobning keyinroq keladigan [“`panic!` qilish kerakmi yoki `panic!` qilmaslikmi?”][to-panic-or-not-to-panic] bo'limida qaytamiz. Keyin `Result` yordamida xatodan qanday tiklanishni ko'rib chiqamiz.

[to-panic-or-not-to-panic]: ch09-03-to-panic-or-not-to-panic.md#to-panic-or-not-to-panic

---

[← 9-bob. Xatolar bilan ishlash](ch09-00-error-handling.md) | [Mundarija](README.md) | [9.2. `Result` va tuzatib bo'ladigan xatolar →](ch09-02-recoverable-errors-with-result.md)
