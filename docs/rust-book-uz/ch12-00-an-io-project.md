# 12-bob. I/O loyihasi: buyruqlar qatori dasturini yaratish

Bu bob shu paytgacha o'rgangan ko'plab ko'nikmalaringizni takrorlash va standart kutubxonaning yana bir nechta imkoniyatini o'rganish uchun. Endi bilgan ba'zi Rust tushunchalaringizni mashq qilish uchun fayl hamda buyruqlar qatori kirishi/chiqishi bilan ishlaydigan buyruqlar qatori vositasini yaratamiz.

Rustning tezligi, xavfsizligi, bitta binary fayl hosil qilishi va turli platformalarni qo'llab-quvvatlashi uni buyruqlar qatori vositalarini yaratish uchun ajoyib tilga aylantiradi. Shuning uchun loyihamizda klassik buyruqlar qatori qidiruv vositasi `grep` (**g**lobally search a **r**egular **e**xpression and **p**rint, ya'ni regular ifodani hamma joydan qidirish va chiqarish) ning o'z versiyamizni yaratamiz. Eng oddiy holatda `grep` ko'rsatilgan fayldan ko'rsatilgan stringni qidiradi. Buning uchun `grep` argument sifatida fayl yo'li va stringni oladi. Keyin faylni o'qiydi, unda argumentdagi string bor qatorlarni topadi va shu qatorlarni chiqaradi.

Yo'l-yo'lakay buyruqlar qatori vositamiz boshqa ko'plab buyruqlar qatori vositalari ishlatadigan terminal imkoniyatlaridan qanday foydalanishini ko'rsatamiz. Foydalanuvchi vositamizning xatti-harakatini sozlashi uchun muhit o'zgaruvchisining qiymatini o'qiymiz. Xato xabarlarini ham standart chiqish (`stdout`) o'rniga standart xato konsol oqimiga (`stderr`) chiqaramiz, shunda foydalanuvchi, masalan, muvaffaqiyatli natijani faylga yo'naltirib, xato xabarlarini baribir ekranda ko'ra oladi.

Rust hamjamiyati a'zosi Andrew Gallant `grep` ning to'liq imkoniyatli, juda tez versiyasini allaqachon yaratgan, u `ripgrep` deb ataladi. Unga qaraganda bizning versiyamiz ancha sodda bo'ladi, lekin bu bob sizga `ripgrep` kabi haqiqiy loyihani tushunish uchun kerakli asosiy bilimlarning bir qismini beradi.

`grep` loyihamiz shu paytgacha o'rgangan bir nechta tushunchangizni birlashtiradi:

- Kodni tashkil qilish ([7-bob][ch7])
- Vectorlar va stringlardan foydalanish ([8-bob][ch8])
- Xatolar bilan ishlash ([9-bob][ch9])
- O'rinli joyda traitlar va lifetimelardan foydalanish ([10-bob][ch10])
- Testlar yozish ([11-bob][ch11])

Closurelar, iteratorlar va trait objectlarni ham qisqacha tanishtiramiz, ular [13-bob][ch13] va [18-bobda][ch18] batafsil ko'rib chiqiladi.

[ch7]: ch07-00-managing-growing-projects-with-packages-crates-and-modules.md
[ch8]: ch08-00-common-collections.md
[ch9]: ch09-00-error-handling.md
[ch10]: ch10-00-generics.md
[ch11]: ch11-00-testing.md
[ch13]: ch13-00-functional-features.md
[ch18]: ch18-00-oop.md

---

[← 11.3. Testlarni tashkil qilish](ch11-03-test-organization.md) | [Mundarija](README.md) | [12.1. Buyruqlar qatori argumentlarini qabul qilish →](ch12-01-accepting-command-line-arguments.md)
