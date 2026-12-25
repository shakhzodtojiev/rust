# 7.3. Modul daraxtidagi elementga murojaat qilish yo'llari

Rustga modul daraxtidagi elementni qayerdan topishni ko'rsatish uchun fayl tizimida yurishda yo'ldan foydalanganimiz kabi yo'ldan (path) foydalanamiz. Funksiyani chaqirish uchun uning yo'lini bilishimiz kerak.

Yo'l ikki ko'rinishda bo'lishi mumkin:

- *Mutlaq yo'l* (absolute path) crate ildizidan boshlanadigan to'liq yo'l. Tashqi cratedagi kod uchun mutlaq yo'l crate nomidan boshlanadi, joriy cratedagi kod uchun esa `crate` literalidan boshlanadi.
- *Nisbiy yo'l* (relative path) joriy moduldan boshlanadi va `self`, `super` yoki joriy moduldagi identifikatordan foydalanadi.

Mutlaq yo'ldan ham, nisbiy yo'ldan ham keyin qo'sh ikki nuqta (`::`) bilan ajratilgan bir yoki bir nechta identifikator keladi.

7-1-listingga qaytib, `add_to_waitlist` funksiyasini chaqirmoqchimiz deylik. Bu `add_to_waitlist` funksiyasining yo'li qanday, deb so'rash bilan bir xil. 7-3-listingda ba'zi modullari va funksiyalari olib tashlangan 7-1-listing berilgan.

Crate ildizida aniqlangan yangi `eat_at_restaurant` funksiyasidan `add_to_waitlist` funksiyasini chaqirishning ikki usulini ko'rsatamiz. Bu yo'llar to'g'ri, lekin bu misolning shu holicha kompilyatsiya bo'lishiga to'sqinlik qiladigan yana bir muammo qolgan. Sababini birozdan keyin tushuntiramiz.

`eat_at_restaurant` funksiyasi kutubxona crateimizning public APIsiga kiradi, shuning uchun uni `pub` kalit so'zi bilan belgilaymiz. [“Yo'llarni `pub` kalit so'zi bilan ochish”][pub] bo'limida `pub` haqida batafsilroq gaplashamiz.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
mod front_of_house {
    mod hosting {
        fn add_to_waitlist() {}
    }
}

