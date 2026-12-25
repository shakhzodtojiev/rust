<a id="storing-utf-8-encoded-text-with-strings"></a>

# 8.2. UTF-8 kodlangan matnni stringlarda saqlash

4-bobda stringlar haqida gaplashgan edik, endi ularni chuqurroq ko'rib chiqamiz. Yangi Rustaceanlar odatda uch sabab birga kelgani uchun stringlarda qiynalib qoladi: Rustning mumkin bo'lgan xatolarni ko'rsatishga moyilligi, stringlar ko'plab dasturchilar o'ylagandan murakkabroq ma'lumot tuzilmasi ekani va UTF-8. Boshqa dasturlash tillaridan kelganingizda, bu omillarning birikmasi qiyin tuyulishi mumkin.

Stringlarni to'plamlar doirasida muhokama qilamiz, chunki stringlar baytlar to'plami sifatida implement qilingan, ustiga bu baytlar matn sifatida talqin qilinganda foydali funksionallik beradigan ba'zi metodlar qo'shilgan. Bu bo'limda `String` ustidagi har bir to'plam turida bor bo'lgan yaratish, yangilash va o'qish kabi amallar haqida gaplashamiz. `String` boshqa to'plamlardan qaysi jihatlari bilan farq qilishini ham muhokama qilamiz, ya'ni odamlar va kompyuterlar `String` ma'lumotini turlicha talqin qilishi `String` ni indekslashni qanday murakkablashtirishini ko'ramiz.

## Stringga ta'rif

Avval *string* atamasi ostida nimani nazarda tutishimizni aniqlab olamiz. Rustning asosiy tilida faqat bitta string turi bor, u odatda borrow qilingan `&str` ko'rinishida uchraydigan string slice `str`. 4-bobda string slicelar haqida gaplashdik, ular boshqa joyda saqlangan UTF-8 kodlangan string ma'lumotiga referencelar. Masalan, string literallar dasturning binary faylida saqlanadi va shuning uchun string slicelar hisoblanadi.

Asosiy tilga yozilmagan, Rust standart kutubxonasi taqdim etadigan `String` turi uzayadigan, o'zgaruvchan, o'z ma'lumotiga egalik qiladigan, UTF-8 kodlangan string turi. Rustaceanlar Rustdagi “stringlar” haqida gapirganda, bu turlarning faqat bittasini emas, `String` yoki string slice `&str` turini nazarda tutgan bo'lishi mumkin. Bu bo'lim asosan `String` haqida bo'lsa-da, ikkala tur ham Rust standart kutubxonasida ko'p ishlatiladi va `String` ham, string slicelar ham UTF-8 kodlangan.

## Yangi string yaratish

`Vec<T>` da bor amallarning ko'pi `String` da ham bor, chunki `String` aslida ba'zi qo'shimcha kafolatlar, cheklovlar va imkoniyatlarga ega baytlar vectori ustidagi o'rovchi (wrapper) sifatida implement qilingan. `Vec<T>` va `String` da bir xil ishlaydigan funksiyaga misol 8-11-listingda ko'rsatilgan, instance yaratadigan `new` funksiyasi.

```rust
    let mut s = String::new();
```

*8-11-listing: Yangi, bo'sh `String` yaratish*

Bu qator `s` nomli yangi, bo'sh string yaratadi, keyin unga ma'lumot yuklashimiz mumkin. Ko'pincha stringni boshlash uchun boshlang'ich ma'lumotimiz bo'ladi. Buning uchun `to_string` metodidan foydalanamiz, u string literallar kabi `Display` traitini implement qiladigan istalgan turda bor. 8-12-listingda ikkita misol ko'rsatilgan.

```rust
    let data = "initial contents";

    let s = data.to_string();

    // Metod to'g'ridan-to'g'ri literalda ham ishlaydi:
    let s = "initial contents".to_string();
```

*8-12-listing: String literaldan `String` yaratish uchun `to_string` metodidan foydalanish*

Bu kod `initial contents` tarkibli string yaratadi.

String literaldan `String` yaratish uchun `String::from` funksiyasidan ham foydalanishimiz mumkin. 8-13-listingdagi kod `to_string` ishlatadigan 8-12-listingdagi kod bilan teng kuchli.

```rust
    let s = String::from("initial contents");
```

*8-13-listing: String literaldan `String` yaratish uchun `String::from` funksiyasidan foydalanish*

