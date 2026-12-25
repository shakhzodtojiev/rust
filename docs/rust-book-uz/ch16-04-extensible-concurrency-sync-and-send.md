# 16.4. `Send` va `Sync` bilan kengaytiriladigan concurrency

Qizig'i shundaki, bu bobda shu paytgacha gaplashgan deyarli har bir concurrency imkoniyatimiz tilning emas, standart kutubxonaning qismi edi. Concurrencyni boshqarish uchun imkoniyatlaringiz til yoki standart kutubxona bilan cheklanmagan: o'z concurrency imkoniyatlaringizni yozishingiz yoki boshqalar yozganlaridan foydalanishingiz mumkin.

Biroq standart kutubxonaga emas, tilning o'ziga joylashtirilgan asosiy concurrency tushunchalari orasida `std::marker` modulidagi `Send` va `Sync` traitlari bor.

## Ownershipni threadlar orasida uzatish

`Send` marker traiti `Send` ni implement qiladigan tur qiymatlarining ownershipini threadlar orasida uzatish mumkinligini bildiradi. Deyarli har bir Rust turi `Send` ni implement qiladi, lekin ba'zi istisnolar bor, jumladan, `Rc<T>`: u `Send` ni implement qila olmaydi, chunki `Rc<T>` qiymatini klonlab, klonning ownershipini boshqa threadga uzatmoqchi bo'lsangiz, ikkala thread ham referencelar hisobini bir vaqtda yangilashi mumkin. Shu sababli `Rc<T>` thread xavfsizligining tezlikka oid xarajatini to'lashni xohlamaydigan bitta threadli vaziyatlarda foydalanish uchun yozilgan.

Shuning uchun Rustning turlar tizimi va trait boundlari `Rc<T>` qiymatini threadlar orasida xavfsiz bo'lmagan tarzda tasodifan hech qachon yubora olmasligingizni ta'minlaydi. 16-14-listingda buni qilmoqchi bo'lganimizda, `` the trait `Send` is not implemented for `Rc<Mutex<i32>>` `` xatosini olgan edik. `Send` ni implement qiladigan `Arc<T>` ga o'tganimizda esa kod kompilyatsiya bo'ldi.

Butunlay `Send` turlaridan tuzilgan har qanday tur ham avtomatik ravishda `Send` deb belgilanadi. 20-bobda muhokama qiladigan raw pointerlardan tashqari, deyarli hamma primitiv turlar `Send`.

## Bir nechta threaddan murojaat qilish

`Sync` marker traiti `Sync` ni implement qiladigan turga bir nechta threaddan murojaat qilish xavfsiz ekanini bildiradi. Boshqacha aytganda, `&T` (`T` ga o'zgarmas reference) `Send` ni implement qilsa, har qanday `T` turi `Sync` ni implement qiladi, ya'ni referenceni boshqa threadga xavfsiz yuborish mumkin. `Send` ga o'xshab, primitiv turlarning hammasi `Sync` ni implement qiladi va butunlay `Sync` ni implement qiladigan turlardan tuzilgan turlar ham `Sync` ni implement qiladi.

`Rc<T>` smart pointeri `Send` ni implement qilmasligi sabablari bilan `Sync` ni ham implement qilmaydi. `RefCell<T>` turi (u haqda 15-bobda gaplashgan edik) va unga yaqin `Cell<T>` turlari oilasi `Sync` ni implement qilmaydi. `RefCell<T>` ishlash vaqtida bajaradigan borrow tekshiruvining implementatsiyasi threadlar uchun xavfsiz emas. `Mutex<T>` smart pointeri `Sync` ni implement qiladi va [“`Mutex<T>` ga umumiy kirish”][shared-access] bo'limida ko'rganingizdek, undan murojaatni bir nechta thread bilan bo'lishish uchun foydalansa bo'ladi.

## `Send` va `Sync` ni qo'lda implement qilish unsafe hisoblanadi

Butunlay `Send` va `Sync` traitlarini implement qiladigan boshqa turlardan tuzilgan turlar `Send` va `Sync` ni ham avtomatik implement qilgani uchun, bu traitlarni qo'lda implement qilishimiz shart emas. Marker traitlar bo'lgani uchun ularda hatto implement qiladigan metodlar ham yo'q. Ular faqat concurrency bilan bog'liq invariantlarni ta'minlash uchun foydali.

Bu traitlarni qo'lda implement qilish unsafe Rust kodini yozishni talab qiladi. Unsafe Rust kodidan foydalanish haqida 20-bobda gaplashamiz. Hozircha muhim ma'lumot shuki, `Send` va `Sync` qismlaridan tuzilmagan yangi concurrent turlarni yaratish xavfsizlik kafolatlarini saqlash uchun puxta o'ylashni talab qiladi. Bu kafolatlar va ularni qanday saqlash haqida [“The Rustonomicon”][nomicon] kitobida ko'proq ma'lumot bor.

## Xulosa

Concurrency bilan bu kitobda yana uchrashasiz: keyingi bob async dasturlashga bag'ishlangan, 21-bobdagi loyiha esa bu bobdagi tushunchalardan bu yerda muhokama qilingan kichikroq misollarga qaraganda haqiqatga yaqinroq vaziyatda foydalanadi.

Avval aytilganidek, Rust concurrencyni boshqarish usullarining juda oz qismi tilning o'ziga tegishli bo'lgani uchun, ko'p concurrency yechimlari cratelar sifatida yozilgan. Ular standart kutubxonadan tezroq rivojlanadi, shuning uchun ko'p threadli vaziyatlarda foydalanish uchun hozirgi eng zamonaviy cratelarni internetdan qidirib ko'ring.

Rust standart kutubxonasi xabar uzatish uchun kanallarni va concurrent kontekstlarda foydalanish xavfsiz bo'lgan `Mutex<T>` va `Arc<T>` kabi smart pointer turlarini taqdim etadi. Turlar tizimi va borrow checker bu yechimlardan foydalanadigan kodda data racelar yoki yaroqsiz referencelar bo'lmasligini ta'minlaydi. Kodingizni kompilyatsiya bo'ladigan holatga keltirganingizdan keyin, u boshqa tillarda ko'p uchraydigan, topish qiyin bo'lgan buglarsiz bir nechta threadda bemalol ishlashiga ishonchingiz komil bo'lishi mumkin. Concurrent dasturlash endi qo'rqadigan tushuncha emas: olg'a, dasturlaringizni qo'rqmasdan concurrent qiling!

[shared-access]: ch16-03-shared-state.md#shared-access-to-mutext
[nomicon]: https://doc.rust-lang.org/nomicon/index.html

---

[← 16.3. Umumiy holatli concurrency](ch16-03-shared-state.md) | [Mundarija](README.md) | [17-bob. Asinxron dasturlash asoslari: async, await, futurelar va streamlar →](ch17-00-async-await.md)
