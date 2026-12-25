# 6.1. Enumni aniqlash

Structlar `width` va `height` maydonlari bor `Rectangle` kabi o'zaro bog'liq maydonlar va ma'lumotlarni birga guruhlash usulini beradi. Enumlar esa qiymat mumkin bo'lgan qiymatlar to'plamidan biri ekanini aytish usulini beradi. Masalan, `Rectangle` `Circle` va `Triangle` ham kiradigan mumkin bo'lgan shakllar to'plamidan biri ekanini aytmoqchi bo'lishimiz mumkin. Buning uchun Rust bu imkoniyatlarni enum sifatida ifodalashga yo'l beradi.

Kodda ifodalamoqchi bo'lishimiz mumkin bo'lgan bir vaziyatni olib, bu holda enumlar nega foydali va structlardan ko'ra mosroq ekanini ko'ramiz. Bizga IP manzillar bilan ishlash kerak deylik. Hozir IP manzillar uchun ikkita asosiy standart ishlatiladi: to'rtinchi va oltinchi versiya. Dasturimiz duch keladigan IP manzil uchun faqat shu imkoniyatlar borligi sababli, hamma mumkin bo'lgan variantlarni *sanab o'tishimiz* (enumerate) mumkin, enumeration nomi ham shundan kelib chiqqan.

Har qanday IP manzil to'rtinchi versiyada yoki oltinchi versiyada bo'lishi mumkin, lekin bir vaqtning o'zida ikkalasida emas. IP manzillarning bu xususiyati enum ma'lumot tuzilmasini mos qiladi, chunki enum qiymati o'z variantlaridan faqat bittasi bo'la oladi. To'rtinchi versiyadagi manzillar ham, oltinchi versiyadagilar ham mohiyatan IP manzillar, shuning uchun kod har qanday turdagi IP manzilga tegishli vaziyatlar bilan ishlaganda ular bir xil tur sifatida qaralishi kerak.

Bu tushunchani kodda `IpAddrKind` enumini aniqlab va IP manzilning mumkin bo'lgan turlari `V4` va `V6` ni sanab ifodalaymiz. Bular enumning variantlari:

```rust
enum IpAddrKind {
    V4,
    V6,
}
```

`IpAddrKind` endi kodimizning boshqa joylarida ishlata oladigan maxsus ma'lumot turi.

<a id="enum-values"></a>

## Enum qiymatlari

`IpAddrKind` ning ikkala variantining instancelarini quyidagicha yarata olamiz:

```rust,ignore
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
```

E'tibor bering, enum variantlari uning identifikatori nomlar fazosida turadi va ikkisini ajratish uchun qo'sh ikki nuqta ishlatamiz. Bu foydali, chunki endi `IpAddrKind::V4` va `IpAddrKind::V6` qiymatlarining ikkalasi ham bir xil turda: `IpAddrKind`. Masalan, istalgan `IpAddrKind` ni oladigan funksiya aniqlashimiz mumkin:

```rust,ignore
fn route(ip_kind: IpAddrKind) {}
```

Va bu funksiyani istalgan variant bilan chaqira olamiz:

```rust,ignore
    route(IpAddrKind::V4);
    route(IpAddrKind::V6);
```

Enumlardan foydalanishning yana ko'p afzalliklari bor. IP manzil turimiz haqida ko'proq o'ylasak, hozir haqiqiy IP manzil *ma'lumotini* saqlash usulimiz yo'q, faqat uning *turini* bilamiz. 5-bobda structlar haqida endigina o'rganganingizni hisobga olsak, bu masalani 6-1-listingda ko'rsatilganidek structlar bilan yechishga moyil bo'lishingiz mumkin.

```rust
    enum IpAddrKind {
        V4,
        V6,
    }

    struct IpAddr {
        kind: IpAddrKind,
        address: String,
    }

    let home = IpAddr {
        kind: IpAddrKind::V4,
        address: String::from("127.0.0.1"),
    };

    let loopback = IpAddr {
        kind: IpAddrKind::V6,
        address: String::from("::1"),
    };
```

*6-1-listing: IP manzil ma'lumotini va `IpAddrKind` variantini `struct` yordamida saqlash*

