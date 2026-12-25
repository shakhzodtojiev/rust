<a id="to-panic-or-not-to-panic"></a>

# 9.3. `panic!` qilish kerakmi yoki `panic!` qilmaslikmi?

Xo'sh, qachon `panic!` ni chaqirish va qachon `Result` qaytarish kerakligini qanday hal qilasiz? Kod panic qilganda tiklanishning iloji yo'q. Tiklanish imkoni bor-yo'qligidan qat'i nazar, istalgan xato vaziyatida `panic!` ni chaqirishingiz mumkin, lekin bunda vaziyatni tuzatib bo'lmaydi degan qarorni chaqiruvchi kod o'rniga siz qabul qilgan bo'lasiz. `Result` qiymatini qaytarishni tanlasangiz, chaqiruvchi kodga tanlov berasiz. Chaqiruvchi kod o'z vaziyatiga mos usulda tiklanishga urinishi yoki bu holdagi `Err` qiymatini tuzatib bo'lmaydi deb hisoblab, `panic!` ni chaqirishi va tuzatib bo'ladigan xatongizni tuzatib bo'lmaydiganga aylantirishi mumkin. Shuning uchun muvaffaqiyatsiz tugashi mumkin bo'lgan funksiyani aniqlayotganda `Result` qaytarish yaxshi standart tanlov.

Misollar, prototip kodi va testlar kabi vaziyatlarda `Result` qaytarish o'rniga panic qiladigan kod yozish mosroq. Buning sababini ko'rib chiqamiz, keyin muvaffaqiyatsizlik imkonsiz ekanini kompilyator ayta olmaydigan, lekin siz inson sifatida ayta oladigan vaziyatlarni muhokama qilamiz. Bob kutubxona kodida panic qilish yoki qilmaslikni qanday hal qilish bo'yicha umumiy tavsiyalar bilan yakunlanadi.

## Misollar, prototip kod va testlar

Biror tushunchani ko'rsatish uchun misol yozayotganda, mustahkam xatolarni qayta ishlash kodini ham qo'shish misolni tushunarsizroq qilishi mumkin. Misollarda `unwrap` kabi panic qilishi mumkin bo'lgan metodni chaqirish ilovangiz xatolarni qanday qayta ishlashini xohlasangiz, o'shaning o'rinbosari ekani tushunarli. Bu esa kodingizning qolgan qismi nima qilayotganiga qarab farq qilishi mumkin.

Xuddi shunga o'xshab, prototip yozayotganda va xatolarni qanday qayta ishlashni hal qilishga hali tayyor bo'lmaganda `unwrap` va `expect` metodlari juda qulay. Ular dasturingizni mustahkamroq qilishga tayyor bo'lganingizda ishlatishingiz uchun kodda aniq belgilar qoldiradi.

Testda metod chaqiruvi muvaffaqiyatsiz tugasa, o'sha metod testlanayotgan funksionallik bo'lmasa ham, butun test yiqilishini xohlaysiz. Test aynan `panic!` orqali yiqilgan deb belgilangani uchun, `unwrap` yoki `expect` ni chaqirish aynan bo'lishi kerak bo'lgan narsa.

<a id="cases-in-which-you-have-more-information-than-the-compiler"></a>

## Siz kompilyatordan ko'proq bilganingizda

`Result` da `Ok` qiymati bo'lishini ta'minlaydigan boshqa mantiqingiz bo'lsa-yu, bu mantiqni kompilyator tushunmasa, `expect` ni chaqirish ham o'rinli. Baribir qayta ishlashingiz kerak bo'lgan `Result` qiymati bo'ladi: siz chaqirayotgan amal aynan sizning vaziyatingizda mantiqan muvaffaqiyatsiz tugashi mumkin bo'lmasa ham, umuman olganda muvaffaqiyatsiz tugash ehtimoli bor. Kodni qo'lda tekshirib, `Err` varianti hech qachon bo'lmasligiga ishonch hosil qila olsangiz, `expect` ni chaqirish va argument matnida `Err` varianti hech qachon bo'lmaydi deb o'ylashingiz sababini yozib qo'yish butunlay maqbul. Misol:

```rust
    use std::net::IpAddr;

    let home: IpAddr = "127.0.0.1"
        .parse()
        .expect("Hardcoded IP address should be valid");
```

