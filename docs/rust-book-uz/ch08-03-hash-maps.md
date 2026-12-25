# 8.3. Kalitlarni qiymatlari bilan hash mapda saqlash

Keng tarqalgan to'plamlarimizning oxirgisi hash map. `HashMap<K, V>` turi `K` turidagi kalitlarning `V` turidagi qiymatlarga moslamasini *xeshlash funksiyasi* (hashing function) yordamida saqlaydi, bu funksiya kalitlar va qiymatlarni xotirada qanday joylashtirishni belgilaydi. Ko'plab dasturlash tillari bunday ma'lumot tuzilmasini qo'llab-quvvatlaydi, lekin ko'pincha boshqa nom ishlatadi, masalan, *hash*, *map*, *object*, *hash table*, *dictionary* yoki *associative array*.

Hash maplar ma'lumotni vectorlardagi kabi indeks bilan emas, istalgan turda bo'lishi mumkin bo'lgan kalit yordamida qidirmoqchi bo'lganingizda foydali. Masalan, o'yinda har bir jamoaning hisobini hash mapda saqlashingiz mumkin, bunda har bir kalit jamoa nomi, qiymatlar esa har bir jamoaning hisobi bo'ladi. Jamoa nomi berilsa, uning hisobini olasiz.

Bu bo'limda hash maplarning asosiy APIsini ko'rib chiqamiz, lekin standart kutubxona `HashMap<K, V>` da aniqlagan funksiyalarda yana ko'p foydali narsalar yashiringan. Har doimgidek, ko'proq ma'lumot uchun standart kutubxona hujjatlarini tekshiring.

## Yangi hash map yaratish

Bo'sh hash map yaratishning bir usuli `new` dan foydalanish va `insert` bilan elementlar qo'shish. 8-20-listingda nomlari *Blue* va *Yellow* bo'lgan ikki jamoaning hisobini yuritamiz. Blue jamoasi 10 ochko bilan, Yellow jamoasi 50 ochko bilan boshlaydi.

```rust
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
```

*8-20-listing: Yangi hash map yaratib, bir nechta kalit va qiymat qo'shish*

E'tibor bering, avval standart kutubxonaning to'plamlar qismidagi `HashMap` ni `use` qilishimiz kerak. Uchta keng tarqalgan to'plamimizdan bunisi eng kam ishlatiladi, shuning uchun u preludeda scopega avtomatik olib kiriladigan imkoniyatlar qatoriga kiritilmagan. Hash maplar standart kutubxonadan kamroq yordam ham oladi, masalan, ularni yaratadigan tayyor makro yo'q.

Vectorlar kabi, hash maplar ham ma'lumotini heapda saqlaydi. Bu `HashMap` ning kalitlari `String` turida, qiymatlari `i32` turida. Vectorlar kabi, hash maplar bir jinsli: hamma kalitlar bir xil turda bo'lishi shart va hamma qiymatlar ham bir xil turda bo'lishi shart.

<a id="accessing-values-in-a-hash-map"></a>

## Hash mapdagi qiymatlarni olish

8-21-listingda ko'rsatilganidek, `get` metodiga kalitini berib, hash mapdan qiymat olishimiz mumkin.

```rust
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let team_name = String::from("Blue");
    let score = scores.get(&team_name).copied().unwrap_or(0);
```

*8-21-listing: Hash mapda saqlangan Blue jamoasining hisobiga murojaat qilish*

Bu yerda `score` Blue jamoasi bilan bog'langan qiymatni oladi va natija `10` bo'ladi. `get` metodi `Option<&V>` qaytaradi: hash mapda bu kalit uchun qiymat bo'lmasa, `get` `None` qaytaradi. Bu dastur `Option` ni qayta ishlash uchun avval `Option<&i32>` o'rniga `Option<i32>` olish maqsadida `copied` ni, keyin `scores` da kalit uchun yozuv bo'lmasa, `score` ga nol berish uchun `unwrap_or` ni chaqiradi.

Hash mapdagi har bir kalit va qiymat juftligini vectorlardagiga o'xshab, `for` sikli yordamida aylanib chiqishimiz mumkin:

```rust
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    for (key, value) in &scores {
        println!("{key}: {value}");
    }
```

Bu kod har bir juftlikni ixtiyoriy tartibda chiqaradi:

```text
Yellow: 50
Blue: 10
```

## Hash maplarda ownershipni boshqarish

`i32` kabi `Copy` traitini implement qiladigan turlarda qiymatlar hash mapga nusxalanadi. `String` kabi o'z ma'lumotiga egalik qiladigan qiymatlar esa ko'chiriladi va 8-22-listingda ko'rsatilganidek, bu qiymatlarning egasi hash map bo'ladi.

```rust
    use std::collections::HashMap;

    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name va field_value bu yerda endi yaroqsiz, ulardan foydalanib ko'ring
    // va kompilyator qanday xato berishini ko'ring!
```

*8-22-listing: Kalitlar va qiymatlar qo'shilgandan keyin ularning egasi hash map bo'lishini ko'rsatish*

