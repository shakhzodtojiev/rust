# 13.4. Tezlik: sikllar va iteratorlar

Sikllardan yoki iteratorlardan foydalanishni hal qilish uchun qaysi implementatsiya tezroq ekanini bilishingiz kerak: `search` funksiyasining ochiq `for` sikli bor versiyasimi yoki iteratorlardan foydalanadigan versiyasimi.

Ser Artur Konan Doylning *The Adventures of Sherlock Holmes* kitobining to'liq matnini `String` ga yuklab va matndan *the* so'zini qidirib, benchmark o'tkazdik. `search` ning `for` siklidan foydalanadigan versiyasi va iteratorlardan foydalanadigan versiyasi uchun benchmark natijalari quyidagicha:

```text
test bench_search_for  ... bench:  19,620,300 ns/iter (+/- 915,700)
test bench_search_iter ... bench:  19,234,900 ns/iter (+/- 657,200)
```

Ikkala implementatsiyaning tezligi o'xshash! Benchmark kodini bu yerda tushuntirmaymiz, chunki maqsad ikkala versiya teng kuchli ekanini isbotlash emas, bu ikkita implementatsiya tezlik jihatidan qanday farq qilishi haqida umumiy tasavvur olish.

To'liqroq benchmark uchun `contents` sifatida turli hajmdagi turli matnlarni, `query` sifatida har xil so'zlar va har xil uzunlikdagi so'zlarni hamda boshqa turli variantlarni tekshirib ko'rishingiz kerak. Asosiy fikr shu: iteratorlar yuqori darajadagi abstraksiya bo'lsa ham, taxminan quyi darajadagi kodni o'zingiz yozgandagi bilan bir xil kodga kompilyatsiya qilinadi. Iteratorlar Rustning *nol xarajatli abstraksiyalaridan* (zero-cost abstractions) biri, bu bilan abstraksiyadan foydalanish ishlash vaqtida hech qanday qo'shimcha xarajat yuklamasligini nazarda tutamiz. Bu C++ ning asl dizayneri va yaratuvchisi Bjarne Stroustrup 2012-yilgi ETAPS konferensiyasidagi “Foundations of C++” asosiy ma'ruzasida nol qo'shimcha xarajatni ta'riflaganiga o'xshaydi:

> Umuman olganda, C++ implementatsiyalari nol qo'shimcha xarajat tamoyiliga amal qiladi: foydalanmagan narsangiz uchun to'lamaysiz. Bundan tashqari, foydalangan narsangizni qo'lda bundan yaxshiroq yozolmasdingiz.

Ko'p hollarda iteratorlardan foydalanadigan Rust kodi qo'lda yozadigan assembly kodingiz bilan bir xil kodga kompilyatsiya qilinadi. Siklni yoyish va massivga murojaatda chegara tekshiruvini olib tashlash kabi optimallashtirishlar qo'llanadi va hosil bo'lgan kodni nihoyatda samarali qiladi. Endi buni bilganingizdan keyin iteratorlar va closurelardan qo'rqmasdan foydalanishingiz mumkin! Ular kodni yuqoriroq darajadagidek ko'rsatadi, lekin buning uchun ishlash vaqtidagi tezlikni pasaytirmaydi.

## Xulosa

Closurelar va iteratorlar funksional dasturlash tillari g'oyalaridan ilhomlangan Rust imkoniyatlari. Ular Rustning yuqori darajadagi g'oyalarni quyi darajadagi tezlik bilan aniq ifodalash qobiliyatiga hissa qo'shadi. Closurelar va iteratorlar ishlash vaqtidagi tezlikka ta'sir qilmaydigan tarzda implement qilingan. Bu Rustning nol xarajatli abstraksiyalar berishga intilish maqsadining bir qismi.

Endi I/O loyihamizning ifodaliligini yaxshilaganimizdan keyin, loyihani dunyo bilan bo'lishishga yordam beradigan `cargo` ning yana bir nechta imkoniyatini ko'rib chiqamiz.

---

[← 13.3. I/O loyihamizni yaxshilash](ch13-03-improving-our-io-project.md) | [Mundarija](README.md) | [14-bob. Cargo va Crates.io haqida batafsilroq →](ch14-00-more-about-cargo.md)
