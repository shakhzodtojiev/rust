# 17.4. Streamlar: ketma-ket keladigan futurelar

Bu bobda avvalroq, [“Xabar uzatish”][17-02-messages] bo'limida async kanalimizning qabul qiluvchisidan qanday foydalanganimizni eslang. Async `recv` metodi vaqt davomida elementlar ketma-ketligini hosil qiladi. Bu *stream* deb ataladigan ancha umumiyroq patternning bir misoli. Ko'p tushunchalar tabiiy ravishda stream ko'rinishida ifodalanadi: navbatda paydo bo'ladigan elementlar, to'liq ma'lumot kompyuter xotirasiga sig'maydigan darajada katta bo'lganda fayl tizimidan bosqichma-bosqich olinadigan ma'lumot bo'laklari yoki vaqt davomida tarmoq orqali keladigan ma'lumotlar. Streamlar future bo'lgani uchun, ularni boshqa istalgan turdagi future bilan ishlata olamiz va qiziqarli usullarda birlashtira olamiz. Masalan, juda ko'p tarmoq chaqiruvini ishga tushirmaslik uchun hodisalarni guruhlab yig'ishimiz, uzoq davom etadigan amallar ketma-ketligiga vaqt chegarasi qo'yishimiz yoki keraksiz ish qilmaslik uchun foydalanuvchi interfeysi hodisalarini siyraklashtirishimiz mumkin.

Elementlar ketma-ketligini 13-bobda, [“Iterator traiti va `next` metodi”][iterator-trait] bo'limida Iterator traitini ko'rib chiqqanimizda ko'rgan edik, lekin iteratorlar va async kanal qabul qiluvchisi orasida ikkita farq bor. Birinchi farq vaqt: iteratorlar sinxron, kanal qabul qiluvchisi esa asinxron. Ikkinchi farq API. `Iterator` bilan to'g'ridan-to'g'ri ishlaganda uning sinxron `next` metodini chaqiramiz. Xususan `trpl::Receiver` streami bilan esa buning o'rniga asinxron `recv` metodini chaqirdik. Qolgan jihatlardan bu APIlar juda o'xshash tuyuladi va bu o'xshashlik tasodif emas. Stream aylanib chiqishning asinxron shakliga o'xshaydi. Lekin `trpl::Receiver` aynan xabarlar qabul qilishni kutsa, umumiy maqsadli stream APIsi ancha kengroq: u keyingi elementni `Iterator` kabi, lekin asinxron taqdim etadi.

Rustda iteratorlar va streamlar orasidagi o'xshashlik tufayli aslida istalgan iteratordan stream yarata olamiz. Iteratordagi kabi, stream bilan ham uning `next` metodini chaqirib, keyin natijani await qilib ishlashimiz mumkin. 17-21-listingda shunday qilingan, lekin u hali kompilyatsiya bo'lmaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
        let values = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let iter = values.iter().map(|n| n * 2);
        let mut stream = trpl::stream_from_iter(iter);

        while let Some(value) = stream.next().await {
            println!("The value was: {value}");
        }
```

*17-21-listing: Iteratordan stream yaratish va uning qiymatlarini chiqarish*

Sonlar massividan boshlaymiz, uni iteratorga aylantiramiz va keyin hamma qiymatlarni ikkilantirish uchun unda `map` ni chaqiramiz. Keyin iteratorni `trpl::stream_from_iter` funksiyasi yordamida streamga aylantiramiz. So'ngra `while let` sikli bilan streamdagi elementlarni ular kelishi bilan aylanib chiqamiz.

Afsuski, kodni ishga tushirishga harakat qilsak, u kompilyatsiya bo'lmaydi, buning o'rniga `next` metodi mavjud emasligini bildiradi:

```text
error[E0599]: no method named `next` found for struct `tokio_stream::iter::Iter` in the current scope
  --> src/main.rs:10:40
   |
10 |         while let Some(value) = stream.next().await {
   |                                        ^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: the following traits which provide `next` are implemented but not in scope; perhaps you want to import one of them
   |
1  + use crate::trpl::StreamExt;
   |
1  + use futures_util::stream::stream::StreamExt;
   |
1  + use std::iter::Iterator;
   |
1  + use std::str::pattern::Searcher;
   |
help: there is a method `try_next` with a similar name
   |
10 |         while let Some(value) = stream.try_next().await {
   |                                        ~~~~~~~~
```

Bu natija tushuntirganidek, kompilyator xatosining sababi shuki, `next` metodidan foydalana olishimiz uchun to'g'ri trait scopeda bo'lishi kerak. Shu paytgacha muhokama qilganlarimizga ko'ra, bu trait `Stream` bo'lishini kutishingiz tabiiy, lekin aslida u `StreamExt`. `Ext` *extension* (kengaytma) so'zining qisqartmasi, Rust hamjamiyatida bir traitni boshqasi bilan kengaytirganda shunday nomlash keng tarqalgan.

`Stream` traiti `Iterator` va `Future` traitlarini amalda birlashtiradigan past darajadagi interfeysni aniqlaydi. `StreamExt` esa `Stream` ustiga yuqoriroq darajadagi APIlar to'plamini, jumladan `next` metodini va `Iterator` traiti taqdim etadiganlarga o'xshash boshqa yordamchi metodlarni qo'shadi. `Stream` va `StreamExt` hali Rust standart kutubxonasining qismi emas, lekin ekotizimdagi ko'pchilik cratelar o'xshash ta'riflardan foydalanadi.

Kompilyator xatosini tuzatish uchun 17-22-listingdagidek, `trpl::StreamExt` uchun `use` statementini qo'shish kerak.

**Fayl nomi: src/main.rs**

```rust,ignore
use trpl::StreamExt;

fn main() {
    trpl::block_on(async {
        let values = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        // --snip--
```

*17-22-listing: Iteratordan stream uchun asos sifatida muvaffaqiyatli foydalanish*

Bu qismlarning hammasini birlashtirsak, kod biz xohlagandek ishlaydi! Bundan tashqari, endi `StreamExt` scopeda bo'lgani uchun, xuddi iteratorlardagi kabi, uning hamma yordamchi metodlaridan foydalana olamiz.

[17-02-messages]: ch17-02-concurrency-with-async.md#message-passing
[iterator-trait]: ch13-02-iterators.md#the-iterator-trait-and-the-next-method

---

[← 17.3. Boshqaruvni runtimega berish](ch17-03-more-futures.md) | [Mundarija](README.md) | [17.5. Async traitlariga yaqinroqdan nazar →](ch17-05-traits-for-async.md)
