# 13.1. Closurelar

Rust closurelari o'zgaruvchiga saqlashingiz yoki boshqa funksiyalarga argument sifatida berishingiz mumkin bo'lgan anonim funksiyalar. Closureni bir joyda yaratib, keyin uni boshqa kontekstda hisoblash uchun boshqa joyda chaqirishingiz mumkin. Funksiyalardan farqli ravishda, closurelar o'zi aniqlangan scopedan qiymatlarni ushlab olishi (capture) mumkin. Closurelarning bu imkoniyatlari koddan qayta foydalanish va xatti-harakatni moslashtirishga qanday imkon berishini ko'rsatamiz.

## Muhitni ushlash (capture)

Avval closurelar aniqlangan muhitdan qiymatlarni keyinroq ishlatish uchun qanday ushlab olishini ko'rib chiqamiz. Vaziyat bunday: futbolka kompaniyamiz vaqti-vaqti bilan pochta ro'yxatimizdagi kimgadir aksiya sifatida maxsus, cheklangan miqdordagi futbolka sovg'a qiladi. Pochta ro'yxatidagi odamlar xohlasa, profiliga sevimli rangini qo'shishi mumkin. Bepul futbolka uchun tanlangan odam sevimli rangini ko'rsatgan bo'lsa, u shu rangdagi futbolkani oladi. Sevimli rangini ko'rsatmagan bo'lsa, kompaniyada hozir qaysi rangdan eng ko'p bo'lsa, shuni oladi.

Buni yozishning ko'p usullari bor. Bu misolda `Red` va `Blue` variantlari bor `ShirtColor` nomli enumdan foydalanamiz (soddalik uchun mavjud ranglar sonini chekladik). Kompaniya omborini `Inventory` structi bilan ifodalaymiz, unda hozir omborda bor futbolka ranglarini ifodalaydigan `Vec<ShirtColor>` saqlaydigan `shirts` nomli maydon bor. `Inventory` da aniqlangan `giveaway` metodi bepul futbolka g'olibining ixtiyoriy futbolka rangi istagini oladi va odam oladigan futbolka rangini qaytaradi. Bu tuzilma 13-1-listingda ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
#[derive(Debug, PartialEq, Copy, Clone)]
enum ShirtColor {
    Red,
    Blue,
}

struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        let mut num_red = 0;
        let mut num_blue = 0;

        for color in &self.shirts {
            match color {
                ShirtColor::Red => num_red += 1,
                ShirtColor::Blue => num_blue += 1,
            }
        }
        if num_red > num_blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

