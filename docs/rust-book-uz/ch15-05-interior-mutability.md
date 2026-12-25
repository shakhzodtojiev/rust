# 15.5. `RefCell<T>` va ichki o'zgaruvchanlik (interior mutability) patterni

*Ichki o'zgaruvchanlik* (interior mutability) ma'lumotga o'zgarmas referencelar bo'lganda ham uni o'zgartirish imkonini beradigan Rust dizayn patterni. Odatda borrowing qoidalari bunga ruxsat bermaydi. Ma'lumotni o'zgartirish uchun bu pattern Rustning o'zgartirish va borrowingni boshqaradigan odatiy qoidalarini chetlab o'tishda ma'lumot tuzilmasi ichida `unsafe` koddan foydalanadi. Unsafe kod kompilyatorga qoidalarni biz uchun kompilyator tekshirishiga tayanmasdan, o'zimiz qo'lda tekshirayotganimizni bildiradi. Unsafe kod haqida 20-bobda batafsilroq gaplashamiz.

Ichki o'zgaruvchanlik patternidan foydalanadigan turlarni, kompilyator buni kafolatlay olmasa ham, ishlash vaqtida borrowing qoidalariga amal qilinishini ta'minlay olganimizdagina ishlatishimiz mumkin. Bunda ishlatilgan `unsafe` kod xavfsiz APIga o'raladi va tashqi tur o'zgarmas bo'lib qoladi.

Bu tushunchani ichki o'zgaruvchanlik patterniga amal qiladigan `RefCell<T>` turini ko'rib chiqish orqali o'rganamiz.

## Borrowing qoidalarini ishlash vaqtida tekshirish

`Rc<T>` dan farqli ravishda, `RefCell<T>` turi o'zi saqlaydigan ma'lumotga yagona ownershipni ifodalaydi. Unda `RefCell<T>` `Box<T>` kabi turdan nimasi bilan farq qiladi? 4-bobda o'rgangan borrowing qoidalarini eslang:

- Istalgan paytda sizda *yo* bitta o'zgaruvchan reference, *yo* istalgan sondagi o'zgarmas reference bo'lishi mumkin (lekin ikkalasi birga emas).
- Referencelar har doim yaroqli bo'lishi shart.

Referencelar va `Box<T>` da borrowing qoidalarining invariantlari kompilyatsiya vaqtida tekshiriladi. `RefCell<T>` da bu invariantlar *ishlash vaqtida* tekshiriladi. Referencelarda bu qoidalarni buzsangiz, kompilyator xatosini olasiz. `RefCell<T>` da bu qoidalarni buzsangiz, dasturingiz panic qilib, chiqib ketadi.

Borrowing qoidalarini kompilyatsiya vaqtida tekshirishning afzalliklari shundaki, xatolar ishlab chiqish jarayonida ertaroq ushlanadi va hamma tahlil oldindan bajarilgani uchun ishlash vaqtidagi tezlikka ta'sir bo'lmaydi. Shu sabablarga ko'ra, borrowing qoidalarini kompilyatsiya vaqtida tekshirish ko'pchilik hollarda eng yaxshi tanlov, shuning uchun bu Rustda standart.

Borrowing qoidalarini ishlash vaqtida tekshirishning afzalligi esa shuki, unda kompilyatsiya vaqtidagi tekshiruvlar ruxsat bermaydigan ma'lum xotira xavfsiz holatlarga ruxsat beriladi. Rust kompilyatori kabi statik tahlil tabiatan ehtiyotkor. Kodning ba'zi xususiyatlarini kodni tahlil qilib aniqlab bo'lmaydi: eng mashhur misol to'xtash muammosi (Halting Problem), u bu kitob doirasidan tashqarida, lekin o'rganish uchun qiziqarli mavzu.

Ba'zi tahlillarni bajarib bo'lmagani uchun, Rust kompilyatori kod ownership qoidalariga mos kelishiga ishonch hosil qila olmasa, to'g'ri dasturni ham rad etishi mumkin, u shu ma'noda ehtiyotkor. Rust noto'g'ri dasturni qabul qilganida, foydalanuvchilar Rust beradigan kafolatlarga ishona olmasdi. Rust to'g'ri dasturni rad etsa esa, dasturchiga noqulay bo'ladi, lekin hech qanday halokatli narsa yuz bermaydi. `RefCell<T>` turi kodingiz borrowing qoidalariga amal qilishiga ishonchingiz komil bo'lib, kompilyator buni tushuna va kafolatlay olmaganda foydali.

