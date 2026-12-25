# 1.2. Hello, World!

Rustni o'rnatdingiz, endi birinchi Rust dasturingizni yozish vaqti keldi. Yangi til o'rganishda ekranga `Hello, world!` matnini chiqaradigan kichik dastur yozish an'anaga aylangan, biz ham shunday qilamiz!

> Eslatma: bu kitob buyruqlar qatori bilan umumiy tanishligingizni nazarda tutadi. Rust qaysi muharrir yoki vositalardan foydalanishingiz va kodingiz qayerda turishiga alohida talab qo'ymaydi. Shuning uchun buyruqlar qatori o'rniga IDE ishlatishni afzal ko'rsangiz, bemalol sevimli IDEingizdan foydalaning. Hozir ko'plab IDElar Rustni ma'lum darajada qo'llab-quvvatlaydi, tafsilotlarni IDE hujjatlaridan ko'ring. Rust jamoasi `rust-analyzer` orqali IDElarda ajoyib qo'llab-quvvatlashni ta'minlashga e'tibor qaratib kelmoqda. Batafsil ma'lumot [D ilovada][devtools].

## Loyiha papkasini tayyorlash

Avval Rust kodingizni saqlaydigan papka yaratasiz. Kod qayerda turishi Rust uchun ahamiyatsiz, lekin bu kitobdagi mashq va loyihalar uchun uy papkangizda *projects* papkasini yaratib, hamma loyihalaringizni o'sha yerda saqlashni tavsiya qilamiz.

Terminalni ochib, *projects* papkasini va uning ichida “Hello, world!” loyihasi uchun papka yaratish uchun quyidagi buyruqlarni kiriting.

Linux, macOS va Windowsdagi PowerShellda:

```console
$ mkdir ~/projects
$ cd ~/projects
$ mkdir hello_world
$ cd hello_world
```

Windows CMDda:

```cmd
> mkdir "%USERPROFILE%\projects"
> cd /d "%USERPROFILE%\projects"
> mkdir hello_world
> cd hello_world
```

<a id="rust-program-basics"></a>

## Rust dasturi asoslari

Endi yangi manba fayl yarating va uni *main.rs* deb nomlang. Rust fayllari har doim *.rs* kengaytmasi bilan tugaydi. Fayl nomida bir nechta so'z ishlatsangiz, odatda ular pastki chiziq bilan ajratiladi. Masalan, *helloworld.rs* emas, *hello_world.rs* deb yozing.

Endi hozirgina yaratgan *main.rs* faylini oching va 1-1-listingdagi kodni yozing.

**Fayl nomi: main.rs**

```rust
fn main() {
    println!("Hello, world!");
}
```

*1-1-listing: `Hello, world!` matnini chiqaradigan dastur*

Faylni saqlang va terminalda *~/projects/hello_world* papkasiga qayting. Linux yoki macOSda faylni kompilyatsiya qilish va ishga tushirish uchun quyidagi buyruqlarni kiriting:

```console
$ rustc main.rs
$ ./main
Hello, world!
```

Windowsda `./main` o'rniga `.\main` buyrug'ini kiriting:

```powershell
> rustc main.rs
> .\main
Hello, world!
```

Operatsion tizimingiz qaysi bo'lishidan qat'i nazar, terminalda `Hello, world!` matni chiqishi kerak. Bu natijani ko'rmasangiz, yordam olish yo'llari uchun O'rnatish bo'limining [“Muammolarni bartaraf etish”][troubleshooting] qismiga qayting.

`Hello, world!` chiqqan bo'lsa, tabriklaymiz! Siz rasman Rust dasturini yozdingiz. Demak, endi siz Rust dasturchisisiz, xush kelibsiz!

## Rust dasturining tuzilishi

Bu “Hello, world!” dasturini batafsil ko'rib chiqamiz. Jumboqning birinchi bo'lagi:

```rust
fn main() {

}
```

Bu qatorlar `main` nomli funksiyani aniqlaydi. `main` funksiyasi alohida o'rin tutadi: har bir bajariladigan Rust dasturida doim birinchi bo'lib shu kod ishlaydi. Bu yerda birinchi qator parametri yo'q va hech narsa qaytarmaydigan `main` nomli funksiyani e'lon qiladi. Parametrlar bo'lganida, ular qavslar (`()`) ichiga yozilardi.

Funksiya tanasi `{}` ichiga olingan. Rust hamma funksiya tanalari jingalak qavslar ichida bo'lishini talab qiladi. Ochuvchi jingalak qavsni funksiya e'loni bilan bir qatorga, orasida bitta bo'sh joy qoldirib qo'yish yaxshi uslub hisoblanadi.

> Eslatma: hamma Rust loyihalarida bir xil uslubga amal qilmoqchi bo'lsangiz, kodni ma'lum uslubda formatlaydigan `rustfmt` nomli avtomatik vositadan foydalanishingiz mumkin (`rustfmt` haqida batafsil [D ilovada][devtools]). Rust jamoasi bu vositani `rustc` kabi standart Rust distributiviga qo'shgan, shuning uchun u kompyuteringizda allaqachon o'rnatilgan bo'lishi kerak!