Bu yerda ikkita maydoni bor `IpAddr` structini aniqladik: `IpAddrKind` turidagi (oldin aniqlagan enumimiz) `kind` maydoni va `String` turidagi `address` maydoni. Bu structning ikkita instancei bor. Birinchisi `home`, uning `kind` maydonida `IpAddrKind::V4` qiymati va u bilan bog'langan `127.0.0.1` manzil ma'lumoti bor. Ikkinchi instance `loopback`. Uning `kind` qiymati `IpAddrKind` ning boshqa varianti `V6` va unga `::1` manzili bog'langan. `kind` va `address` qiymatlarini birlashtirish uchun structdan foydalandik, shunda endi variant qiymat bilan bog'langan.

Biroq xuddi shu tushunchani faqat enum bilan ifodalash ixchamroq: struct ichida enum o'rniga, ma'lumotni to'g'ridan-to'g'ri har bir enum variantiga joylay olamiz. `IpAddr` enumining bu yangi ta'rifi `V4` va `V6` variantlarining ikkalasida ham bog'langan `String` qiymatlari bo'lishini aytadi:

```rust
    enum IpAddr {
        V4(String),
        V6(String),
    }

    let home = IpAddr::V4(String::from("127.0.0.1"));

    let loopback = IpAddr::V6(String::from("::1"));
```

Ma'lumotni enumning har bir variantiga to'g'ridan-to'g'ri biriktiramiz, shuning uchun qo'shimcha struct kerak emas. Bu yerda enumlar qanday ishlashining yana bir tafsilotini ko'rish ham osonroq: biz aniqlagan har bir enum variantining nomi enum instanceini yaratadigan funksiyaga ham aylanadi. Ya'ni `IpAddr::V4()` `String` argumentini olib, `IpAddr` turidagi instanceni qaytaradigan funksiya chaqiruvi. Enumni aniqlash natijasida bu konstruktor funksiyasi avtomatik aniqlanadi.

Struct o'rniga enum ishlatishning yana bir afzalligi bor: har bir variantda bog'langan ma'lumotning turi va miqdori har xil bo'lishi mumkin. To'rtinchi versiyadagi IP manzillarda har doim qiymati 0 dan 255 gacha bo'lgan to'rtta sonli qism bo'ladi. `V4` manzillarini to'rtta `u8` qiymati sifatida saqlab, `V6` manzillarini esa bitta `String` qiymati sifatida ifodalamoqchi bo'lsak, buni struct bilan qila olmasdik. Enumlar bu holatni osonlikcha hal qiladi:

```rust
    enum IpAddr {
        V4(u8, u8, u8, u8),
        V6(String),
    }

    let home = IpAddr::V4(127, 0, 0, 1);

    let loopback = IpAddr::V6(String::from("::1"));
```

To'rtinchi va oltinchi versiyadagi IP manzillarni saqlash uchun ma'lumot tuzilmalarini aniqlashning bir nechta har xil usulini ko'rsatdik. Lekin ma'lum bo'lishicha, IP manzillarni saqlash va ularning qaysi turda ekanini ifodalash shunchalik keng tarqalganki, [standart kutubxonada biz foydalana oladigan tayyor ta'rif bor!][IpAddr] Standart kutubxona `IpAddr` ni qanday aniqlashini ko'ramiz. Unda biz aniqlagan va ishlatgan enum va variantlarning aynan o'zi bor, lekin u manzil ma'lumotini variantlar ichiga har bir variant uchun har xil aniqlangan ikkita turli struct ko'rinishida joylaydi:

```rust
struct Ipv4Addr {
    // --snip--
}

struct Ipv6Addr {
    // --snip--
}

enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}
```

Bu kod enum varianti ichiga istalgan turdagi ma'lumotni, masalan, stringlarni, son turlarini yoki structlarni joylash mumkinligini ko'rsatadi. Hatto boshqa enumni ham qo'shsa bo'ladi! Bundan tashqari, standart kutubxona turlari ko'pincha o'zingiz o'ylab topishingiz mumkin bo'lgandan ancha murakkab bo'lmaydi.

E'tibor bering, standart kutubxonada `IpAddr` ta'rifi bo'lsa ham, o'z ta'rifimizni ziddiyatsiz yaratib, ishlata olamiz, chunki standart kutubxona ta'rifini scopeimizga olib kirmaganmiz. Turlarni scopega olib kirish haqida 7-bobda batafsilroq gaplashamiz.