Kodga qotirib yozilgan stringni parse qilib, `IpAddr` instanceini yaratyapmiz. `127.0.0.1` yaroqli IP manzil ekanini ko'rib turibmiz, shuning uchun bu yerda `expect` dan foydalanish maqbul. Biroq qotirib yozilgan yaroqli string bo'lishi `parse` metodining qaytarish turini o'zgartirmaydi: baribir `Result` qiymatini olamiz va kompilyator `Err` varianti bo'lishi mumkindek `Result` ni qayta ishlashimizni talab qiladi, chunki kompilyator bu string har doim yaroqli IP manzil ekanini tushunadigan darajada aqlli emas. IP manzil stringi dasturga qotirib yozilmasdan, foydalanuvchidan kelgan va shuning uchun muvaffaqiyatsiz tugash ehtimoli *bor* bo'lganida, `Result` ni albatta mustahkamroq usulda qayta ishlashni xohlardik. Bu IP manzil qotirib yozilgan degan taxminni aytib qo'yish kelajakda IP manzilni boshqa manbadan olish kerak bo'lsa, `expect` ni xatolarni yaxshiroq qayta ishlaydigan kodga almashtirishga undaydi.

<a id="guidelines-for-error-handling"></a>

## Xatolar bilan ishlash bo'yicha tavsiyalar

Kodingiz yomon holatga tushib qolishi mumkin bo'lsa, u panic qilgani ma'qul. Bu yerda *yomon holat* biror taxmin, kafolat, shartnoma yoki invariant buzilgan holatni bildiradi, masalan, kodingizga yaroqsiz, bir-biriga zid yoki yetishmayotgan qiymatlar berilgan va qo'shimcha ravishda quyidagilardan bir yoki bir nechtasi o'rinli:

- Yomon holat kutilmagan narsa, foydalanuvchi ma'lumotni noto'g'ri formatda kiritishi kabi vaqti-vaqti bilan yuz berishi mumkin bo'lgan narsa emas.
- Shu nuqtadan keyingi kodingiz har qadamda muammoni tekshirish o'rniga, bu yomon holatda emasligiga tayanishi kerak.
- Bu ma'lumotni siz ishlatadigan turlarda ifodalashning yaxshi usuli yo'q. Nimani nazarda tutayotganimizni 18-bobning [“Holat va xatti-harakatni turlar bilan ifodalash”][encoding] bo'limida misol bilan ko'rib chiqamiz.

Kimdir kodingizni chaqirib, ma'nosiz qiymatlar bersa, imkon bo'lsa xato qaytarganingiz ma'qul, shunda kutubxona foydalanuvchisi bunday holda nima qilishni o'zi hal qiladi. Biroq davom etish xavfli yoki zararli bo'lishi mumkin bo'lgan hollarda eng yaxshi tanlov `panic!` ni chaqirib, kutubxonangizdan foydalanayotgan odamni kodidagi bug haqida ogohlantirish bo'lishi mumkin, shunda u ishlab chiqish davomida uni tuzatadi. Xuddi shunga o'xshab, siz nazorat qilolmaydigan tashqi kodni chaqirayotgan bo'lsangiz va u tuzatishning iloji bo'lmagan yaroqsiz holat qaytarsa, `panic!` ko'pincha o'rinli.

Lekin muvaffaqiyatsizlik kutilgan bo'lsa, `panic!` chaqirishdan ko'ra `Result` qaytarish mosroq. Masalan, parserga noto'g'ri shakllangan ma'lumot berilishi yoki HTTP so'rovi so'rovlar chegarasiga yetganingizni bildiradigan holat qaytarishi. Bunday hollarda `Result` qaytarish muvaffaqiyatsizlik kutilgan ehtimol ekanini va uni qanday qayta ishlashni chaqiruvchi kod hal qilishi kerakligini bildiradi.

Kodingiz yaroqsiz qiymatlar bilan chaqirilsa, foydalanuvchini xavf ostiga qo'yishi mumkin bo'lgan amalni bajarsa, kodingiz avval qiymatlar yaroqli ekanini tekshirishi va yaroqsiz bo'lsa, panic qilishi kerak. Bu asosan xavfsizlik uchun: yaroqsiz ma'lumot bilan ishlashga urinish kodingizni zaifliklarga ochib qo'yishi mumkin. Chegaradan tashqaridagi xotiraga murojaat qilmoqchi bo'lganingizda standart kutubxona `panic!` ni chaqirishining asosiy sababi ham shu: joriy ma'lumot tuzilmasiga tegishli bo'lmagan xotiraga murojaat qilishga urinish keng tarqalgan xavfsizlik muammosi. Funksiyalarda ko'pincha *shartnomalar* (contracts) bo'ladi: ularning xatti-harakati faqat kirish qiymatlari ma'lum talablarga javob bersagina kafolatlanadi. Shartnoma buzilganda panic qilish mantiqan to'g'ri, chunki shartnomaning buzilishi har doim chaqiruvchi tomondagi bugni bildiradi va bu chaqiruvchi kod ochiq qayta ishlashi kerak bo'lgan xato turi emas. Aslida chaqiruvchi kodning tiklanishi uchun aqlga sig'adigan yo'l yo'q: chaqiruvchi *dasturchilar* kodni tuzatishi kerak. Funksiya shartnomalari, ayniqsa ularning buzilishi panicga olib kelsa, funksiyaning API hujjatlarida tushuntirilishi kerak.

