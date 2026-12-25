# 3.4. Izohlar

Hamma dasturchilar kodini tushunarli qilishga intiladi, lekin ba'zan qo'shimcha tushuntirish kerak bo'ladi. Bunday hollarda dasturchilar manba kodda *izohlar* (comments) qoldiradi. Kompilyator ularni e'tiborsiz qoldiradi, lekin manba kodni o'qiyotgan odamlarga ular foydali bo'lishi mumkin.

Oddiy izohga misol:

```rust
// salom, dunyo
```

Rustda izohning odatiy uslubi ikkita qiya chiziq bilan boshlanadi va qator oxirigacha davom etadi. Bir qatordan uzun izohlarda har bir qatorga `//` qo'yish kerak bo'ladi, mana bunday:

```rust
// Bu yerda murakkab ish qilyapmiz, u shunchalik uzunki, uni tushuntirish
// uchun bir necha qatorli izoh kerak! Uf! Umid qilamizki, bu izoh nima
// bo'layotganini tushuntirib beradi.
```

Izohlarni kod turgan qatorlarning oxiriga ham qo'yish mumkin:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let lucky_number = 7; // Bugun omadim chopyapti
}
```

Lekin ularni ko'pincha mana bu ko'rinishda uchratasiz: izoh o'zi tushuntirayotgan kod ustida, alohida qatorda turadi:

**Fayl nomi: src/main.rs**

```rust
fn main() {
    // Bugun omadim chopyapti
    let lucky_number = 7;
}
```

Rustda izohlarning yana bir turi, hujjat izohlari (documentation comments) ham bor. Ularni 14-bobning [“Crateni Crates.io saytida nashr qilish”][publishing] bo'limida muhokama qilamiz.

[publishing]: ch14-02-publishing-to-crates-io.md

---

[← 3.3. Funksiyalar](ch03-03-how-functions-work.md) | [Mundarija](README.md) | [3.5. Boshqaruv oqimi →](ch03-05-control-flow.md)