pub fn eat_at_restaurant() {
    // Mutlaq yo'l
    crate::front_of_house::hosting::add_to_waitlist();

    // Nisbiy yo'l
    front_of_house::hosting::add_to_waitlist();
}
```

*7-3-listing: `add_to_waitlist` funksiyasini mutlaq va nisbiy yo'llar bilan chaqirish*

`eat_at_restaurant` da `add_to_waitlist` funksiyasini birinchi marta chaqirganimizda, mutlaq yo'ldan foydalanamiz. `add_to_waitlist` funksiyasi `eat_at_restaurant` bilan bitta crateda aniqlangan, demak, mutlaq yo'lni `crate` kalit so'zi bilan boshlashimiz mumkin. Keyin `add_to_waitlist` ga yetib borguncha ketma-ket modullarning har birini qo'shib boramiz. Xuddi shunday tuzilishga ega fayl tizimini tasavvur qiling: `add_to_waitlist` dasturini ishga tushirish uchun `/front_of_house/hosting/add_to_waitlist` yo'lini ko'rsatgan bo'lardik. `crate` nomi bilan crate ildizidan boshlash shellda `/` bilan fayl tizimi ildizidan boshlashga o'xshaydi.

`eat_at_restaurant` da `add_to_waitlist` ni ikkinchi marta chaqirganimizda, nisbiy yo'ldan foydalanamiz. Yo'l `front_of_house` dan boshlanadi, bu modul daraxtida `eat_at_restaurant` bilan bir darajada aniqlangan modulning nomi. Bu yerda fayl tizimidagi muqobili `front_of_house/hosting/add_to_waitlist` yo'lini ishlatish bo'lardi. Modul nomidan boshlash yo'l nisbiy ekanini bildiradi.

Nisbiy yoki mutlaq yo'lni tanlash loyihangizga qarab qabul qiladigan qaroringiz va u element ta'rifi kodini undan foydalanadigan koddan alohida ko'chirish ehtimoli ko'proqmi yoki birga ko'chirish ehtimolimi, shunga bog'liq. Masalan, `front_of_house` modulini va `eat_at_restaurant` funksiyasini `customer_experience` nomli modulga ko'chirsak, `add_to_waitlist` ga bo'lgan mutlaq yo'lni yangilashimiz kerak bo'lardi, lekin nisbiy yo'l to'g'ri bo'lib qolaverardi. Biroq `eat_at_restaurant` funksiyasini alohida `dining` nomli modulga ko'chirsak, `add_to_waitlist` chaqiruvining mutlaq yo'li o'zgarmaydi, lekin nisbiy yo'lni yangilash kerak bo'ladi. Umuman olganda, biz mutlaq yo'llarni ko'rsatishni afzal ko'ramiz, chunki kod ta'riflari va element chaqiruvlarini bir-biridan mustaqil ko'chirishni xohlash ehtimoli ko'proq.

7-3-listingni kompilyatsiya qilib ko'ramiz va u nega hozircha kompilyatsiya bo'lmasligini aniqlaymiz! Biz oladigan xatolar 7-4-listingda ko'rsatilgan.

```console
$ cargo build
   Compiling restaurant v0.1.0 (file:///projects/restaurant)
error[E0603]: module `hosting` is private
 --> src/lib.rs:9:28
  |
9 |     crate::front_of_house::hosting::add_to_waitlist();
  |                            ^^^^^^^  --------------- function `add_to_waitlist` is not publicly re-exported
  |                            |
  |                            private module
  |
note: the module `hosting` is defined here
 --> src/lib.rs:2:5
  |
2 |     mod hosting {
  |     ^^^^^^^^^^^

error[E0603]: module `hosting` is private
  --> src/lib.rs:12:21
   |
12 |     front_of_house::hosting::add_to_waitlist();
   |                     ^^^^^^^  --------------- function `add_to_waitlist` is not publicly re-exported
   |                     |
   |                     private module
   |
note: the module `hosting` is defined here
  --> src/lib.rs:2:5
   |
 2 |     mod hosting {
   |     ^^^^^^^^^^^

For more information about this error, try `rustc --explain E0603`.
error: could not compile `restaurant` (lib) due to 2 previous errors
```

*7-4-listing: 7-3-listingdagi kodni yig'ishdagi kompilyator xatolari*

Xato xabarlari `hosting` moduli private ekanini aytadi. Boshqacha aytganda, `hosting` moduli va `add_to_waitlist` funksiyasi uchun to'g'ri yo'llarimiz bor, lekin Rust ulardan foydalanishimizga ruxsat bermaydi, chunki uning private qismlarga kirish huquqi yo'q. Rustda hamma elementlar (funksiyalar, metodlar, structlar, enumlar, modullar va konstantalar) standart holatda ota modullar uchun private. Funksiya yoki struct kabi elementni private qilmoqchi bo'lsangiz, uni modulga joylaysiz.

Ota moduldagi elementlar bola modullar ichidagi private elementlardan foydalana olmaydi, lekin bola modullardagi elementlar ajdod modullaridagi elementlardan foydalana oladi. Buning sababi, bola modullar o'z implementatsiya tafsilotlarini o'rab, yashiradi, lekin bola modullar o'zlari aniqlangan kontekstni ko'ra oladi. O'xshatishimizni davom ettirsak, maxfiylik qoidalarini restoranning orqadagi idorasi deb tasavvur qiling: u yerda nima bo'layotgani restoran mijozlari uchun yopiq, lekin idora menejerlari o'zlari boshqaradigan restoranda hamma narsani ko'rishi va qilishi mumkin.

Rust modul tizimini shunday ishlaydigan qilishni tanlagan, shunda ichki implementatsiya tafsilotlarini yashirish standart holat bo'ladi. Shu tariqa ichki kodning qaysi qismlarini tashqi kodni buzmasdan o'zgartirish mumkinligini bilasiz. Biroq Rust elementni `pub` kalit so'zi bilan public qilib, bola modullar kodining ichki qismlarini tashqi ajdod modullarga ochish imkonini ham beradi.

<a id="exposing-paths-with-the-pub-keyword"></a>

## Yo'llarni `pub` kalit so'zi bilan ochish

`hosting` moduli private ekanini aytgan 7-4-listingdagi xatoga qaytamiz. Ota moduldagi `eat_at_restaurant` funksiyasi bola moduldagi `add_to_waitlist` funksiyasidan foydalana olishini xohlaymiz, shuning uchun 7-5-listingda ko'rsatilganidek, `hosting` modulini `pub` kalit so'zi bilan belgilaymiz.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
mod front_of_house {
    pub mod hosting {
        fn add_to_waitlist() {}
    }
}

// -- snip --
```

*7-5-listing: `eat_at_restaurant` da foydalanish uchun `hosting` modulini `pub` deb e'lon qilish*

Afsuski, 7-5-listingdagi kod ham 7-6-listingda ko'rsatilgan kompilyator xatolarini beradi.

```console
$ cargo build
   Compiling restaurant v0.1.0 (file:///projects/restaurant)
error[E0603]: function `add_to_waitlist` is private
  --> src/lib.rs:10:37
   |
10 |     crate::front_of_house::hosting::add_to_waitlist();
   |                                     ^^^^^^^^^^^^^^^ private function
   |
note: the function `add_to_waitlist` is defined here
  --> src/lib.rs:3:9
   |
 3 |         fn add_to_waitlist() {}
   |         ^^^^^^^^^^^^^^^^^^^^

error[E0603]: function `add_to_waitlist` is private
  --> src/lib.rs:13:30
   |
13 |     front_of_house::hosting::add_to_waitlist();
   |                              ^^^^^^^^^^^^^^^ private function
   |
note: the function `add_to_waitlist` is defined here
  --> src/lib.rs:3:9
   |
 3 |         fn add_to_waitlist() {}
   |         ^^^^^^^^^^^^^^^^^^^^

For more information about this error, try `rustc --explain E0603`.
error: could not compile `restaurant` (lib) due to 2 previous errors
```

*7-6-listing: 7-5-listingdagi kodni yig'ishdagi kompilyator xatolari*

Nima bo'ldi? `mod hosting` oldiga `pub` kalit so'zini qo'shish modulni public qiladi. Bu o'zgarish bilan `front_of_house` dan foydalana olsak, `hosting` dan ham foydalana olamiz. Lekin `hosting` ning *tarkibi* hali ham private: modulni public qilish uning tarkibini public qilmaydi. Moduldagi `pub` kalit so'zi faqat ajdod modullardagi kodga unga murojaat qilish imkonini beradi, uning ichki kodidan foydalanish imkonini emas. Modullar konteynerlar bo'lgani uchun, faqat modulni public qilish bilan ko'p narsa qilolmaymiz. Davom etib, modul ichidagi bir yoki bir nechta elementni ham public qilishimiz kerak.

7-6-listingdagi xatolar `add_to_waitlist` funksiyasi private ekanini aytadi. Maxfiylik qoidalari modullar bilan birga structlar, enumlar, funksiyalar va metodlarga ham tegishli.

7-7-listingdagidek, `add_to_waitlist` funksiyasining ta'rifi oldiga ham `pub` kalit so'zini qo'shib, uni public qilamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

// -- snip --
```

*7-7-listing: `mod hosting` va `fn add_to_waitlist` ga `pub` kalit so'zini qo'shish funksiyani `eat_at_restaurant` dan chaqirish imkonini beradi.*

Endi kod kompilyatsiya bo'ladi! `pub` kalit so'zini qo'shish maxfiylik qoidalariga ko'ra nega `eat_at_restaurant` da bu yo'llardan foydalanish imkonini berishini tushunish uchun mutlaq va nisbiy yo'llarni ko'rib chiqamiz.

Mutlaq yo'lda crateimiz modul daraxtining ildizi bo'lgan `crate` dan boshlaymiz. `front_of_house` moduli crate ildizida aniqlangan. `front_of_house` public bo'lmasa ham, `eat_at_restaurant` funksiyasi `front_of_house` bilan bitta modulda aniqlangani uchun (ya'ni `eat_at_restaurant` va `front_of_house` qo'shni), `eat_at_restaurant` dan `front_of_house` ga murojaat qila olamiz. Keyingisi `pub` bilan belgilangan `hosting` moduli. `hosting` ning ota moduliga murojaat qila olamiz, demak, `hosting` ga ham murojaat qila olamiz. Va nihoyat, `add_to_waitlist` funksiyasi `pub` bilan belgilangan va uning ota moduliga murojaat qila olamiz, shuning uchun bu funksiya chaqiruvi ishlaydi!

Nisbiy yo'lda mantiq birinchi qadamdan boshqa hamma joyda mutlaq yo'ldagi bilan bir xil: yo'l crate ildizidan emas, `front_of_house` dan boshlanadi. `front_of_house` moduli `eat_at_restaurant` bilan bitta modulda aniqlangan, shuning uchun `eat_at_restaurant` aniqlangan moduldan boshlanadigan nisbiy yo'l ishlaydi. Keyin `hosting` va `add_to_waitlist` `pub` bilan belgilangani uchun yo'lning qolgan qismi ham ishlaydi va bu funksiya chaqiruvi to'g'ri!

Boshqa loyihalar kodingizdan foydalanishi uchun kutubxona crateingizni ulashmoqchi bo'lsangiz, public APIingiz crateingiz foydalanuvchilari bilan tuzgan shartnomangiz bo'ladi va u kodingiz bilan qanday ishlash mumkinligini belgilaydi. Odamlar crateingizga tayanishi osonroq bo'lishi uchun public APIingizdagi o'zgarishlarni boshqarishda hisobga oladigan ko'p narsa bor. Ular bu kitob doirasidan tashqarida. Bu mavzu sizni qiziqtirsa, [Rust API Guidelines][api-guidelines] ga qarang.

> ### Ham binary, ham kutubxonasi bor paketlar uchun yaxshi amaliyot
>
> Paketda *src/main.rs* binary crate ildizi ham, *src/lib.rs* kutubxona crate ildizi ham bo'lishi mumkinligini va standart holatda ikkala cratening nomi paket nomi bilan bir xil bo'lishini aytgan edik. Odatda kutubxona crateni ham, binary crateni ham o'z ichiga olgan bunday paketlarda binary crateda faqat kutubxona crateda aniqlangan kodni chaqiradigan bajariladigan faylni ishga tushirishga yetarli kod bo'ladi. Bu boshqa loyihalarga paket taqdim etadigan funksionallikning ko'p qismidan foydalanish imkonini beradi, chunki kutubxona crate kodini ulashish mumkin.
>
> Modul daraxti *src/lib.rs* da aniqlanishi kerak. Shunda istalgan public elementlardan binary crateda yo'llarni paket nomidan boshlab foydalanish mumkin. Binary crate, xuddi butunlay tashqi crate kabi, kutubxona cratening foydalanuvchisiga aylanadi: u faqat public APIdan foydalana oladi. Bu yaxshi API loyihalashga yordam beradi: siz nafaqat muallif, balki mijoz ham bo'lasiz!
>
> [12-bobda][ch12] tartibga solishning bu usulini ham binary crate, ham kutubxona crate bo'ladigan buyruqlar qatori dasturi bilan ko'rsatamiz.

## Nisbiy yo'llarni `super` bilan boshlash

Yo'l boshida `super` ishlatib, joriy moduldan yoki crate ildizidan emas, ota moduldan boshlanadigan nisbiy yo'llarni tuzishimiz mumkin. Bu fayl tizimi yo'lini ota papkaga o'tishni bildiradigan `..` sintaksisi bilan boshlashga o'xshaydi. `super` ota modulda ekani bizga ma'lum bo'lgan elementga murojaat qilish imkonini beradi. Modul otasi bilan yaqin bog'liq bo'lib, ota modul bir kun kelib modul daraxtining boshqa joyiga ko'chirilishi mumkin bo'lsa, bu modul daraxtini qayta tartiblashni osonlashtiradi.

Oshpaz noto'g'ri buyurtmani tuzatib, uni mijozga shaxsan o'zi olib chiqadigan vaziyatni modellashtiradigan 7-8-listingdagi kodni ko'ring. `back_of_house` modulida aniqlangan `fix_incorrect_order` funksiyasi `super` dan boshlanadigan `deliver_order` yo'lini ko'rsatib, ota modulda aniqlangan `deliver_order` funksiyasini chaqiradi.

**Fayl nomi: src/lib.rs**

```rust,ignore
fn deliver_order() {}

mod back_of_house {
    fn fix_incorrect_order() {
        cook_order();
        super::deliver_order();
    }

    fn cook_order() {}
}
```

*7-8-listing: `super` dan boshlanadigan nisbiy yo'l yordamida funksiyani chaqirish*

`fix_incorrect_order` funksiyasi `back_of_house` modulida, shuning uchun `super` yordamida `back_of_house` ning ota moduliga o'tishimiz mumkin, bu holda u ildiz, ya'ni `crate`. U yerdan `deliver_order` ni qidiramiz va topamiz. Muvaffaqiyat! Bizningcha, cratening modul daraxtini qayta tartiblashga qaror qilsak ham, `back_of_house` moduli va `deliver_order` funksiyasi orasidagi munosabat o'zgarmay, ular birga ko'chirilsa kerak. Shuning uchun `super` dan foydalandik, shunda bu kod kelajakda boshqa modulga ko'chirilsa, yangilash kerak bo'ladigan joylar kamroq bo'ladi.

## Struct va enumlarni public qilish

`pub` dan structlar va enumlarni public qilish uchun ham foydalanishimiz mumkin, lekin `pub` ni structlar va enumlar bilan ishlatishda bir nechta qo'shimcha tafsilot bor. Struct ta'rifi oldiga `pub` qo'ysak, structni public qilamiz, lekin struct maydonlari hali ham private bo'lib qoladi. Har bir maydonni alohida holatga qarab public qilish yoki qilmaslik mumkin. 7-9-listingda public `toast` maydoni, lekin private `seasonal_fruit` maydoni bor public `back_of_house::Breakfast` structini aniqladik. Bu restorandagi mana bunday holatni modellashtiradi: mijoz taomga qo'shib beriladigan non turini tanlashi mumkin, lekin taomga qaysi meva qo'shilishini fasl va zaxiraga qarab oshpaz hal qiladi. Mavjud mevalar tez o'zgaradi, shuning uchun mijozlar mevani tanlay olmaydi, hatto qaysi mevani olishini ham ko'ra olmaydi.

**Fayl nomi: src/lib.rs**

```rust,ignore
mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }
}

pub fn eat_at_restaurant() {
    // Yozda javdar (Rye) noni bilan nonushta buyurtma qilamiz.
    let mut meal = back_of_house::Breakfast::summer("Rye");
    // Qaysi nonni xohlashimiz haqidagi fikrimizni o'zgartiramiz.
    meal.toast = String::from("Wheat");
    println!("I'd like {} toast please", meal.toast);

    // Keyingi qatorni izohdan chiqarsak, u kompilyatsiya bo'lmaydi; ovqat bilan
    // keladigan mavsumiy mevani ko'rish yoki o'zgartirishga ruxsatimiz yo'q.
    // meal.seasonal_fruit = String::from("blueberries");
}
```

*7-9-listing: Ba'zi maydonlari public, ba'zilari private bo'lgan struct*

`back_of_house::Breakfast` structidagi `toast` maydoni public bo'lgani uchun, `eat_at_restaurant` da nuqta yozuvi yordamida `toast` maydoniga yozishimiz va uni o'qishimiz mumkin. E'tibor bering, `eat_at_restaurant` da `seasonal_fruit` maydonidan foydalana olmaymiz, chunki `seasonal_fruit` private. `seasonal_fruit` maydoni qiymatini o'zgartiradigan qatorni izohdan chiqarib, qanday xato olishingizni ko'ring!

Shunga ham e'tibor bering: `back_of_house::Breakfast` da private maydon bo'lgani uchun, struct `Breakfast` instanceini yaratadigan public bog'langan funksiyani taqdim etishi kerak (bu yerda uni `summer` deb nomladik). `Breakfast` da bunday funksiya bo'lmaganda, `eat_at_restaurant` da `Breakfast` instanceini yarata olmasdik, chunki `eat_at_restaurant` da private `seasonal_fruit` maydoniga qiymat bera olmasdik.

Buning aksicha, enumni public qilsak, uning hamma variantlari public bo'ladi. 7-10-listingda ko'rsatilganidek, faqat `enum` kalit so'zi oldiga `pub` qo'yish kifoya.

**Fayl nomi: src/lib.rs**

```rust,ignore
mod back_of_house {
    pub enum Appetizer {
        Soup,
        Salad,
    }
}

pub fn eat_at_restaurant() {
    let order1 = back_of_house::Appetizer::Soup;
    let order2 = back_of_house::Appetizer::Salad;
}
```

*7-10-listing: Enumni public deb belgilash uning hamma variantlarini public qiladi.*

`Appetizer` enumini public qilganimiz uchun `eat_at_restaurant` da `Soup` va `Salad` variantlaridan foydalana olamiz.

Variantlari public bo'lmasa, enumlar unchalik foydali emas. Har safar hamma enum variantlariga `pub` yozib chiqish asabga tegardi, shuning uchun enum variantlari standart holatda public. Structlar esa maydonlari public bo'lmasa ham ko'pincha foydali, shuning uchun struct maydonlari umumiy qoidaga, ya'ni `pub` yozilmagan bo'lsa, hamma narsa standart holatda private bo'lishiga amal qiladi.

`pub` bilan bog'liq hali ko'rib chiqmagan yana bir vaziyat bor va bu modul tizimining oxirgi imkoniyati: `use` kalit so'zi. Avval `use` ning o'zini ko'rib chiqamiz, keyin `pub` va `use` ni qanday birlashtirishni ko'rsatamiz.

[pub]: #exposing-paths-with-the-pub-keyword
[api-guidelines]: https://rust-lang.github.io/api-guidelines/
[ch12]: ch12-00-an-io-project.md

---

[← 7.2. Scope va maxfiylikni modullar bilan boshqarish](ch07-02-defining-modules-to-control-scope-and-privacy.md) | [Mundarija](README.md) | [7.4. Yo'llarni `use` kalit so'zi bilan scopega olib kirish →](ch07-04-bringing-paths-into-scope-with-the-use-keyword.md)
