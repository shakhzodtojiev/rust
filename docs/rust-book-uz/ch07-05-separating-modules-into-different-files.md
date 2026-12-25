# 7.5. Modullarni alohida fayllarga ajratish

Shu paytgacha bu bobdagi hamma misollar bir nechta modulni bitta faylda aniqladi. Modullar kattalashganda, kod bo'ylab yurish osonroq bo'lishi uchun ularning ta'riflarini alohida faylga ko'chirmoqchi bo'lishingiz mumkin.

Masalan, restoranning bir nechta moduli bo'lgan 7-17-listingdagi koddan boshlaymiz. Hamma modullarni crate ildizi faylida aniqlash o'rniga, modullarni fayllarga ajratamiz. Bu holda crate ildizi fayli *src/lib.rs*, lekin bu usul crate ildizi fayli *src/main.rs* bo'lgan binary cratelar bilan ham ishlaydi.

Avval `front_of_house` modulini o'z fayliga ajratamiz. `front_of_house` modulining jingalak qavslari ichidagi kodni olib tashlab, faqat `mod front_of_house;` e'lonini qoldiring, shunda *src/lib.rs* da 7-21-listingda ko'rsatilgan kod bo'ladi. E'tibor bering, 7-22-listingdagi *src/front_of_house.rs* faylini yaratmagunimizcha bu kompilyatsiya bo'lmaydi.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
mod front_of_house;

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

*7-21-listing: Tanasi _src/front_of_house.rs_ da bo'ladigan `front_of_house` modulini e'lon qilish*

Keyin jingalak qavslar ichidagi kodni 7-22-listingda ko'rsatilganidek, *src/front_of_house.rs* nomli yangi faylga joylang. Kompilyator aynan shu faylga qarashni biladi, chunki u crate ildizida `front_of_house` nomli modul e'loniga duch keldi.

**Fayl nomi: src/front_of_house.rs**

```rust,ignore
pub mod hosting {
    pub fn add_to_waitlist() {}
}
```

*7-22-listing: _src/front_of_house.rs_ dagi `front_of_house` moduli ichidagi ta'riflar*

E'tibor bering, faylni `mod` e'loni bilan modul daraxtingizda faqat *bir marta* yuklash kifoya. Kompilyator fayl loyihaning qismi ekanini bilgandan keyin (va `mod` statementini qayerga qo'yganingizga qarab kod modul daraxtining qayerida turishini bilgandan keyin), loyihangizdagi boshqa fayllar yuklangan fayl kodiga [“Modul daraxtidagi elementga murojaat qilish yo'llari”][paths] bo'limida ko'rib chiqilganidek, u e'lon qilingan joyga bo'lgan yo'l orqali murojaat qilishi kerak. Boshqacha aytganda, `mod` boshqa dasturlash tillarida ko'rgan bo'lishingiz mumkin bo'lgan “include” amali *emas*.

Keyin `hosting` modulini o'z fayliga ajratamiz. Jarayon biroz boshqacha, chunki `hosting` ildiz modulining emas, `front_of_house` ning bola moduli. `hosting` faylini modul daraxtidagi ajdodlari nomi bilan ataladigan yangi papkaga joylaymiz, bu holda u *src/front_of_house*.

`hosting` ni ko'chirishni boshlash uchun *src/front_of_house.rs* ni faqat `hosting` modulining e'loni qoladigan qilib o'zgartiramiz:

**Fayl nomi: src/front_of_house.rs**

```rust,ignore
pub mod hosting;
```

Keyin `hosting` modulidagi ta'riflar turadigan *src/front_of_house* papkasini va *hosting.rs* faylini yaratamiz:

**Fayl nomi: src/front_of_house/hosting.rs**

```rust,ignore
pub fn add_to_waitlist() {}
```

