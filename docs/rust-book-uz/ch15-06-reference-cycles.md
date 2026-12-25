# 15.6. Reference halqalari xotirani sizdirishi mumkin

Rustning xotira xavfsizligi kafolatlari hech qachon tozalanmaydigan xotirani (bu *xotira sizishi*, memory leak deb ataladi) tasodifan yaratishni qiyinlashtiradi, lekin imkonsiz qilmaydi. Xotira sizishining butunlay oldini olish Rust kafolatlaridan biri emas, ya'ni xotira sizishi Rustda xotira xavfsiz. Rust xotira sizishiga ruxsat berishini `Rc<T>` va `RefCell<T>` dan foydalanib ko'rishimiz mumkin: elementlar halqa bo'lib bir-biriga ishora qiladigan referencelarni yaratish mumkin. Bu xotira sizishini keltirib chiqaradi, chunki halqadagi har bir elementning referencelar hisobi hech qachon 0 ga yetmaydi va qiymatlar hech qachon drop qilinmaydi.

## Reference halqasini yaratish

Reference halqasi qanday paydo bo'lishi mumkinligini va uning oldini qanday olishni ko'rib chiqamiz, 15-25-listingdagi `List` enumi ta'rifi va `tail` metodidan boshlaymiz.

**Fayl nomi: src/main.rs**

```rust,ignore
use crate::List::{Cons, Nil};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(i32, RefCell<Rc<List>>),
    Nil,
}

impl List {
    fn tail(&self) -> Option<&RefCell<Rc<List>>> {
        match self {
            Cons(_, item) => Some(item),
            Nil => None,
        }
    }
}
```

*15-25-listing: `Cons` varianti ishora qiladigan narsani o'zgartira olishimiz uchun `RefCell<T>` saqlaydigan cons list ta'rifi*

15-5-listingdagi `List` ta'rifining yana bir ko'rinishidan foydalanyapmiz. `Cons` variantining ikkinchi elementi endi `RefCell<Rc<List>>`, ya'ni 15-24-listingda qilganimizdek `i32` qiymatini o'zgartira olish o'rniga, `Cons` varianti ko'rsatayotgan `List` qiymatini o'zgartirmoqchimiz. `Cons` variantimiz bo'lsa, ikkinchi elementga murojaat qilish qulay bo'lishi uchun `tail` metodini ham qo'shyapmiz.