`Rc<T>` ga o'xshab, `RefCell<T>` ham faqat bitta threadli holatlar uchun mo'ljallangan va undan ko'p threadli kontekstda foydalanishga urinsangiz, kompilyatsiya vaqtida xato beradi. Ko'p threadli dasturda `RefCell<T>` funksionalligiga qanday ega bo'lish haqida 16-bobda gaplashamiz.

`Box<T>`, `Rc<T>` yoki `RefCell<T>` ni tanlash sabablarining qisqacha takrori:

- `Rc<T>` bir ma'lumotning bir nechta egasi bo'lishiga imkon beradi, `Box<T>` va `RefCell<T>` ning egasi esa bitta.
- `Box<T>` kompilyatsiya vaqtida tekshiriladigan o'zgarmas yoki o'zgaruvchan borrowlarga ruxsat beradi, `Rc<T>` kompilyatsiya vaqtida tekshiriladigan faqat o'zgarmas borrowlarga ruxsat beradi, `RefCell<T>` ishlash vaqtida tekshiriladigan o'zgarmas yoki o'zgaruvchan borrowlarga ruxsat beradi.
- `RefCell<T>` ishlash vaqtida tekshiriladigan o'zgaruvchan borrowlarga ruxsat bergani uchun, `RefCell<T>` o'zgarmas bo'lganda ham `RefCell<T>` ichidagi qiymatni o'zgartirishingiz mumkin.

O'zgarmas qiymat ichidagi qiymatni o'zgartirish ichki o'zgaruvchanlik patterni bo'ladi. Ichki o'zgaruvchanlik foydali bo'ladigan vaziyatni ko'rib chiqamiz va bu qanday mumkin bo'lishini o'rganamiz.

## Ichki o'zgaruvchanlikdan foydalanish

