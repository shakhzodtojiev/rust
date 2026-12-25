# 13-bob. Funksional til imkoniyatlari: iteratorlar va closurelar

Rust dizayni ko'plab mavjud tillar va usullardan ilhomlangan, ulardan biri *funksional dasturlash* bo'lib, u katta ta'sir ko'rsatgan. Funksional uslubda dasturlash ko'pincha funksiyalardan qiymat sifatida foydalanishni o'z ichiga oladi: ularni argumentlarda berish, boshqa funksiyalardan qaytarish, keyin bajarish uchun o'zgaruvchilarga saqlash va hokazo.

Bu bobda funksional dasturlash nima yoki nima emasligi haqida bahslashmaymiz, buning o'rniga Rustning ko'pincha funksional deb ataladigan ko'plab tillardagi imkoniyatlarga o'xshash ba'zi imkoniyatlarini muhokama qilamiz.

Aniqrog'i, quyidagilarni ko'rib chiqamiz:

- *Closurelar*: o'zgaruvchiga saqlash mumkin bo'lgan, funksiyaga o'xshash konstruksiya
- *Iteratorlar*: elementlar ketma-ketligini qayta ishlash usuli
- 12-bobdagi I/O loyihasini yaxshilash uchun closurelar va iteratorlardan qanday foydalanish
- Closurelar va iteratorlarning tezligi (oldindan aytib qo'yamiz: ular siz o'ylagandan tezroq!)

Rustning pattern matching va enumlar kabi funksional uslub ta'siridagi ba'zi boshqa imkoniyatlarini allaqachon ko'rib chiqqanmiz. Closurelar va iteratorlarni puxta o'zlashtirish tez va Rust uslubidagi kod yozishning muhim qismi bo'lgani uchun, butun shu bobni ularga bag'ishlaymiz.

---

[← 12.6. Xatolarni standart xato oqimiga yo'naltirish](ch12-06-writing-to-stderr-instead-of-stdout.md) | [Mundarija](README.md) | [13.1. Closurelar →](ch13-01-closures.md)
