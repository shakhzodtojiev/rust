# 7-bob. Paketlar, cratelar va modullar

Katta dasturlar yozgan sari kodni tartibga solish tobora muhimroq bo'lib boradi. Bir-biriga bog'liq funksionallikni guruhlab, har xil imkoniyatlarga tegishli kodni ajratsangiz, ma'lum imkoniyatni bajaradigan kodni qayerdan topish va uning ishlashini o'zgartirish uchun qayerga borish kerakligi aniq bo'ladi.

Shu paytgacha yozgan dasturlarimiz bitta fayldagi bitta modulda edi. Loyiha o'sgan sari kodni avval bir nechta modulga, keyin bir nechta faylga bo'lib tartibga solishingiz kerak. Paketda bir nechta binary crate va ixtiyoriy ravishda bitta kutubxona crate bo'lishi mumkin. Paket o'sgan sari uning qismlarini alohida cratelarga ajratib chiqarishingiz mumkin, ular tashqi bog'liqliklarga aylanadi. Bu bobda shu usullarning hammasi ko'rib chiqiladi. Birga rivojlanadigan, o'zaro bog'liq paketlar to'plamidan iborat juda katta loyihalar uchun Cargo workspacelarni taqdim etadi, ularni 14-bobning [“Cargo workspacelari”][workspaces] bo'limida ko'rib chiqamiz.

Implementatsiya tafsilotlarini inkapsulyatsiya qilishni ham muhokama qilamiz. U koddan yuqoriroq darajada qayta foydalanish imkonini beradi: biror amalni yozib bo'lganingizdan keyin, boshqa kod uning ichki tuzilishini bilmasdan ham kodingizni public interfeysi orqali chaqira oladi. Kodni qanday yozishingiz qaysi qismlar boshqa kod foydalanishi uchun public va qaysi qismlar o'zgartirish huquqini o'zingizda qoldirgan private implementatsiya tafsilotlari ekanini belgilaydi. Bu ham yodda tutishingiz kerak bo'lgan tafsilotlar miqdorini cheklashning bir usuli.

Bunga bog'liq yana bir tushuncha scope: kod yoziladigan ichma-ich kontekstda “scopeda” deb aniqlangan nomlar to'plami bor. Kodni o'qiyotganda, yozayotganda va kompilyatsiya qilayotganda dasturchilar ham, kompilyatorlar ham ma'lum joydagi ma'lum nom o'zgaruvchi, funksiya, struct, enum, modul, konstanta yoki boshqa elementga ishora qiladimi va o'sha element nimani anglatadi, bilishi kerak. Scopelar yaratish va qaysi nomlar scopeda bo'lishi yoki bo'lmasligini o'zgartirish mumkin. Bitta scopeda bir xil nomli ikkita element bo'lishi mumkin emas, nomlar ziddiyatini hal qilish uchun vositalar bor.

Rustda kodingizni tartibga solishni, jumladan qaysi tafsilotlar ochiq, qaysilari private ekanini va dasturlaringizdagi har bir scopeda qanday nomlar borligini boshqarish imkonini beradigan bir nechta imkoniyat bor. Ba'zan birgalikda *modul tizimi* deb ataladigan bu imkoniyatlarga quyidagilar kiradi:

- **Paketlar**: cratelarni yig'ish, testlash va ulashish imkonini beradigan Cargo imkoniyati
- **Cratelar**: kutubxona yoki bajariladigan fayl hosil qiladigan modullar daraxti
- **Modullar va use**: yo'llarning tartibi, scopei va maxfiyligini boshqarish imkonini beradi
- **Yo'llar (paths)**: struct, funksiya yoki modul kabi elementni nomlash usuli

Bu bobda shu imkoniyatlarning hammasini ko'rib chiqamiz, ular bir-biri bilan qanday ishlashini muhokama qilamiz va scopeni boshqarish uchun ulardan qanday foydalanishni tushuntiramiz. Bob oxirida modul tizimini puxta tushunadigan va scopelar bilan professionaldek ishlay oladigan bo'lishingiz kerak!

[workspaces]: ch14-03-cargo-workspaces.md

---

[← 6.3. `if let` va `let...else` bilan ixcham boshqaruv oqimi](ch06-03-if-let.md) | [Mundarija](README.md) | [7.1. Paketlar va cratelar →](ch07-01-packages-and-crates.md)