`insert` chaqiruvi bilan hash mapga ko'chirilgandan keyin `field_name` va `field_value` o'zgaruvchilaridan foydalana olmaymiz.

Hash mapga qiymatlarga referencelarni qo'shsak, qiymatlar hash mapga ko'chirilmaydi. Referencelar ko'rsatayotgan qiymatlar kamida hash map yaroqli bo'lgan vaqtgacha yaroqli bo'lishi shart. Bu masalalar haqida 10-bobning [“Referencelarni lifetimelar bilan tekshirish”][validating-references-with-lifetimes] bo'limida batafsilroq gaplashamiz.

## Hash mapni yangilash

Kalit va qiymat juftliklari soni o'sishi mumkin bo'lsa-da, har bir noyob kalitga bir vaqtning o'zida faqat bitta qiymat bog'lanishi mumkin (lekin aksi emas: masalan, `scores` hash mapida Blue jamoasida ham, Yellow jamoasida ham `10` qiymati saqlanishi mumkin).

Hash mapdagi ma'lumotni o'zgartirmoqchi bo'lsangiz, kalitga allaqachon qiymat berilgan holatda nima qilishni hal qilishingiz kerak. Eski qiymatni butunlay e'tiborsiz qoldirib, uni yangi qiymat bilan almashtirishingiz mumkin. Eski qiymatni saqlab, yangisini e'tiborsiz qoldirib, yangi qiymatni faqat kalitda hali qiymat *bo'lmasa* qo'shishingiz mumkin. Yoki eski va yangi qiymatlarni birlashtirishingiz mumkin. Bularning har birini qanday qilishni ko'rib chiqamiz!

### Qiymat ustidan yozish

Hash mapga kalit va qiymat qo'shib, keyin xuddi shu kalitni boshqa qiymat bilan qo'shsak, o'sha kalit bilan bog'langan qiymat almashtiriladi. 8-23-listingdagi kod `insert` ni ikki marta chaqirsa ham, hash mapda faqat bitta kalit va qiymat juftligi bo'ladi, chunki ikkala safar ham Blue jamoasining kaliti uchun qiymat qo'shyapmiz.

```rust
    use std::collections::HashMap;

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Blue"), 25);

    println!("{scores:?}");
```

*8-23-listing: Ma'lum kalit bilan saqlangan qiymatni almashtirish*

Bu kod `{"Blue": 25}` ni chiqaradi. Boshlang'ich `10` qiymati ustiga yozildi.

### Kalit yo'q bo'lsagina kalit va qiymat qo'shish

Ko'pincha hash mapda ma'lum kalit qiymati bilan mavjud ekani tekshiriladi va keyin quyidagicha ish tutiladi: kalit hash mapda bor bo'lsa, mavjud qiymat o'z holicha qoladi, kalit bo'lmasa, u qiymati bilan birga qo'shiladi.

Hash maplarda buning uchun `entry` deb ataladigan maxsus API bor, u parametr sifatida tekshirmoqchi bo'lgan kalitingizni oladi. `entry` metodi qaytaradigan qiymat `Entry` deb ataladigan enum bo'lib, mavjud bo'lishi ham, bo'lmasligi ham mumkin bo'lgan qiymatni ifodalaydi. Yellow jamoasining kaliti bilan qiymat bog'langanini tekshirmoqchimiz deylik. Bog'lanmagan bo'lsa, `50` qiymatini qo'shmoqchimiz, Blue jamoasi uchun ham xuddi shunday. `entry` APIsi yordamida kod 8-24-listingdagidek bo'ladi.

```rust
    use std::collections::HashMap;

    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);

    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50);

    println!("{scores:?}");
```

*8-24-listing: Kalitda hali qiymat bo'lmasagina qo'shish uchun `entry` metodidan foydalanish*

`Entry` dagi `or_insert` metodi shunday aniqlangan: tegishli `Entry` kaliti mavjud bo'lsa, u kalit qiymatiga o'zgaruvchan reference qaytaradi, mavjud bo'lmasa, parametrni shu kalitning yangi qiymati sifatida qo'shadi va yangi qiymatga o'zgaruvchan reference qaytaradi. Bu usul mantiqni o'zimiz yozishdan ancha toza va bundan tashqari, borrow checker bilan yaxshiroq chiqishadi.

8-24-listingdagi kodni ishga tushirish `{"Yellow": 50, "Blue": 10}` ni chiqaradi. `entry` ning birinchi chaqiruvi Yellow jamoasi kalitini `50` qiymati bilan qo'shadi, chunki Yellow jamoasida hali qiymat yo'q. `entry` ning ikkinchi chaqiruvi hash mapni o'zgartirmaydi, chunki Blue jamoasida allaqachon `10` qiymati bor.

### Qiymatni eski qiymat asosida yangilash

Hash maplar ko'p ishlatiladigan yana bir holat kalitning qiymatini topib, keyin uni eski qiymat asosida yangilash. Masalan, 8-25-listingda matnda har bir so'z necha marta uchrashini sanaydigan kod ko'rsatilgan. So'zlar kalit bo'lgan hash mapdan foydalanamiz va shu so'zni necha marta ko'rganimizni kuzatib borish uchun qiymatni oshiramiz. So'zni birinchi marta ko'rayotgan bo'lsak, avval `0` qiymatini qo'shamiz.

