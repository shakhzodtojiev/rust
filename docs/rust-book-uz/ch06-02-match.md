<a id="the-match-control-flow-construct"></a>

# 6.2. `match` boshqaruv konstruksiyasi

Rustda `match` deb ataladigan nihoyatda kuchli boshqaruv konstruksiyasi bor. U qiymatni bir qator patternlar bilan solishtirish va keyin qaysi pattern mos kelganiga qarab kodni bajarish imkonini beradi. Patternlar literal qiymatlar, o'zgaruvchi nomlari, wildcardlar va boshqa ko'p narsalardan tuzilishi mumkin. Patternlarning hamma turlari va ular nima qilishi [19-bobda][ch19-00-patterns] ko'rib chiqiladi. `match` ning kuchi patternlarning ifodaliligidan va kompilyator hamma mumkin bo'lgan holatlar qayta ishlanganini tasdiqlashidan kelib chiqadi.

`match` ifodasini tangalarni saralaydigan mashina deb tasavvur qiling: tangalar har xil o'lchamdagi teshiklari bor yo'lakdan sirpanib tushadi va har bir tanga o'zi sig'adigan birinchi uchragan teshikdan tushib ketadi. Xuddi shunday, qiymatlar `match` dagi har bir patterndan o'tadi va qiymat “sig'adigan” birinchi patternda unga bog'langan kod blokiga tushib, bajarilish davomida ishlatiladi.

Tangalar haqida gap ketganda, ularni `match` uchun misol qilib olamiz! Noma'lum AQSH tangasini oladigan va sanash mashinasiga o'xshab, u qaysi tanga ekanini aniqlab, qiymatini sentlarda qaytaradigan funksiyani 6-3-listingda ko'rsatilganidek yozishimiz mumkin.

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

*6-3-listing: Enum va patternlari shu enumning variantlari bo'lgan `match` ifodasi*

`value_in_cents` funksiyasidagi `match` ni qismlarga ajratib ko'ramiz. Avval `match` kalit so'zini va undan keyin ifodani yozamiz, bu holda ifoda `coin` qiymati. Bu `if` bilan ishlatiladigan shartli ifodaga juda o'xshaydi, lekin katta farqi bor: `if` da shart mantiqiy qiymatga hisoblanishi kerak, bu yerda esa u istalgan turda bo'lishi mumkin. Bu misolda `coin` ning turi birinchi qatorda aniqlagan `Coin` enumimiz.

Keyin `match` tarmoqlari keladi. Tarmoq ikki qismdan iborat: pattern va kod. Bu yerdagi birinchi tarmoqning patterni `Coin::Penny` qiymati, undan keyin pattern bilan bajariladigan kodni ajratadigan `=>` operatori keladi. Bu holda kod shunchaki `1` qiymati. Har bir tarmoq keyingisidan vergul bilan ajratiladi.

`match` ifodasi bajarilganda, u natijaviy qiymatni har bir tarmoqning patterni bilan tartib bo'yicha solishtiradi. Pattern qiymatga mos kelsa, o'sha pattern bilan bog'langan kod bajariladi. Pattern qiymatga mos kelmasa, bajarilish keyingi tarmoqqa o'tadi, xuddi tanga saralaydigan mashinadagi kabi. Qancha tarmoq kerak bo'lsa, shuncha yozish mumkin: 6-3-listingda `match` imizning to'rtta tarmog'i bor.

Har bir tarmoq bilan bog'langan kod ifoda hisoblanadi va mos kelgan tarmoqdagi ifodaning natijaviy qiymati butun `match` ifodasi qaytaradigan qiymat bo'ladi.

Match tarmog'ining kodi qisqa bo'lsa, odatda jingalak qavslar ishlatmaymiz, masalan, 6-3-listingda har bir tarmoq shunchaki qiymat qaytaradi. Match tarmog'ida bir necha qator kod bajarmoqchi bo'lsangiz, jingalak qavslar ishlatishingiz shart, bunda tarmoqdan keyingi vergul ixtiyoriy bo'ladi. Masalan, quyidagi kod metod har safar `Coin::Penny` bilan chaqirilganda “Lucky penny!” deb chiqaradi, lekin baribir blokning oxirgi qiymati `1` ni qaytaradi:

