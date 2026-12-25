<a id="methods"></a>

# 5.3. Metodlar

Metodlar funksiyalarga o'xshaydi: ularni `fn` kalit so'zi va nom bilan e'lon qilamiz, ularda parametrlar va qaytariladigan qiymat bo'lishi mumkin, metod boshqa joydan chaqirilganda ishlaydigan kodi bor. Funksiyalardan farqli ravishda, metodlar struct ichida aniqlanadi (yoki enum yoxud trait object ichida, ularni mos ravishda [6-bobda][enums] va [18-bobda][trait-objects] ko'rib chiqamiz) va ularning birinchi parametri har doim `self` bo'ladi. U metod chaqirilayotgan struct instanceini ifodalaydi.

<a id="method-syntax"></a>

## Metod sintaksisi

Parametri `Rectangle` instancei bo'lgan `area` funksiyasini o'zgartirib, uning o'rniga 5-13-listingda ko'rsatilganidek, `Rectangle` structida aniqlangan `area` metodini yozamiz.

**Fayl nomi: src/main.rs**

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );
}
```

*5-13-listing: `Rectangle` structida `area` metodini aniqlash*

Funksiyani `Rectangle` doirasida aniqlash uchun `Rectangle` uchun `impl` (implementatsiya) blokini boshlaymiz. Bu `impl` bloki ichidagi hamma narsa `Rectangle` turi bilan bog'lanadi. Keyin `area` funksiyasini `impl` jingalak qavslari ichiga ko'chiramiz va signaturadagi birinchi (bu holda yagona) parametrni hamda tanadagi hamma joyda uni `self` ga o'zgartiramiz. `main` da `area` funksiyasini chaqirib, `rect1` ni argument qilib bergan joyda endi *metod sintaksisi* yordamida `Rectangle` instanceimizning `area` metodini chaqirishimiz mumkin. Metod sintaksisi instancedan keyin yoziladi: nuqta, undan keyin metod nomi, qavslar va argumentlar bo'lsa, ularni qo'shamiz.

`area` signaturasida `rectangle: &Rectangle` o'rniga `&self` ishlatamiz. `&self` aslida `self: &Self` ning qisqartmasi. `impl` bloki ichida `Self` turi shu `impl` bloki tegishli bo'lgan turning taxallusi. Metodlarning birinchi parametri `Self` turidagi `self` nomli parametr bo'lishi shart, shuning uchun Rust birinchi parametr o'rnida buni faqat `self` nomi bilan qisqartirishga ruxsat beradi. E'tibor bering, bu metod `Self` instanceini borrow qilishini bildirish uchun, xuddi `rectangle: &Rectangle` da qilganimizdek, `self` qisqartmasi oldiga `&` qo'yish baribir kerak. Metodlar boshqa har qanday parametr kabi `self` ning ownershipini olishi, bu yerda qilganimizdek `self` ni o'zgarmas borrow qilishi yoki `self` ni o'zgaruvchan borrow qilishi mumkin.

Bu yerda `&self` ni funksiya versiyasida `&Rectangle` ni tanlaganimiz bilan bir xil sababga ko'ra tanladik: ownershipni olishni xohlamaymiz, structdagi ma'lumotni faqat o'qimoqchimiz, unga yozmoqchi emasmiz. Agar metod o'z ishining qismi sifatida o'zi chaqirilgan instanceni o'zgartirishini xohlasak, birinchi parametr sifatida `&mut self` ishlatamiz. Birinchi parametri shunchaki `self` bo'lib, instancening ownershipini oladigan metod kam uchraydi. Bu usul odatda metod `self` ni boshqa narsaga aylantirsa va aylantirilgandan keyin chaqiruvchi asl instancedan foydalanishining oldini olmoqchi bo'lsangiz ishlatiladi.

Metod sintaksisini berish va har bir metod signaturasida `self` turini takrorlamaslikdan tashqari, funksiyalar o'rniga metodlardan foydalanishning asosiy sababi tartib. Kodimizdan keyin foydalanadiganlar biz taqdim etgan kutubxonaning turli joylaridan `Rectangle` imkoniyatlarini qidirib yurmasligi uchun, tur instancei bilan qila oladigan hamma narsamizni bitta `impl` blokiga joyladik.

E'tibor bering, metodga struct maydonlaridan birining nomini berish ham mumkin. Masalan, `Rectangle` da `width` deb nomlangan metodni ham aniqlay olamiz:

**Fayl nomi: src/main.rs**

```rust,ignore
impl Rectangle {
    fn width(&self) -> bool {
        self.width > 0
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    if rect1.width() {
        println!("The rectangle has a nonzero width; it is {}", rect1.width);
    }
}
```

Bu yerda `width` metodi instancening `width` maydonidagi qiymat `0` dan katta bo'lsa `true`, qiymat `0` bo'lsa `false` qaytaradigan qilib yozdik: maydondan xuddi shu nomli metod ichida istalgan maqsadda foydalana olamiz. `main` da `rect1.width` dan keyin qavslar yozsak, Rust `width` metodini nazarda tutayotganimizni biladi. Qavslar yozmasak, Rust `width` maydonini nazarda tutganimizni biladi.

Har doim emas, lekin ko'pincha metodga maydon bilan bir xil nom berganimizda, u faqat maydondagi qiymatni qaytarishini va boshqa hech narsa qilmasligini xohlaymiz. Bunday metodlar *getterlar* deb ataladi. Ba'zi boshqa tillardan farqli ravishda, Rust ularni struct maydonlari uchun avtomatik yaratmaydi. Getterlar foydali, chunki maydonni private, metodni esa public qilib, turning public APIsida shu maydonni faqat o'qish imkonini berish mumkin. Public va private nima ekanini hamda maydon yoki metodni public yoki private deb qanday belgilashni [7-bobda][public] muhokama qilamiz.

> <a id="wheres-the---operator"></a>
>
> ## `->` operatori qayerda?
>
> C va C++ da metodlarni chaqirish uchun ikki xil operator ishlatiladi: metodni to'g'ridan-to'g'ri obyektda chaqirayotgan bo'lsangiz `.`, metodni obyektga ko'rsatuvchi pointer orqali chaqirayotgan va avval pointerni dereference qilishingiz kerak bo'lsa `->`. Boshqacha aytganda, `object` pointer bo'lsa, `object->something()` `(*object).something()` ga o'xshaydi.
>
> Rustda `->` operatorining muqobili yo'q. Buning o'rniga Rustda *avtomatik referencing va dereferencing* deb ataladigan imkoniyat bor. Metodlarni chaqirish Rustda bunday xatti-harakat bor bo'lgan kam sonli joylardan biri.
>
> U shunday ishlaydi: metodni `object.something()` bilan chaqirganingizda, Rust `object` metod signaturasiga mos kelishi uchun avtomatik ravishda `&`, `&mut` yoki `*` qo'shadi. Boshqacha aytganda, quyidagilar bir xil:
>
> ```rust,ignore
> p1.distance(&p2);
> (&p1).distance(&p2);
> ```
>
> Birinchisi ancha toza ko'rinadi. Bu avtomatik referencing ishlaydi, chunki metodlarda aniq qabul qiluvchi, ya'ni `self` ning turi bor. Qabul qiluvchi va metod nomini bilgan Rust metod o'qiyaptimi (`&self`), o'zgartiryaptimi (`&mut self`) yoki sarflayaptimi (`self`), aniq ayta oladi. Rust metod qabul qiluvchilari uchun borrowingni yashirin qilgani ownershipni amalda qulay qiladigan katta omil.

## Ko'proq parametrli metodlar

`Rectangle` structida ikkinchi metodni yozib, metodlardan foydalanishni mashq qilamiz. Bu safar `Rectangle` instancei boshqa `Rectangle` instanceini olib, ikkinchi `Rectangle` `self` (birinchi `Rectangle`) ichiga to'liq sig'sa `true`, aks holda `false` qaytarishini xohlaymiz. Ya'ni `can_hold` metodini aniqlaganimizdan keyin 5-14-listingda ko'rsatilgan dasturni yoza olishni istaymiz.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));
}
```

*5-14-listing: Hali yozilmagan `can_hold` metodidan foydalanish*

Kutilgan natija quyidagicha bo'ladi, chunki `rect2` ning ikkala o'lchami ham `rect1` o'lchamlaridan kichik, `rect3` esa `rect1` dan kengroq:

```text
Can rect1 hold rect2? true
Can rect1 hold rect3? false
```

Metod aniqlamoqchi ekanimizni bilamiz, demak, u `impl Rectangle` bloki ichida bo'ladi. Metod nomi `can_hold` bo'ladi va u parametr sifatida boshqa `Rectangle` ning o'zgarmas borrowini oladi. Parametrning turi qanday bo'lishini metodni chaqiradigan koddan bilib olamiz: `rect1.can_hold(&rect2)` `&rect2` ni beradi, bu esa `Rectangle` instancei bo'lgan `rect2` ning o'zgarmas borrowi. Bu mantiqan to'g'ri, chunki `rect2` ni faqat o'qishimiz kerak (yozish emas, yozish uchun o'zgaruvchan borrow kerak bo'lardi) va `can_hold` metodini chaqirgandan keyin ham undan foydalana olishimiz uchun `rect2` ning ownershipi `main` da qolishini xohlaymiz. `can_hold` mantiqiy qiymat qaytaradi va implementatsiyasi `self` ning eni va bo'yi mos ravishda boshqa `Rectangle` ning eni va bo'yidan katta ekanini tekshiradi. Yangi `can_hold` metodini 5-15-listingda ko'rsatilganidek, 5-13-listingdagi `impl` blokiga qo'shamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}
```

*5-15-listing: `Rectangle` da parametr sifatida boshqa `Rectangle` instanceini oladigan `can_hold` metodini yozish*

Bu kodni 5-14-listingdagi `main` funksiyasi bilan ishga tushirsak, xohlagan natijamizni olamiz. Metodlar bir nechta parametr olishi mumkin, ularni signaturada `self` parametridan keyin qo'shamiz va bu parametrlar xuddi funksiyalardagi parametrlar kabi ishlaydi.

## Bog'langan funksiyalar

`impl` bloki ichida aniqlangan hamma funksiyalar *bog'langan funksiyalar* deb ataladi, chunki ular `impl` dan keyin nomi yozilgan tur bilan bog'langan. Birinchi parametri `self` bo'lmagan (va shuning uchun metod hisoblanmaydigan) bog'langan funksiyalarni ham aniqlashimiz mumkin, chunki ularga ishlash uchun tur instancei kerak emas. Bunday funksiyalardan birini allaqachon ishlatganmiz: `String` turida aniqlangan `String::from` funksiyasi.

Metod bo'lmagan bog'langan funksiyalar ko'pincha structning yangi instanceini qaytaradigan konstruktorlar uchun ishlatiladi. Ular odatda `new` deb nomlanadi, lekin `new` maxsus nom emas va tilga o'rnatilmagan. Masalan, bitta o'lcham parametrini oladigan va uni en sifatida ham, bo'y sifatida ham ishlatadigan `square` nomli bog'langan funksiyani taqdim etishimiz mumkin. Shunda kvadrat `Rectangle` yaratish uchun bir xil qiymatni ikki marta yozish kerak bo'lmaydi:

**Fayl nomi: src/main.rs**

```rust,ignore
impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}
```

Qaytarish turidagi va funksiya tanasidagi `Self` kalit so'zlari `impl` kalit so'zidan keyin turgan turning, bu holda `Rectangle` ning taxallusi.

Bu bog'langan funksiyani chaqirish uchun struct nomi bilan `::` sintaksisidan foydalanamiz, masalan: `let sq = Rectangle::square(3);`. Bu funksiya structning nomlar fazosida turadi: `::` sintaksisi bog'langan funksiyalar uchun ham, modullar yaratgan nomlar fazolari uchun ham ishlatiladi. Modullarni [7-bobda][modules] muhokama qilamiz.

## Bir nechta `impl` bloki

Har bir structda bir nechta `impl` bloki bo'lishiga ruxsat beriladi. Masalan, 5-15-listing har bir metodi o'z `impl` blokida turgan 5-16-listingdagi kod bilan teng kuchli.

```rust,ignore
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}
```

*5-16-listing: 5-15-listingni bir nechta `impl` bloki bilan qayta yozish*

Bu yerda metodlarni bir nechta `impl` blokiga ajratishga sabab yo'q, lekin bu to'g'ri sintaksis. Bir nechta `impl` bloki foydali bo'ladigan holatni 10-bobda, generic turlar va traitlarni muhokama qilganda ko'ramiz.

## Xulosa

Structlar sohangiz uchun ma'noli bo'lgan maxsus turlarni yaratish imkonini beradi. Structlar yordamida bog'liq ma'lumot bo'laklarini bir-biriga bog'langan holda ushlab turasiz va kodingiz tushunarli bo'lishi uchun har bir bo'lakka nom berasiz. `impl` bloklarida turingiz bilan bog'langan funksiyalarni aniqlashingiz mumkin, metodlar esa structlaringiz instancelarining xatti-harakatini belgilash imkonini beradigan bog'langan funksiyalar turi.

Lekin structlar maxsus turlar yaratishning yagona yo'li emas: asboblar qutingizga yana bitta asbob qo'shish uchun Rustning enum imkoniyatiga o'tamiz.

[enums]: ch06-00-enums.md
[trait-objects]: ch18-02-trait-objects.md
[public]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.md#exposing-paths-with-the-pub-keyword
[modules]: ch07-02-defining-modules-to-control-scope-and-privacy.md

---

[← 5.2. Structlardan foydalanadigan namuna dastur](ch05-02-example-structs.md) | [Mundarija](README.md) | [6-bob. Enumlar va pattern matching →](ch06-00-enums.md)