```rust
    use std::collections::HashMap;

    let text = "hello world wonderful world";

    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{map:?}");
```

*8-25-listing: So'zlar va ularning sonini saqlaydigan hash map yordamida so'zlar uchrashini sanash*

Bu kod `{"world": 2, "hello": 1, "wonderful": 1}` ni chiqaradi. Xuddi shu kalit va qiymat juftliklari boshqa tartibda chiqqanini ko'rishingiz ham mumkin: [“Hash mapdagi qiymatlarni olish”][access] bo'limidan eslang, hash mapni aylanib chiqish ixtiyoriy tartibda bo'ladi.

`split_whitespace` metodi `text` dagi qiymatning bo'sh joylar bilan ajratilgan slicelari bo'yicha iterator qaytaradi. `or_insert` metodi ko'rsatilgan kalit qiymatiga o'zgaruvchan reference (`&mut V`) qaytaradi. Bu yerda o'sha o'zgaruvchan referenceni `count` o'zgaruvchisida saqlaymiz, shuning uchun qiymatga biror narsa berish uchun avval yulduzcha (`*`) yordamida `count` ni dereference qilishimiz kerak. O'zgaruvchan reference `for` sikli oxirida scopedan chiqadi, shuning uchun bu o'zgarishlarning hammasi xavfsiz va borrowing qoidalari ularga ruxsat beradi.

## Hash funksiyalari

`HashMap` standart holatda hash tablelar bilan bog'liq xizmat ko'rsatishni rad etish (denial-of-service, DoS) hujumlariga qarshilik bera oladigan *SipHash* deb ataladigan xeshlash funksiyasidan foydalanadi[^siphash]. Bu mavjud xeshlash algoritmlarining eng tezi emas, lekin tezlikning biroz pasayishi evaziga olinadigan yaxshiroq xavfsizlik bunga arziydi. Kodingizni profillab, standart xesh funksiyasi maqsadlaringiz uchun juda sekin ekanini aniqlasangiz, boshqa hasher ko'rsatib, boshqa funksiyaga o'tishingiz mumkin. *Hasher* `BuildHasher` traitini implement qiladigan tur. Traitlar va ularni qanday implement qilish haqida [10-bobda][traits] gaplashamiz. O'z hasheringizni noldan implement qilishingiz shart emas: [crates.io](https://crates.io/) da boshqa Rust foydalanuvchilari ulashgan, ko'plab keng tarqalgan xeshlash algoritmlarini implement qiladigan hasherlar bor kutubxonalar mavjud.

## Xulosa

Vectorlar, stringlar va hash maplar dasturlarda ma'lumotni saqlash, unga murojaat qilish va uni o'zgartirish kerak bo'lganda zarur bo'ladigan funksionallikning katta qismini beradi. Endi siz yecha oladigan bir nechta mashq:

1. Butun sonlar ro'yxati berilgan. Vectordan foydalanib, ro'yxatning medianasini (saralanganda o'rtada turgan qiymat) va modasini (eng ko'p uchraydigan qiymat, bu yerda hash map foydali bo'ladi) qaytaring.
1. Stringlarni Pig Latin tiliga o'giring. Har bir so'zning birinchi undoshi so'z oxiriga ko'chiriladi va *ay* qo'shiladi, ya'ni *first* *irst-fay* bo'ladi. Unli bilan boshlanadigan so'zlar oxiriga esa *hay* qo'shiladi (*apple* *apple-hay* bo'ladi). UTF-8 kodlash tafsilotlarini yodda tuting!
1. Hash map va vectorlardan foydalanib, foydalanuvchiga kompaniya bo'limiga xodimlar ismini qo'shish imkonini beradigan matnli interfeys yarating, masalan, “Add Sally to Engineering” yoki “Add Amir to Sales.”. Keyin foydalanuvchi bo'limdagi hamma odamlar ro'yxatini yoki kompaniyadagi hamma odamlarni bo'limlar bo'yicha, alifbo tartibida olishi mumkin bo'lsin.

Standart kutubxonaning API hujjatlarida vectorlar, stringlar va hash maplarning shu mashqlarda foydali bo'ladigan metodlari tasvirlangan!

Amallar muvaffaqiyatsiz tugashi mumkin bo'lgan murakkabroq dasturlarga yetib keldik, shuning uchun xatolarni qayta ishlashni muhokama qilishning ayni vaqti. Keyin shuni qilamiz!

[validating-references-with-lifetimes]: ch10-03-lifetime-syntax.md#validating-references-with-lifetimes
[access]: #accessing-values-in-a-hash-map
[traits]: ch10-02-traits.md

[^siphash]: [https://en.wikipedia.org/wiki/SipHash](https://en.wikipedia.org/wiki/SipHash)

---

[← 8.2. UTF-8 kodlangan matnni stringlarda saqlash](ch08-02-strings.md) | [Mundarija](README.md) | [9-bob. Xatolar bilan ishlash →](ch09-00-error-handling.md)