```rust,ignore
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

<a id="patterns-that-bind-to-values"></a>

## Qiymatlarga bog'lanadigan patternlar

Match tarmoqlarining yana bir foydali xususiyati shuki, ular qiymatning patternga mos kelgan qismlariga bog'lana oladi. Enum variantlaridan qiymatlarni aynan shu yo'l bilan ajratib olamiz.

Misol tariqasida, enum variantlarimizdan birini ichida ma'lumot saqlaydigan qilib o'zgartiramiz. 1999-yildan 2008-yilgacha AQSH bir tomonida 50 ta shtatning har biri uchun alohida dizayn bo'lgan 25 sentlik tangalar (quarter) zarb qilgan. Boshqa tangalarga shtat dizayni berilmagan, shuning uchun bu qo'shimcha qiymat faqat 25 sentliklarda bor. Bu ma'lumotni `enum` imizga qo'shish uchun `Quarter` variantini ichida `UsState` qiymati saqlanadigan qilib o'zgartiramiz, bu 6-4-listingda qilingan.

```rust
#[derive(Debug)] // shtatni birozdan keyin ko'ra olishimiz uchun
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}
```

*6-4-listing: `Quarter` varianti `UsState` qiymatini ham saqlaydigan `Coin` enumi*

Tasavvur qilaylik, do'stimiz 50 ta shtatning hamma 25 sentliklarini yig'moqchi. Mayda pulimizni tanga turlari bo'yicha saralar ekanmiz, har bir 25 sentlik bilan bog'langan shtat nomini ham aytib boramiz, shunda u do'stimizda yo'q tanga bo'lsa, uni to'plamiga qo'shib olishi mumkin.

Bu kodning match ifodasida `Coin::Quarter` variantining qiymatlariga mos keladigan patternga `state` nomli o'zgaruvchi qo'shamiz. `Coin::Quarter` mos kelganda, `state` o'zgaruvchisi o'sha 25 sentlikning shtati qiymatiga bog'lanadi. Keyin `state` dan shu tarmoq kodida foydalana olamiz, mana bunday:

```rust,ignore
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}
```

`value_in_cents(Coin::Quarter(UsState::Alaska))` ni chaqirsak, `coin` `Coin::Quarter(UsState::Alaska)` bo'ladi. Bu qiymatni match tarmoqlarining har biri bilan solishtirganda, `Coin::Quarter(state)` ga yetguncha hech biri mos kelmaydi. Shu paytda `state` ga `UsState::Alaska` qiymati bog'lanadi. Keyin bu bog'lanishdan `println!` ifodasida foydalanib, `Coin` enumining `Quarter` varianti ichidagi shtat qiymatini olamiz.

## `Option<T>` uchun `match` patterni

Oldingi bo'limda `Option<T>` ishlatganda `Some` holatidan ichki `T` qiymatini olmoqchi edik. `Coin` enumi bilan qilganimiz kabi, `Option<T>` ni ham `match` yordamida qayta ishlashimiz mumkin! Tangalarni solishtirish o'rniga `Option<T>` variantlarini solishtiramiz, lekin `match` ifodasining ishlash usuli o'zgarmaydi.

Aytaylik, `Option<i32>` oladigan va ichida qiymat bo'lsa, o'sha qiymatga 1 qo'shadigan funksiya yozmoqchimiz. Ichida qiymat bo'lmasa, funksiya `None` qiymatini qaytarishi va hech qanday amal bajarishga urinmasligi kerak.

`match` tufayli bu funksiyani yozish juda oson va u 6-5-listingdagidek bo'ladi.

```rust
    fn plus_one(x: Option<i32>) -> Option<i32> {
        match x {
            None => None,
            Some(i) => Some(i + 1),
        }
    }

    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
```

*6-5-listing: `Option<i32>` uchun `match` ifodasidan foydalanadigan funksiya*

`plus_one` ning birinchi bajarilishini batafsilroq ko'rib chiqamiz. `plus_one(five)` ni chaqirganimizda, `plus_one` tanasidagi `x` o'zgaruvchisi `Some(5)` qiymatini oladi. Keyin uni har bir match tarmog'i bilan solishtiramiz:

```rust,ignore
            None => None,
```

`Some(5)` qiymati `None` patterniga mos kelmaydi, shuning uchun keyingi tarmoqqa o'tamiz:

```rust,ignore
            Some(i) => Some(i + 1),
