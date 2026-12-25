# 9-bob. Xatolar bilan ishlash

Xatolar dasturiy ta'minotda muqarrar, shuning uchun Rustda biror narsa noto'g'ri ketadigan vaziyatlar bilan ishlash uchun bir qator imkoniyatlar bor. Ko'p hollarda Rust kodingiz kompilyatsiya bo'lishidan oldin xato ehtimolini tan olishingizni va biror chora ko'rishingizni talab qiladi. Bu talab xatolarni kodingizni productionga chiqarishdan oldin topib, to'g'ri qayta ishlashingizni ta'minlab, dasturingizni mustahkamroq qiladi!

Rust xatolarni ikkita katta toifaga ajratadi: tuzatib bo'ladigan va tuzatib bo'lmaydigan xatolar. *Fayl topilmadi* kabi *tuzatib bo'ladigan xatoda* (recoverable error) ko'pincha muammoni foydalanuvchiga xabar qilib, amalni qayta urinib ko'rishni xohlaymiz. *Tuzatib bo'lmaydigan xatolar* (unrecoverable errors) esa har doim buglarning alomati, masalan, massiv oxiridan keyingi joyga murojaat qilishga urinish, shuning uchun bunda dasturni darhol to'xtatishni xohlaymiz.

Aksariyat tillar xatolarning bu ikki turini farqlamaydi va ikkalasini ham exceptionlar kabi mexanizmlar yordamida bir xil usulda qayta ishlaydi. Rustda exceptionlar yo'q. Buning o'rniga unda tuzatib bo'ladigan xatolar uchun `Result<T, E>` turi va dastur tuzatib bo'lmaydigan xatoga duch kelganda bajarilishni to'xtatadigan `panic!` makrosi bor. Bu bobda avval `panic!` ni chaqirish ko'rib chiqiladi, keyin `Result<T, E>` qiymatlarini qaytarish haqida gaplashamiz. Bundan tashqari, xatodan keyin tiklanishga urinish yoki bajarilishni to'xtatish haqida qaror qabul qilganda nimalarni hisobga olish kerakligini o'rganamiz.

---

[← 8.3. Kalitlarni qiymatlari bilan hash mapda saqlash](ch08-03-hash-maps.md) | [Mundarija](README.md) | [9.1. `panic!` va tuzatib bo'lmaydigan xatolar →](ch09-01-unrecoverable-errors-with-panic.md)