Agar *hosting.rs* ni *src* papkasiga joylaganimizda, kompilyator *hosting.rs* kodi `front_of_house` modulining bolasi sifatida emas, crate ildizida e'lon qilingan `hosting` modulida bo'lishini kutardi. Kompilyatorning qaysi modul kodi uchun qaysi fayllarni tekshirish qoidalari tufayli papkalar va fayllar modul daraxtiga yaqinroq mos keladi.

> <a id="alternate-file-paths"></a>
>
> ## Muqobil fayl yo'llari
>
> Shu paytgacha Rust kompilyatori ishlatadigan eng idiomatik fayl yo'llarini ko'rib chiqdik, lekin Rust fayl yo'lining eskiroq uslubini ham qo'llab-quvvatlaydi. Crate ildizida e'lon qilingan `front_of_house` nomli modul uchun kompilyator modul kodini mana bu joylardan qidiradi:
>
> - *src/front_of_house.rs* (ko'rib chiqqanimiz)
> - *src/front_of_house/mod.rs* (eskiroq uslub, hali ham qo'llab-quvvatlanadigan yo'l)
>
> `front_of_house` ning ichki moduli bo'lgan `hosting` nomli modul uchun kompilyator modul kodini mana bu joylardan qidiradi:
>
> - *src/front_of_house/hosting.rs* (ko'rib chiqqanimiz)
> - *src/front_of_house/hosting/mod.rs* (eskiroq uslub, hali ham qo'llab-quvvatlanadigan yo'l)
>
> Bitta modul uchun ikkala uslubni ham ishlatsangiz, kompilyator xatosini olasiz. Bitta loyihada turli modullar uchun ikkala uslubni aralash ishlatishga ruxsat bor, lekin bu loyihangiz bo'ylab yuradigan odamlarni chalkashtirishi mumkin.
>
> *mod.rs* nomli fayllar ishlatiladigan uslubning asosiy kamchiligi shuki, loyihangizda *mod.rs* nomli fayllar ko'payib ketishi mumkin, ularni muharrirda bir vaqtda ochsangiz, bu chalkashlikka olib keladi.

Har bir modul kodini alohida faylga ko'chirdik, modul daraxti esa o'zgarmadi. Ta'riflar turli fayllarda tursa ham, `eat_at_restaurant` dagi funksiya chaqiruvlari hech qanday o'zgarishsiz ishlaydi. Bu usul modullar o'sgan sari ularni yangi fayllarga ko'chirish imkonini beradi.

E'tibor bering, *src/lib.rs* dagi `pub use crate::front_of_house::hosting` statementi ham o'zgarmadi va `use` crate tarkibida qaysi fayllar kompilyatsiya qilinishiga hech qanday ta'sir qilmaydi. `mod` kalit so'zi modullarni e'lon qiladi va Rust o'sha modulga kiradigan kodni modul bilan bir xil nomli fayldan qidiradi.

## Xulosa

Rust paketni bir nechta cratega va crateni modullarga bo'lish imkonini beradi, shunda bitta modulda aniqlangan elementlarga boshqa moduldan murojaat qila olasiz. Buni mutlaq yoki nisbiy yo'llarni ko'rsatib qilish mumkin. Bu yo'llarni `use` statementi bilan scopega olib kirsa bo'ladi, shunda o'sha scopeda elementdan bir necha marta foydalanish uchun qisqaroq yo'l ishlatasiz. Modul kodi standart holatda private, lekin `pub` kalit so'zini qo'shib, ta'riflarni public qilish mumkin.

Keyingi bobda tartibli kodingizda ishlatishingiz mumkin bo'lgan standart kutubxonadagi ba'zi to'plam ma'lumot tuzilmalarini ko'rib chiqamiz.

[paths]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.md

---

[← 7.4. Yo'llarni `use` kalit so'zi bilan scopega olib kirish](ch07-04-bringing-paths-into-scope-with-the-use-keyword.md) | [Mundarija](README.md) | [8-bob. Keng tarqalgan to'plamlar →](ch08-00-common-collections.md)
