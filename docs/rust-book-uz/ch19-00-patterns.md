# 19-bob. Patternlar va matching

Patternlar Rustda ham murakkab, ham sodda turlarning tuzilishiga moslash uchun maxsus sintaksis. Patternlardan `match` ifodalari va boshqa konstruksiyalar bilan birga foydalanish dasturning boshqaruv oqimi ustidan ko'proq nazorat beradi. Pattern mana bularning qandaydir birikmasidan iborat:

- Literallar
- Destructure qilingan massivlar, enumlar, structlar yoki tuplelar
- O'zgaruvchilar
- Wildcardlar
- O'rinbosarlar

Patternlarga ba'zi misollar: `x`, `(a, 3)` va `Some(Color::Red)`. Patternlar yaroqli bo'lgan kontekstlarda bu qismlar ma'lumotning shaklini tasvirlaydi. Keyin dasturimiz qiymatlarni patternlarga solishtirib, ma'lum kod qismini bajarishda davom etish uchun ma'lumotning shakli to'g'ri yoki noto'g'riligini aniqlaydi.

Patterndan foydalanish uchun uni biror qiymat bilan taqqoslaymiz. Pattern qiymatga mos kelsa, qiymatning qismlaridan kodimizda foydalanamiz. 6-bobda patternlardan foydalangan `match` ifodalarini, masalan, tangalarni saralash mashinasi misolini eslang. Qiymat patternning shakliga mos kelsa, nomlangan qismlardan foydalana olamiz. Mos kelmasa, pattern bilan bog'liq kod ishlamaydi.

Bu bob patternlarga oid hamma narsa bo'yicha ma'lumotnoma. Patternlardan foydalanish mumkin bo'lgan joylarni, refutable (mos kelmay qolishi mumkin bo'lgan) va irrefutable (har doim mos keladigan) patternlar orasidagi farqni va uchratishingiz mumkin bo'lgan har xil pattern sintaksislarini ko'rib chiqamiz. Bob oxirida ko'p tushunchalarni aniq ifodalash uchun patternlardan qanday foydalanishni bilib olasiz.

---

[← 18.3. Obyektga yo'naltirilgan dizayn patternini yozish](ch18-03-oo-design-patterns.md) | [Mundarija](README.md) | [19.1. Pattern ishlatish mumkin bo'lgan barcha joylar →](ch19-01-all-the-places-for-patterns.md)
