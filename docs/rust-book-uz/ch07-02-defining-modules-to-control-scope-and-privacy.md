# 7.2. Scope va maxfiylikni modullar bilan boshqarish

Bu bo'limda modullar va modul tizimining boshqa qismlari haqida gaplashamiz: elementlarni nomlash imkonini beradigan *yo'llar* (paths), yo'lni scopega olib kiradigan `use` kalit so'zi va elementlarni public qiladigan `pub` kalit so'zi. `as` kalit so'zi, tashqi paketlar va glob operatorini ham muhokama qilamiz.

## Modullar bo'yicha qisqa eslatma

Modullar va yo'llarning tafsilotlariga o'tishdan oldin, bu yerda modullar, yo'llar, `use` va `pub` kalit so'zlari kompilyatorda qanday ishlashi hamda aksariyat dasturchilar kodini qanday tartibga solishi haqida qisqa ma'lumotnoma beramiz. Bob davomida bu qoidalarning har biriga misollar ko'ramiz, lekin modullar qanday ishlashini eslash kerak bo'lganda murojaat qilish uchun bu ajoyib joy.

- **Crate ildizidan boshlang**: crateni kompilyatsiya qilganda kompilyator avval kompilyatsiya qilinadigan kodni crate ildizi faylidan qidiradi (odatda kutubxona crate uchun *src/lib.rs* va binary crate uchun *src/main.rs*).
- **Modullarni e'lon qilish**: crate ildizi faylida yangi modullarni e'lon qilish mumkin. Masalan, `mod garden;` bilan “garden” modulini e'lon qildingiz deylik. Kompilyator modul kodini mana bu joylardan qidiradi:
  - Shu yerning o'zida, `mod garden` dan keyingi nuqtali vergul o'rniga yozilgan jingalak qavslar ichida
  - *src/garden.rs* faylida
  - *src/garden/mod.rs* faylida
- **Ichki modullarni (submodules) e'lon qilish**: crate ildizidan boshqa har qanday faylda ichki modullarni e'lon qilish mumkin. Masalan, *src/garden.rs* da `mod vegetables;` ni e'lon qilishingiz mumkin. Kompilyator ichki modul kodini ota modul nomi bilan atalgan papka ichida mana bu joylardan qidiradi:
  - Shu yerning o'zida, bevosita `mod vegetables` dan keyin, nuqtali vergul o'rniga yozilgan jingalak qavslar ichida
  - *src/garden/vegetables.rs* faylida
  - *src/garden/vegetables/mod.rs* faylida
- **Modullardagi kodga yo'llar**: modul crateingizning qismi bo'lgandan keyin, maxfiylik qoidalari ruxsat bersa, shu cratening istalgan joyidan o'sha moduldagi kodga uning yo'li orqali murojaat qilish mumkin. Masalan, garden vegetables modulidagi `Asparagus` turi `crate::garden::vegetables::Asparagus` da topiladi.
- **Private va public**: modul ichidagi kod standart holatda ota modullari uchun private. Modulni public qilish uchun uni `mod` o'rniga `pub mod` bilan e'lon qiling. Public modul ichidagi elementlarni ham public qilish uchun ularning e'loni oldiga `pub` qo'ying.
- **`use` kalit so'zi**: `use` kalit so'zi scope ichida uzun yo'llarni takrorlashni kamaytirish uchun elementlarga qisqa yo'l yaratadi. `crate::garden::vegetables::Asparagus` ga murojaat qila oladigan istalgan scopeda `use crate::garden::vegetables::Asparagus;` bilan qisqa yo'l yaratishingiz mumkin, shundan keyin scopeda bu turdan foydalanish uchun faqat `Asparagus` deb yozish kifoya.

Bu yerda shu qoidalarni ko'rsatadigan `backyard` nomli binary crate yaratamiz. Cratening papkasi ham *backyard* deb nomlangan va unda quyidagi fayllar va papkalar bor:

```text
backyard
├── Cargo.lock
├── Cargo.toml
└── src
    ├── garden
    │   └── vegetables.rs
    ├── garden.rs
    └── main.rs
```

Bu holda crate ildizi fayli *src/main.rs* va unda quyidagilar bor:

**Fayl nomi: src/main.rs**

```rust,ignore
use crate::garden::vegetables::Asparagus;

pub mod garden;

fn main() {
    let plant = Asparagus {};
    println!("I'm growing {plant:?}!");
}
```

`pub mod garden;` qatori kompilyatorga *src/garden.rs* da topgan kodini qo'shishni aytadi, u yerda quyidagi kod bor:

**Fayl nomi: src/garden.rs**

```rust,ignore
pub mod vegetables;
```

Bu yerda `pub mod vegetables;` *src/garden/vegetables.rs* dagi kod ham qo'shilishini bildiradi. U yerdagi kod:

```rust,ignore
#[derive(Debug)]
pub struct Asparagus {}
```

Endi bu qoidalarning tafsilotlariga o'tamiz va ularni amalda ko'rsatamiz!

## Bog'liq kodni modullarga guruhlash

