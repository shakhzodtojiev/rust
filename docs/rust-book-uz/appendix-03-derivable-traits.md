# C ilova: derive qilinadigan traitlar

Kitobning turli joylarida struct yoki enum ta'rifiga qo'llash mumkin bo'lgan `derive` atributini muhokama qildik. `derive` atributi `derive` sintaksisi bilan belgilangan turingizda traitni uning o'z standart implementatsiyasi bilan implement qiladigan kodni hosil qiladi.

Bu ilovada standart kutubxonadagi `derive` bilan foydalanishingiz mumkin bo'lgan hamma traitlar bo'yicha ma'lumotnoma beramiz. Har bir bo'lim quyidagilarni o'z ichiga oladi:

- Bu traitni derive qilish qaysi operatorlar va metodlardan foydalanish imkonini berishi
- `derive` taqdim etadigan trait implementatsiyasi nima qilishi
- Traitni implement qilish tur haqida nimani bildirishi
- Traitni implement qilishga qaysi shartlarda ruxsat berilishi yoki berilmasligi
- Traitni talab qiladigan amallarga misollar

`derive` atributi taqdim etadigan xatti-harakatdan boshqacha xatti-harakat kerak bo'lsa, traitlarni qo'lda qanday implement qilish tafsilotlari uchun har bir trait bo'yicha [standart kutubxona hujjatlariga](https://doc.rust-lang.org/std/index.html) qarang.

Bu yerda sanab o'tilgan traitlar standart kutubxonada aniqlangan va `derive` yordamida turlaringizda implement qilish mumkin bo'lgan yagona traitlar. Standart kutubxonada aniqlangan boshqa traitlarda ma'noli standart xatti-harakat yo'q, shuning uchun ularni erishmoqchi bo'lgan maqsadingizga mos tarzda implement qilish sizning ixtiyoringizda.

Derive qilib bo'lmaydigan traitga misol `Display`, u oxirgi foydalanuvchilar uchun formatlashni bajaradi. Turni oxirgi foydalanuvchiga ko'rsatishning mos usulini har doim o'ylab ko'rishingiz kerak. Oxirgi foydalanuvchiga turning qaysi qismlarini ko'rishga ruxsat berilishi kerak? Qaysi qismlar uning uchun ahamiyatli bo'ladi? Ma'lumotning qaysi formati unga eng mos keladi? Rust kompilyatorida bunday tushuncha yo'q, shuning uchun u sizga mos standart xatti-harakatni taqdim eta olmaydi.

Bu ilovada berilgan derive qilinadigan traitlar ro'yxati to'liq emas: kutubxonalar o'z traitlari uchun `derive` ni implement qilishi mumkin, shuning uchun `derive` bilan foydalanish mumkin bo'lgan traitlar ro'yxati aslida ochiq qoladi. `derive` ni implement qilish protsedurali makrodan foydalanishni talab qiladi, bu 20-bobning [“Maxsus `derive` makrolari”][custom-derive-macros] bo'limida ko'rib chiqilgan.

## Dasturchi uchun chiqish: `Debug`

`Debug` traiti format stringlarda debug formatlashdan foydalanish imkonini beradi, buni `{}` o'rinbosarlari ichiga `:?` qo'shib ko'rsatasiz.

`Debug` traiti tur instancelarini debug qilish maqsadida chiqarish imkonini beradi, shunda siz ham, turingizdan foydalanadigan boshqa dasturchilar ham dastur bajarilishining ma'lum bir nuqtasida instanceni tekshirib ko'ra oladi.

`Debug` traiti, masalan, `assert_eq!` makrosidan foydalanishda talab qilinadi. Tenglik tasdig'i bajarilmasa, bu makro argument sifatida berilgan instancelarning qiymatlarini chiqaradi, shunda dasturchilar ikki instance nega teng bo'lmaganini ko'ra oladi.

## Tenglikni solishtirish: `PartialEq` va `Eq`

`PartialEq` traiti tenglikni tekshirish uchun tur instancelarini solishtirish imkonini beradi va `==` hamda `!=` operatorlaridan foydalanishga yo'l ochadi.

`PartialEq` ni derive qilish `eq` metodini implement qiladi. `PartialEq` structlarda derive qilinganda, ikki instance faqat *hamma* maydonlari teng bo'lsa teng bo'ladi, *birorta* maydoni teng bo'lmasa, instancelar teng bo'lmaydi. Enumlarda derive qilinganda har bir variant o'ziga teng va boshqa variantlarga teng emas.