fn main() {
    let store = Inventory {
        shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
    };

    let user_pref1 = Some(ShirtColor::Red);
    let giveaway1 = store.giveaway(user_pref1);
    println!(
        "The user with preference {:?} gets {:?}",
        user_pref1, giveaway1
    );

    let user_pref2 = None;
    let giveaway2 = store.giveaway(user_pref2);
    println!(
        "The user with preference {:?} gets {:?}",
        user_pref2, giveaway2
    );
}
```

*13-1-listing: Futbolka kompaniyasining sovg'a tarqatish vaziyati*

`main` da aniqlangan `store` da bu cheklangan aksiya uchun tarqatishga ikkita ko'k va bitta qizil futbolka qolgan. `giveaway` metodini qizil futbolkani xohlaydigan foydalanuvchi va hech qanday istagi yo'q foydalanuvchi uchun chaqiramiz.

Yana aytamiz, bu kodni ko'p usullarda yozish mumkin edi va bu yerda closurelarga e'tibor qaratish uchun, closuredan foydalanadigan `giveaway` metodining tanasidan tashqari, siz allaqachon o'rgangan tushunchalardan foydalandik. `giveaway` metodida foydalanuvchi istagini `Option<ShirtColor>` turidagi parametr sifatida olamiz va `user_preference` da `unwrap_or_else` metodini chaqiramiz. [`Option<T>` dagi `unwrap_or_else` metodi][unwrap-or-else] standart kutubxonada aniqlangan. U bitta argument oladi: argumentlari yo'q va `T` qiymatini qaytaradigan closure (bu `Option<T>` ning `Some` variantida saqlanadigan tur bilan bir xil tur, bu holda `ShirtColor`). `Option<T>` `Some` varianti bo'lsa, `unwrap_or_else` `Some` ichidagi qiymatni qaytaradi. `Option<T>` `None` varianti bo'lsa, `unwrap_or_else` closureni chaqiradi va closure qaytargan qiymatni qaytaradi.

`unwrap_or_else` ga argument sifatida `|| self.most_stocked()` closure ifodasini ko'rsatamiz. Bu o'zi hech qanday parametr olmaydigan closure (closureda parametrlar bo'lsa, ular ikkita vertikal chiziq orasida turardi). Closure tanasi `self.most_stocked()` ni chaqiradi. Closureni shu yerda aniqlayapmiz, `unwrap_or_else` implementatsiyasi esa natija kerak bo'lsa, closureni keyinroq hisoblaydi.

Bu kodni ishga tushirish quyidagini chiqaradi:

```console
$ cargo run
   Compiling shirt-company v0.1.0 (file:///projects/shirt-company)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s
     Running `target/debug/shirt-company`
The user with preference Some(Red) gets Red
The user with preference None gets Blue
```

Bu yerda qiziq jihat shuki, joriy `Inventory` instanceida `self.most_stocked()` ni chaqiradigan closureni berdik. Standart kutubxona biz aniqlagan `Inventory` yoki `ShirtColor` turlari haqida ham, bu vaziyatda ishlatmoqchi bo'lgan mantiqimiz haqida ham hech narsa bilishi shart emas edi. Closure `self` `Inventory` instanceiga o'zgarmas referenceni ushlab oladi va uni biz ko'rsatgan kod bilan birga `unwrap_or_else` metodiga beradi. Funksiyalar esa o'z muhitini bunday ushlab ola olmaydi.

<a id="closure-type-inference-and-annotation"></a>

## Closure turlarini aniqlash va annotatsiya qilish

Funksiyalar va closurelar orasida yana farqlar bor. Closurelar odatda `fn` funksiyalari kabi parametrlar yoki qaytariladigan qiymatning turlarini yozishni talab qilmaydi. Funksiyalarda tur annotatsiyalari shart, chunki turlar foydalanuvchilaringizga ko'rinadigan ochiq interfeysning qismi. Funksiya qanday turdagi qiymatlardan foydalanishi va qanday turni qaytarishi haqida hamma bir fikrda bo'lishini ta'minlash uchun bu interfeysni qat'iy belgilash muhim. Closurelar esa bunday ochiq interfeysda ishlatilmaydi: ular o'zgaruvchilarda saqlanadi, nom berilmasdan va kutubxonamiz foydalanuvchilariga ko'rsatilmasdan ishlatiladi.

Closurelar odatda qisqa bo'ladi va istalgan vaziyatda emas, faqat tor kontekstda ahamiyatga ega bo'ladi. Bu cheklangan kontekstlarda kompilyator, aksariyat o'zgaruvchilarning turlarini aniqlay olgani kabi, parametrlarning turlari va qaytarish turini aniqlay oladi (kompilyatorga closurelarda ham tur annotatsiyalari kerak bo'ladigan kamdan-kam holatlar bor).

O'zgaruvchilardagi kabi, shart bo'lganidan ko'ra ko'proq yozish evaziga aniqlik va ravshanlikni oshirmoqchi bo'lsak, tur annotatsiyalarini qo'shishimiz mumkin. Closure uchun turlarni yozish 13-2-listingda ko'rsatilgan ta'rifga o'xshaydi. Bu misolda closureni, 13-1-listingda qilganimizdek, argument sifatida beradigan joyda aniqlash o'rniga, uni aniqlab, o'zgaruvchiga saqlayapmiz.

**Fayl nomi: src/main.rs**

```rust,ignore
    let expensive_closure = |num: u32| -> u32 {
        println!("calculating slowly...");
        thread::sleep(Duration::from_secs(2));
        num
    };
```

*13-2-listing: Closureda parametr va qaytariladigan qiymat turlarining ixtiyoriy annotatsiyalarini qo'shish*

Tur annotatsiyalari qo'shilgach, closurelar sintaksisi funksiyalar sintaksisiga ko'proq o'xshaydi. Bu yerda solishtirish uchun parametriga 1 qo'shadigan funksiyani va xuddi shunday xatti-harakatli closureni aniqlaymiz. Tegishli qismlarni bir chiziqqa to'g'rilash uchun bir nechta bo'sh joy qo'shdik. Bu vertikal chiziqlardan foydalanish va sintaksisning ixtiyoriy qismi miqdoridan tashqari, closure sintaksisi funksiya sintaksisiga qanchalik o'xshashini ko'rsatadi:

```rust,ignore
fn  add_one_v1   (x: u32) -> u32 { x + 1 }
let add_one_v2 = |x: u32| -> u32 { x + 1 };
let add_one_v3 = |x|             { x + 1 };
let add_one_v4 = |x|               x + 1  ;
```

Birinchi qator funksiya ta'rifini, ikkinchi qator esa to'liq annotatsiyalangan closure ta'rifini ko'rsatadi. Uchinchi qatorda closure ta'rifidan tur annotatsiyalarini olib tashlaymiz. To'rtinchi qatorda qavslarni olib tashlaymiz, ular ixtiyoriy, chunki closure tanasida faqat bitta ifoda bor. Bularning hammasi chaqirilganda bir xil xatti-harakat beradigan yaroqli ta'riflar. `add_one_v3` va `add_one_v4` qatorlari kompilyatsiya bo'lishi uchun closurelar hisoblanishi kerak, chunki turlar ularning ishlatilishidan aniqlanadi. Bu `let v = Vec::new();` da Rust turni aniqlay olishi uchun yo tur annotatsiyalari, yo `Vec` ga qo'yiladigan biror turdagi qiymatlar kerak bo'lishiga o'xshaydi.

Closure ta'riflarida kompilyator ularning har bir parametri va qaytariladigan qiymati uchun bitta aniq turni aniqlaydi. Masalan, 13-3-listingda parametr sifatida olgan qiymatni shunchaki qaytaradigan qisqa closure ta'rifi ko'rsatilgan. Bu closure shu misoldan boshqa joyda unchalik foydali emas. E'tibor bering, ta'rifga hech qanday tur annotatsiyasi qo'shmadik. Tur annotatsiyalari bo'lmagani uchun closureni istalgan tur bilan chaqira olamiz, bu yerda birinchi marta uni `String` bilan chaqirdik. Keyin `example_closure` ni butun son bilan chaqirishga urinsak, xato olamiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let example_closure = |x| x;

    let s = example_closure(String::from("hello"));
    let n = example_closure(5);
```

*13-3-listing: Turlari aniqlanadigan closureni ikki xil tur bilan chaqirishga urinish*

Kompilyator bizga mana bu xatoni beradi:

```console
$ cargo run
   Compiling closure-example v0.1.0 (file:///projects/closure-example)
error[E0308]: mismatched types
 --> src/main.rs:5:29
  |
5 |     let n = example_closure(5);
  |             --------------- ^ expected `String`, found integer
  |             |
  |             arguments to this function are incorrect
  |
note: expected because the closure was earlier called with an argument of type `String`
 --> src/main.rs:4:29
  |
4 |     let s = example_closure(String::from("hello"));
  |             --------------- ^^^^^^^^^^^^^^^^^^^^^ expected because this argument is of type `String`
  |             |
  |             in this closure call
note: closure parameter defined here
 --> src/main.rs:2:28
  |
2 |     let example_closure = |x| x;
  |                            ^
help: try using a conversion method
  |
5 |     let n = example_closure(5.to_string());
  |                              ++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `closure-example` (bin "closure-example") due to 1 previous error
```

`example_closure` ni birinchi marta `String` qiymati bilan chaqirganimizda, kompilyator `x` ning turini va closurening qaytarish turini `String` deb aniqlaydi. Keyin bu turlar `example_closure` dagi closurega qotib qoladi va keyingi safar xuddi shu closure bilan boshqa turdan foydalanmoqchi bo'lsak, tur xatosini olamiz.

<a id="capturing-references-or-moving-ownership"></a>

## Referenceni ushlash yoki ownershipni ko'chirish

Closurelar o'z muhitidan qiymatlarni uch xil usulda ushlab olishi mumkin va ular funksiya parametr olishining uch usuliga to'g'ridan-to'g'ri mos keladi: o'zgarmas borrow qilish, o'zgaruvchan borrow qilish va ownershipini olish. Closure funksiya tanasi ushlab olingan qiymatlar bilan nima qilishiga qarab, bulardan qaysi birini ishlatishni hal qiladi.

13-4-listingda `list` nomli vectorga o'zgarmas referenceni ushlab oladigan closureni aniqlaymiz, chunki qiymatni chiqarish uchun unga faqat o'zgarmas reference kerak.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let list = vec![1, 2, 3];
    println!("Before defining closure: {list:?}");

    let only_borrows = || println!("From closure: {list:?}");

    println!("Before calling closure: {list:?}");
    only_borrows();
    println!("After calling closure: {list:?}");
}
```

*13-4-listing: O'zgarmas referenceni ushlab oladigan closureni aniqlash va chaqirish*

Bu misol o'zgaruvchi closure ta'rifiga bog'lanishi mumkinligini va keyin closureni, xuddi o'zgaruvchi nomi funksiya nomi bo'lgandek, o'zgaruvchi nomi va qavslar yordamida chaqira olishimizni ham ko'rsatadi.

Bir vaqtda `list` ga bir nechta o'zgarmas referencelarimiz bo'lishi mumkinligi uchun, `list` closure ta'rifidan oldingi kodda, closure ta'rifidan keyin, lekin closure chaqirilishidan oldin va closure chaqirilgandan keyin ham mavjud. Bu kod kompilyatsiya bo'ladi, ishlaydi va quyidagini chiqaradi:

```console
$ cargo run
   Compiling closure-example v0.1.0 (file:///projects/closure-example)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.43s
     Running `target/debug/closure-example`
Before defining closure: [1, 2, 3]
Before calling closure: [1, 2, 3]
From closure: [1, 2, 3]
After calling closure: [1, 2, 3]
```

Keyin 13-5-listingda closure tanasini `list` vectoriga element qo'shadigan qilib o'zgartiramiz. Closure endi o'zgaruvchan referenceni ushlab oladi.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let mut list = vec![1, 2, 3];
    println!("Before defining closure: {list:?}");

    let mut borrows_mutably = || list.push(7);

    borrows_mutably();
    println!("After calling closure: {list:?}");
}
```

*13-5-listing: O'zgaruvchan referenceni ushlab oladigan closureni aniqlash va chaqirish*

Bu kod kompilyatsiya bo'ladi, ishlaydi va quyidagini chiqaradi:

```console
$ cargo run
   Compiling closure-example v0.1.0 (file:///projects/closure-example)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.43s
     Running `target/debug/closure-example`
Before defining closure: [1, 2, 3]
After calling closure: [1, 2, 3, 7]
```

E'tibor bering, `borrows_mutably` closurening ta'rifi bilan chaqiruvi orasida endi `println!` yo'q: `borrows_mutably` aniqlanganda, u `list` ga o'zgaruvchan referenceni ushlab oladi. Closure chaqirilgandan keyin undan boshqa foydalanmaymiz, shuning uchun o'zgaruvchan borrow tugaydi. Closure ta'rifi bilan closure chaqiruvi orasida chiqarish uchun o'zgarmas borrowga ruxsat yo'q, chunki o'zgaruvchan borrow bor paytda boshqa borrowlarga ruxsat berilmaydi. Qanday xato xabari olishingizni ko'rish uchun u yerga `println!` qo'shib ko'ring!

Closure tanasiga ownership aslida shart bo'lmasa ham, closureni muhitdan ishlatadigan qiymatlarining ownershipini olishga majburlamoqchi bo'lsangiz, parametrlar ro'yxatidan oldin `move` kalit so'zidan foydalanishingiz mumkin.

Bu usul asosan closureni yangi threadga berganda, ma'lumot yangi threadga tegishli bo'lishi uchun uni ko'chirishda foydali. Threadlarni va ulardan nega foydalanishni xohlashingizni 16-bobda concurrency haqida gaplashganimizda batafsil muhokama qilamiz, lekin hozircha `move` kalit so'zi kerak bo'lgan closure yordamida yangi thread yaratishni qisqacha ko'rib chiqamiz. 13-6-listingda vectorni asosiy threadda emas, yangi threadda chiqaradigan qilib o'zgartirilgan 13-4-listing ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
use std::thread;

fn main() {
    let list = vec![1, 2, 3];
    println!("Before defining closure: {list:?}");

    thread::spawn(move || println!("From thread: {list:?}"))
        .join()
        .unwrap();
}
```

*13-6-listing: Thread uchun closureni `list` ownershipini olishga majburlash uchun `move` dan foydalanish*

Yangi thread yaratamiz va threadga argument sifatida ishga tushiriladigan closureni beramiz. Closure tanasi ro'yxatni chiqaradi. 13-4-listingda closure `list` ni faqat o'zgarmas reference yordamida ushlab olgan edi, chunki uni chiqarish uchun `list` ga kerak bo'ladigan eng kam murojaat shu. Bu misolda closure tanasiga hali ham faqat o'zgarmas reference kerak bo'lsa ham, closure ta'rifining boshiga `move` kalit so'zini qo'yib, `list` closurega ko'chirilishi kerakligini ko'rsatishimiz kerak. Asosiy thread yangi threadda `join` ni chaqirishdan oldin yana amallar bajarsa, yangi thread asosiy threadning qolgan qismi tugashidan oldin tugashi yoki asosiy thread birinchi tugashi mumkin. Asosiy thread `list` ownershipini saqlab qolib, yangi threaddan oldin tugasa va `list` ni drop qilsa, threaddagi o'zgarmas reference yaroqsiz bo'lib qolardi. Shuning uchun kompilyator reference yaroqli bo'lishi uchun `list` yangi threadga berilgan closurega ko'chirilishini talab qiladi. Qanday kompilyator xatolari olishingizni ko'rish uchun `move` kalit so'zini olib tashlab yoki closure aniqlangandan keyin asosiy threadda `list` dan foydalanib ko'ring!

<a id="moving-captured-values-out-of-closures"></a>

## Ushlangan qiymatlarni closuredan tashqariga ko'chirish

Closure o'zi aniqlangan muhitdan referenceni yoki qiymatning ownershipini ushlab olgandan keyin (bu closure *ichiga* nima ko'chirilishiga ta'sir qiladi), closure tanasidagi kod keyinroq closure hisoblanganda referencelar yoki qiymatlar bilan nima bo'lishini belgilaydi (bu closuredan *tashqariga* nima ko'chirilishiga ta'sir qiladi).

Closure tanasi quyidagilardan istalganini qilishi mumkin: ushlab olingan qiymatni closuredan tashqariga ko'chirish, ushlab olingan qiymatni o'zgartirish, qiymatni ko'chirmaslik ham, o'zgartirmaslik ham yoki boshidan muhitdan hech narsani ushlab olmaslik.

Closure muhitdan qiymatlarni qanday ushlab olishi va ular bilan qanday ishlashi closure qaysi traitlarni implement qilishiga ta'sir qiladi, traitlar esa funksiyalar va structlar qanday closurelardan foydalana olishini ko'rsatish usuli. Closurelar, tanasi qiymatlar bilan qanday ishlashiga qarab, shu uchta `Fn` traitidan bittasini, ikkitasini yoki uchalasini ham qo'shilib boradigan tarzda avtomatik implement qiladi:

- `FnOnce` bir marta chaqirilishi mumkin bo'lgan closurelarga tegishli. Hamma closurelar kamida shu traitni implement qiladi, chunki hamma closurelarni chaqirish mumkin. Ushlab olingan qiymatlarni tanasidan tashqariga ko'chiradigan closure boshqa `Fn` traitlaridan hech birini emas, faqat `FnOnce` ni implement qiladi, chunki uni faqat bir marta chaqirish mumkin.
- `FnMut` ushlab olingan qiymatlarni tanasidan tashqariga ko'chirmaydigan, lekin ularni o'zgartirishi mumkin bo'lgan closurelarga tegishli. Bu closurelarni bir martadan ko'p chaqirish mumkin.
- `Fn` ushlab olingan qiymatlarni tanasidan tashqariga ko'chirmaydigan va ularni o'zgartirmaydigan closurelarga, shuningdek, muhitidan hech narsani ushlab olmaydigan closurelarga tegishli. Bu closurelarni muhitini o'zgartirmasdan bir martadan ko'p chaqirish mumkin, bu closureni bir vaqtda ko'p marta chaqirish kabi hollarda muhim.

13-1-listingda ishlatgan `Option<T>` dagi `unwrap_or_else` metodining ta'rifini ko'ramiz:

```rust,ignore
impl<T> Option<T> {
    pub fn unwrap_or_else<F>(self, f: F) -> T
    where
        F: FnOnce() -> T
    {
        match self {
            Some(x) => x,
            None => f(),
        }
    }
}
```

Eslang, `T` `Option` ning `Some` variantidagi qiymat turini ifodalaydigan generic tur. Shu `T` turi `unwrap_or_else` funksiyasining qaytarish turi ham: masalan, `Option<String>` da `unwrap_or_else` ni chaqiradigan kod `String` oladi.

Keyin e'tibor bering, `unwrap_or_else` funksiyasida qo'shimcha `F` generic tur parametri bor. `F` turi `f` nomli parametrning turi, u `unwrap_or_else` ni chaqirganda biz beradigan closure.

`F` generic turida ko'rsatilgan trait bound `FnOnce() -> T`, ya'ni `F` ni bir marta chaqirish mumkin bo'lishi, u argument olmasligi va `T` qaytarishi shart. Trait boundda `FnOnce` ishlatish `unwrap_or_else` `f` ni bir martadan ko'p chaqirmasligi haqidagi cheklovni ifodalaydi. `unwrap_or_else` tanasida `Option` `Some` bo'lsa, `f` chaqirilmasligini ko'ramiz. `Option` `None` bo'lsa, `f` bir marta chaqiriladi. Hamma closurelar `FnOnce` ni implement qilgani uchun, `unwrap_or_else` closurelarning uchala turini ham qabul qiladi va imkon qadar moslashuvchan.

> Eslatma: qilmoqchi bo'lgan ishimiz muhitdan qiymat ushlab olishni talab qilmasa, `Fn` traitlaridan birini implement qiladigan narsa kerak bo'lgan joyda closure o'rniga funksiya nomini ishlatishimiz mumkin. Masalan, `Option<Vec<T>>` qiymatida, qiymat `None` bo'lsa, yangi bo'sh vector olish uchun `unwrap_or_else(Vec::new)` ni chaqirishimiz mumkin. Kompilyator funksiya ta'rifi uchun `Fn` traitlaridan mos keladiganini avtomatik implement qiladi.

Endi standart kutubxonaning slicelarda aniqlangan `sort_by_key` metodini ko'rib chiqamiz: u `unwrap_or_else` dan qanday farq qiladi va nega `sort_by_key` trait bound uchun `FnOnce` emas, `FnMut` dan foydalanadi. Closure slicening ko'rilayotgan joriy elementiga reference ko'rinishida bitta argument oladi va tartiblash mumkin bo'lgan `K` turidagi qiymatni qaytaradi. Bu funksiya sliceni har bir elementning ma'lum xususiyati bo'yicha saralamoqchi bo'lganingizda foydali. 13-7-listingda `Rectangle` instancelari ro'yxati bor va ularni `width` xususiyati bo'yicha kichikdan kattaga tartiblash uchun `sort_by_key` dan foydalanamiz.

**Fayl nomi: src/main.rs**

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let mut list = [
        Rectangle { width: 10, height: 1 },
        Rectangle { width: 3, height: 5 },
        Rectangle { width: 7, height: 12 },
    ];

    list.sort_by_key(|r| r.width);
    println!("{list:#?}");
}
```

*13-7-listing: To'rtburchaklarni kengligi bo'yicha tartiblash uchun `sort_by_key` dan foydalanish*

Bu kod quyidagini chiqaradi:

```console
$ cargo run
   Compiling rectangles v0.1.0 (file:///projects/rectangles)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.41s
     Running `target/debug/rectangles`
[
    Rectangle {
        width: 3,
        height: 5,
    },
    Rectangle {
        width: 7,
        height: 12,
    },
    Rectangle {
        width: 10,
        height: 1,
    },
]
```

`sort_by_key` `FnMut` closureini oladigan qilib aniqlanganining sababi, u closureni ko'p marta chaqiradi: slicedagi har bir element uchun bir martadan. `|r| r.width` closurei o'z muhitidan hech narsani ushlab olmaydi, o'zgartirmaydi va tashqariga ko'chirmaydi, shuning uchun u trait bound talablariga javob beradi.

Bunga qarama-qarshi ravishda, 13-8-listingda faqat `FnOnce` traitini implement qiladigan closure misoli ko'rsatilgan, chunki u muhitdan qiymatni tashqariga ko'chiradi. Kompilyator bu closureni `sort_by_key` bilan ishlatishimizga yo'l qo'ymaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let mut list = [
        Rectangle { width: 10, height: 1 },
        Rectangle { width: 3, height: 5 },
        Rectangle { width: 7, height: 12 },
    ];

    let mut sort_operations = vec![];
    let value = String::from("closure called");

    list.sort_by_key(|r| {
        sort_operations.push(value);
        r.width
    });
    println!("{list:#?}");
}
```

*13-8-listing: `FnOnce` closureini `sort_by_key` bilan ishlatishga urinish*

Bu `list` ni saralaganda `sort_by_key` closureni necha marta chaqirishini sanashga urinishning (ishlamaydigan) sun'iy, chalkash usuli. Bu kod closure muhitidagi `String` bo'lgan `value` ni `sort_operations` vectoriga qo'yib, shunday sanashga urinadi. Closure `value` ni ushlab oladi va keyin `value` ownershipini `sort_operations` vectoriga o'tkazib, `value` ni closuredan tashqariga ko'chiradi. Bu closureni bir marta chaqirish mumkin. Uni ikkinchi marta chaqirishga urinish ishlamasdi, chunki `value` endi uni yana `sort_operations` ga qo'yish uchun muhitda bo'lmaydi! Shuning uchun bu closure faqat `FnOnce` ni implement qiladi. Bu kodni kompilyatsiya qilishga urinsak, closure `FnMut` ni implement qilishi shart bo'lgani uchun `value` ni closuredan tashqariga ko'chirib bo'lmasligi haqidagi mana bu xatoni olamiz:

```console
$ cargo run
   Compiling rectangles v0.1.0 (file:///projects/rectangles)
error[E0507]: cannot move out of `value`, a captured variable in an `FnMut` closure
  --> src/main.rs:18:30
   |
15 |     let value = String::from("closure called");
   |         -----   ------------------------------ move occurs because `value` has type `String`, which does not implement the `Copy` trait
   |         |
   |         captured outer variable
16 |
17 |     list.sort_by_key(|r| {
   |                      --- captured by this `FnMut` closure
18 |         sort_operations.push(value);
   |                              ^^^^^ `value` is moved here
   |
help: `Fn` and `FnMut` closures require captured values to be able to be consumed multiple times, but `FnOnce` closures may consume them only once
  --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/alloc/src/slice.rs:249:11
help: consider cloning the value if the performance cost is acceptable
   |
18 |         sort_operations.push(value.clone());
   |                                   ++++++++

For more information about this error, try `rustc --explain E0507`.
error: could not compile `rectangles` (bin "rectangles") due to 1 previous error
```

Xato closure tanasida `value` ni muhitdan tashqariga ko'chiradigan qatorni ko'rsatadi. Buni tuzatish uchun closure tanasini qiymatlarni muhitdan tashqariga ko'chirmaydigan qilib o'zgartirishimiz kerak. Closure necha marta chaqirilganini sanashning soddaroq usuli muhitda hisoblagich saqlash va closure tanasida uning qiymatini oshirish. 13-9-listingdagi closure `sort_by_key` bilan ishlaydi, chunki u faqat `num_sort_operations` hisoblagichiga o'zgaruvchan referenceni ushlab oladi va shuning uchun bir martadan ko'p chaqirilishi mumkin.

**Fayl nomi: src/main.rs**

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let mut list = [
        Rectangle { width: 10, height: 1 },
        Rectangle { width: 3, height: 5 },
        Rectangle { width: 7, height: 12 },
    ];

    let mut num_sort_operations = 0;
    list.sort_by_key(|r| {
        num_sort_operations += 1;
        r.width
    });
    println!("{list:#?}, sorted in {num_sort_operations} operations");
}
```

*13-9-listing: `FnMut` closureini `sort_by_key` bilan ishlatishga ruxsat bor.*

`Fn` traitlari closurelardan foydalanadigan funksiyalar yoki turlarni aniqlashda yoki ishlatishda muhim. Keyingi bo'limda iteratorlarni muhokama qilamiz. Ko'p iterator metodlari closure argumentlarini oladi, shuning uchun davom etganda closurelarning bu tafsilotlarini yodda tuting!

[unwrap-or-else]: https://doc.rust-lang.org/std/option/enum.Option.html#method.unwrap_or_else

---

[← 13-bob. Funksional til imkoniyatlari: iteratorlar va closurelar](ch13-00-functional-features.md) | [Mundarija](README.md) | [13.2. Elementlar ketma-ketligini iteratorlar bilan qayta ishlash →](ch13-02-iterators.md)