Biroq hamma funksiyalaringizda ko'plab xato tekshiruvlari bo'lishi ko'p so'zli va zerikarli bo'lardi. Yaxshiyamki, ko'p tekshiruvlarni siz uchun bajarishda Rustning turlar tizimidan (va demak, kompilyator bajaradigan tur tekshiruvidan) foydalanishingiz mumkin. Funksiyangizning parametri ma'lum turda bo'lsa, kompilyator sizda yaroqli qiymat borligini allaqachon ta'minlaganini bilgan holda kod mantig'ini davom ettiraverasiz. Masalan, `Option` emas, oddiy tur bo'lsa, dasturingiz *hech narsa* emas, *nimadir* bo'lishini kutadi. Unda kodingiz `Some` va `None` variantlari uchun ikkita holatni qayta ishlashi shart emas: faqat qiymat aniq bor bo'lgan bitta holat bo'ladi. Funksiyangizga hech narsa bermaslikka urinadigan kod kompilyatsiya ham bo'lmaydi, shuning uchun funksiyangiz ishlash vaqtida bu holatni tekshirishi shart emas. Yana bir misol `u32` kabi ishorasiz butun son turidan foydalanish, u parametr hech qachon manfiy bo'lmasligini ta'minlaydi.

<a id="creating-custom-types-for-validation"></a>

## Tekshirish uchun maxsus turlar

Yaroqli qiymatga ega bo'lishimizni ta'minlash uchun Rustning turlar tizimidan foydalanish g'oyasini yana bir qadam oldinga surib, tekshirish uchun maxsus tur yaratishni ko'rib chiqamiz. Kodimiz foydalanuvchidan 1 dan 100 gacha bo'lgan sonni topishni so'ragan 2-bobdagi sonni topish o'yinini eslang. Foydalanuvchi taxminini maxfiy sonimiz bilan solishtirishdan oldin u shu sonlar orasida ekanini hech qachon tekshirmaganmiz, faqat taxmin musbat ekanini tekshirgan edik. Bu holda oqibatlar unchalik og'ir emas edi: “Too high” yoki “Too low” degan natijamiz baribir to'g'ri bo'lardi. Lekin foydalanuvchini yaroqli taxminlarga yo'naltirish hamda u oraliqdan tashqaridagi sonni kiritganda va, masalan, son o'rniga harflar yozganda turlicha yo'l tutish foydali yaxshilanish bo'lardi.

Buning bir usuli taxminni faqat `u32` emas, `i32` sifatida parse qilib, manfiy sonlarga ham yo'l qo'yish va keyin son oraliqda ekanini tekshirishni qo'shish, mana bunday:

**Fayl nomi: src/main.rs**

```rust,ignore
    loop {
        // --snip--

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        if guess < 1 || guess > 100 {
            println!("The secret number will be between 1 and 100.");
            continue;
        }

        match guess.cmp(&secret_number) {
            // --snip--
    }
```

`if` ifodasi qiymatimiz oraliqdan tashqarida ekanini tekshiradi, foydalanuvchiga muammoni aytadi va siklning keyingi takrorlanishini boshlab, yana taxmin so'rash uchun `continue` ni chaqiradi. `if` ifodasidan keyin `guess` 1 bilan 100 orasida ekanini bilgan holda `guess` bilan maxfiy sonni solishtirishni davom ettira olamiz.

Biroq bu ideal yechim emas: dastur faqat 1 dan 100 gacha bo'lgan qiymatlar bilan ishlashi mutlaqo muhim bo'lsa va bunday talab ko'p funksiyalarda bo'lsa, har bir funksiyada bunday tekshiruv yozish zerikarli bo'lardi (va tezlikka ta'sir qilishi mumkin edi).

Buning o'rniga, tekshiruvlarni hamma joyda takrorlamasdan, alohida modulda yangi tur yaratib, tekshiruvlarni shu turning instanceini yaratadigan funksiyaga joylashimiz mumkin. Shunda funksiyalar signaturalarida yangi turdan xavfsiz foydalanadi va olgan qiymatlarini ishonch bilan ishlatadi. 9-13-listingda faqat `new` funksiyasi 1 dan 100 gacha bo'lgan qiymat olgandagina `Guess` instanceini yaratadigan `Guess` turini aniqlashning bir usuli ko'rsatilgan.