6-2-listingdagi yana bir enum misolini ko'ramiz: bunisining variantlariga har xil turlar joylangan.

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}
```

*6-2-listing: Har bir varianti har xil miqdor va turdagi qiymatlarni saqlaydigan `Message` enumi*

Bu enumning turlari har xil to'rtta varianti bor:

- `Quit`: u bilan hech qanday ma'lumot bog'lanmagan
- `Move`: structdagi kabi nomlangan maydonlari bor
- `Write`: bitta `String` ni o'z ichiga oladi
- `ChangeColor`: uchta `i32` qiymatini o'z ichiga oladi

6-2-listingdagi kabi variantlari bor enumni aniqlash har xil struct ta'riflarini yozishga o'xshaydi. Farqi shuki, enumda `struct` kalit so'zi ishlatilmaydi va hamma variantlar `Message` turi ostida birga guruhlangan. Quyidagi structlar yuqoridagi enum variantlari saqlaydigan ma'lumotni saqlashi mumkin edi:

```rust
struct QuitMessage; // unit struct
struct MoveMessage {
    x: i32,
    y: i32,
}
struct WriteMessage(String); // tuple struct
struct ChangeColorMessage(i32, i32, i32); // tuple struct
```

Lekin har biri o'z turiga ega bo'lgan turli structlardan foydalansak, bu xabar turlarining istalganini oladigan funksiyani 6-2-listingda aniqlangan va bitta tur bo'lgan `Message` enumidagi kabi oson aniqlay olmasdik.

Enumlar va structlar orasida yana bir o'xshashlik bor: `impl` yordamida structlarda metod aniqlay olganimiz kabi, enumlarda ham metod aniqlay olamiz. `Message` enumimizda aniqlashimiz mumkin bo'lgan `call` nomli metod:

```rust,ignore
    impl Message {
        fn call(&self) {
            // metod tanasi shu yerda aniqlanadi
        }
    }

    let m = Message::Write(String::from("hello"));
    m.call();
