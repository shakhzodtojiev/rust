# 10-bob. Generic turlar, traitlar va lifetimelar

Har bir dasturlash tilida tushunchalarning takrorlanishini samarali hal qiladigan vositalar bor. Rustda shunday vositalardan biri *genericlar*: aniq turlar yoki boshqa xususiyatlarning mavhum o'rinbosarlari. Kodni kompilyatsiya qilayotganda va ishga tushirayotganda ularning o'rnida nima bo'lishini bilmasdan ham genericlarning xatti-harakatini yoki ular boshqa genericlar bilan qanday bog'lanishini ifodalashimiz mumkin.

Funksiyalar bir xil kodni ko'plab aniq qiymatlar ustida bajarish uchun qiymati noma'lum parametrlar olgani kabi, `i32` yoki `String` kabi aniq tur o'rniga biror generic turdagi parametrlarni ham olishi mumkin. Aslida genericlardan 6-bobda `Option<T>` bilan, 8-bobda `Vec<T>` va `HashMap<K, V>` bilan, 9-bobda esa `Result<T, E>` bilan foydalanganmiz. Bu bobda o'z turlaringiz, funksiyalaringiz va metodlaringizni genericlar bilan qanday aniqlashni o'rganasiz!

Avval kod takrorlanishini kamaytirish uchun funksiyani qanday ajratib olishni takrorlaymiz. Keyin faqat parametrlarining turlari bilan farq qiladigan ikkita funksiyadan xuddi shu usul bilan generic funksiya yasaymiz. Struct va enum ta'riflarida generic turlardan qanday foydalanishni ham tushuntiramiz.

Keyin xatti-harakatni umumiy tarzda aniqlash uchun traitlardan qanday foydalanishni o'rganasiz. Generic tur istalgan turni emas, faqat ma'lum xatti-harakati bor turlarni qabul qilishi uchun traitlarni generic turlar bilan birlashtirishingiz mumkin.

Oxirida *lifetimelarni* muhokama qilamiz: bular kompilyatorga referencelar bir-biri bilan qanday bog'langani haqida ma'lumot beradigan genericlar turi. Lifetimelar kompilyatorga borrow qilingan qiymatlar haqida yetarlicha ma'lumot berish imkonini yaratadi, shunda u referencelar yaroqli bo'lishini bizning yordamimizsiz ta'minlay oladiganidan ko'ra ko'proq vaziyatda ta'minlay oladi.

## Funksiya ajratib olish bilan takrorlanishni yo'qotish

Genericlar kod takrorlanishini yo'qotish uchun aniq turlarni bir nechta turni ifodalaydigan o'rinbosar bilan almashtirish imkonini beradi. Genericlar sintaksisiga sho'ng'ishdan oldin, generic turlarsiz takrorlanishni qanday yo'qotishni ko'rib chiqamiz: aniq qiymatlarni bir nechta qiymatni ifodalaydigan o'rinbosar bilan almashtiradigan funksiyani ajratib olamiz. Keyin generic funksiyani ajratib olish uchun xuddi shu usulni qo'llaymiz! Funksiyaga ajratib olish mumkin bo'lgan takroriy kodni qanday tanishni ko'rib, genericlardan foydalanish mumkin bo'lgan takroriy kodni ham taniy boshlaysiz.

Ro'yxatdagi eng katta sonni topadigan 10-1-listingdagi qisqa dasturdan boshlaymiz.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let number_list = vec![34, 50, 25, 100, 65];

    let mut largest = &number_list[0];

    for number in &number_list {
        if number > largest {
            largest = number;
        }
    }

    println!("The largest number is {largest}");
}
```

*10-1-listing: Sonlar ro'yxatidagi eng katta sonni topish*

Butun sonlar ro'yxatini `number_list` o'zgaruvchisida saqlaymiz va ro'yxatdagi birinchi songa referenceni `largest` nomli o'zgaruvchiga joylaymiz. Keyin ro'yxatdagi hamma sonlarni aylanib chiqamiz va joriy son `largest` da saqlangan sondan katta bo'lsa, shu o'zgaruvchidagi referenceni almashtiramiz. Biroq joriy son shu paytgacha ko'rilgan eng katta sondan kichik yoki unga teng bo'lsa, o'zgaruvchi o'zgarmaydi va kod ro'yxatdagi keyingi songa o'tadi. Ro'yxatdagi hamma sonlarni ko'rib chiqqandan keyin `largest` eng katta songa ishora qilishi kerak, bu holda u 100.

Endi bizga ikkita har xil sonlar ro'yxatidagi eng katta sonni topish topshirildi. Buning uchun 10-2-listingda ko'rsatilganidek, 10-1-listingdagi kodni takrorlab, bir xil mantiqni dasturning ikki xil joyida ishlatishimiz mumkin.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let number_list = vec![34, 50, 25, 100, 65];

    let mut largest = &number_list[0];

    for number in &number_list {
        if number > largest {
            largest = number;
        }
    }

    println!("The largest number is {largest}");

    let number_list = vec![102, 34, 6000, 89, 54, 2, 43, 8];

    let mut largest = &number_list[0];

    for number in &number_list {
        if number > largest {
            largest = number;
        }
    }

    println!("The largest number is {largest}");
}
```