*Modullar* crate ichidagi kodni o'qish va qayta ishlatish oson bo'ladigan qilib tartibga solish imkonini beradi. Modullar elementlarning *maxfiyligini* (privacy) boshqarish imkonini ham beradi, chunki modul ichidagi kod standart holatda private. Private elementlar tashqaridan foydalanish mumkin bo'lmagan ichki implementatsiya tafsilotlari. Modullarni va ularning ichidagi elementlarni public qilishimiz mumkin, shunda ular ochiladi va tashqi kod ulardan foydalana oladigan hamda ularga tayana oladigan bo'ladi.

Misol uchun restoran funksionalligini taqdim etadigan kutubxona crate yozamiz. Restoran implementatsiyasiga emas, kodni tartibga solishga e'tibor qaratish uchun funksiyalarning signaturalarini aniqlab, tanalarini bo'sh qoldiramiz.

Restoran sohasida restoranning ba'zi qismlari front of house (oldi tomoni), boshqalari esa back of house (orqa tomoni) deb ataladi. *Front of house* mijozlar bo'ladigan joy: bu yerda mezbonlar mijozlarni o'tqazadi, ofitsiantlar buyurtma va to'lov qabul qiladi, barmenlar ichimlik tayyorlaydi. *Back of house* oshpazlar oshxonada ishlaydigan, idish yuvuvchilar tozalaydigan va menejerlar ma'muriy ish qiladigan joy.

Crateimizni shunday tuzish uchun uning funksiyalarini ichma-ich modullarga joylashimiz mumkin. `cargo new restaurant --lib` ni ishga tushirib, `restaurant` nomli yangi kutubxona yarating. Keyin ba'zi modullar va funksiya signaturalarini aniqlash uchun 7-1-listingdagi kodni *src/lib.rs* ga kiriting. Bu kod front of house qismi.

**Fayl nomi: src/lib.rs**

```rust,ignore
mod front_of_house {
    mod hosting {
        fn add_to_waitlist() {}

        fn seat_at_table() {}
    }

    mod serving {
        fn take_order() {}

        fn serve_order() {}

        fn take_payment() {}
    }
}
```

*7-1-listing: Ichida funksiyalar bor boshqa modullarni o'z ichiga olgan `front_of_house` moduli*

Modulni `mod` kalit so'zi va undan keyin modul nomi (bu holda `front_of_house`) bilan aniqlaymiz. Keyin modul tanasi jingalak qavslar ichiga yoziladi. Modullar ichiga boshqa modullarni joylash mumkin, bu holda `hosting` va `serving` modullari shunday. Modullarda structlar, enumlar, konstantalar, traitlar va 7-1-listingdagi kabi funksiyalar kabi boshqa elementlarning ta'riflari ham bo'lishi mumkin.

Modullar yordamida bir-biriga bog'liq ta'riflarni birga guruhlab, ular nega bog'liqligini nom bilan bildira olamiz. Bu koddan foydalanadigan dasturchilar hamma ta'riflarni o'qib chiqish o'rniga guruhlarga qarab kod bo'ylab yura oladi, shuning uchun o'zlariga kerakli ta'riflarni topish osonroq bo'ladi. Bu kodga yangi funksionallik qo'shadigan dasturchilar dastur tartibli qolishi uchun kodni qayerga joylash kerakligini biladi.

Avvalroq *src/main.rs* va *src/lib.rs* *crate ildizlari* deb atalishini aytgan edik. Bunday nomlanishining sababi shuki, bu ikki fayldan istalganining tarkibi cratening *modul daraxti* (module tree) deb ataladigan modul tuzilmasining ildizida `crate` nomli modulni hosil qiladi.

7-2-listing 7-1-listingdagi tuzilma uchun modul daraxtini ko'rsatadi.

```text
crate
 └── front_of_house
     ├── hosting
     │   ├── add_to_waitlist
     │   └── seat_at_table
     └── serving
         ├── take_order
         ├── serve_order
         └── take_payment
```

*7-2-listing: 7-1-listingdagi kod uchun modul daraxti*

Bu daraxt ba'zi modullar boshqa modullar ichida qanday joylashishini ko'rsatadi, masalan, `hosting` `front_of_house` ichida joylashgan. Daraxt ba'zi modullar *qo'shni* (sibling) ekanini, ya'ni ular bitta modulda aniqlanganini ham ko'rsatadi: `hosting` va `serving` `front_of_house` ichida aniqlangan qo'shni modullar. A modul B modul ichida bo'lsa, A modul B modulning *bolasi* (child), B modul esa A modulning *otasi* (parent) deymiz. E'tibor bering, butun modul daraxtining ildizi `crate` nomli yashirin modul ostida.

Modul daraxti sizga kompyuteringizdagi fayl tizimining papkalar daraxtini eslatishi mumkin, bu juda o'rinli taqqoslash! Fayl tizimidagi papkalar kabi, modullardan kodingizni tartibga solish uchun foydalanasiz. Papkadagi fayllar kabi, modullarimizni ham topish usuli kerak.

---

[← 7.1. Paketlar va cratelar](ch07-01-packages-and-crates.md) | [Mundarija](README.md) | [7.3. Modul daraxtidagi elementga murojaat qilish yo'llari →](ch07-03-paths-for-referring-to-an-item-in-the-module-tree.md)