```

Metod tanasi metod chaqirilgan qiymatni olish uchun `self` dan foydalanadi. Bu misolda qiymati `Message::Write(String::from("hello"))` bo'lgan `m` o'zgaruvchisini yaratdik va `m.call()` ishlaganda `call` metodining tanasida `self` aynan shu bo'ladi.

Standart kutubxonadagi juda keng tarqalgan va foydali yana bir enumni ko'rib chiqamiz: `Option`.

## `Option` enumi

Bu bo'limda `Option` misoli ko'rib chiqiladi, u standart kutubxona aniqlagan yana bir enum. `Option` turi qiymat nimadir bo'lishi ham, hech narsa bo'lmasligi ham mumkin bo'lgan juda keng tarqalgan holatni ifodalaydi.

Masalan, bo'sh bo'lmagan ro'yxatdan birinchi elementni so'rasangiz, qiymat olasiz. Bo'sh ro'yxatdan birinchi elementni so'rasangiz, hech narsa olmaysiz. Bu tushunchani turlar tizimi orqali ifodalash kompilyator siz qayta ishlashingiz kerak bo'lgan hamma holatlarni qayta ishlaganingizni tekshira olishini bildiradi. Bu imkoniyat boshqa dasturlash tillarida nihoyatda keng tarqalgan buglarning oldini oladi.

Dasturlash tili dizayni haqida ko'pincha unga qanday imkoniyatlar kiritilganiga qarab o'ylashadi, lekin kiritilmagan imkoniyatlar ham muhim. Rustda ko'plab boshqa tillarda bor bo'lgan null imkoniyati yo'q. *Null* u yerda qiymat yo'qligini bildiradigan qiymat. Null bor tillarda o'zgaruvchilar har doim ikki holatdan birida bo'lishi mumkin: null yoki null emas.

Null ixtirochisi Toni Xoar (Tony Hoare) 2009-yildagi “Null References: The Billion Dollar Mistake” (Null referencelar: milliard dollarlik xato) nomli ma'ruzasida shunday degan:

> Men buni o'zimning milliard dollarlik xatom deb atayman. O'sha paytda men obyektga yo'naltirilgan tildagi referencelar uchun birinchi keng qamrovli turlar tizimini loyihalayotgan edim. Maqsadim referencelardan har qanday foydalanish mutlaqo xavfsiz bo'lishini, tekshiruvni esa kompilyator avtomatik bajarishini ta'minlash edi. Lekin null referenceni qo'shib qo'yish vasvasasiga qarshi tura olmadim, shunchaki uni implement qilish juda oson edi. Bu son-sanoqsiz xatolar, zaifliklar va tizim ishdan chiqishlariga olib keldi va ular so'nggi qirq yil ichida, ehtimol, milliard dollarlik azob va zarar keltirgandir.

Null qiymatlarning muammosi shundaki, null qiymatni null bo'lmagan qiymat sifatida ishlatmoqchi bo'lsangiz, qandaydir xato olasiz. Null yoki null emaslik xususiyati hamma joyga tarqalgani uchun bunday xatoga yo'l qo'yish nihoyatda oson.

Lekin null ifodalamoqchi bo'lgan tushuncha baribir foydali: null biror sababga ko'ra hozir yaroqsiz yoki yo'q bo'lgan qiymat.

Muammo aslida tushunchada emas, uning aynan shu implementatsiyasida. Shuning uchun Rustda nulllar yo'q, lekin qiymat borligi yoki yo'qligi tushunchasini ifodalay oladigan enum bor. Bu enum `Option<T>` bo'lib, [standart kutubxona uni quyidagicha aniqlaydi][option]:

```rust
enum Option<T> {
    None,
    Some(T),
}
```

`Option<T>` enumi shunchalik foydaliki, u hatto preludega kiritilgan, uni scopega ochiq olib kirishingiz shart emas. Uning variantlari ham preludega kiritilgan: `Some` va `None` ni `Option::` prefiksisiz to'g'ridan-to'g'ri ishlatish mumkin. `Option<T>` baribir oddiy enum, `Some(T)` va `None` esa `Option<T>` turining variantlari.

`<T>` sintaksisi Rustning hali gapirmagan imkoniyati. Bu generic tur parametri, genericlarni 10-bobda batafsilroq ko'rib chiqamiz. Hozircha bilishingiz kerak bo'lgan yagona narsa: `<T>` `Option` enumining `Some` varianti istalgan turdagi bitta ma'lumot bo'lagini saqlay olishini va `T` o'rnida ishlatilgan har bir aniq tur butun `Option<T>` turini alohida turga aylantirishini bildiradi. Son turlari va char turlarini saqlash uchun `Option` qiymatlaridan foydalanishga misollar:

```rust
    let some_number = Some(5);
    let some_char = Some('e');

    let absent_number: Option<i32> = None;
```

`some_number` ning turi `Option<i32>`. `some_char` ning turi `Option<char>`, bu boshqa tur. Rust bu turlarni aniqlay oladi, chunki `Some` varianti ichida qiymat ko'rsatdik. `absent_number` uchun esa Rust butun `Option` turini yozishimizni talab qiladi: kompilyator faqat `None` qiymatiga qarab, unga mos `Some` varianti qaysi turni saqlashini aniqlay olmaydi. Bu yerda Rustga `absent_number` `Option<i32>` turida bo'lishini nazarda tutganimizni aytamiz.

Bizda `Some` qiymati bo'lsa, qiymat borligini va u `Some` ichida turganini bilamiz. `None` qiymati bo'lsa, u ma'lum ma'noda null bilan bir xil narsani bildiradi: yaroqli qiymatimiz yo'q. Xo'sh, `Option<T>` ning null bo'lishidan nimasi yaxshi?

Qisqasi, `Option<T>` va `T` (bu yerda `T` istalgan tur bo'lishi mumkin) har xil turlar bo'lgani uchun, kompilyator `Option<T>` qiymatini aniq yaroqli qiymatdek ishlatishimizga yo'l qo'ymaydi. Masalan, mana bu kod kompilyatsiya bo'lmaydi, chunki u `i8` ni `Option<i8>` ga qo'shishga urinadi:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    let sum = x + y;
```

Bu kodni ishga tushirsak, quyidagiga o'xshash xato xabarini olamiz:

```console
$ cargo run
   Compiling enums v0.1.0 (file:///projects/enums)
error[E0277]: cannot add `Option<i8>` to `i8`
 --> src/main.rs:5:17
  |
5 |     let sum = x + y;
  |                 ^ no implementation for `i8 + Option<i8>`
  |
  = help: the trait `Add<Option<i8>>` is not implemented for `i8`
help: the following other types implement trait `Add<Rhs>`
 --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/ops/arith.rs:98:8
  |
  = note: `i8` implements `Add`
 ::: /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/ops/arith.rs:113:0
  |
  = note: in this macro invocation
 --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/internal_macros.rs:22:8
  |
  = note: `&i8` implements `Add<i8>`
 ::: /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/internal_macros.rs:33:8
  |
  = note: `i8` implements `Add<&i8>`
 ::: /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/internal_macros.rs:44:8
  |
  = note: `&i8` implements `Add`
  = note: this error originates in the macro `add_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

For more information about this error, try `rustc --explain E0277`.
error: could not compile `enums` (bin "enums") due to 1 previous error
```

Shiddatli! Amalda bu xato xabari Rust `i8` va `Option<i8>` ni qanday qo'shishni tushunmasligini bildiradi, chunki ular har xil turlar. Rustda `i8` kabi turdagi qiymatimiz bo'lsa, kompilyator bizda har doim yaroqli qiymat borligini ta'minlaydi. Bu qiymatdan foydalanishdan oldin nullni tekshirmasdan, bemalol davom eta olamiz. Faqat `Option<i8>` (yoki ishlayotgan qiymatimizning turi qanday bo'lsa, shu) bo'lgandagina qiymat yo'q bo'lishi mumkinligi haqida qayg'urishimiz kerak va kompilyator qiymatdan foydalanishdan oldin bu holatni qayta ishlaganimizga ishonch hosil qiladi.

Boshqacha aytganda, `T` amallarini bajarishdan oldin `Option<T>` ni `T` ga aylantirishingiz kerak. Bu odatda null bilan bog'liq eng keng tarqalgan muammolardan birini, ya'ni aslida null bo'lgan narsani null emas deb o'ylashni ushlashga yordam beradi.

Null emas deb noto'g'ri taxmin qilish xavfini yo'qotish kodingizga ko'proq ishonch beradi. Null bo'lishi mumkin bo'lgan qiymatga ega bo'lish uchun o'sha qiymatning turini `Option<T>` qilib, bunga ochiq rozilik bildirishingiz kerak. Keyin bu qiymatdan foydalanganingizda, qiymat null bo'lgan holatni ochiq qayta ishlashingiz talab qilinadi. Qiymatning turi `Option<T>` bo'lmagan har bir joyda qiymat null emas deb bemalol hisoblashingiz *mumkin*. Bu nullning hamma joyga tarqalishini cheklash va Rust kodining xavfsizligini oshirish uchun Rust dizaynida ataylab qabul qilingan qaror edi.

Xo'sh, `Option<T>` turidagi qiymatingiz bo'lganda, undan foydalanish uchun `Some` varianti ichidan `T` qiymatini qanday olasiz? `Option<T>` enumida turli vaziyatlarda foydali bo'lgan ko'plab metodlar bor, ularni [hujjatlaridan][docs] ko'rishingiz mumkin. `Option<T>` metodlari bilan tanishish Rust sayohatingizda nihoyatda foydali bo'ladi.

Umuman olganda, `Option<T>` qiymatidan foydalanish uchun har bir variantni qayta ishlaydigan kod kerak. Faqat `Some(T)` qiymati bo'lganda ishlaydigan kod kerak va bu kod ichki `T` dan foydalana oladi. Faqat `None` qiymati bo'lganda ishlaydigan boshqa kod ham kerak va bu kodda `T` qiymati mavjud bo'lmaydi. `match` ifodasi enumlar bilan ishlatilganda aynan shuni bajaradigan boshqaruv konstruksiyasi: u enumning qaysi varianti borligiga qarab turli kodni bajaradi va bu kod mos kelgan qiymat ichidagi ma'lumotdan foydalana oladi.

[IpAddr]: https://doc.rust-lang.org/std/net/enum.IpAddr.html
[option]: https://doc.rust-lang.org/std/option/enum.Option.html
[docs]: https://doc.rust-lang.org/std/option/enum.Option.html

---

[← 6-bob. Enumlar va pattern matching](ch06-00-enums.md) | [Mundarija](README.md) | [6.2. `match` boshqaruv konstruksiyasi →](ch06-02-match.md)