*10-2-listing: _Ikkita_ sonlar ro'yxatidagi eng katta sonni topadigan kod*

Bu kod ishlasa ham, kodni takrorlash zerikarli va xatoga moyil. Kodni o'zgartirmoqchi bo'lganimizda, uni bir nechta joyda yangilashni ham unutmasligimiz kerak.

Bu takrorlanishni yo'qotish uchun parametr sifatida berilgan istalgan butun sonlar ro'yxati bilan ishlaydigan funksiya aniqlab, abstraksiya yaratamiz. Bu yechim kodimizni tushunarliroq qiladi va ro'yxatdagi eng katta sonni topish tushunchasini mavhum ifodalash imkonini beradi.

10-3-listingda eng katta sonni topadigan kodni `largest` nomli funksiyaga ajratamiz. Keyin 10-2-listingdagi ikkita ro'yxatdagi eng katta sonni topish uchun shu funksiyani chaqiramiz. Bu funksiyadan kelajakda bizda bo'lishi mumkin bo'lgan boshqa istalgan `i32` qiymatlari ro'yxati uchun ham foydalanishimiz mumkin.

**Fayl nomi: src/main.rs**

```rust
fn largest(list: &[i32]) -> &i32 {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    let number_list = vec![34, 50, 25, 100, 65];

    let result = largest(&number_list);
    println!("The largest number is {result}");

    let number_list = vec![102, 34, 6000, 89, 54, 2, 43, 8];

    let result = largest(&number_list);
    println!("The largest number is {result}");
}
```

*10-3-listing: Ikkita ro'yxatdagi eng katta sonni topadigan abstraksiyalangan kod*

`largest` funksiyasida `list` nomli parametr bor, u funksiyaga berishimiz mumkin bo'lgan `i32` qiymatlarining istalgan aniq sliceini ifodalaydi. Natijada funksiyani chaqirganimizda, kod biz bergan aniq qiymatlar ustida ishlaydi.

Xulosa qilib aytganda, 10-2-listingdagi koddan 10-3-listingga o'tish uchun quyidagi qadamlarni bajardik:

1. Takroriy kodni aniqlash.
1. Takroriy kodni funksiya tanasiga ajratib olish va shu kodning kirish hamda qaytariladigan qiymatlarini funksiya signaturasida ko'rsatish.
1. Takroriy kodning ikkala joyini uning o'rniga funksiyani chaqiradigan qilib yangilash.

Keyin kod takrorlanishini kamaytirish uchun xuddi shu qadamlarni genericlar bilan bajaramiz. Funksiya tanasi aniq qiymatlar o'rniga mavhum `list` bilan ishlay olgani kabi, genericlar kodga mavhum turlar bilan ishlash imkonini beradi.

Masalan, ikkita funksiyamiz bor deylik: biri `i32` qiymatlari slicedagi eng katta elementni, ikkinchisi `char` qiymatlari slicedagi eng katta elementni topadi. Bu takrorlanishni qanday yo'qotardik? Buni aniqlaymiz!

---

[← 9.3. `panic!` qilish kerakmi yoki `panic!` qilmaslikmi?](ch09-03-to-panic-or-not-to-panic.md) | [Mundarija](README.md) | [10.1. Generic ma'lumot turlari →](ch10-01-syntax.md)