Stringlar juda ko'p narsa uchun ishlatilgani sababli, ular uchun ko'plab har xil generic APIlardan foydalanishimiz mumkin, bu bizga ko'p tanlov beradi. Ulardan ba'zilari ortiqchadek tuyulishi mumkin, lekin hammasining o'z o'rni bor! Bu holda `String::from` va `to_string` bir xil ish qiladi, shuning uchun qaysi birini tanlash uslub va o'qishga qulaylik masalasi.

Stringlar UTF-8 kodlanganini eslang, shuning uchun 8-14-listingda ko'rsatilganidek, ularga to'g'ri kodlangan istalgan ma'lumotni qo'shishimiz mumkin.

```rust
    let hello = String::from("السلام عليكم");
    let hello = String::from("Dobrý den");
    let hello = String::from("Hello");
    let hello = String::from("שלום");
    let hello = String::from("नमस्ते");
    let hello = String::from("こんにちは");
    let hello = String::from("안녕하세요");
    let hello = String::from("你好");
    let hello = String::from("Olá");
    let hello = String::from("Здравствуйте");
    let hello = String::from("Hola");
```

*8-14-listing: Turli tillardagi salomlashishlarni stringlarda saqlash*

Bularning hammasi yaroqli `String` qiymatlari.

## Stringni yangilash

`String` ga ko'proq ma'lumot qo'shsangiz, xuddi `Vec<T>` tarkibi kabi, uning hajmi o'sishi va tarkibi o'zgarishi mumkin. Bundan tashqari, `String` qiymatlarini birlashtirish uchun `+` operatori yoki `format!` makrosidan qulay foydalanish mumkin.

### `push_str` yoki `push` bilan qo'shish

8-15-listingda ko'rsatilganidek, string slice qo'shadigan `push_str` metodi yordamida `String` ni uzaytirishimiz mumkin.

```rust
    let mut s = String::from("foo");
    s.push_str("bar");
```

*8-15-listing: `push_str` metodi yordamida `String` ga string slice qo'shish*

Bu ikki qatordan keyin `s` da `foobar` bo'ladi. `push_str` metodi string slice oladi, chunki parametrning ownershipini olishni xohlashimiz shart emas. Masalan, 8-16-listingdagi kodda `s2` dan uning tarkibini `s1` ga qo'shganimizdan keyin ham foydalana olishni xohlaymiz.

```rust
    let mut s1 = String::from("foo");
    let s2 = "bar";
    s1.push_str(s2);
    println!("s2 is {s2}");
```

*8-16-listing: Tarkibini `String` ga qo'shgandan keyin string slicedan foydalanish*

`push_str` metodi `s2` ning ownershipini olganida, oxirgi qatorda uning qiymatini chiqara olmasdik. Lekin bu kod biz kutgandek ishlaydi!

`push` metodi parametr sifatida bitta belgi oladi va uni `String` ga qo'shadi. 8-17-listing `push` metodi yordamida `String` ga *l* harfini qo'shadi.

```rust
    let mut s = String::from("lo");
    s.push('l');
```

*8-17-listing: `push` yordamida `String` qiymatiga bitta belgi qo'shish*

Natijada `s` da `lol` bo'ladi.

<a id="concatenating-with--or-format"></a>

### `+` yoki `format!` bilan birlashtirish

Ko'pincha mavjud ikkita stringni birlashtirmoqchi bo'lasiz. Buning bir usuli 8-18-listingda ko'rsatilganidek, `+` operatoridan foydalanish.

```rust
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // e'tibor bering, s1 bu yerda ko'chirildi va undan endi foydalanib bo'lmaydi
```

*8-18-listing: Ikkita `String` qiymatini yangi `String` qiymatiga birlashtirish uchun `+` operatoridan foydalanish*

`s3` stringida `Hello, world!` bo'ladi. Qo'shishdan keyin `s1` nega endi yaroqli emasligi va nega `s2` ga reference ishlatganimiz `+` operatoridan foydalanganda chaqiriladigan metodning signaturasi bilan bog'liq. `+` operatori `add` metodidan foydalanadi, uning signaturasi taxminan quyidagicha:

```rust,ignore
fn add(self, s: &str) -> String {
```

Standart kutubxonada `add` genericlar va bog'langan turlar yordamida aniqlanganini ko'rasiz. Bu yerda ularning o'rniga aniq turlarni qo'ydik, bu metodni `String` qiymatlari bilan chaqirganimizda aynan shunday bo'ladi. Genericlarni 10-bobda muhokama qilamiz. Bu signatura `+` operatorining nozik joylarini tushunish uchun kerakli ishoralarni beradi.