`PartialEq` traiti, masalan, turning ikki instancei tengligini solishtira olishi kerak bo'lgan `assert_eq!` makrosidan foydalanishda talab qilinadi.

`Eq` traitining metodlari yo'q. Uning maqsadi belgilangan turning har bir qiymati o'ziga teng ekanini bildirish. `Eq` traitini faqat `PartialEq` ni ham implement qiladigan turlarga qo'llash mumkin, lekin `PartialEq` ni implement qiladigan hamma turlar ham `Eq` ni implement qila olmaydi. Bunga bir misol suzuvchi nuqtali son turlari: suzuvchi nuqtali sonlar implementatsiyasiga ko'ra, “son emas” (`NaN`, not-a-number) qiymatining ikki instancei bir-biriga teng emas.

`Eq` talab qilinadigan holatga misol `HashMap<K, V>` dagi kalitlar, shunda `HashMap<K, V>` ikki kalit bir xil yoki bir xil emasligini ayta oladi.

## Tartibni solishtirish: `PartialOrd` va `Ord`

`PartialOrd` traiti saralash maqsadida tur instancelarini solishtirish imkonini beradi. `PartialOrd` ni implement qiladigan tur bilan `<`, `>`, `<=` va `>=` operatorlaridan foydalanish mumkin. `PartialOrd` traitini faqat `PartialEq` ni ham implement qiladigan turlarga qo'llay olasiz.

`PartialOrd` ni derive qilish `partial_cmp` metodini implement qiladi, u `Option<Ordering>` qaytaradi, berilgan qiymatlar tartib hosil qilmasa, natija `None` bo'ladi. Turning ko'pchilik qiymatlarini solishtirish mumkin bo'lsa ham, tartib hosil qilmaydigan qiymatga misol suzuvchi nuqtali `NaN` qiymati. `partial_cmp` ni istalgan suzuvchi nuqtali son va suzuvchi nuqtali `NaN` qiymati bilan chaqirish `None` qaytaradi.

Structlarda derive qilinganda `PartialOrd` ikki instanceni har bir maydondagi qiymatlarni maydonlar struct ta'rifida kelgan tartibda solishtirib taqqoslaydi. Enumlarda derive qilinganda enum ta'rifida oldinroq e'lon qilingan variantlar keyinroq keltirilgan variantlardan kichik hisoblanadi.

`PartialOrd` traiti, masalan, oraliq ifodasi bilan ko'rsatilgan oraliqda tasodifiy qiymat hosil qiladigan `rand` crateidagi `gen_range` metodi uchun talab qilinadi.

`Ord` traiti belgilangan turning istalgan ikki qiymati uchun yaroqli tartib mavjud bo'lishini bilish imkonini beradi. `Ord` traiti `cmp` metodini implement qiladi, u `Option<Ordering>` emas, `Ordering` qaytaradi, chunki yaroqli tartib har doim mavjud bo'ladi. `Ord` traitini faqat `PartialOrd` va `Eq` ni ham implement qiladigan turlarga qo'llay olasiz (`Eq` esa `PartialEq` ni talab qiladi). Structlar va enumlarda derive qilinganda `cmp` xuddi `PartialOrd` dagi `partial_cmp` ning derive qilingan implementatsiyasi kabi ishlaydi.

`Ord` talab qilinadigan holatga misol qiymatlarni `BTreeSet<T>` da saqlash, bu ma'lumotni qiymatlarning saralash tartibi asosida saqlaydigan ma'lumot tuzilmasi.

## Qiymatlardan nusxa olish: `Clone` va `Copy`

`Clone` traiti qiymatning chuqur nusxasini (deep copy) ochiq yaratish imkonini beradi, nusxa olish jarayoni ixtiyoriy kodni ishga tushirish va heapdagi ma'lumotni nusxalashni o'z ichiga olishi mumkin. `Clone` haqida ko'proq ma'lumot uchun 4-bobning [“O'zgaruvchi va ma'lumotlar: klonlash (clone)”][variables-and-data-interacting-with-clone] bo'limiga qarang.

`Clone` ni derive qilish `clone` metodini implement qiladi, bu metod butun tur uchun implement qilinganda turning har bir qismida `clone` ni chaqiradi. Demak, `Clone` ni derive qilish uchun turdagi hamma maydonlar yoki qiymatlar ham `Clone` ni implement qilishi kerak.

