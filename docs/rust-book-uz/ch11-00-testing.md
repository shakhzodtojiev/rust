# 11-bob. Avtomatik testlar yozish

Edsger V. Deykstra 1972-yilda yozgan “The Humble Programmer” essesida shunday degan edi: “dasturni testlash buglar borligini ko'rsatishning juda samarali usuli bo'lishi mumkin, lekin ularning yo'qligini ko'rsatish uchun u butunlay yaroqsiz”. Bu imkonimiz boricha ko'proq testlashga harakat qilmasligimiz kerak degani emas!

Dasturlarimizning *to'g'riligi* (correctness) kodimiz biz mo'ljallagan ishni qay darajada bajarishini bildiradi. Rust dasturlarning to'g'riligiga katta e'tibor bilan yaratilgan, lekin to'g'rilik murakkab va uni isbotlash oson emas. Rustning turlar tizimi bu yukning juda katta qismini o'z zimmasiga oladi, lekin turlar tizimi hamma narsani ushlay olmaydi. Shuning uchun Rustda dasturning avtomatlashtirilgan testlarini yozish imkoniyati ham bor.

Berilgan har qanday songa 2 qo'shadigan `add_two` funksiyasini yozdik deylik. Bu funksiyaning signaturasi parametr sifatida butun son qabul qiladi va natija sifatida butun son qaytaradi. Bu funksiyani yozib, kompilyatsiya qilganimizda, Rust shu paytgacha o'rgangan hamma tur va borrow tekshiruvlarini bajaradi va, masalan, bu funksiyaga `String` qiymati yoki yaroqsiz reference bermayotganimizni ta'minlaydi. Lekin Rust bu funksiya aynan biz mo'ljallagan ishni bajarishini, ya'ni, aytaylik, parametrga 10 qo'shib yoki parametrdan 50 ayirib emas, unga 2 qo'shib qaytarishini tekshira *olmaydi*! Testlar aynan shu yerda kerak bo'ladi.

Masalan, `add_two` funksiyasiga `3` ni berganimizda qaytarilgan qiymat `5` bo'lishini tasdiqlaydigan testlar yozishimiz mumkin. Mavjud to'g'ri xatti-harakat o'zgarmaganiga ishonch hosil qilish uchun kodimizga o'zgartirish kiritgan har safar bu testlarni ishga tushira olamiz.

Testlash murakkab ko'nikma: yaxshi testlar yozishning hamma tafsilotlarini bir bobda qamrab ololmasak ham, bu bobda Rustning testlash vositalari qanday ishlashini muhokama qilamiz. Testlar yozishda sizga mavjud annotatsiyalar va makrolar, testlarni ishga tushirishning standart xatti-harakati va opsiyalari hamda testlarni unit testlar va integratsion testlarga qanday tashkil qilish haqida gaplashamiz.

---

[← 10.3. Referencelarni lifetimelar bilan tekshirish](ch10-03-lifetime-syntax.md) | [Mundarija](README.md) | [11.1. Testlar qanday yoziladi →](ch11-01-writing-tests.md)