Birinchidan, `s2` da `&` bor, ya'ni birinchi stringga ikkinchi stringning referenceini qo'shyapmiz. Buning sababi `add` funksiyasidagi `s` parametri: `String` ga faqat string slice qo'sha olamiz, ikkita `String` qiymatini bir-biriga qo'sha olmaymiz. Lekin to'xtang: `&s2` ning turi `add` ning ikkinchi parametrida ko'rsatilganidek `&str` emas, `&String`. Xo'sh, 8-18-listing nega kompilyatsiya bo'ladi?

`add` chaqiruvida `&s2` dan foydalana olishimizning sababi shuki, kompilyator `&String` argumentini `&str` ga majburan aylantira (coerce) oladi. `add` metodini chaqirganimizda, Rust deref coerciondan foydalanadi, bu yerda u `&s2` ni `&s2[..]` ga aylantiradi. Deref coercionni 15-bobda chuqurroq muhokama qilamiz. `add` `s` parametrining ownershipini olmagani uchun, bu amaldan keyin ham `s2` yaroqli `String` bo'lib qoladi.

Ikkinchidan, signaturada `add` `self` ning ownershipini olishini ko'ramiz, chunki `self` da `&` *yo'q*. Bu 8-18-listingdagi `s1` `add` chaqiruviga ko'chirilishini va shundan keyin yaroqli bo'lmasligini bildiradi. Demak, `let s3 = s1 + &s2;` ikkala stringdan nusxa olib, yangisini yaratadigandek ko'rinsa ham, aslida bu statement `s1` ning ownershipini oladi, `s2` tarkibining nusxasini qo'shadi va keyin natijaning ownershipini qaytaradi. Boshqacha aytganda, u juda ko'p nusxa olayotgandek ko'rinadi, lekin unday emas: implementatsiya nusxalashdan samaraliroq.

Bir nechta stringni birlashtirish kerak bo'lsa, `+` operatori noqulay bo'lib qoladi:

```rust
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = s1 + "-" + &s2 + "-" + &s3;
```

Shu paytda `s` `tic-tac-toe` bo'ladi. Shuncha `+` va `"` belgilari orasida nima bo'layotganini ko'rish qiyin. Stringlarni murakkabroq usulda birlashtirish uchun buning o'rniga `format!` makrosidan foydalanishimiz mumkin:

```rust
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{s1}-{s2}-{s3}");
```

Bu kod ham `s` ni `tic-tac-toe` qiladi. `format!` makrosi `println!` kabi ishlaydi, lekin natijani ekranga chiqarish o'rniga, tarkibida o'sha natija bo'lgan `String` qaytaradi. Kodning `format!` ishlatadigan versiyasini o'qish ancha oson va `format!` makrosi hosil qiladigan kod referencelardan foydalanadi, shuning uchun bu chaqiruv o'z parametrlaridan hech birining ownershipini olmaydi.

## Stringga indeks bilan murojaat qilish

Ko'plab boshqa dasturlash tillarida stringdagi alohida belgilarga indeks orqali murojaat qilish to'g'ri va keng tarqalgan amal. Biroq Rustda `String` ning qismlariga indekslash sintaksisi bilan murojaat qilmoqchi bo'lsangiz, xato olasiz. 8-19-listingdagi noto'g'ri kodni ko'ring.

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let s1 = String::from("hi");
    let h = s1[0];
