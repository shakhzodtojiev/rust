# 15-bob. Smart pointerlar

Pointer xotiradagi manzilni saqlaydigan o'zgaruvchi uchun umumiy tushuncha. Bu manzil boshqa biror ma'lumotga ishora qiladi, ya'ni uni “ko'rsatadi”. Rustda pointerning eng keng tarqalgan turi 4-bobda o'rgangan referenceingiz. Referencelar `&` belgisi bilan bildiriladi va ko'rsatayotgan qiymatini borrow qiladi. Ularda ma'lumotga ishora qilishdan boshqa maxsus imkoniyatlar yo'q va qo'shimcha xarajat ham yo'q.

*Smart pointerlar* esa pointer kabi ishlaydigan, lekin qo'shimcha metama'lumot va imkoniyatlari ham bor ma'lumot tuzilmalari. Smart pointerlar tushunchasi faqat Rustga xos emas: smart pointerlar C++ da paydo bo'lgan va boshqa tillarda ham bor. Rustning standart kutubxonasida referencelar beradigan funksionallikdan ko'proq narsa beradigan turli smart pointerlar aniqlangan. Umumiy tushunchani o'rganish uchun smart pointerlarning bir nechta har xil misolini, jumladan *referencelarni sanaydigan* (reference counting) smart pointer turini ko'rib chiqamiz. Bu pointer egalar sonini kuzatib borib va egalar qolmaganda ma'lumotni tozalab, ma'lumotning bir nechta egasi bo'lishiga ruxsat berish imkonini beradi.

Ownership va borrowing tushunchasi bor Rustda referencelar va smart pointerlar orasida yana bir farq bor: referencelar ma'lumotni faqat borrow qiladi, smart pointerlar esa ko'p hollarda ko'rsatayotgan ma'lumotiga *egalik qiladi*.

Smart pointerlar odatda structlar yordamida implement qilinadi. Oddiy structdan farqli ravishda, smart pointerlar `Deref` va `Drop` traitlarini implement qiladi. `Deref` traiti smart pointer structining instancei reference kabi ishlashiga imkon beradi, shunda kodingizni referencelar bilan ham, smart pointerlar bilan ham ishlaydigan qilib yoza olasiz. `Drop` traiti smart pointer instancei scopedan chiqqanda ishga tushiriladigan kodni moslashtirish imkonini beradi. Bu bobda shu ikkala traitni muhokama qilamiz va ular smart pointerlar uchun nega muhim ekanini ko'rsatamiz.

Smart pointer patterni Rustda tez-tez ishlatiladigan umumiy dizayn patterni bo'lgani uchun, bu bob mavjud hamma smart pointerlarni qamrab olmaydi. Ko'p kutubxonalarning o'z smart pointerlari bor va siz ham o'zingiznikini yozishingiz mumkin. Standart kutubxonadagi eng keng tarqalgan smart pointerlarni ko'rib chiqamiz:

- `Box<T>`, heapda qiymatlar uchun xotira ajratish uchun
- `Rc<T>`, bir nechta egaga ruxsat beradigan, referencelarni sanaydigan tur
- `Ref<T>` va `RefMut<T>`: ularga borrowing qoidalarini kompilyatsiya vaqtida emas, ishlash vaqtida tekshiradigan `RefCell<T>` turi orqali murojaat qilinadi

Bundan tashqari, o'zgarmas tur ichki qiymatni o'zgartirish uchun API taqdim etadigan *ichki o'zgaruvchanlik* (interior mutability) patternini ko'rib chiqamiz. Reference halqalarini ham muhokama qilamiz: ular qanday qilib xotira sizishiga olib kelishi mumkin va buning oldini qanday olish kerak.

Boshladik!

---

[← 14.5. Cargoni o'z buyruqlaringiz bilan kengaytirish](ch14-05-extending-cargo.md) | [Mundarija](README.md) | [15.1. Heapdagi ma'lumotga `Box<T>` bilan ishora qilish →](ch15-01-box.md)