```

`Some(5)` `Some(i)` ga mos keladimi? Ha! Variantlari bir xil. `i` `Some` ichidagi qiymatga bog'lanadi, shuning uchun `i` `5` qiymatini oladi. Keyin match tarmog'idagi kod bajariladi, ya'ni `i` ning qiymatiga 1 qo'shamiz va ichida `6` natijamiz bor yangi `Some` qiymatini yaratamiz.

Endi 6-5-listingdagi `plus_one` ning ikkinchi chaqiruvini ko'raylik, bunda `x` `None` ga teng. `match` ga kirib, birinchi tarmoq bilan solishtiramiz:

```rust,ignore
            None => None,
```

Mos keldi! Qo'shadigan qiymat yo'q, shuning uchun dastur to'xtaydi va `=>` ning o'ng tomonidagi `None` qiymatini qaytaradi. Birinchi tarmoq mos kelgani uchun boshqa tarmoqlar solishtirilmaydi.

`match` va enumlarni birlashtirish ko'p vaziyatlarda foydali. Bu patternni Rust kodida ko'p uchratasiz: enumni `match` qilish, o'zgaruvchini ichidagi ma'lumotga bog'lash va keyin shunga qarab kod bajarish. Boshida bu biroz qiyin, lekin ko'nikib qolganingizdan keyin hamma tillarda shu bo'lsa edi deysiz. U doim foydalanuvchilarning sevimli imkoniyati bo'lib keladi.

## Match barcha holatni qamrashi shart

`match` ning muhokama qilishimiz kerak bo'lgan yana bir jihati bor: tarmoqlarning patternlari hamma imkoniyatlarni qamrab olishi shart. `plus_one` funksiyamizning bugi bor va kompilyatsiya bo'lmaydigan mana bu versiyasini ko'ring:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    fn plus_one(x: Option<i32>) -> Option<i32> {
        match x {
            Some(i) => Some(i + 1),
        }
    }
```

`None` holatini qayta ishlamadik, shuning uchun bu kod bugga olib keladi. Yaxshiyamki, bu Rust ushlay oladigan bug. Bu kodni kompilyatsiya qilishga urinsak, mana bu xatoni olamiz:

```console
$ cargo run
   Compiling enums v0.1.0 (file:///projects/enums)
error[E0004]: non-exhaustive patterns: `None` not covered
 --> src/main.rs:3:15
  |
3 |         match x {
  |               ^ pattern `None` not covered
  |
note: `Option<i32>` defined here
 --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/option.rs:598:0
 ::: /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/option.rs:602:4
  |
  = note: not covered
  = note: the matched value is of type `Option<i32>`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
  |
4 ~             Some(i) => Some(i + 1),
5 ~             None => todo!(),
  |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `enums` (bin "enums") due to 1 previous error
```

Rust hamma mumkin bo'lgan holatlarni qamrab olmaganimizni biladi, hatto qaysi patternni unutganimizni ham biladi! Rustda matchlar *to'liq qamrovli* (exhaustive): kod to'g'ri bo'lishi uchun oxirgi imkoniyatgacha hammasini qamrab olishimiz shart. Ayniqsa `Option<T>` holatida, Rust `None` holatini ochiq qayta ishlashni unutishimizga yo'l qo'ymasa, u bizni null bo'lishi mumkin bo'lgan joyda qiymat bor deb o'ylashdan himoya qiladi va shu bilan avvalroq muhokama qilingan milliard dollarlik xatoni imkonsiz qiladi.

## Qolgan hamma holatni ushlaydigan patternlar va `_` o'rinbosari

Enumlar yordamida bir nechta aniq qiymat uchun maxsus amallar bajarib, qolgan hamma qiymatlar uchun bitta standart amalni bajarishimiz ham mumkin. O'yin yozyapmiz deb tasavvur qiling: oshiq tashlaganda 3 tushsa, o'yinchingiz yurmaydi, buning o'rniga yangi bejirim shlyapa oladi. 7 tushsa, o'yinchingiz bejirim shlyapasini yo'qotadi. Boshqa hamma qiymatlarda o'yinchingiz o'yin taxtasida shuncha katak yuradi. Quyida shu mantiqni bajaradigan `match` berilgan. Unda oshiq natijasi tasodifiy qiymat emas, kodga qotirib yozilgan, qolgan mantiq esa tanasiz funksiyalar bilan ifodalangan, chunki ularni haqiqatan yozish bu misol doirasiga kirmaydi:

```rust
    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        other => move_player(other),
    }

    fn add_fancy_hat() {}
    fn remove_fancy_hat() {}
    fn move_player(num_spaces: u8) {}
```

Birinchi ikki tarmoqning patternlari `3` va `7` literal qiymatlari. Qolgan hamma mumkin bo'lgan qiymatlarni qamraydigan oxirgi tarmoqning patterni biz `other` deb nomlagan o'zgaruvchi. `other` tarmog'ida ishlaydigan kod bu o'zgaruvchini `move_player` funksiyasiga berib, undan foydalanadi.

`u8` ola oladigan hamma qiymatlarni sanab o'tmagan bo'lsak ham, bu kod kompilyatsiya bo'ladi, chunki oxirgi pattern alohida ko'rsatilmagan hamma qiymatlarga mos keladi. Hammasini qamraydigan (catch-all) bu pattern `match` to'liq qamrovli bo'lishi shart degan talabni bajaradi. E'tibor bering, hammasini qamraydigan tarmoqni oxiriga qo'yishimiz kerak, chunki patternlar tartib bo'yicha tekshiriladi. Uni oldinroq qo'yganimizda, boshqa tarmoqlar hech qachon ishlamas edi, shuning uchun hammasini qamraydigan tarmoqdan keyin tarmoqlar qo'shsak, Rust bizni ogohlantiradi!

Rustda hammasini qamraydigan pattern kerak bo'lsa-yu, undagi qiymatdan *foydalanishni* xohlamasak ishlatadigan pattern ham bor: `_` istalgan qiymatga mos keladigan va o'sha qiymatga bog'lanmaydigan maxsus pattern. Bu Rustga qiymatdan foydalanmasligimizni aytadi, shuning uchun Rust ishlatilmagan o'zgaruvchi haqida ogohlantirmaydi.

O'yin qoidalarini o'zgartiramiz: endi 3 yoki 7 dan boshqa son tushsa, qaytadan tashlashingiz kerak. Hammasini qamraydigan qiymat endi kerak emas, shuning uchun kodimizda `other` nomli o'zgaruvchi o'rniga `_` ishlatishimiz mumkin:

```rust
    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => reroll(),
    }

    fn add_fancy_hat() {}
    fn remove_fancy_hat() {}
    fn reroll() {}
```

Bu misol ham to'liq qamrov talabini bajaradi, chunki oxirgi tarmoqda qolgan hamma qiymatlarni ochiq e'tiborsiz qoldiryapmiz, hech narsani unutmadik.

Oxirida o'yin qoidalarini yana bir marta o'zgartiramiz: 3 yoki 7 dan boshqa son tushsa, navbatingizda boshqa hech narsa sodir bo'lmaydi. Buni `_` tarmog'ining kodi sifatida unit qiymatini ([“Tuple turi”][tuples] bo'limida aytib o'tgan bo'sh tuple turi) ishlatib ifodalashimiz mumkin:

```rust
    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => (),
    }

    fn add_fancy_hat() {}
    fn remove_fancy_hat() {}
```

Bu yerda Rustga oldingi tarmoqlardagi patternlarga mos kelmaydigan boshqa hech qanday qiymatdan foydalanmasligimizni va bu holda hech qanday kod bajarishni xohlamasligimizni ochiq aytyapmiz.

Patternlar va moslashtirish haqida [19-bobda][ch19-00-patterns] ko'rib chiqadigan yana ko'p narsa bor. Hozircha `match` ifodasi biroz ko'p so'zli bo'lgan vaziyatlarda foydali bo'lishi mumkin bo'lgan `if let` sintaksisiga o'tamiz.

[tuples]: ch03-02-data-types.md#the-tuple-type
[ch19-00-patterns]: ch19-00-patterns.md

---

[← 6.1. Enumni aniqlash](ch06-01-defining-an-enum.md) | [Mundarija](README.md) | [6.3. `if let` va `let...else` bilan ixcham boshqaruv oqimi →](ch06-03-if-let.md)
