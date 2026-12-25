# 21-bob. Yakuniy loyiha: ko'p threadli veb-server yaratish

Uzoq yo'l bosib o'tdik, lekin kitobning oxiriga yetib keldik. Bu bobda oxirgi boblarda ko'rib chiqqan ba'zi tushunchalarni ko'rsatish va avvalgi ba'zi darslarni takrorlash uchun birga yana bir loyiha yaratamiz.

Yakuniy loyihamizda “Hello!” deydigan va veb-brauzerda 21-1-rasmdagidek ko'rinadigan veb-server yaratamiz.

Veb-server yaratish rejamiz mana bunday:

1. TCP va HTTP haqida biroz o'rganish.
2. Socketda TCP ulanishlarini tinglash.
3. Oz sondagi HTTP so'rovlarini parse qilish.
4. To'g'ri HTTP javobini yaratish.
5. Thread pool bilan serverimizning o'tkazuvchanligini oshirish.

<img src="img/trpl21-01.png" width="50%" alt="127.0.0.1:8080 manzilini ochgan veb-brauzer skrinshoti, unda “Hello! Hi from Rust” matni bor veb-sahifa ko'rsatilgan">

*21-1-rasm: birga yaratadigan yakuniy loyihamiz*

Boshlashdan oldin ikkita tafsilotni aytib o'tishimiz kerak. Birinchidan, biz foydalanadigan usul Rust bilan veb-server yaratishning eng yaxshi usuli bo'lmaydi. Hamjamiyat a'zolari [crates.io](https://crates.io/) da productionga tayyor bir qancha cratelarni e'lon qilgan, ularda biz yaratadiganimizdan to'liqroq veb-server va thread pool implementatsiyalari bor. Biroq bu bobdagi maqsadimiz oson yo'lni tanlash emas, o'rganishingizga yordam berish. Rust tizim dasturlash tili bo'lgani uchun, o'zimizga kerakli abstraksiya darajasini tanlay olamiz va boshqa tillarda mumkin yoki amaliy bo'lganidan pastroq darajaga tusha olamiz.

Ikkinchidan, bu yerda async va awaitdan foydalanmaymiz. Async runtime yaratishni qo'shmasa ham, thread pool yaratishning o'zi yetarlicha katta vazifa! Biroq async va await bu bobda ko'radigan ba'zi muammolarga qanday qo'llanishi mumkinligini aytib o'tamiz. Oxir-oqibat, 17-bobda ta'kidlaganimizdek, ko'p async runtimelar o'z ishini boshqarish uchun thread poollardan foydalanadi.

Shuning uchun oddiy HTTP server va thread poolni qo'lda yozamiz, shunda kelajakda foydalanishingiz mumkin bo'lgan cratelar ortidagi umumiy g'oyalar va usullarni o'rganasiz.

---

[← 20.5. Makrolar](ch20-05-macros.md) | [Mundarija](README.md) | [21.1. Bitta threadli veb-server yaratish →](ch21-01-single-threaded.md)