```

*8-19-listing: `String` bilan indekslash sintaksisidan foydalanishga urinish*

Bu kod quyidagi xatoni beradi:

```console
$ cargo run
   Compiling collections v0.1.0 (file:///projects/collections)
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:16
  |
3 |     let h = s1[0];
  |                ^ string indices are ranges of `usize`
  |
  = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
  = note: you can use `.chars().nth()` or `.bytes().nth()`
          for more information, see chapter 8 in The Book: <https://doc.rust-lang.org/book/ch08-02-strings.html#indexing-into-strings>
help: `usize` implements trait `SliceIndex<T>`
 --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/slice/index.rs:179:0
  |
  = note: `SliceIndex<[T]>`
 --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/core/src/bstr/traits.rs:197:0
  |
  = note: `SliceIndex<ByteStr>`
  = note: required for `String` to implement `Index<{integer}>`

For more information about this error, try `rustc --explain E0277`.
error: could not compile `collections` (bin "collections") due to 1 previous error
```

Xato hammasini aytib turibdi: Rust stringlari indekslashni qo'llab-quvvatlamaydi. Lekin nega? Bu savolga javob berish uchun Rust stringlarni xotirada qanday saqlashini muhokama qilishimiz kerak.

### Ichki tuzilishi

`String` `Vec<u8>` ustidagi o'rama. 8-14-listingdagi to'g'ri kodlangan UTF-8 string misollarimizdan ba'zilarini ko'rib chiqamiz. Avval mana bunisi:

```rust
    let hello = String::from("Hola");
```

Bu holda `len` `4` bo'ladi, ya'ni `"Hola"` stringini saqlaydigan vector uzunligi 4 bayt. Bu harflarning har biri UTF-8 da kodlanganda 1 bayt oladi. Lekin keyingi qator sizni ajablantirishi mumkin (e'tibor bering, bu string 3 raqami bilan emas, kirillcha katta *Ze* harfi bilan boshlanadi):

```rust
    let hello = String::from("Здравствуйте");
```

Sizdan bu string qancha uzunligini so'rashsa, 12 deyishingiz mumkin. Aslida Rustning javobi 24: bu “Здравствуйте” ni UTF-8 da kodlash uchun ketadigan baytlar soni, chunki shu stringdagi har bir Unicode skalyar qiymati 2 bayt joy oladi. Demak, string baytlariga qaratilgan indeks har doim ham yaroqli Unicode skalyar qiymatiga to'g'ri kelavermaydi. Buni ko'rsatish uchun mana bu noto'g'ri Rust kodini ko'ring:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
let hello = "Здравствуйте";
let answer = &hello[0];
```

`answer` birinchi harf bo'lgan `З` bo'lmasligini allaqachon bilasiz. UTF-8 da kodlanganda `З` ning birinchi bayti `208`, ikkinchisi `151`, demak, `answer` aslida `208` bo'lishi kerakdek, lekin `208` o'z holicha yaroqli belgi emas. Foydalanuvchi bu stringning birinchi harfini so'raganda, unga `208` qaytishini xohlamasa kerak, lekin Rustda bayt indeksi 0 da faqat shu ma'lumot bor. String faqat lotin harflaridan iborat bo'lsa ham, foydalanuvchilar odatda bayt qiymati qaytishini xohlamaydi: `&"hi"[0]` bayt qiymatini qaytaradigan to'g'ri kod bo'lganida, u `h` emas, `104` qaytargan bo'lardi.

Demak, javob shuki, kutilmagan qiymat qaytarib, darhol topilmasligi mumkin bo'lgan buglarni keltirib chiqarmaslik uchun Rust bu kodni umuman kompilyatsiya qilmaydi va tushunmovchiliklarning oldini ishlab chiqish jarayonining boshidayoq oladi.

### Baytlar, skalyar qiymatlar va grafema klasterlari

UTF-8 haqida yana bir jihat: Rust nuqtai nazaridan stringlarga qarashning aslida uchta tegishli usuli bor: baytlar sifatida, skalyar qiymatlar sifatida va grafema klasterlari sifatida (biz *harflar* deb ataydigan narsaga eng yaqini shu).

Devanagari yozuvida yozilgan hindcha “नमस्ते” so'ziga qarasak, u quyidagicha ko'rinadigan `u8` qiymatlari vectori sifatida saqlanadi:

```text
[224, 164, 168, 224, 164, 174, 224, 164, 184, 224, 165, 141, 224, 164, 164,
224, 165, 135]
```

Bu 18 bayt va kompyuterlar bu ma'lumotni oxir-oqibat aynan shunday saqlaydi. Ularga Unicode skalyar qiymatlari sifatida qarasak (Rustning `char` turi aynan shu), bu baytlar quyidagicha ko'rinadi:

```text
['न', 'म', 'स', '्', 'त', 'े']
```

Bu yerda oltita `char` qiymati bor, lekin to'rtinchisi va oltinchisi harf emas: ular o'z holicha ma'no bermaydigan diakritik belgilar. Va nihoyat, ularga grafema klasterlari sifatida qarasak, odam shu hindcha so'zni tashkil qiladigan to'rtta harf deb ataydigan narsani olamiz:

```text
["न", "म", "स्", "ते"]
```

Rust kompyuterlar saqlaydigan xom string ma'lumotini talqin qilishning turli usullarini beradi, shunda ma'lumot qaysi inson tilida bo'lishidan qat'i nazar, har bir dastur o'ziga kerakli talqinni tanlay oladi.

Rust belgi olish uchun `String` ni indekslashga ruxsat bermasligining oxirgi sababi shuki, indekslash amallari har doim o'zgarmas vaqt (O(1)) olishi kutiladi. Lekin `String` bilan bunday tezlikni kafolatlab bo'lmaydi, chunki Rust nechta yaroqli belgi borligini aniqlash uchun tarkibni boshidan indeksgacha ko'rib chiqishi kerak bo'lardi.

## Stringdan slice olish

Stringni indekslash ko'pincha yomon g'oya, chunki stringni indekslash amalining qaytarish turi nima bo'lishi kerakligi aniq emas: bayt qiymatimi, belgimi, grafema klasterimi yoki string slicemi? Shuning uchun string slicelar yaratishda indekslardan foydalanish chindan ham kerak bo'lsa, Rust sizdan aniqroq bo'lishni so'raydi.

`[]` ni bitta son bilan indekslash o'rniga, ma'lum baytlarni o'z ichiga olgan string slice yaratish uchun `[]` ni oraliq bilan ishlatishingiz mumkin:

```rust
let hello = "Здравствуйте";

let s = &hello[0..4];
```

Bu yerda `s` stringning birinchi 4 baytini o'z ichiga olgan `&str` bo'ladi. Avvalroq bu belgilarning har biri 2 bayt ekanini aytgan edik, demak, `s` `Зд` bo'ladi.

Belgi baytlarining faqat bir qismidan `&hello[0..1]` kabi slice olmoqchi bo'lsak, Rust xuddi vectorda yaroqsiz indeksga murojaat qilingandagi kabi, ishlash vaqtida panic qiladi:

```console
$ cargo run
   Compiling collections v0.1.0 (file:///projects/collections)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.43s
     Running `target/debug/collections`

thread 'main' (6017738) panicked at src/main.rs:4:19:
end byte index 1 is not a char boundary; it is inside 'З' (bytes 0..2 of string)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Oraliqlar bilan string slicelar yaratganda ehtiyot bo'lishingiz kerak, chunki bu dasturingizni ishdan to'xtatishi mumkin.

## Stringni aylanib chiqish

String qismlari bilan ishlashning eng yaxshi usuli belgilar kerakmi yoki baytlar kerakmi, ochiq ko'rsatish. Alohida Unicode skalyar qiymatlari uchun `chars` metodidan foydalaning. “Зд” uchun `chars` ni chaqirish `char` turidagi ikkita qiymatni ajratib qaytaradi va har bir elementga murojaat qilish uchun natijani aylanib chiqishingiz mumkin:

```rust
for c in "Зд".chars() {
    println!("{c}");
}
```

Bu kod quyidagini chiqaradi:

```text
З
д
```

Yoki `bytes` metodi har bir xom baytni qaytaradi, bu sizning sohangiz uchun mos bo'lishi mumkin:

```rust
for b in "Зд".bytes() {
    println!("{b}");
}
```

Bu kod shu stringni tashkil qiladigan 4 baytni chiqaradi:

```text
208
151
208
180
```

Lekin yaroqli Unicode skalyar qiymatlari 1 baytdan ko'p bo'lishi mumkinligini albatta yodda tuting.

Devanagari yozuvidagi kabi stringlardan grafema klasterlarini olish murakkab, shuning uchun standart kutubxona bu funksionallikni taqdim etmaydi. Sizga shunday funksionallik kerak bo'lsa, [crates.io](https://crates.io/) da cratelar bor.

## Stringlarning murakkabligi bilan ishlash

Xulosa qilib aytganda, stringlar murakkab. Turli dasturlash tillari bu murakkablikni dasturchiga qanday ko'rsatish haqida turlicha qaror qiladi. Rust `String` ma'lumoti bilan to'g'ri ishlashni hamma Rust dasturlari uchun standart xatti-harakat qilishni tanlagan, ya'ni dasturchilar UTF-8 ma'lumotini qayta ishlash haqida oldindan ko'proq o'ylashi kerak. Bu kelishuv stringlarning murakkabligini boshqa dasturlash tillaridagidan ko'ra ko'proq ochib qo'yadi, lekin keyinroq, ishlab chiqish davomida ASCII bo'lmagan belgilar bilan bog'liq xatolarni qayta ishlashdan xalos qiladi.

Yaxshi tomoni shuki, standart kutubxona bu murakkab vaziyatlarni to'g'ri hal qilishga yordam berish uchun `String` va `&str` turlari asosida qurilgan ko'p funksionallik taklif qiladi. Stringda qidirish uchun `contains` va stringning qismlarini boshqa string bilan almashtirish uchun `replace` kabi foydali metodlar haqida hujjatlarni albatta ko'rib chiqing.

Biroz soddaroq narsaga o'tamiz: hash maplar!

---

[← 8.1. Qiymatlar ro'yxatini vectorlarda saqlash](ch08-01-vectors.md) | [Mundarija](README.md) | [8.3. Kalitlarni qiymatlari bilan hash mapda saqlash →](ch08-03-hash-maps.md)