`Clone` talab qilinadigan holatga misol sliceda `to_vec` metodini chaqirish. Slice o'zidagi tur instancelarining egasi emas, lekin `to_vec` dan qaytarilgan vector o'z instancelarining egasi bo'lishi kerak, shuning uchun `to_vec` har bir elementda `clone` ni chaqiradi. Shunday qilib, sliceda saqlanadigan tur `Clone` ni implement qilishi kerak.

`Copy` traiti faqat stackda saqlanadigan bitlarni nusxalash orqali qiymatdan nusxa olish imkonini beradi; hech qanday ixtiyoriy kod kerak emas. `Copy` haqida ko'proq ma'lumot uchun 4-bobning [“Faqat stackdagi ma'lumotlar: nusxalash (copy)”][stack-only-data-copy] bo'limiga qarang.

Dasturchilar metodlarni qayta yuklab, hech qanday ixtiyoriy kod ishga tushmaydi degan farazni buzib qo'ymasligi uchun `Copy` traiti hech qanday metod aniqlamaydi. Shu tufayli hamma dasturchilar qiymatni nusxalash juda tez bo'ladi deb hisoblay oladi.

`Copy` ni hamma qismlari `Copy` ni implement qiladigan istalgan turda derive qila olasiz. `Copy` ni implement qiladigan tur `Clone` ni ham implement qilishi kerak, chunki `Copy` ni implement qiladigan turda `Copy` bilan bir xil vazifani bajaradigan oddiy `Clone` implementatsiyasi bo'ladi.

`Copy` traiti kamdan-kam talab qilinadi; `Copy` ni implement qiladigan turlar uchun optimallashtirishlar mavjud, ya'ni `clone` ni chaqirish shart emas, bu kodni ixchamroq qiladi.

`Copy` bilan mumkin bo'lgan hamma narsani `Clone` bilan ham bajara olasiz, lekin kod sekinroq bo'lishi yoki ba'zi joylarda `clone` dan foydalanishga to'g'ri kelishi mumkin.

## Qiymatni o'lchami belgilangan qiymatga aylantirish: `Hash`

`Hash` traiti ixtiyoriy o'lchamdagi turning instanceini olib, uni xesh funksiyasi yordamida o'lchami belgilangan qiymatga aylantirish imkonini beradi. `Hash` ni derive qilish `hash` metodini implement qiladi. `hash` metodining derive qilingan implementatsiyasi turning har bir qismida `hash` ni chaqirish natijalarini birlashtiradi, ya'ni `Hash` ni derive qilish uchun hamma maydonlar yoki qiymatlar ham `Hash` ni implement qilishi kerak.

`Hash` talab qilinadigan holatga misol ma'lumotni samarali saqlash uchun kalitlarni `HashMap<K, V>` da saqlash.

## Standart qiymatlar: `Default`

`Default` traiti tur uchun standart qiymat yaratish imkonini beradi. `Default` ni derive qilish `default` funksiyasini implement qiladi. `default` funksiyasining derive qilingan implementatsiyasi turning har bir qismida `default` funksiyasini chaqiradi, ya'ni `Default` ni derive qilish uchun turdagi hamma maydonlar yoki qiymatlar ham `Default` ni implement qilishi kerak.

`Default::default` funksiyasi ko'pincha 5-bobning [“Struct yangilash sintaksisi bilan instance yaratish”][creating-instances-from-other-instances-with-struct-update-syntax] bo'limida muhokama qilingan struct yangilash sintaksisi bilan birga ishlatiladi. Structning bir nechta maydonini o'zingiz belgilab, qolgan maydonlar uchun `..Default::default()` yordamida standart qiymatlardan foydalanishingiz mumkin.

`Default` traiti, masalan, `Option<T>` instancelarida `unwrap_or_default` metodidan foydalanganda talab qilinadi. `Option<T>` qiymati `None` bo'lsa, `unwrap_or_default` metodi `Option<T>` da saqlanadigan `T` turi uchun `Default::default` natijasini qaytaradi.

[creating-instances-from-other-instances-with-struct-update-syntax]: ch05-01-defining-structs.md#creating-instances-from-other-instances-with-struct-update-syntax
[stack-only-data-copy]: ch04-01-what-is-ownership.md#stack-only-data-copy
[variables-and-data-interacting-with-clone]: ch04-01-what-is-ownership.md#variables-and-data-interacting-with-clone
[custom-derive-macros]: ch20-05-macros.md#custom-derive-macros

---

[← B ilova: operatorlar va belgilar](appendix-02-operators.md) | [Mundarija](README.md) | [D ilova: foydali dasturlash vositalari →](appendix-04-useful-development-tools.md)
