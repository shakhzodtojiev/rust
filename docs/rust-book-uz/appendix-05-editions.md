# E ilova: editionlar

1-bobda `cargo new` *Cargo.toml* faylingizga edition haqida biroz metama'lumot qo'shishini ko'rdingiz. Bu ilovada u nimani anglatishi haqida gaplashamiz!

Rust tili va kompilyatori olti haftalik reliz sikliga ega, ya'ni foydalanuvchilar yangi imkoniyatlarni uzluksiz olib turadi. Boshqa dasturlash tillari kattaroq o'zgarishlarni kamroq chiqaradi; Rust esa kichikroq yangilanishlarni tez-tez chiqaradi. Vaqt o'tishi bilan bu kichik o'zgarishlarning hammasi yig'ilib boradi. Lekin relizdan relizga orqaga qarab “Voy, Rust 1.10 bilan Rust 1.31 orasida Rust qanchalik o'zgarib ketibdi!” deyish qiyin bo'lishi mumkin.

Taxminan har uch yilda Rust jamoasi Rustning yangi *editionini* chiqaradi. Har bir edition tilga qo'shilgan imkoniyatlarni to'liq yangilangan hujjatlar va vositalar bilan tushunarli bir paketga birlashtiradi. Yangi editionlar odatdagi olti haftalik reliz jarayonining bir qismi sifatida chiqadi.

Editionlar har xil odamlar uchun har xil maqsadga xizmat qiladi:

- Rustdan faol foydalanadiganlar uchun yangi edition bosqichma-bosqich kiritilgan o'zgarishlarni tushunish oson bo'lgan bir paketga birlashtiradi.
- Rustdan foydalanmaydiganlar uchun yangi edition katta yutuqlar qo'shilganini, ya'ni Rustga yana bir bor qarab chiqishga arzishini bildiradi.
- Rustni ishlab chiqadiganlar uchun yangi edition butun loyihani umumiy maqsad atrofida birlashtiradi.

Bu matn yozilayotgan paytda to'rtta Rust editioni mavjud: Rust 2015, Rust 2018, Rust 2021 va Rust 2024. Bu kitob Rust 2024 editionida qabul qilingan uslubda yozilgan.

*Cargo.toml* dagi `edition` kaliti kompilyator kodingiz uchun qaysi editiondan foydalanishi kerakligini ko'rsatadi. Bu kalit bo'lmasa, eski kod bilan moslikni saqlash uchun Rust edition qiymati sifatida `2015` dan foydalanadi.

Har bir loyiha standart 2015 editionidan boshqa editionni tanlashi mumkin. Editionlarda mos kelmaydigan o'zgarishlar bo'lishi mumkin, masalan, koddagi identifikatorlar bilan to'qnashadigan yangi kalit so'z qo'shilishi. Biroq bunday o'zgarishlarni o'zingiz tanlamaguningizcha, foydalanayotgan Rust kompilyatori versiyasini yangilasangiz ham, kodingiz kompilyatsiya bo'lishda davom etadi.

Rust kompilyatorining hamma versiyalari o'zi chiqishidan oldin mavjud bo'lgan istalgan editionni qo'llab-quvvatlaydi va qo'llab-quvvatlanadigan istalgan editionlardagi cratelarni birga bog'lay (link) oladi. Edition o'zgarishlari faqat kompilyator kodni dastlab parse qilishiga ta'sir qiladi. Shuning uchun siz Rust 2015 dan, bog'liqliklaringizdan biri esa Rust 2018 dan foydalansa, loyihangiz kompilyatsiya bo'ladi va shu bog'liqlikdan foydalana oladi. Teskari vaziyat, ya'ni loyihangiz Rust 2018 dan, bog'liqlik esa Rust 2015 dan foydalanadigan holat ham ishlaydi.

Aniqroq aytsak: ko'pchilik imkoniyatlar hamma editionlarda mavjud bo'ladi. Istalgan Rust editionidan foydalanadigan dasturchilar yangi barqaror relizlar chiqqan sari yaxshilanishlarni ko'rishda davom etadi. Biroq ba'zi hollarda, asosan yangi kalit so'zlar qo'shilganda, ba'zi yangi imkoniyatlar faqat keyingi editionlarda mavjud bo'lishi mumkin. Bunday imkoniyatlardan foydalanmoqchi bo'lsangiz, editionni almashtirishingiz kerak bo'ladi.

Batafsilroq ma'lumot uchun [*The Rust Edition Guide*][edition-guide] ga qarang. Bu editionlar orasidagi farqlarni sanab o'tadigan va kodingizni `cargo fix` orqali yangi editionga avtomatik yangilashni tushuntiradigan to'liq kitob.

[edition-guide]: https://doc.rust-lang.org/stable/edition-guide

---

[← D ilova: foydali dasturlash vositalari](appendix-04-useful-development-tools.md) | [Mundarija](README.md) | [F ilova: kitobning tarjimalari →](appendix-06-translation.md)
