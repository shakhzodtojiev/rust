# 16-bob. Qo'rquvsiz concurrency

Concurrent dasturlashni xavfsiz va samarali boshqarish Rustning yana bir asosiy maqsadi. Dasturning turli qismlari mustaqil bajariladigan *concurrent dasturlash* va dasturning turli qismlari bir vaqtda bajariladigan *parallel dasturlash* ko'proq kompyuterlar o'zining bir nechta protsessoridan foydalangani sari tobora muhimroq bo'lib bormoqda. Tarixan bunday kontekstlarda dasturlash qiyin va xatolarga moyil bo'lgan. Rust buni o'zgartirishga umid qiladi.

Boshida Rust jamoasi xotira xavfsizligini ta'minlash va concurrency muammolarining oldini olishni har xil usullar bilan hal qilinadigan ikkita alohida masala deb o'ylagan. Vaqt o'tib, jamoa ownership va turlar tizimi xotira xavfsizligini *va* concurrency muammolarini boshqarishga yordam beradigan kuchli vositalar to'plami ekanini aniqladi! Ownership va turlarni tekshirishdan foydalanish tufayli, Rustda ko'p concurrency xatolari ishlash vaqtidagi emas, kompilyatsiya vaqtidagi xatolar. Shuning uchun, ishlash vaqtidagi concurrency bugi yuz beradigan aniq sharoitlarni qayta yaratishga ko'p vaqt sarflashingiz o'rniga, noto'g'ri kod kompilyatsiya bo'lmaydi va muammoni tushuntiradigan xatoni ko'rsatadi. Natijada kodingizni u productionga chiqarilganidan keyin emas, uning ustida ishlayotganingizda tuzata olasiz. Rustning bu jihatiga *fearless concurrency* (qo'rqmasdan concurrency) deb nom qo'yganmiz. Fearless concurrency sezilmas buglardan xoli va yangi buglar kiritmasdan refaktoring qilish oson bo'lgan kod yozish imkonini beradi.

> Eslatma: soddalik uchun ko'p muammolarni aniqroq qilib *concurrent va/yoki parallel* deyish o'rniga *concurrent* deb ataymiz. Bu bobda *concurrent* so'zini har safar ishlatganimizda, uni xayolan *concurrent va/yoki parallel* bilan almashtiring. Bu farq muhimroq bo'ladigan keyingi bobda aniqroq gapiramiz.

Ko'p tillar concurrent muammolarni hal qilish uchun taklif qiladigan yechimlarida qat'iy. Masalan, Erlangda xabar uzatishga asoslangan concurrency uchun nafis funksionallik bor, lekin threadlar orasida holatni bo'lishishning faqat noqulay yo'llari bor. Mumkin bo'lgan yechimlarning faqat bir qismini qo'llab-quvvatlash yuqori darajali tillar uchun oqilona strategiya, chunki yuqori darajali til abstraksiyalarga ega bo'lish uchun boshqaruvning bir qismidan voz kechish evaziga foyda va'da qiladi. Biroq quyi darajali tillardan har qanday vaziyatda eng tez ishlaydigan yechimni berish kutiladi va ularda apparat ustidagi abstraksiyalar kamroq. Shuning uchun Rust muammolarni vaziyatingiz va talablaringizga mos usulda modellashtirish uchun turli vositalarni taklif qiladi.

Bu bobda ko'rib chiqadigan mavzular:

- Bir vaqtda bir nechta kod qismini ishga tushirish uchun threadlarni qanday yaratish
- Kanallar threadlar orasida xabar yuboradigan *xabar uzatishga asoslangan* (message-passing) concurrency
- Bir nechta thread biror ma'lumotga murojaat qila oladigan *umumiy holatga asoslangan* (shared-state) concurrency
- Rustning concurrency kafolatlarini standart kutubxona taqdim etadigan turlar bilan birga foydalanuvchi aniqlagan turlarga ham kengaytiradigan `Sync` va `Send` traitlari

---

[← 15.6. Reference halqalari xotirani sizdirishi mumkin](ch15-06-reference-cycles.md) | [Mundarija](README.md) | [16.1. Kodni bir vaqtda bajarish uchun threadlardan foydalanish →](ch16-01-threads.md)
