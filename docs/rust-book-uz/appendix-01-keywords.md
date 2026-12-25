# A ilova: kalit so'zlar

Quyidagi ro'yxatlarda Rust tili hozir ishlatadigan yoki kelajakda ishlatish uchun band qilib qo'ygan kalit so'zlar keltirilgan. Shu sababli ulardan identifikator sifatida foydalanib bo'lmaydi ([“Raw identifikatorlar”][raw-identifiers] bo'limida muhokama qilinadigan raw identifikatorlar bundan mustasno). *Identifikatorlar* funksiyalar, o'zgaruvchilar, parametrlar, struct maydonlari, modullar, cratelar, konstantalar, makrolar, statik qiymatlar, atributlar, turlar, traitlar yoki lifetimelarning nomlari hisoblanadi.

## Hozir ishlatiladigan kalit so'zlar

Quyida hozir ishlatiladigan kalit so'zlar ro'yxati va ularning vazifasi berilgan.

- **`as`**: primitiv turlarni o'girish (casting), elementni o'z ichiga olgan aniq traitni ko'rsatib, noaniqlikni bartaraf qilish yoki `use` statementlarida elementlarni qayta nomlash.
- **`async`**: joriy threadni bloklash o'rniga `Future` qaytarish.
- **`await`**: `Future` natijasi tayyor bo'lguncha bajarilishni to'xtatib turish.
- **`break`**: sikldan darhol chiqish.
- **`const`**: konstanta elementlarni yoki konstanta raw pointerlarni aniqlash.
- **`continue`**: siklning keyingi iteratsiyasiga o'tish.
- **`crate`**: modul yo'lida crate ildiziga ishora qiladi.
- **`dyn`**: trait objectga dinamik dispatch.
- **`else`**: `if` va `if let` boshqaruv oqimi konstruksiyalarida shart bajarilmagan holat uchun tarmoq.
- **`enum`**: sanab o'tiladigan turni (enumeration) aniqlash.
- **`extern`**: tashqi funksiya yoki o'zgaruvchini bog'lash (link).
- **`false`**: mantiqiy false literali.
- **`fn`**: funksiyani yoki funksiya pointeri turini aniqlash.
- **`for`**: iterator elementlarini sikl bilan aylanib chiqish, traitni implement qilish yoki yuqori tartibli (higher ranked) lifetimeni ko'rsatish.
- **`if`**: shartli ifoda natijasiga qarab tarmoqlanish.
- **`impl`**: turning o'ziga xos (inherent) yoki trait funksionalligini implement qilish.
- **`in`**: `for` sikli sintaksisining qismi.
- **`let`**: o'zgaruvchini bog'lash.
- **`loop`**: shartsiz sikl.
- **`match`**: qiymatni patternlarga solishtirish.
- **`mod`**: modulni aniqlash.
- **`move`**: closureni ushlab olgan hamma qiymatlarining ownershipini oladigan qilish.
- **`mut`**: referencelar, raw pointerlar yoki pattern bog'lanishlarida o'zgaruvchanlikni bildirish.
- **`pub`**: struct maydonlari, `impl` bloklari yoki modullarda ochiq (public) ko'rinishni bildirish.
- **`ref`**: reference orqali bog'lash.
- **`return`**: funksiyadan qaytish.
- **`Self`**: biz aniqlayotgan yoki implement qilayotgan turning tur taxallusi.
- **`self`**: metod chaqirilayotgan instance yoki joriy modul.
- **`static`**: global o'zgaruvchi yoki dastur ishlashining oxirigacha davom etadigan lifetime.
- **`struct`**: structni (structure) aniqlash.
- **`super`**: joriy modulning ota moduli.
- **`trait`**: traitni aniqlash.
- **`true`**: mantiqiy true literali.
- **`type`**: tur taxallusini yoki bog'langan turni aniqlash.
- **`union`**: [union][union] aniqlash; faqat union e'lonida ishlatilganda kalit so'z hisoblanadi.
- **`unsafe`**: unsafe kod, funksiyalar, traitlar yoki implementatsiyalarni bildirish.
- **`use`**: nomlarni scopega olib kirish.
- **`where`**: turni cheklaydigan shartlarni bildirish.
- **`while`**: ifoda natijasiga qarab ishlaydigan shartli sikl.

## Kelajak uchun band qilingan kalit so'zlar

Quyidagi kalit so'zlarning hali hech qanday vazifasi yo'q, lekin Rust ularni kelajakda ishlatish ehtimoli uchun band qilib qo'ygan:

- `abstract`
- `become`
- `box`
- `do`
- `final`
- `gen`
- `macro`
- `override`
- `priv`
- `try`
- `typeof`
- `unsized`
- `virtual`
- `yield`

<a id="raw-identifiers"></a>

## Raw identifikatorlar

*Raw identifikatorlar* kalit so'zlardan odatda ruxsat berilmaydigan joylarda foydalanish imkonini beradigan sintaksis. Raw identifikatordan foydalanish uchun kalit so'z oldiga `r#` prefiksini qo'yasiz.

Masalan, `match` kalit so'z. Nomi `match` bo'lgan mana bu funksiyani kompilyatsiya qilishga harakat qilsangiz:

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn match(needle: &str, haystack: &str) -> bool {
    haystack.contains(needle)
}
```

mana bu xatoni olasiz:

```text
error: expected identifier, found keyword `match`
 --> src/main.rs:4:4
  |
4 | fn match(needle: &str, haystack: &str) -> bool {
  |    ^^^^^ expected identifier, found keyword
```

Xato `match` kalit so'zidan funksiya identifikatori sifatida foydalanib bo'lmasligini ko'rsatadi. `match` dan funksiya nomi sifatida foydalanish uchun raw identifikator sintaksisidan foydalanishingiz kerak, mana bunday:

**Fayl nomi: src/main.rs**

```rust
fn r#match(needle: &str, haystack: &str) -> bool {
    haystack.contains(needle)
}

fn main() {
    assert!(r#match("foo", "foobar"));
}
```

Bu kod hech qanday xatosiz kompilyatsiya bo'ladi. E'tibor bering, funksiya nomidagi `r#` prefiksi uning ta'rifida ham, funksiya `main` da chaqirilgan joyda ham bor.

Raw identifikatorlar tanlagan istalgan so'zingizdan, hatto u band qilingan kalit so'z bo'lsa ham, identifikator sifatida foydalanish imkonini beradi. Bu bizga identifikator nomlarini tanlashda ko'proq erkinlik beradi, shuningdek, bu so'zlar kalit so'z bo'lmagan tilda yozilgan dasturlar bilan integratsiya qilishga imkon beradi. Bundan tashqari, raw identifikatorlar crateingiz ishlatadigan editiondan boshqa Rust editionida yozilgan kutubxonalardan foydalanish imkonini beradi. Masalan, `try` 2015 editionida kalit so'z emas, lekin 2018, 2021 va 2024 editionlarida kalit so'z. 2015 editionida yozilgan va `try` funksiyasi bor kutubxonaga bog'liq bo'lsangiz, keyingi editionlardagi kodingizdan shu funksiyani chaqirish uchun raw identifikator sintaksisidan, bu holda `r#try` dan foydalanishingiz kerak bo'ladi. Editionlar haqida ko'proq ma'lumot uchun [E ilovaga][appendix-e] qarang.

[raw-identifiers]: #raw-identifiers
[union]: https://doc.rust-lang.org/reference/items/unions.html
[appendix-e]: appendix-05-editions.md

---

[← Ilovalar](appendix-00.md) | [Mundarija](README.md) | [B ilova: operatorlar va belgilar →](appendix-02-operators.md)