15-26-listingda 15-25-listingdagi ta'riflardan foydalanadigan `main` funksiyasini qo'shyapmiz. Bu kod `a` da ro'yxat va `b` da `a` dagi ro'yxatni ko'rsatadigan ro'yxat yaratadi. Keyin `a` dagi ro'yxatni `b` ni ko'rsatadigan qilib o'zgartirib, reference halqasini yaratadi. Bu jarayonning turli nuqtalarida referencelar hisobi qanday ekanini ko'rsatish uchun yo'l-yo'lakay `println!` statementlari bor.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let a = Rc::new(Cons(5, RefCell::new(Rc::new(Nil))));

    println!("a initial rc count = {}", Rc::strong_count(&a));
    println!("a next item = {:?}", a.tail());

    let b = Rc::new(Cons(10, RefCell::new(Rc::clone(&a))));

    println!("a rc count after b creation = {}", Rc::strong_count(&a));
    println!("b initial rc count = {}", Rc::strong_count(&b));
    println!("b next item = {:?}", b.tail());

    if let Some(link) = a.tail() {
        *link.borrow_mut() = Rc::clone(&b);
    }

    println!("b rc count after changing a = {}", Rc::strong_count(&b));
    println!("a rc count after changing a = {}", Rc::strong_count(&a));

    // Halqa hosil bo'lganini ko'rish uchun keyingi qatorni izohdan chiqaring;
    // u stackni to'ldirib toshiradi.
    // println!("a next item = {:?}", a.tail());
}
```

*15-26-listing: Bir-birini ko'rsatadigan ikkita `List` qiymatidan reference halqasini yaratish*

`a` o'zgaruvchisida boshlang'ich `5, Nil` ro'yxati bor `List` qiymatini saqlaydigan `Rc<List>` instanceini yaratamiz. Keyin `b` o'zgaruvchisida `10` qiymati bor va `a` dagi ro'yxatni ko'rsatadigan boshqa `List` qiymatini saqlaydigan `Rc<List>` instanceini yaratamiz.

`a` ni `Nil` o'rniga `b` ni ko'rsatadigan qilib o'zgartirib, halqa yaratamiz. Buning uchun `tail` metodidan foydalanib, `a` dagi `RefCell<Rc<List>>` ga reference olamiz va uni `link` o'zgaruvchisiga qo'yamiz. Keyin ichkaridagi qiymatni `Nil` qiymatini saqlaydigan `Rc<List>` dan `b` dagi `Rc<List>` ga o'zgartirish uchun `RefCell<Rc<List>>` da `borrow_mut` metodidan foydalanamiz.

Oxirgi `println!` ni hozircha izohga olib qo'ygan holda bu kodni ishga tushirsak, mana bu natijani olamiz:

```console
$ cargo run
   Compiling cons-list v0.1.0 (file:///projects/cons-list)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.53s
     Running `target/debug/cons-list`
a initial rc count = 1
a next item = Some(RefCell { value: Nil })
a rc count after b creation = 2
b initial rc count = 1
b next item = Some(RefCell { value: Cons(5, RefCell { value: Nil }) })
b rc count after changing a = 2
a rc count after changing a = 2
```

`a` dagi ro'yxatni `b` ni ko'rsatadigan qilib o'zgartirganimizdan keyin, `a` va `b` dagi `Rc<List>` instancelarining ikkalasida ham referencelar hisobi 2. `main` oxirida Rust `b` o'zgaruvchisini drop qiladi, bu `b` ning `Rc<List>` instanceidagi referencelar hisobini 2 dan 1 ga kamaytiradi. `Rc<List>` ning heapdagi xotirasi bu paytda drop qilinmaydi, chunki uning referencelar hisobi 0 emas, 1. Keyin Rust `a` ni drop qiladi, bu ham `a` ning `Rc<List>` instanceidagi referencelar hisobini 2 dan 1 ga kamaytiradi. Bu instancening xotirasini ham drop qilib bo'lmaydi, chunki boshqa `Rc<List>` instancei hali ham unga ishora qilyapti. Ro'yxat uchun ajratilgan xotira abadiy yig'ishtirilmay qoladi. Bu reference halqasini tasavvur qilish uchun 15-4-rasmdagi diagrammani chizdik.

![“a” deb belgilangan to'rtburchak 5 butun soni bor to'rtburchakni ko'rsatadi. “b” deb belgilangan to'rtburchak 10 butun soni bor to'rtburchakni ko'rsatadi. 5 bor to'rtburchak 10 bor to'rtburchakni, 10 bor to'rtburchak esa 5 bor to'rtburchakni ko'rsatib, halqa hosil qiladi.](img/trpl15-04.svg)

*15-4-rasm: Bir-birini ko'rsatadigan `a` va `b` ro'yxatlarining reference halqasi*

Oxirgi `println!` ni izohdan chiqarib, dasturni ishga tushirsangiz, Rust bu halqani `a` `b` ni, u yana `a` ni ko'rsatadigan qilib, stack to'lib toshguncha chiqarishga urinadi.

Haqiqiy dastur bilan solishtirganda, bu misolda reference halqasini yaratishning oqibatlari unchalik og'ir emas: reference halqasini yaratganimizdan keyin dastur darhol tugaydi. Biroq murakkabroq dastur halqada ko'p xotira ajratib, uni uzoq vaqt ushlab tursa, dastur keragidan ko'p xotira ishlatadi va tizimni haddan tashqari yuklab, mavjud xotira tugashiga olib kelishi mumkin.

Reference halqalarini yaratish oson emas, lekin imkonsiz ham emas. `Rc<T>` qiymatlari bor `RefCell<T>` qiymatlaringiz yoki ichki o'zgaruvchanlik va referencelarni sanash bor turlarning shunga o'xshash ichma-ich birikmalari bo'lsa, halqalar yaratmasligingizga o'zingiz ishonch hosil qilishingiz shart, Rust ularni ushlashiga tayana olmaysiz. Reference halqasini yaratish dasturingizdagi mantiqiy bug bo'ladi va uni kamaytirish uchun avtomatik testlar, code reviewlar va dasturiy ta'minot ishlab chiqishning boshqa amaliyotlaridan foydalanishingiz kerak.

Reference halqalaridan qochishning yana bir yechimi ma'lumot tuzilmalaringizni ba'zi referencelar ownershipni ifodalaydigan, ba'zilari esa ifodalamaydigan qilib qayta tashkil qilish. Natijada ba'zi ownership munosabatlari va ba'zi ownership bo'lmagan munosabatlardan iborat halqalaringiz bo'lishi mumkin va qiymatni drop qilish mumkinmi yoki yo'qmi, bunga faqat ownership munosabatlari ta'sir qiladi. 15-25-listingda `Cons` variantlari har doim o'z ro'yxatiga egalik qilishini xohlaymiz, shuning uchun ma'lumot tuzilmasini qayta tashkil qilib bo'lmaydi. Ownership bo'lmagan munosabatlar reference halqalarining oldini olish uchun qachon mos usul bo'lishini ko'rish uchun ota tugunlar va bola tugunlardan tashkil topgan graflar bilan misolni ko'rib chiqamiz.

<a id="preventing-reference-cycles-turning-an-rct-into-a-weakt"></a>

## Reference halqalarining oldini `Weak<T>` bilan olish

Shu paytgacha `Rc::clone` ni chaqirish `Rc<T>` instanceining `strong_count` ini oshirishini va `Rc<T>` instancei faqat uning `strong_count` i 0 bo'lgandagina tozalanishini ko'rsatdik. `Rc::downgrade` ni chaqirib va unga `Rc<T>` ga referenceni berib, `Rc<T>` instancei ichidagi qiymatga weak reference ham yaratishingiz mumkin. *Strong referencelar* yordamida `Rc<T>` instanceining ownershipini bo'lishish mumkin. *Weak referencelar* ownership munosabatini ifodalamaydi va ularning hisobi `Rc<T>` instancei qachon tozalanishiga ta'sir qilmaydi. Ular reference halqasini keltirib chiqarmaydi, chunki weak referencelar qatnashgan har qanday halqa undagi qiymatlarning strong referencelar hisobi 0 bo'lganda uziladi.

`Rc::downgrade` ni chaqirsangiz, `Weak<T>` turidagi smart pointer olasiz. `Rc::downgrade` ni chaqirish `Rc<T>` instanceidagi `strong_count` ni 1 ga oshirish o'rniga `weak_count` ni 1 ga oshiradi. `Rc<T>` turi `strong_count` ga o'xshab, nechta `Weak<T>` reference mavjudligini kuzatib borish uchun `weak_count` dan foydalanadi. Farqi shundaki, `Rc<T>` instancei tozalanishi uchun `weak_count` 0 bo'lishi shart emas.

`Weak<T>` ishora qilayotgan qiymat drop qilingan bo'lishi mumkin, shuning uchun `Weak<T>` ko'rsatayotgan qiymat bilan biror narsa qilish uchun qiymat hali mavjudligiga ishonch hosil qilishingiz shart. Buning uchun `Weak<T>` instanceida `Option<Rc<T>>` qaytaradigan `upgrade` metodini chaqiring. `Rc<T>` qiymati hali drop qilinmagan bo'lsa, `Some` natijasini, `Rc<T>` qiymati drop qilingan bo'lsa, `None` natijasini olasiz. `upgrade` `Option<Rc<T>>` qaytargani uchun, Rust `Some` holati ham, `None` holati ham qayta ishlanishini ta'minlaydi va yaroqsiz pointer bo'lmaydi.

Misol sifatida, elementlari faqat keyingi element haqida biladigan ro'yxat o'rniga, elementlari o'zining bola elementlari haqida ham, *ota* elementlari haqida ham biladigan daraxt yaratamiz.

### Daraxt ma'lumot tuzilmasini yaratish

Boshlash uchun o'zining bola tugunlari haqida biladigan tugunlari bor daraxt quramiz. O'zining `i32` qiymatini, shuningdek, bola `Node` qiymatlariga referencelarni saqlaydigan `Node` nomli struct yaratamiz:

**Fayl nomi: src/main.rs**

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Node {
    value: i32,
    children: RefCell<Vec<Rc<Node>>>,
}
```

`Node` o'z bolalariga egalik qilishini xohlaymiz va daraxtdagi har bir `Node` ga to'g'ridan-to'g'ri murojaat qila olishimiz uchun bu ownershipni o'zgaruvchilar bilan bo'lishmoqchimiz. Buning uchun `Vec<T>` elementlarini `Rc<Node>` turidagi qiymatlar qilib aniqlaymiz. Qaysi tugunlar boshqa tugunning bolasi bo'lishini ham o'zgartirmoqchimiz, shuning uchun `children` da `Vec<Rc<Node>>` atrofida `RefCell<T>` bor.

Keyin 15-27-listingda ko'rsatilganidek, struct ta'rifimizdan foydalanib, qiymati `3` va bolalari yo'q `leaf` nomli bitta `Node` instanceini va qiymati `5` hamda bolalaridan biri `leaf` bo'lgan `branch` nomli boshqa instanceni yaratamiz.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        children: RefCell::new(vec![]),
    });

    let branch = Rc::new(Node {
        value: 5,
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
}
```

*15-27-listing: Bolalari yo'q `leaf` tugunini va bolalaridan biri `leaf` bo'lgan `branch` tugunini yaratish*

`leaf` dagi `Rc<Node>` ni klonlab, uni `branch` ga saqlaymiz, ya'ni `leaf` dagi `Node` ning endi ikkita egasi bor: `leaf` va `branch`. `branch.children` orqali `branch` dan `leaf` ga bora olamiz, lekin `leaf` dan `branch` ga borishning yo'li yo'q. Sababi, `leaf` da `branch` ga reference yo'q va u ular bog'liqligini bilmaydi. `leaf` `branch` uning otasi ekanini bilishini xohlaymiz. Keyin shuni qilamiz.

### Boladan otaga reference qo'shish

Bola tugunga otasi haqida bildirish uchun `Node` structimiz ta'rifiga `parent` maydonini qo'shishimiz kerak. Muammo `parent` turi nima bo'lishi kerakligini hal qilishda. Bilamizki, unda `Rc<T>` bo'lishi mumkin emas, chunki bu `leaf.parent` `branch` ni va `branch.children` `leaf` ni ko'rsatadigan reference halqasini yaratadi, natijada ularning `strong_count` qiymatlari hech qachon 0 bo'lmaydi.

Munosabatlarga boshqa tomondan qarasak, ota tugun o'z bolalariga egalik qilishi kerak: ota tugun drop qilinsa, uning bola tugunlari ham drop qilinishi kerak. Biroq bola o'z otasiga egalik qilmasligi kerak: bola tugunni drop qilsak, ota hali ham mavjud bo'lishi kerak. Bu weak referencelar uchun mos holat!

Shuning uchun `parent` turini `Rc<T>` o'rniga `Weak<T>` dan foydalanadigan, aniqrog'i `RefCell<Weak<Node>>` qilamiz. Endi `Node` structimizning ta'rifi mana bunday:

**Fayl nomi: src/main.rs**

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}
```

Tugun o'zining ota tuguniga ishora qila oladi, lekin otasiga egalik qilmaydi. 15-28-listingda `main` ni `leaf` tuguni o'z otasi `branch` ga ishora qila oladigan qilib, shu yangi ta'rifdan foydalanishga moslaymiz.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });

    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());
}
```

*15-28-listing: O'zining ota tuguni `branch` ga weak referencei bor `leaf` tuguni*

`leaf` tugunini yaratish `parent` maydonidan tashqari 15-27-listingdagiga o'xshaydi: `leaf` boshida otasiz bo'ladi, shuning uchun yangi, bo'sh `Weak<Node>` reference instanceini yaratamiz.

Shu paytda `upgrade` metodidan foydalanib `leaf` ning otasiga reference olmoqchi bo'lsak, `None` qiymatini olamiz. Buni birinchi `println!` statementining natijasida ko'ramiz:

```text
leaf parent = None
```

`branch` tugunini yaratganimizda, uning `parent` maydonida ham yangi `Weak<Node>` reference bo'ladi, chunki `branch` ning ota tuguni yo'q. `leaf` hali ham `branch` ning bolalaridan biri. `branch` dagi `Node` instanceiga ega bo'lgach, `leaf` ga o'z otasiga `Weak<Node>` reference berish uchun uni o'zgartira olamiz. `leaf` ning `parent` maydonidagi `RefCell<Weak<Node>>` da `borrow_mut` metodidan, keyin esa `branch` dagi `Rc<Node>` dan `branch` ga `Weak<Node>` reference yaratish uchun `Rc::downgrade` funksiyasidan foydalanamiz.

`leaf` ning otasini yana chiqarsak, bu safar `branch` ni saqlaydigan `Some` variantini olamiz: endi `leaf` o'z otasiga murojaat qila oladi! `leaf` ni chiqarganda, 15-26-listingdagi kabi oxir-oqibat stack to'lib toshishi bilan tugagan halqadan ham qochamiz, chunki `Weak<Node>` referencelar `(Weak)` ko'rinishida chiqariladi:

```text
leaf parent = Some(Node { value: 5, parent: RefCell { value: (Weak) },
children: RefCell { value: [Node { value: 3, parent: RefCell { value: (Weak) },
children: RefCell { value: [] } }] } })
```

Natijaning cheksiz emasligi bu kod reference halqasini yaratmaganini bildiradi. Buni `Rc::strong_count` va `Rc::weak_count` ni chaqirib olgan qiymatlarimizdan ham bilishimiz mumkin.

### `strong_count` va `weak_count` o'zgarishini kuzatish

Yangi ichki scope yaratib, `branch` ni yaratishni shu scopega ko'chirib, `Rc<Node>` instancelarining `strong_count` va `weak_count` qiymatlari qanday o'zgarishini ko'rib chiqamiz. Shunda `branch` yaratilganda va keyin scopedan chiqib drop qilinganda nima bo'lishini ko'ra olamiz. O'zgartirishlar 15-29-listingda ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    println!(
        "leaf strong = {}, weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf),
    );

    {
        let branch = Rc::new(Node {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });

        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

        println!(
            "branch strong = {}, weak = {}",
            Rc::strong_count(&branch),
            Rc::weak_count(&branch),
        );

        println!(
            "leaf strong = {}, weak = {}",
            Rc::strong_count(&leaf),
            Rc::weak_count(&leaf),
        );
    }

    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());
    println!(
        "leaf strong = {}, weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf),
    );
}
```