`main` funksiyasining tanasida quyidagi kod bor:

```rust
println!("Hello, world!");
```

Bu kichik dasturdagi hamma ishni shu qator bajaradi: u ekranga matn chiqaradi. Bu yerda uchta muhim tafsilotga e'tibor bering.

Birinchidan, `println!` Rust makrosini chaqiradi. Agar u funksiyani chaqirganda edi, `println` deb (`!` belgisisiz) yozilardi. Rust makrolari Rust sintaksisini kengaytirish uchun kod hosil qiladigan kod yozish usuli. Ularni [20-bobda][ch20-macros] batafsilroq muhokama qilamiz. Hozircha shuni bilish kifoya: `!` belgisi oddiy funksiya emas, makro chaqirayotganingizni bildiradi va makrolar har doim ham funksiyalar bilan bir xil qoidalarga bo'ysunmaydi.

Ikkinchidan, siz `"Hello, world!"` stringini ko'ryapsiz. Bu stringni `println!` ga argument sifatida beramiz va u ekranga chiqariladi.

Uchinchidan, qatorni nuqtali vergul (`;`) bilan tugatamiz. U bu ifoda tugaganini va keyingisi boshlanishiga tayyorligini bildiradi. Rust kodidagi aksariyat qatorlar nuqtali vergul bilan tugaydi.

## Kompilyatsiya qilish va ishga tushirish

Siz hozirgina yangi yaratilgan dasturni ishga tushirdingiz, endi jarayonning har bir qadamini ko'rib chiqamiz.

Rust dasturini ishga tushirishdan oldin uni Rust kompilyatori bilan kompilyatsiya qilishingiz kerak. Buning uchun `rustc` buyrug'ini berib, unga manba faylingiz nomini uzatasiz, mana bunday:

```console
$ rustc main.rs
```

C yoki C++ tajribangiz bo'lsa, bu `gcc` yoki `clang` ga o'xshashini sezasiz. Muvaffaqiyatli kompilyatsiyadan keyin Rust bajariladigan binary faylni chiqaradi.

Linux, macOS va Windowsdagi PowerShellda bajariladigan faylni shellda `ls` buyrug'i bilan ko'rish mumkin:

```console
$ ls
main  main.rs
```

Linux va macOSda ikkita fayl ko'rasiz. Windowsdagi PowerShellda CMDda ko'rinadigan uchta faylning o'zini ko'rasiz. Windowsdagi CMDda esa quyidagini kiritasiz:

```cmd
> dir /B %= the /B option says to only show the file names =%
main.exe
main.pdb
main.rs
```

Bu yerda *.rs* kengaytmali manba kod fayli, bajariladigan fayl (Windowsda *main.exe*, qolgan hamma platformalarda *main*) va Windowsda debug ma'lumotlari saqlanadigan *.pdb* kengaytmali fayl ko'rinadi. Endi *main* yoki *main.exe* faylini quyidagicha ishga tushirasiz:

```console
$ ./main # or .\main on Windows
```

Agar *main.rs* faylingiz “Hello, world!” dasturi bo'lsa, bu qator terminalga `Hello, world!` matnini chiqaradi.

Ruby, Python yoki JavaScript kabi dinamik tillarga ko'proq o'rgangan bo'lsangiz, dasturni kompilyatsiya qilish va ishga tushirish alohida qadamlar ekani sizga notanish bo'lishi mumkin. Rust *oldindan kompilyatsiya qilinadigan* (ahead-of-time compiled) til. Ya'ni dasturni kompilyatsiya qilib, bajariladigan faylni boshqa odamga bersangiz, u Rust o'rnatilmagan bo'lsa ham uni ishga tushira oladi. Agar kimgadir *.rb*, *.py* yoki *.js* fayl bersangiz, unda mos ravishda Ruby, Python yoki JavaScript implementatsiyasi o'rnatilgan bo'lishi kerak. Lekin bu tillarda dasturni kompilyatsiya qilish va ishga tushirish uchun bitta buyruq yetarli. Til dizaynida har bir narsaning o'z bahosi bor.

Oddiy dasturlar uchun `rustc` bilan kompilyatsiya qilish yetarli, lekin loyihangiz o'sgani sari hamma sozlamalarni boshqarishni va kodingizni bo'lishishni osonlashtirishni xohlaysiz. Endi sizni haqiqiy Rust dasturlarini yozishga yordam beradigan Cargo vositasi bilan tanishtiramiz.

[troubleshooting]: ch01-01-installation.md#troubleshooting
[devtools]: appendix-04-useful-development-tools.md
[ch20-macros]: ch20-05-macros.md

---

[← 1.1. O'rnatish](ch01-01-installation.md) | [Mundarija](README.md) | [1.3. Hello, Cargo! →](ch01-03-hello-cargo.md)
