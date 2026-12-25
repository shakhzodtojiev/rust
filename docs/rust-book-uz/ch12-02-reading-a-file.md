# 12.2. Faylni o'qish

Endi `file_path` argumentida ko'rsatilgan faylni o'qish funksionalligini qo'shamiz. Avval uni sinash uchun namunaviy fayl kerak: bir nechta qatorda ozgina matni va ba'zi takrorlanadigan so'zlari bor fayldan foydalanamiz. 12-3-listingda juda mos keladigan Emily Dickinson she'ri bor! Loyihangizning ildiz papkasida *poem.txt* nomli fayl yarating va unga “I'm Nobody! Who are you?” she'rini kiriting.

**Fayl nomi: poem.txt**

```text
I'm nobody! Who are you?
Are you nobody, too?
Then there's a pair of us - don't tell!
They'd banish us, you know.

How dreary to be somebody!
How public, like a frog
To tell your name the livelong day
To an admiring bog!
```

*12-3-listing: Emily Dickinsonning she'ri yaxshi test misoli bo'ladi.*

Matn joyida bo'lgach, 12-4-listingda ko'rsatilganidek, *src/main.rs* ni tahrirlab, faylni o'qiydigan kodni qo'shing.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::env;
use std::fs;

fn main() {
    // --snip--
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}
```

*12-4-listing: Ikkinchi argumentda ko'rsatilgan fayl tarkibini o'qish*

Avval `use` statementi bilan standart kutubxonaning tegishli qismini olib kiramiz: fayllar bilan ishlash uchun `std::fs` kerak.

`main` da yangi `fs::read_to_string` statementi `file_path` ni oladi, shu faylni ochadi va fayl tarkibi bor `std::io::Result<String>` turidagi qiymatni qaytaradi.

Shundan keyin, dastur shu paytgacha ishlayotganini tekshirish uchun fayl o'qilgandan so'ng `contents` qiymatini chiqaradigan vaqtinchalik `println!` statementini yana qo'shamiz.

Bu kodni birinchi buyruqlar qatori argumenti sifatida istalgan string (chunki qidiruv qismini hali yozmaganmiz) va ikkinchi argument sifatida *poem.txt* fayli bilan ishga tushiramiz:

```console
$ cargo run -- the poem.txt
   Compiling minigrep v0.1.0 (file:///projects/minigrep)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.0s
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

Ajoyib! Kod faylni o'qidi va tarkibini chiqardi. Lekin kodning bir nechta kamchiligi bor. Hozir `main` funksiyasi bir nechta vazifani bajaradi: odatda har bir funksiya faqat bitta g'oya uchun javobgar bo'lsa, funksiyalar tushunarliroq va ularni qo'llab-quvvatlash osonroq bo'ladi. Boshqa muammo shuki, xatolarni imkon qadar yaxshi qayta ishlamayapmiz. Dastur hali kichik, shuning uchun bu kamchiliklar katta muammo emas, lekin dastur o'sgani sari ularni toza tuzatish qiyinlashadi. Dastur ishlab chiqishda refaktoringni erta boshlash yaxshi amaliyot, chunki kam miqdordagi kodni refaktoring qilish ancha oson. Keyin shu ish bilan shug'ullanamiz.

---

[← 12.1. Buyruqlar qatori argumentlarini qabul qilish](ch12-01-accepting-command-line-arguments.md) | [Mundarija](README.md) | [12.3. Modullilik va xatolar bilan ishlashni yaxshilash uchun refaktoring →](ch12-03-improving-error-handling-and-modularity.md)