Borrowing qoidalarining natijasi shuki, o'zgarmas qiymatingiz bo'lsa, uni o'zgaruvchan qilib borrow qila olmaysiz. Masalan, mana bu kod kompilyatsiya bo'lmaydi:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let x = 5;
    let y = &mut x;
}
```

Bu kodni kompilyatsiya qilmoqchi bo'lsangiz, quyidagi xatoni olasiz:

```console
$ cargo run
   Compiling borrowing v0.1.0 (file:///projects/borrowing)
error[E0596]: cannot borrow `x` as mutable, as it is not declared as mutable
 --> src/main.rs:3:13
  |
3 |     let y = &mut x;
  |             ^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut x = 5;
  |         +++

For more information about this error, try `rustc --explain E0596`.
error: could not compile `borrowing` (bin "borrowing") due to 1 previous error
```

Biroq qiymat o'z metodlarida o'zini o'zgartirishi, lekin boshqa kodga o'zgarmas ko'rinishi foydali bo'ladigan vaziyatlar bor. Qiymatning metodlaridan tashqaridagi kod qiymatni o'zgartira olmaydi. `RefCell<T>` dan foydalanish ichki o'zgaruvchanlikka ega bo'lish usullaridan biri, lekin `RefCell<T>` borrowing qoidalarini butunlay chetlab o'tmaydi: kompilyatordagi borrow checker bu ichki o'zgaruvchanlikka ruxsat beradi va borrowing qoidalari buning o'rniga ishlash vaqtida tekshiriladi. Qoidalarni buzsangiz, kompilyator xatosi o'rniga `panic!` olasiz.

O'zgarmas qiymatni o'zgartirish uchun `RefCell<T>` dan foydalana oladigan amaliy misolni bosqichma-bosqich ko'rib chiqamiz va bu nega foydali ekanini ko'ramiz.

### Mock obyektlar bilan test qilish

Ba'zan testlash paytida dasturchi ma'lum xatti-harakatni kuzatish va uning to'g'ri yozilganini tasdiqlash uchun bir tur o'rniga boshqa turdan foydalanadi. Bu o'rinbosar tur *test double* (test dublyori) deb ataladi. Buni kinodagi kaskadyor dublyor kabi tasavvur qiling: u ayniqsa qiyin sahnani bajarish uchun aktyor o'rniga chiqadi. Test dublyorlari testlarni ishga tushirganimizda boshqa turlar o'rnini bosadi. *Mock objectlar* test dublyorlarining to'g'ri amallar bajarilganini tasdiqlashingiz uchun test paytida nima bo'lganini yozib boradigan maxsus turi.

Rustda boshqa tillardagi ma'noda objectlar yo'q va Rustda ba'zi boshqa tillardagidek standart kutubxonaga o'rnatilgan mock object funksionalligi ham yo'q. Biroq mock object bilan bir xil maqsadga xizmat qiladigan structni bemalol yaratishingiz mumkin.

Biz testlaydigan holat mana bunday: qiymatni maksimal qiymatga nisbatan kuzatib boradigan va joriy qiymat maksimal qiymatga qanchalik yaqinligiga qarab xabarlar yuboradigan kutubxona yaratamiz. Bu kutubxonadan, masalan, foydalanuvchiga ruxsat berilgan API chaqiruvlari soni bo'yicha kvotani kuzatish uchun foydalansa bo'ladi.

Kutubxonamiz faqat qiymat maksimumga qanchalik yaqinligini va qaysi paytda qanday xabarlar bo'lishi kerakligini kuzatish funksionalligini beradi. Xabarlarni yuborish mexanizmini kutubxonamizdan foydalanadigan ilovalar berishi kutiladi: ilova xabarni foydalanuvchiga to'g'ridan-to'g'ri ko'rsatishi, elektron pochta yuborishi, SMS yuborishi yoki boshqa biror narsa qilishi mumkin. Kutubxona bu tafsilotni bilishi shart emas. Unga faqat biz taqdim etadigan `Messenger` nomli traitni implement qiladigan narsa kerak. 15-20-listingda kutubxona kodi ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub trait Messenger {
    fn send(&self, msg: &str);
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<'a, T> LimitTracker<'a, T>
where
    T: Messenger,
{
    pub fn new(messenger: &'a T, max: usize) -> LimitTracker<'a, T> {
        LimitTracker {
            messenger,
            value: 0,
            max,
        }
    }

    pub fn set_value(&mut self, value: usize) {
        self.value = value;

        let percentage_of_max = self.value as f64 / self.max as f64;

        if percentage_of_max >= 1.0 {
            self.messenger.send("Error: You are over your quota!");
        } else if percentage_of_max >= 0.9 {
            self.messenger
                .send("Urgent warning: You've used up over 90% of your quota!");
        } else if percentage_of_max >= 0.75 {
            self.messenger
                .send("Warning: You've used up over 75% of your quota!");
        }
    }
}
```

*15-20-listing: Qiymat maksimal qiymatga qanchalik yaqinligini kuzatib boradigan va qiymat ma'lum darajalarga yetganda ogohlantiradigan kutubxona*

Bu kodning bir muhim qismi shuki, `Messenger` traitida `self` ga o'zgarmas reference va xabar matnini oladigan `send` nomli bitta metod bor. Bu trait mock objectimiz implement qilishi kerak bo'lgan interfeys, shunda mockdan haqiqiy object kabi foydalanish mumkin bo'ladi. Boshqa muhim qismi shuki, `LimitTracker` dagi `set_value` metodining xatti-harakatini testlamoqchimiz. `value` parametriga beradigan narsamizni o'zgartira olamiz, lekin `set_value` tasdiqlashimiz uchun hech narsa qaytarmaydi. Biz shuni ayta olishni xohlaymiz: `Messenger` traitini implement qiladigan biror narsa va `max` uchun ma'lum qiymat bilan `LimitTracker` yaratsak, `value` uchun har xil sonlar berganimizda messengerga tegishli xabarlarni yuborish buyuriladi.

Bizga `send` ni chaqirganimizda elektron pochta yoki SMS yuborish o'rniga, faqat yuborish buyurilgan xabarlarni kuzatib boradigan mock object kerak. Mock objectning yangi instanceini yaratib, mock objectdan foydalanadigan `LimitTracker` yaratib, `LimitTracker` da `set_value` metodini chaqirib, keyin mock objectda biz kutgan xabarlar borligini tekshirishimiz mumkin. 15-21-listingda aynan shuni qiladigan mock objectni yozishga urinish ko'rsatilgan, lekin borrow checker bunga ruxsat bermaydi.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    struct MockMessenger {
        sent_messages: Vec<String>,
    }

    impl MockMessenger {
        fn new() -> MockMessenger {
            MockMessenger {
                sent_messages: vec![],
            }
        }
    }

    impl Messenger for MockMessenger {
        fn send(&self, message: &str) {
            self.sent_messages.push(String::from(message));
        }
    }

    #[test]
    fn it_sends_an_over_75_percent_warning_message() {
        let mock_messenger = MockMessenger::new();
        let mut limit_tracker = LimitTracker::new(&mock_messenger, 100);

        limit_tracker.set_value(80);

        assert_eq!(mock_messenger.sent_messages.len(), 1);
    }
}
```

*15-21-listing: Borrow checker ruxsat bermaydigan `MockMessenger` ni yozishga urinish*

Bu test kodi yuborish buyurilgan xabarlarni kuzatib borish uchun `String` qiymatlarining `Vec` i bor `sent_messages` maydoniga ega `MockMessenger` structini aniqlaydi. Bo'sh xabarlar ro'yxati bilan boshlanadigan yangi `MockMessenger` qiymatlarini yaratish qulay bo'lishi uchun bog'langan `new` funksiyasini ham aniqlaymiz. Keyin `MockMessenger` ni `LimitTracker` ga bera olishimiz uchun `Messenger` traitini `MockMessenger` uchun implement qilamiz. `send` metodining ta'rifida parametr sifatida berilgan xabarni olib, uni `MockMessenger` ning `sent_messages` ro'yxatiga saqlaymiz.

Testda `LimitTracker` ga `value` ni `max` qiymatining 75 foizidan ko'proq qiymatga o'rnatish buyurilganda nima bo'lishini testlayapmiz. Avval bo'sh xabarlar ro'yxati bilan boshlanadigan yangi `MockMessenger` yaratamiz. Keyin yangi `LimitTracker` yaratib, unga yangi `MockMessenger` ga referenceni va `max` qiymati sifatida `100` ni beramiz. `LimitTracker` da `set_value` metodini 100 ning 75 foizidan ko'p bo'lgan `80` qiymati bilan chaqiramiz. Keyin `MockMessenger` kuzatib borayotgan xabarlar ro'yxatida endi bitta xabar bo'lishi kerakligini tasdiqlaymiz.

Biroq bu testda bitta muammo bor, u bu yerda ko'rsatilgan:

```console
$ cargo test
   Compiling limit-tracker v0.1.0 (file:///projects/limit-tracker)
error[E0596]: cannot borrow `self.sent_messages` as mutable, as it is behind a `&` reference
  --> src/lib.rs:58:13
   |
58 |             self.sent_messages.push(String::from(message));
   |             ^^^^^^^^^^^^^^^^^^ `self` is a `&` reference, so it cannot be borrowed as mutable
   |
help: consider changing this to be a mutable reference in the `impl` method and the `trait` definition
   |
 2 ~     fn send(&mut self, msg: &str);
 3 | }
