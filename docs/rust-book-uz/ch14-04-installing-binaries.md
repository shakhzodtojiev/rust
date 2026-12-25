# 14.4. Binary fayllarni `cargo install` bilan o'rnatish

`cargo install` buyrug'i binary cratelarni lokal o'rnatish va ulardan foydalanish imkonini beradi. Bu tizim paketlarini almashtirish uchun mo'ljallanmagan, u Rust dasturchilari boshqalar [crates.io](https://crates.io/) da bo'lishgan vositalarni o'rnatishi uchun qulay usul. E'tibor bering, faqat binary target bor paketlarni o'rnatishingiz mumkin. *Binary target* cratening *src/main.rs* fayli yoki binary deb ko'rsatilgan boshqa fayli bo'lganda yaratiladigan, ishga tushirsa bo'ladigan dastur. Kutubxona targeti esa o'zi ishga tushmaydi, lekin boshqa dasturlarga qo'shish uchun mos. Odatda cratelarning README faylida crate kutubxonami, unda binary target bormi yoki ikkalasi hammi, shu haqda ma'lumot bo'ladi.

`cargo install` bilan o'rnatilgan hamma binary fayllar o'rnatish ildizining *bin* papkasida saqlanadi. Rustni *rustup.rs* yordamida o'rnatgan bo'lsangiz va maxsus konfiguratsiyalaringiz bo'lmasa, bu papka *$HOME/.cargo/bin* bo'ladi. `cargo install` bilan o'rnatgan dasturlaringizni ishga tushira olish uchun bu papka `$PATH` ingizda ekaniga ishonch hosil qiling.

Masalan, 12-bobda fayllarda qidirish uchun `grep` vositasining `ripgrep` deb ataladigan Rust implementatsiyasi borligini aytgan edik. `ripgrep` ni o'rnatish uchun quyidagini ishga tushirishimiz mumkin:

```console
$ cargo install ripgrep
    Updating crates.io index
  Downloaded ripgrep v14.1.1
  Downloaded 1 crate (213.6 KB) in 0.40s
  Installing ripgrep v14.1.1
--snip--
   Compiling grep v0.3.2
    Finished `release` profile [optimized + debuginfo] target(s) in 6.73s
  Installing ~/.cargo/bin/rg
   Installed package `ripgrep v14.1.1` (executable `rg`)
```

Natijaning oxirgidan oldingi qatori o'rnatilgan binary faylning joyini va nomini ko'rsatadi, `ripgrep` da bu `rg`. Avval aytilganidek, o'rnatish papkasi `$PATH` ingizda bo'lsa, `rg --help` ni ishga tushirib, fayllarda qidirish uchun tezroq, Rustga yaqinroq vositadan foydalanishni boshlashingiz mumkin!

---

[← 14.3. Cargo workspacelari](ch14-03-cargo-workspaces.md) | [Mundarija](README.md) | [14.5. Cargoni o'z buyruqlaringiz bilan kengaytirish →](ch14-05-extending-cargo.md)
