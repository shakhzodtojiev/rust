# 14.1. Buildni reliz profillari bilan sozlash

Rustda *reliz profillari* (release profiles) dasturchiga kodni kompilyatsiya qilishning turli opsiyalarini ko'proq boshqarish imkonini beradigan, har xil konfiguratsiyali, oldindan aniqlangan va moslashtirish mumkin bo'lgan profillar. Har bir profil boshqalaridan mustaqil sozlanadi.

Cargoda ikkita asosiy profil bor: `cargo build` ni ishga tushirganingizda Cargo ishlatadigan `dev` profili va `cargo build --release` ni ishga tushirganingizda Cargo ishlatadigan `release` profili. `dev` profili ishlab chiqish uchun yaxshi standart qiymatlar bilan aniqlangan, `release` profilida esa reliz yig'ishlari uchun yaxshi standart qiymatlar bor.

Bu profil nomlari sizga yig'ish natijalaridan tanish bo'lishi mumkin:

```console
$ cargo build
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
$ cargo build --release
    Finished `release` profile [optimized] target(s) in 0.32s
```

`dev` va `release` kompilyator ishlatadigan shu har xil profillar.

Loyihaning *Cargo.toml* faylida `[profile.*]` bo'limlarini ochiq qo'shmagan bo'lsangiz, Cargo har bir profil uchun standart sozlamalarni qo'llaydi. Moslashtirmoqchi bo'lgan profilingiz uchun `[profile.*]` bo'limlarini qo'shib, standart sozlamalarning istalgan qismini qayta belgilaysiz. Masalan, `dev` va `release` profillari uchun `opt-level` sozlamasining standart qiymatlari quyidagicha:

**Fayl nomi: Cargo.toml**

```toml
[profile.dev]
opt-level = 0

[profile.release]
opt-level = 3
```

`opt-level` sozlamasi Rust kodingizga qo'llaydigan optimallashtirishlar sonini 0 dan 3 gacha bo'lgan oraliqda boshqaradi. Ko'proq optimallashtirish qo'llash kompilyatsiya vaqtini uzaytiradi, shuning uchun ishlab chiqish bosqichida bo'lsangiz va kodingizni tez-tez kompilyatsiya qilsangiz, hosil bo'lgan kod sekinroq ishlasa ham, tezroq kompilyatsiya qilish uchun kamroq optimallashtirishni xohlaysiz. Shu sababli `dev` uchun standart `opt-level` `0`. Kodingizni reliz qilishga tayyor bo'lganingizda, kompilyatsiyaga ko'proq vaqt sarflagan ma'qul. Reliz rejimida faqat bir marta kompilyatsiya qilasiz, lekin kompilyatsiya qilingan dasturni ko'p marta ishga tushirasiz, shuning uchun reliz rejimi tezroq ishlaydigan kod evaziga kompilyatsiya vaqtini uzaytiradi. Shu sababli `release` profili uchun standart `opt-level` `3`.

Standart sozlamani *Cargo.toml* da unga boshqa qiymat qo'shib qayta belgilashingiz mumkin. Masalan, ishlab chiqish profilida 1-darajali optimallashtirishdan foydalanmoqchi bo'lsak, loyihamizning *Cargo.toml* fayliga shu ikki qatorni qo'shishimiz mumkin:

**Fayl nomi: Cargo.toml**

```toml
[profile.dev]
opt-level = 1
```

Bu kod standart `0` sozlamasini qayta belgilaydi. Endi `cargo build` ni ishga tushirsak, Cargo `dev` profilining standart qiymatlaridan va biz moslashtirgan `opt-level` dan foydalanadi. `opt-level` ni `1` ga o'rnatganimiz uchun, Cargo standart holatdagidan ko'proq, lekin reliz yig'ishidagidan kamroq optimallashtirish qo'llaydi.

Har bir profil uchun konfiguratsiya opsiyalari va standart qiymatlarning to'liq ro'yxati uchun [Cargo hujjatlariga](https://doc.rust-lang.org/cargo/reference/profiles.html) qarang.

---

[← 14-bob. Cargo va Crates.io haqida batafsilroq](ch14-00-more-about-cargo.md) | [Mundarija](README.md) | [14.2. Crateni Crates.io saytida nashr qilish →](ch14-02-publishing-to-crates-io.md)
