# 6.3. `if let` va `let...else` bilan ixcham boshqaruv oqimi

`if let` sintaksisi `if` va `let` ni birlashtirib, bitta patternga mos keladigan qiymatlarni qayta ishlash va qolganlarini e'tiborsiz qoldirishning qisqaroq usulini beradi. 6-6-listingdagi dasturni ko'ring: u `config_max` o'zgaruvchisidagi `Option<u8>` qiymatini match qiladi, lekin faqat qiymat `Some` varianti bo'lgandagina kod bajarmoqchi.

```rust
    let config_max = Some(3u8);
    match config_max {
        Some(max) => println!("The maximum is configured to be {max}"),
        _ => (),
    }
```

*6-6-listing: Faqat qiymat `Some` bo'lganda kod bajarish bilan qiziqadigan `match`*

Qiymat `Some` bo'lsa, patterndagi `max` o'zgaruvchisini qiymatga bog'lash orqali `Some` variantidagi qiymatni chiqaramiz. `None` qiymati bilan hech narsa qilmoqchi emasmiz. `match` ifodasini qanoatlantirish uchun faqat bitta variantni qayta ishlagandan keyin `_ => ()` qo'shishimiz kerak, bu esa asabga tegadigan shablon kod.

Buning o'rniga `if let` yordamida buni qisqaroq yozishimiz mumkin. Quyidagi kod 6-6-listingdagi `match` bilan bir xil ishlaydi:

```rust
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        println!("The maximum is configured to be {max}");
    }
```

`if let` sintaksisi tenglik belgisi bilan ajratilgan pattern va ifodani oladi. U `match` bilan bir xil ishlaydi, bunda ifoda `match` ga beriladi, pattern esa uning birinchi tarmog'i bo'ladi. Bu holda pattern `Some(max)` va `max` `Some` ichidagi qiymatga bog'lanadi. Keyin `if let` blokining tanasida `max` dan xuddi mos `match` tarmog'ida `max` dan foydalangandek foydalana olamiz. `if let` blokidagi kod faqat qiymat patternga mos kelgandagina ishlaydi.

`if let` dan foydalanish kamroq yozish, kamroq joy tashlash va kamroq shablon kodni bildiradi. Biroq `match` talab qiladigan va birorta holatni qayta ishlashni unutmaganingizni ta'minlaydigan to'liq qamrov tekshiruvini yo'qotasiz. `match` va `if let` orasida tanlash sizning aynan shu vaziyatda nima qilayotganingizga va ixchamlik uchun to'liq qamrov tekshiruvidan voz kechish maqbul kelishuv ekaniga bog'liq.

Boshqacha aytganda, `if let` ni qiymat bitta patternga mos kelganda kodni bajaradigan va boshqa hamma qiymatlarni e'tiborsiz qoldiradigan `match` uchun sintaktik qulaylik (syntax sugar) deb o'ylash mumkin.

`if let` bilan birga `else` ham qo'shishimiz mumkin. `else` bilan keladigan kod bloki `if let` va `else` ga teng kuchli `match` ifodasidagi `_` holatining kod bloki bilan bir xil. 6-4-listingdagi `Coin` enumi ta'rifini eslang, unda `Quarter` varianti `UsState` qiymatini ham saqlagan edi. Uchragan 25 sentlik bo'lmagan hamma tangalarni sanab, shu bilan birga 25 sentliklarning shtatini e'lon qilmoqchi bo'lsak, buni `match` ifodasi bilan quyidagicha qilishimiz mumkin:

```rust,ignore
    let mut count = 0;
    match coin {
        Coin::Quarter(state) => println!("State quarter from {state:?}!"),
        _ => count += 1,
    }
```

Yoki `if let` va `else` ifodasidan quyidagicha foydalanishimiz mumkin:

```rust,ignore
    let mut count = 0;
    if let Coin::Quarter(state) = coin {
        println!("State quarter from {state:?}!");
    } else {
        count += 1;
    }
```

## `let...else` bilan “asosiy yo'l”da qolish

Keng tarqalgan pattern shunday: qiymat bor bo'lsa, qandaydir hisob-kitob bajarish, aks holda standart qiymatni qaytarish. `UsState` qiymatli tangalar misolimizni davom ettirsak, 25 sentlikdagi shtat qancha eski ekaniga qarab biror kulgili gap aytmoqchi bo'lsak, shtat yoshini tekshiradigan metodni `UsState` ga qo'shishimiz mumkin, mana bunday:

```rust,ignore
impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
            // -- snip --
        }
    }
}
```

Keyin 6-7-listingdagidek, shart tanasida `state` o'zgaruvchisini kiritib, tanga turini `if let` bilan match qilishimiz mumkin.

```rust,ignore
fn describe_state_quarter(coin: Coin) -> Option<String> {
    if let Coin::Quarter(state) = coin {
        if state.existed_in(1900) {
            Some(format!("{state:?} is pretty old, for America!"))
        } else {
            Some(format!("{state:?} is relatively new."))
        }
    } else {
        None
    }
}
```

*6-7-listing: `if let` ichiga joylangan shartlar yordamida shtat 1900-yilda mavjud bo'lganini tekshirish*

Bu ishni bajaradi, lekin u ishni `if let` statementining tanasiga surib qo'ydi va bajariladigan ish murakkabroq bo'lsa, yuqori darajadagi tarmoqlar o'zaro qanday bog'langanini kuzatish qiyin bo'lishi mumkin. Ifodalar qiymat hosil qilishidan foydalanib, 6-8-listingdagidek `if let` dan `state` ni hosil qilishimiz yoki erta qaytishimiz ham mumkin. (Shunga o'xshash ishni `match` bilan ham qilsa bo'ladi.)

```rust,ignore
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let state = if let Coin::Quarter(state) = coin {
        state
    } else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}
```

*6-8-listing: Qiymat hosil qilish yoki erta qaytish uchun `if let` dan foydalanish*

Lekin buni kuzatish ham o'ziga yarasha asabga tegadi! `if let` ning bir tarmog'i qiymat hosil qiladi, ikkinchisi esa funksiyadan butunlay qaytadi.

Bu keng tarqalgan patternni chiroyliroq ifodalash uchun Rustda `let...else` bor. `let...else` sintaksisi `if let` ga juda o'xshab, chap tomonda patternni, o'ng tomonda ifodani oladi, lekin unda `if` tarmog'i yo'q, faqat `else` tarmog'i bor. Pattern mos kelsa, u patterndagi qiymatni tashqi scopeda bog'laydi. Pattern mos *kelmasa*, dastur `else` tarmog'iga o'tadi va bu tarmoq funksiyadan qaytishi shart.

6-9-listingda `if let` o'rniga `let...else` ishlatilganda 6-8-listing qanday ko'rinishini ko'rishingiz mumkin.

```rust,ignore
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}
```

*6-9-listing: Funksiya bo'ylab oqimni aniqroq qilish uchun `let...else` dan foydalanish*

E'tibor bering, bu usulda kod funksiyaning asosiy tanasida “baxtli yo'lda” (happy path) qoladi va `if let` dagi kabi ikki tarmoq uchun jiddiy farq qiladigan boshqaruv oqimi bo'lmaydi.

Dasturingizda `match` bilan ifodalash uchun juda uzun bo'lgan mantiq uchrasa, Rust asboblar qutingizda `if let` va `let...else` ham borligini eslang.

## Xulosa

Sanab o'tilgan qiymatlar to'plamidan biri bo'la oladigan maxsus turlar yaratish uchun enumlardan qanday foydalanishni ko'rib chiqdik. Standart kutubxonaning `Option<T>` turi xatolarning oldini olish uchun turlar tizimidan foydalanishga qanday yordam berishini ko'rsatdik. Enum qiymatlari ichida ma'lumot bo'lsa, nechta holatni qayta ishlashingiz kerakligiga qarab, `match` yoki `if let` yordamida bu qiymatlarni ajratib olib, ishlatishingiz mumkin.

Endi Rust dasturlaringiz sohangizdagi tushunchalarni structlar va enumlar yordamida ifodalay oladi. APIingizda ishlatish uchun maxsus turlar yaratish turlar xavfsizligini ta'minlaydi: kompilyator funksiyalaringiz faqat har bir funksiya kutgan turdagi qiymatlarni olishiga ishonch hosil qiladi.

Foydalanuvchilaringizga ishlatish oson va faqat ularga kerakli narsalarni ochib beradigan yaxshi tashkil etilgan API taqdim etish uchun endi Rust modullariga o'tamiz.

---

[← 6.2. `match` boshqaruv konstruksiyasi](ch06-02-match.md) | [Mundarija](README.md) | [7-bob. Paketlar, cratelar va modullar →](ch07-00-managing-growing-projects-with-packages-crates-and-modules.md)