**Fayl nomi: src/guessing_game.rs**

```rust
pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100, got {value}.");
        }

        Guess { value }
    }

    pub fn value(&self) -> i32 {
        self.value
    }
}
```

*9-13-listing: Faqat 1 dan 100 gacha bo'lgan qiymatlar bilan davom etadigan `Guess` turi*

E'tibor bering, *src/guessing_game.rs* dagi bu kod *src/lib.rs* ga `mod guessing_game;` modul e'lonini qo'shishga bog'liq, uni bu yerda ko'rsatmadik. Bu yangi modul faylida `i32` saqlaydigan `value` nomli maydoni bor `Guess` nomli structni aniqlaymiz. Son shu yerda saqlanadi.

Keyin `Guess` da `Guess` qiymatlarining instancelarini yaratadigan `new` nomli bog'langan funksiyani yozamiz. `new` funksiyasi `i32` turidagi `value` nomli bitta parametr oladigan va `Guess` qaytaradigan qilib aniqlangan. `new` funksiyasi tanasidagi kod `value` 1 bilan 100 orasida ekanini tekshiradi. `value` bu tekshiruvdan o'tmasa, `panic!` ni chaqiramiz, bu chaqiruvchi kodni yozayotgan dasturchini tuzatishi kerak bo'lgan bugi borligi haqida ogohlantiradi, chunki bu oraliqdan tashqaridagi `value` bilan `Guess` yaratish `Guess::new` tayanadigan shartnomani buzgan bo'lardi. `Guess::new` qanday sharoitda panic qilishi mumkinligi uning public API hujjatlarida yozilishi kerak. O'zingiz yaratadigan API hujjatlarida `panic!` ehtimolini ko'rsatish kelishuvlarini 14-bobda ko'rib chiqamiz. `value` tekshiruvdan o'tsa, `value` maydoniga `value` parametri berilgan yangi `Guess` yaratamiz va shu `Guess` ni qaytaramiz.

Keyin `self` ni borrow qiladigan, boshqa parametri yo'q va `i32` qaytaradigan `value` nomli metodni yozamiz. Bunday metod ba'zan *getter* deb ataladi, chunki uning maqsadi maydonlaridan ma'lumot olib, uni qaytarish. Bu public metod zarur, chunki `Guess` structining `value` maydoni private. `value` maydoni private bo'lishi muhim, shunda `Guess` structidan foydalanadigan kod `value` ga to'g'ridan-to'g'ri qiymat bera olmaydi: `guessing_game` modulidan tashqaridagi kod `Guess` instanceini yaratish uchun `Guess::new` funksiyasidan foydalanishi *shart*, bu esa `Guess` da `Guess::new` funksiyasidagi shartlar bilan tekshirilmagan `value` bo'lib qolishining iloji yo'qligini ta'minlaydi.

Shunda faqat 1 dan 100 gacha bo'lgan sonlarni parametr sifatida oladigan yoki qaytaradigan funksiya signaturasida `i32` emas, `Guess` olishini yoki qaytarishini e'lon qilishi mumkin va tanasida qo'shimcha tekshiruvlar qilishi shart bo'lmaydi.

## Xulosa

Rustning xatolar bilan ishlash imkoniyatlari mustahkamroq kod yozishga yordam berish uchun yaratilgan. `panic!` makrosi dasturingiz o'zi hal qila olmaydigan holatda ekanini bildiradi va jarayonga yaroqsiz yoki noto'g'ri qiymatlar bilan davom etishga urinish o'rniga to'xtashni aytish imkonini beradi. `Result` enumi Rustning turlar tizimidan foydalanib, amallar kodingiz tiklana oladigan tarzda muvaffaqiyatsiz tugashi mumkinligini bildiradi. `Result` yordamida kodingizni chaqiradigan kodga ham u muvaffaqiyat yoki muvaffaqiyatsizlik ehtimolini qayta ishlashi kerakligini aytishingiz mumkin. `panic!` va `Result` ni mos vaziyatlarda ishlatish kodingizni muqarrar muammolar oldida ishonchliroq qiladi.

Standart kutubxona `Option` va `Result` enumlari bilan genericlardan qanday foydali usulda foydalanishini ko'rganingizdan keyin, genericlar qanday ishlashi va ulardan kodingizda qanday foydalanish haqida gaplashamiz.

[encoding]: ch18-03-oo-design-patterns.md#encoding-states-and-behavior-as-types

---

[← 9.2. `Result` va tuzatib bo'ladigan xatolar](ch09-02-recoverable-errors-with-result.md) | [Mundarija](README.md) | [10-bob. Generic turlar, traitlar va lifetimelar →](ch10-00-generics.md)
