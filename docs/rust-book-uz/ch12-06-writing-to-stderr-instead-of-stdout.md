# 12.6. Xatolarni standart xato oqimiga yo'naltirish

Hozir hamma natijalarimizni terminalga `println!` makrosi yordamida yozyapmiz. Ko'pchilik terminallarda ikki xil chiqish bor: umumiy ma'lumot uchun *standart chiqish* (`stdout`) va xato xabarlari uchun *standart xato oqimi* (`stderr`). Bu farq foydalanuvchilarga dasturning muvaffaqiyatli natijasini faylga yo'naltirib, xato xabarlarini baribir ekranga chiqarishni tanlash imkonini beradi.

`println!` makrosi faqat standart chiqishga chiqara oladi, shuning uchun standart xato oqimiga chiqarishda boshqa narsadan foydalanishimiz kerak.

## Xatolar qayerga yozilayotganini tekshirish

Avval `minigrep` chiqaradigan matn, jumladan biz standart xato oqimiga yozmoqchi bo'lgan xato xabarlari ham, hozir standart chiqishga qanday yozilayotganini kuzatamiz. Buning uchun standart chiqish oqimini faylga yo'naltiramiz va ataylab xato keltirib chiqaramiz. Standart xato oqimini yo'naltirmaymiz, shuning uchun standart xato oqimiga yuborilgan har qanday matn ekranda ko'rinishda davom etadi.

Buyruqlar qatori dasturlari xato xabarlarini standart xato oqimiga yuborishi kerak, shunda standart chiqish oqimini faylga yo'naltirsak ham, xato xabarlarini ekranda ko'ra olamiz. Dasturimiz hozir bunga amal qilmayapti: u xato xabarini buning o'rniga faylga saqlashini hozir ko'ramiz!

Bu xatti-harakatni ko'rsatish uchun dasturni `>` va standart chiqish oqimini yo'naltirmoqchi bo'lgan *output.txt* fayl yo'li bilan ishga tushiramiz. Hech qanday argument bermaymiz, bu xatoga olib kelishi kerak:

```console
$ cargo run > output.txt
```

`>` sintaksisi shellga standart chiqish tarkibini ekran o'rniga *output.txt* ga yozishni aytadi. Ekranga chiqishini kutgan xato xabarimizni ko'rmadik, demak, u faylga tushgan bo'lishi kerak. *output.txt* da mana bular bor:

```text
Problem parsing arguments: not enough arguments
```

Ha, xato xabarimiz standart chiqishga chiqarilyapti. Bunday xato xabarlari standart xato oqimiga chiqarilgani ancha foydali, shunda faylga faqat muvaffaqiyatli ishlagandagi ma'lumot tushadi. Buni o'zgartiramiz.

## Xatolarni standart xato oqimiga chiqarish

Xato xabarlari qanday chiqarilishini o'zgartirish uchun 12-24-listingdagi koddan foydalanamiz. Shu bobda avvalroq qilgan refaktoringimiz tufayli xato xabarlarini chiqaradigan hamma kod bitta funksiyada, `main` da turibdi. Standart kutubxona standart xato oqimiga chiqaradigan `eprintln!` makrosini taqdim etadi, shuning uchun xatolarni chiqarish uchun `println!` ni chaqirgan ikkita joyimizni `eprintln!` dan foydalanadigan qilib o'zgartiramiz.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
```

*12-24-listing: `eprintln!` yordamida xato xabarlarini standart chiqish o'rniga standart xato oqimiga yozish*

Endi dasturni xuddi avvalgidek, hech qanday argumentsiz va standart chiqishni `>` bilan yo'naltirib, yana ishga tushiramiz:

```console
$ cargo run > output.txt
Problem parsing arguments: not enough arguments
```

Endi xatoni ekranda ko'ramiz va *output.txt* da hech narsa yo'q, bu buyruqlar qatori dasturlaridan kutadigan xatti-harakatimiz.

Dasturni xatoga olib kelmaydigan argumentlar bilan, lekin standart chiqishni baribir faylga yo'naltirib, yana ishga tushiramiz, mana bunday:

```console
$ cargo run -- to poem.txt > output.txt
```

Terminalda hech qanday natija ko'rmaymiz, *output.txt* da esa natijalarimiz bo'ladi:

**Fayl nomi: output.txt**

```text
Are you nobody, too?
How dreary to be somebody!
```

Bu endi muvaffaqiyatli natija uchun standart chiqishdan, xatolar uchun esa standart xato oqimidan o'rinli foydalanayotganimizni ko'rsatadi.

## Xulosa

Bu bobda shu paytgacha o'rgangan ba'zi asosiy tushunchalaringiz takrorlandi va Rustda keng tarqalgan kirish/chiqish amallarini qanday bajarish ko'rib chiqildi. Buyruqlar qatori argumentlari, fayllar, muhit o'zgaruvchilari va xatolarni chiqarish uchun `eprintln!` makrosidan foydalanib, endi buyruqlar qatori ilovalarini yozishga tayyorsiz. Oldingi boblardagi tushunchalar bilan birga, kodingiz yaxshi tashkil qilingan bo'ladi, ma'lumotni mos ma'lumot tuzilmalarida samarali saqlaydi, xatolarni yaxshi qayta ishlaydi va yaxshi testlangan bo'ladi.

Keyin Rustning funksional tillar ta'sirida paydo bo'lgan ba'zi imkoniyatlarini o'rganamiz: closurelar va iteratorlar.

---

[← 12.5. Muhit o'zgaruvchilari bilan ishlash](ch12-05-working-with-environment-variables.md) | [Mundarija](README.md) | [13-bob. Funksional til imkoniyatlari: iteratorlar va closurelar →](ch13-00-functional-features.md)