...
56 |     impl Messenger for MockMessenger {
57 ~         fn send(&mut self, message: &str) {
   |

For more information about this error, try `rustc --explain E0596`.
error: could not compile `limit-tracker` (lib test) due to 1 previous error
```

Xabarlarni kuzatib borish uchun `MockMessenger` ni o'zgartira olmaymiz, chunki `send` metodi `self` ga o'zgarmas reference oladi. Xato matnidagi `impl` metodida ham, trait ta'rifida ham `&mut self` dan foydalanish taklifini ham qabul qila olmaymiz. Faqat testlash uchun `Messenger` traitini o'zgartirishni xohlamaymiz. Buning o'rniga test kodimiz mavjud dizaynimiz bilan to'g'ri ishlashining yo'lini topishimiz kerak.

Bu ichki o'zgaruvchanlik yordam bera oladigan vaziyat! `sent_messages` ni `RefCell<T>` ichida saqlaymiz, shunda `send` metodi ko'rgan xabarlarimizni saqlash uchun `sent_messages` ni o'zgartira oladi. 15-22-listingda bu qanday ko'rinishi ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct MockMessenger {
        sent_messages: RefCell<Vec<String>>,
    }

    impl MockMessenger {
        fn new() -> MockMessenger {
            MockMessenger {
                sent_messages: RefCell::new(vec![]),
            }
        }
    }

    impl Messenger for MockMessenger {
        fn send(&self, message: &str) {
            self.sent_messages.borrow_mut().push(String::from(message));
        }
    }

    #[test]
    fn it_sends_an_over_75_percent_warning_message() {
        // --snip--

        assert_eq!(mock_messenger.sent_messages.borrow().len(), 1);
    }
}
```

*15-22-listing: Tashqi qiymat o'zgarmas deb hisoblanganda ichki qiymatni o'zgartirish uchun `RefCell<T>` dan foydalanish*

`sent_messages` maydonining turi endi `Vec<String>` emas, `RefCell<Vec<String>>`. `new` funksiyasida bo'sh vector atrofida yangi `RefCell<Vec<String>>` instanceini yaratamiz.

`send` metodining implementatsiyasida birinchi parametr hali ham `self` ning o'zgarmas borrowi, bu trait ta'rifiga mos keladi. `RefCell<Vec<String>>` ichidagi qiymatga, ya'ni vectorga o'zgaruvchan reference olish uchun `self.sent_messages` dagi `RefCell<Vec<String>>` da `borrow_mut` ni chaqiramiz. Keyin test paytida yuborilgan xabarlarni kuzatib borish uchun vectorga o'zgaruvchan referenceda `push` ni chaqira olamiz.

Qilishimiz kerak bo'lgan oxirgi o'zgartirish tasdiqda: ichki vectorda nechta element borligini ko'rish uchun, vectorga o'zgarmas reference olishda `RefCell<Vec<String>>` da `borrow` ni chaqiramiz.

Endi `RefCell<T>` dan qanday foydalanishni ko'rganingizdan keyin, u qanday ishlashini chuqurroq o'rganamiz!

### Borrowlarni ishlash vaqtida kuzatish

O'zgarmas va o'zgaruvchan referencelarni yaratganda, mos ravishda `&` va `&mut` sintaksisidan foydalanamiz. `RefCell<T>` bilan esa `RefCell<T>` ga tegishli xavfsiz APIning qismi bo'lgan `borrow` va `borrow_mut` metodlaridan foydalanamiz. `borrow` metodi `Ref<T>` smart pointer turini, `borrow_mut` esa `RefMut<T>` smart pointer turini qaytaradi. Ikkala tur ham `Deref` ni implement qiladi, shuning uchun ular bilan oddiy referencelar kabi ishlay olamiz.

`RefCell<T>` hozir nechta `Ref<T>` va `RefMut<T>` smart pointeri faolligini kuzatib boradi. `borrow` ni chaqirgan har safar `RefCell<T>` faol o'zgarmas borrowlar hisobini oshiradi. `Ref<T>` qiymati scopedan chiqqanda, o'zgarmas borrowlar hisobi 1 ga kamayadi. Kompilyatsiya vaqtidagi borrowing qoidalari kabi, `RefCell<T>` istalgan paytda ko'p o'zgarmas borrow yoki bitta o'zgaruvchan borrowga ega bo'lishimizga ruxsat beradi.

Bu qoidalarni buzishga urinsak, referencelardagi kabi kompilyator xatosini olish o'rniga, `RefCell<T>` implementatsiyasi ishlash vaqtida panic qiladi. 15-23-listingda 15-22-listingdagi `send` implementatsiyasining o'zgartirilgan ko'rinishi ko'rsatilgan. `RefCell<T>` buni ishlash vaqtida qilishimizga yo'l qo'ymasligini ko'rsatish uchun ataylab bir scopeda ikkita faol o'zgaruvchan borrow yaratishga urinyapmiz.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/panics.svg" width="50" alt="Ferris"> *Bu kod panic qiladi!*

```rust,ignore
    impl Messenger for MockMessenger {
        fn send(&self, message: &str) {
            let mut one_borrow = self.sent_messages.borrow_mut();
            let mut two_borrow = self.sent_messages.borrow_mut();

            one_borrow.push(String::from(message));
            two_borrow.push(String::from(message));
        }
    }
```

*15-23-listing: `RefCell<T>` panic qilishini ko'rish uchun bir scopeda ikkita o'zgaruvchan reference yaratish*

`borrow_mut` qaytargan `RefMut<T>` smart pointeri uchun `one_borrow` o'zgaruvchisini yaratamiz. Keyin xuddi shunday `two_borrow` o'zgaruvchisida yana bir o'zgaruvchan borrow yaratamiz. Bu bir scopeda ikkita o'zgaruvchan reference hosil qiladi, bunga ruxsat yo'q. Kutubxonamizning testlarini ishga tushirsak, 15-23-listingdagi kod hech qanday xatosiz kompilyatsiya bo'ladi, lekin test yiqiladi:

```console
$ cargo test
   Compiling limit-tracker v0.1.0 (file:///projects/limit-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.91s
     Running unittests src/lib.rs (target/debug/deps/limit_tracker-e599811fa246dbde)

running 1 test
test tests::it_sends_an_over_75_percent_warning_message ... FAILED

failures:

---- tests::it_sends_an_over_75_percent_warning_message stdout ----

thread 'tests::it_sends_an_over_75_percent_warning_message' (6028024) panicked at src/lib.rs:60:53:
RefCell already borrowed
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::it_sends_an_over_75_percent_warning_message

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

E'tibor bering, kod `already borrowed: BorrowMutError` xabari bilan panic qildi. `RefCell<T>` ishlash vaqtida borrowing qoidalarining buzilishini shunday qayta ishlaydi.

Bu yerda qilganimizdek, borrowing xatolarini kompilyatsiya vaqtida emas, ishlash vaqtida ushlashni tanlash kodingizdagi xatolarni ishlab chiqish jarayonining keyinroq bosqichida, ehtimol kodingiz productionga chiqarilgandan keyingina topishingiz mumkinligini bildiradi. Bundan tashqari, borrowlarni kompilyatsiya vaqtida emas, ishlash vaqtida kuzatib borish natijasida kodingiz ishlash vaqtida biroz sekinlashadi. Biroq `RefCell<T>` dan foydalanish faqat o'zgarmas qiymatlarga ruxsat berilgan kontekstda ishlatayotganingizda, ko'rgan xabarlarini kuzatib borish uchun o'zini o'zgartira oladigan mock object yozish imkonini beradi. `RefCell<T>` ning kamchiliklari bo'lsa ham, oddiy referencelar beradigandan ko'proq imkoniyatga ega bo'lish uchun undan foydalanishingiz mumkin.

## O'zgaruvchan ma'lumotga bir nechta ega berish

`RefCell<T>` dan foydalanishning keng tarqalgan usuli uni `Rc<T>` bilan birga ishlatish. Eslang, `Rc<T>` ma'lumotning bir nechta egasi bo'lishiga imkon beradi, lekin bu ma'lumotga faqat o'zgarmas murojaat beradi. `RefCell<T>` ni saqlaydigan `Rc<T>` ingiz bo'lsa, bir nechta egasi bo'la oladigan *va* o'zgartira oladigan qiymatga ega bo'lasiz!

Masalan, 15-18-listingdagi cons list misolini eslang, u yerda bir nechta ro'yxat boshqa ro'yxatning ownershipini birgalikda olishi uchun `Rc<T>` dan foydalangan edik. `Rc<T>` faqat o'zgarmas qiymatlarni saqlagani uchun, ro'yxatdagi qiymatlarni yaratganimizdan keyin ularning hech birini o'zgartira olmaymiz. Ro'yxatlardagi qiymatlarni o'zgartira olish uchun `RefCell<T>` ni qo'shamiz. 15-24-listing `Cons` ta'rifida `RefCell<T>` dan foydalanib, hamma ro'yxatlarda saqlangan qiymatni o'zgartira olishimizni ko'rsatadi.

**Fayl nomi: src/main.rs**

```rust
#[derive(Debug)]
enum List {
    Cons(Rc<RefCell<i32>>, Rc<List>),
    Nil,
}

use crate::List::{Cons, Nil};
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let value = Rc::new(RefCell::new(5));

    let a = Rc::new(Cons(Rc::clone(&value), Rc::new(Nil)));

    let b = Cons(Rc::new(RefCell::new(3)), Rc::clone(&a));
    let c = Cons(Rc::new(RefCell::new(4)), Rc::clone(&a));

    *value.borrow_mut() += 10;

    println!("a after = {a:?}");
    println!("b after = {b:?}");
    println!("c after = {c:?}");
}
```

*15-24-listing: O'zgartira oladigan `List` yaratish uchun `Rc<RefCell<i32>>` dan foydalanish*

`Rc<RefCell<i32>>` ning instancei bo'lgan qiymatni yaratamiz va keyinroq unga to'g'ridan-to'g'ri murojaat qila olish uchun uni `value` nomli o'zgaruvchiga saqlaymiz. Keyin `a` da `value` ni saqlaydigan `Cons` varianti bilan `List` yaratamiz. Ownershipni `value` dan `a` ga o'tkazish yoki `a` ni `value` dan borrow qiladigan qilish o'rniga, `a` ham, `value` ham ichki `5` qiymatining ownershipiga ega bo'lishi uchun `value` ni klonlashimiz kerak.

`a` ro'yxatini `Rc<T>` ga o'raymiz, shunda `b` va `c` ro'yxatlarini yaratganimizda, ularning ikkalasi ham `a` ga ishora qila oladi, 15-18-listingda ham shunday qilgan edik.

`a`, `b` va `c` ro'yxatlarini yaratganimizdan keyin `value` dagi qiymatga 10 ni qo'shmoqchimiz. Buni `value` da `borrow_mut` ni chaqirib qilamiz, bu `Rc<T>` ni ichki `RefCell<T>` qiymatiga dereference qilish uchun 5-bobning [“`->` operatori qayerda?”][wheres-the---operator] bo'limida muhokama qilgan avtomatik dereference imkoniyatidan foydalanadi. `borrow_mut` metodi `RefMut<T>` smart pointerini qaytaradi va biz unda dereference operatoridan foydalanib, ichki qiymatni o'zgartiramiz.

`a`, `b` va `c` ni chiqarsak, ularning hammasida `5` emas, o'zgartirilgan `15` qiymati borligini ko'ramiz:

```console
$ cargo run
   Compiling cons-list v0.1.0 (file:///projects/cons-list)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.63s
     Running `target/debug/cons-list`
a after = Cons(RefCell { value: 15 }, Nil)
b after = Cons(RefCell { value: 3 }, Cons(RefCell { value: 15 }, Nil))
c after = Cons(RefCell { value: 4 }, Cons(RefCell { value: 15 }, Nil))
```

Bu usul juda chiroyli! `RefCell<T>` dan foydalanib, tashqaridan o'zgarmas `List` qiymatiga ega bo'lamiz. Lekin kerak bo'lganda ma'lumotimizni o'zgartirishimiz uchun `RefCell<T>` ning ichki o'zgaruvchanligiga murojaat beradigan metodlaridan foydalana olamiz. Borrowing qoidalarining ishlash vaqtidagi tekshiruvlari bizni data racelardan himoya qiladi va ba'zan ma'lumot tuzilmalarimizdagi bu moslashuvchanlik evaziga biroz tezlikdan voz kechish arziydi. E'tibor bering, `RefCell<T>` ko'p threadli kodda ishlamaydi! `Mutex<T>` `RefCell<T>` ning thread uchun xavfsiz versiyasi, `Mutex<T>` ni 16-bobda muhokama qilamiz.

[wheres-the---operator]: ch05-03-method-syntax.md#wheres-the---operator

---

[← 15.4. `Rc<T>`: referencelarni sanaydigan smart pointer](ch15-04-rc.md) | [Mundarija](README.md) | [15.6. Reference halqalari xotirani sizdirishi mumkin →](ch15-06-reference-cycles.md)