*15-29-listing: `branch` ni ichki scopeda yaratish va strong va weak referencelar hisobini tekshirish*

`leaf` yaratilgandan keyin uning `Rc<Node>` ida strong hisob 1, weak hisob 0. Ichki scopeda `branch` ni yaratib, uni `leaf` bilan bog'laymiz, shu paytda hisoblarni chiqarsak, `branch` dagi `Rc<Node>` da strong hisob 1 va weak hisob 1 bo'ladi (`leaf.parent` `Weak<Node>` bilan `branch` ni ko'rsatgani uchun). `leaf` dagi hisoblarni chiqarsak, unda strong hisob 2 ekanini ko'ramiz, chunki `branch` da endi `leaf` ning `Rc<Node>` idan `branch.children` da saqlangan klon bor, lekin weak hisob hali ham 0.

Ichki scope tugaganda `branch` scopedan chiqadi va `Rc<Node>` ning strong hisobi 0 ga kamayadi, shuning uchun uning `Node` i drop qilinadi. `leaf.parent` dan kelgan 1 ga teng weak hisob `Node` drop qilinishi yoki qilinmasligiga hech qanday ta'sir qilmaydi, shuning uchun hech qanday xotira sizishi bo'lmaydi!

Scope tugagandan keyin `leaf` ning otasiga murojaat qilmoqchi bo'lsak, yana `None` ni olamiz. Dastur oxirida `leaf` dagi `Rc<Node>` da strong hisob 1 va weak hisob 0, chunki `leaf` o'zgaruvchisi endi yana `Rc<Node>` ga yagona reference.

Hisoblarni va qiymatlarni drop qilishni boshqaradigan butun mantiq `Rc<T>` va `Weak<T>` ga hamda ularning `Drop` traiti implementatsiyalariga o'rnatilgan. `Node` ta'rifida boladan otaga munosabat `Weak<T>` reference bo'lishi kerakligini ko'rsatib, reference halqasi va xotira sizishini yaratmasdan ota tugunlar bola tugunlarni ko'rsatishiga va aksincha bo'lishiga erishasiz.

## Xulosa

Bu bobda smart pointerlardan qanday foydalanish ko'rib chiqildi: ularning kafolatlari, yutuq va kamchiliklari Rust oddiy referencelar bilan standart holatda beradiganidan farq qiladi. `Box<T>` turining o'lchami ma'lum va u heapda ajratilgan ma'lumotni ko'rsatadi. `Rc<T>` turi ma'lumotning bir nechta egasi bo'lishi uchun heapdagi ma'lumotga referencelar sonini kuzatib boradi. `RefCell<T>` turi o'zining ichki o'zgaruvchanligi bilan bizga o'zgarmas tur kerak bo'lib, shu turning ichki qiymatini o'zgartirish zarur bo'lganda foydalana oladigan turni beradi. U borrowing qoidalarini ham kompilyatsiya vaqtida emas, ishlash vaqtida tekshiradi.

Smart pointerlar funksionalligining katta qismini ta'minlaydigan `Deref` va `Drop` traitlari ham muhokama qilindi. Xotira sizishiga olib kelishi mumkin bo'lgan reference halqalarini va `Weak<T>` yordamida ularning oldini qanday olishni o'rgandik.

Bu bob sizni qiziqtirib qo'ygan bo'lsa va o'z smart pointerlaringizni yozmoqchi bo'lsangiz, ko'proq foydali ma'lumot uchun [“The Rustonomicon”][nomicon] kitobiga qarang.

Keyin Rustdagi concurrency haqida gaplashamiz. Hatto bir nechta yangi smart pointerni ham o'rganasiz.

[nomicon]: https://doc.rust-lang.org/nomicon/index.html

---

[← 15.5. `RefCell<T>` va ichki o'zgaruvchanlik (interior mutability) patterni](ch15-05-interior-mutability.md) | [Mundarija](README.md) | [16-bob. Qo'rquvsiz concurrency →](ch16-00-concurrency.md)
