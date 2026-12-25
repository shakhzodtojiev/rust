# 10.2. Umumiy xatti-harakatni traitlar bilan belgilash

*Trait* ma'lum turda bor bo'lgan va u boshqa turlar bilan bo'lisha oladigan funksionallikni aniqlaydi. Umumiy xatti-harakatni mavhum usulda aniqlash uchun traitlardan foydalanishimiz mumkin. *Trait boundlar* yordamida generic tur ma'lum xatti-harakati bor istalgan tur bo'lishi mumkinligini ko'rsatishimiz mumkin.

> Eslatma: traitlar boshqa tillarda ko'pincha *interfeyslar* deb ataladigan imkoniyatga o'xshaydi, lekin ba'zi farqlari bor.

## Traitni aniqlash

Turning xatti-harakati o'sha turda chaqira oladigan metodlarimizdan iborat. Turli turlarning hammasida bir xil metodlarni chaqira olsak, ularning xatti-harakati bir xil bo'ladi. Trait ta'riflari biror maqsadga erishish uchun zarur bo'lgan xatti-harakatlar to'plamini aniqlash maqsadida metod signaturalarini birga guruhlash usuli.

Masalan, har xil turdagi va miqdordagi matnni saqlaydigan bir nechta structimiz bor deylik: ma'lum joydan yuborilgan yangilikni saqlaydigan `NewsArticle` structi va ko'pi bilan 280 ta belgidan iborat bo'lishi mumkin bo'lgan `SocialPost`, unda yangi post, repost yoki boshqa postga javob ekanini bildiradigan metama'lumotlar ham bor.

`NewsArticle` yoki `SocialPost` instanceida saqlanishi mumkin bo'lgan ma'lumotlarning qisqa mazmunini ko'rsata oladigan `aggregator` nomli media agregator kutubxona crateini yaratmoqchimiz. Buning uchun har bir turdan qisqa mazmun kerak va bu mazmunni instanceda `summarize` metodini chaqirib so'raymiz. 10-12-listingda shu xatti-harakatni ifodalaydigan public `Summary` traitining ta'rifi ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub trait Summary {
    fn summarize(&self) -> String;
}
```

*10-12-listing: `summarize` metodi beradigan xatti-harakatdan iborat `Summary` traiti*

Bu yerda `trait` kalit so'zi va undan keyin trait nomi, bu holda `Summary` bilan trait e'lon qilamiz. Bir nechta misolda ko'radiganimizdek, shu cratega bog'liq cratelar ham bu traitdan foydalana olishi uchun traitni `pub` deb ham e'lon qilamiz. Jingalak qavslar ichida bu traitni implement qiladigan turlarning xatti-harakatlarini tasvirlaydigan metod signaturalarini e'lon qilamiz, bu holda u `fn summarize(&self) -> String`.

Metod signaturasidan keyin jingalak qavslar ichida implementatsiya berish o'rniga nuqtali vergul qo'yamiz. Bu traitni implement qiladigan har bir tur metod tanasi uchun o'zining xatti-harakatini taqdim etishi shart. Kompilyator `Summary` traiti bor istalgan turda `summarize` metodi aynan shu signatura bilan aniqlangan bo'lishini talab qiladi.

Trait tanasida bir nechta metod bo'lishi mumkin: metod signaturalari har qatorda bittadan yoziladi va har bir qator nuqtali vergul bilan tugaydi.

<a id="implementing-a-trait-on-a-type"></a>

## Traitni tur uchun implement qilish

`Summary` traiti metodlarining kerakli signaturalarini aniqlaganimizdan keyin, uni media agregatorimizdagi turlar uchun implement qilishimiz mumkin. 10-13-listingda `NewsArticle` structi uchun `Summary` traitining implementatsiyasi ko'rsatilgan, u `summarize` qaytaradigan qiymatni sarlavha, muallif va joydan tuzadi. `SocialPost` structi uchun `summarize` ni, post tarkibi allaqachon 280 belgi bilan cheklangan deb hisoblab, foydalanuvchi nomi va undan keyin postning butun matni deb aniqlaymiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct SocialPost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool,
}

impl Summary for SocialPost {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}
```

*10-13-listing: `Summary` traitini `NewsArticle` va `SocialPost` turlari uchun implement qilish*

Traitni tur uchun implement qilish oddiy metodlarni yozishga o'xshaydi. Farqi shuki, `impl` dan keyin implement qilmoqchi bo'lgan trait nomini yozamiz, keyin `for` kalit so'zini ishlatamiz va so'ng traitni qaysi tur uchun implement qilmoqchi bo'lsak, shu turning nomini ko'rsatamiz. `impl` bloki ichiga trait ta'rifi aniqlagan metod signaturalarini joylaymiz. Har bir signaturadan keyin nuqtali vergul qo'yish o'rniga jingalak qavslar ishlatamiz va metod tanasini trait metodlari aynan shu tur uchun qanday ishlashini xohlasak, shunday to'ldiramiz.

Endi kutubxona `Summary` traitini `NewsArticle` va `SocialPost` uchun implement qilgani sababli, crate foydalanuvchilari `NewsArticle` va `SocialPost` instancelarida trait metodlarini xuddi oddiy metodlarni chaqirgandek chaqira oladi. Yagona farqi shuki, foydalanuvchi turlar bilan birga traitni ham scopega olib kirishi kerak. Binary crate `aggregator` kutubxona crateimizdan qanday foydalanishi mumkinligiga misol:

```rust,ignore
use aggregator::{SocialPost, Summary};

fn main() {
    let post = SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from(
            "of course, as you probably already know, people",
        ),
        reply: false,
        repost: false,
    };

    println!("1 new post: {}", post.summarize());
}
```

Bu kod `1 new post: horse_ebooks: of course, as you probably already know, people` ni chiqaradi.

`aggregator` cratega bog'liq boshqa cratelar ham `Summary` ni o'z turlari uchun implement qilish maqsadida `Summary` traitini scopega olib kirishi mumkin. Bir cheklovga e'tibor bering: traitni tur uchun faqat trait yoki tur, yoxud ikkalasi crateimiz uchun lokal bo'lgandagina implement qila olamiz. Masalan, `aggregator` crateimiz funksionalligining qismi sifatida `Display` kabi standart kutubxona traitlarini `SocialPost` kabi maxsus tur uchun implement qilishimiz mumkin, chunki `SocialPost` turi `aggregator` crateimiz uchun lokal. `aggregator` crateimizda `Summary` ni `Vec<T>` uchun ham implement qilishimiz mumkin, chunki `Summary` traiti `aggregator` crateimiz uchun lokal.

Lekin tashqi traitlarni tashqi turlar uchun implement qila olmaymiz. Masalan, `aggregator` crateimiz ichida `Display` traitini `Vec<T>` uchun implement qila olmaymiz, chunki `Display` ham, `Vec<T>` ham standart kutubxonada aniqlangan va `aggregator` crateimiz uchun lokal emas. Bu cheklov *kogerentlik* (coherence) deb ataladigan xususiyatning, aniqrog'i, *yetim qoidasining* (orphan rule) qismi, ota tur mavjud bo'lmagani uchun shunday nomlangan. Bu qoida boshqalarning kodi sizning kodingizni va aksincha buza olmasligini ta'minlaydi. Bu qoida bo'lmaganida, ikkita crate bitta tur uchun bitta traitni implement qilishi mumkin edi va Rust qaysi implementatsiyadan foydalanishni bilmasdi.

## Standart (default) implementatsiyalardan foydalanish

Ba'zan har bir turda hamma metodlar uchun implementatsiya talab qilish o'rniga, traitdagi ba'zi yoki hamma metodlarning standart xatti-harakati bo'lgani foydali. Shunda traitni ma'lum tur uchun implement qilayotganda har bir metodning standart xatti-harakatini saqlab qolishimiz yoki qayta yozishimiz mumkin.

10-14-listingda `Summary` traitining `summarize` metodi uchun, 10-12-listingda qilganimizdek faqat metod signaturasini aniqlash o'rniga, standart string ko'rsatamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub trait Summary {
    fn summarize(&self) -> String {
        String::from("(Read more...)")
    }
}
```

*10-14-listing: `summarize` metodining standart implementatsiyasi bor `Summary` traitini aniqlash*

`NewsArticle` instancelarining qisqa mazmunini olishda standart implementatsiyadan foydalanish uchun `impl Summary for NewsArticle {}` bilan bo'sh `impl` blokini ko'rsatamiz.

Endi `summarize` metodini `NewsArticle` da bevosita aniqlamayotgan bo'lsak ham, standart implementatsiyani berdik va `NewsArticle` `Summary` traitini implement qilishini ko'rsatdik. Natijada `NewsArticle` instanceida `summarize` metodini hali ham chaqira olamiz, mana bunday:

```rust,ignore
    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from(
            "The Pittsburgh Penguins once again are the best \
             hockey team in the NHL.",
        ),
    };

    println!("New article available! {}", article.summarize());
```

Bu kod `New article available! (Read more...)` ni chiqaradi.

Standart implementatsiyani yaratish 10-13-listingdagi `SocialPost` uchun `Summary` implementatsiyasida biror narsani o'zgartirishni talab qilmaydi. Buning sababi, standart implementatsiyani qayta yozish sintaksisi standart implementatsiyasi yo'q trait metodini implement qilish sintaksisi bilan bir xil.

Standart implementatsiyalar shu traitdagi boshqa metodlarni chaqirishi mumkin, hatto o'sha metodlarning standart implementatsiyasi bo'lmasa ham. Shu tariqa trait ko'p foydali funksionallik berib, implement qiluvchilardan uning faqat kichik qismini ko'rsatishni talab qilishi mumkin. Masalan, `Summary` traitini implementatsiyasi talab qilinadigan `summarize_author` metodi bilan aniqlab, keyin `summarize_author` metodini chaqiradigan standart implementatsiyali `summarize` metodini aniqlashimiz mumkin:

```rust,ignore
pub trait Summary {
    fn summarize_author(&self) -> String;

    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}
```

`Summary` ning bu versiyasidan foydalanish uchun traitni tur uchun implement qilganda faqat `summarize_author` ni aniqlashimiz kerak:

```rust,ignore
impl Summary for SocialPost {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}
```

`summarize_author` ni aniqlaganimizdan keyin `SocialPost` structining instancelarida `summarize` ni chaqira olamiz va `summarize` ning standart implementatsiyasi biz bergan `summarize_author` ta'rifini chaqiradi. `summarize_author` ni implement qilganimiz uchun `Summary` traiti boshqa kod yozishni talab qilmasdan bizga `summarize` metodining xatti-harakatini berdi. U quyidagicha ko'rinadi:

```rust,ignore
    let post = SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from(
            "of course, as you probably already know, people",
        ),
        reply: false,
        repost: false,
    };

    println!("1 new post: {}", post.summarize());
```

Bu kod `1 new post: (Read more from @horse_ebooks...)` ni chiqaradi.

E'tibor bering, xuddi shu metodning qayta yozilgan implementatsiyasidan standart implementatsiyani chaqirib bo'lmaydi.

<a id="traits-as-parameters"></a>

## Traitlardan parametr sifatida foydalanish

Traitlarni qanday aniqlash va implement qilishni bilganingizdan keyin, ko'plab har xil turlarni qabul qiladigan funksiyalarni aniqlash uchun traitlardan qanday foydalanishni o'rganishimiz mumkin. 10-13-listingda `NewsArticle` va `SocialPost` turlari uchun implement qilgan `Summary` traitimizdan foydalanib, `Summary` traitini implement qiladigan biror turdagi `item` parametrida `summarize` metodini chaqiradigan `notify` funksiyasini aniqlaymiz. Buning uchun `impl Trait` sintaksisidan foydalanamiz, mana bunday:

```rust,ignore
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}
```

`item` parametri uchun aniq tur o'rniga `impl` kalit so'zini va trait nomini ko'rsatamiz. Bu parametr ko'rsatilgan traitni implement qiladigan istalgan turni qabul qiladi. `notify` tanasida `item` da `Summary` traitidan kelgan istalgan metodni, masalan, `summarize` ni chaqira olamiz. `notify` ni chaqirib, unga `NewsArticle` yoki `SocialPost` ning istalgan instanceini berishimiz mumkin. Funksiyani `String` yoki `i32` kabi boshqa tur bilan chaqiradigan kod kompilyatsiya bo'lmaydi, chunki bu turlar `Summary` ni implement qilmaydi.

### Trait bound sintaksisi

`impl Trait` sintaksisi oddiy holatlar uchun ishlaydi, lekin aslida u *trait bound* deb ataladigan uzunroq shaklning sintaktik qulayligi. U quyidagicha ko'rinadi:

```rust,ignore
pub fn notify<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}
```

Bu uzunroq shakl oldingi bo'limdagi misol bilan teng kuchli, lekin ko'proq yozishni talab qiladi. Trait boundlarni generic tur parametri e'loni bilan birga, ikki nuqtadan keyin, burchak qavslar ichiga joylaymiz.

`impl Trait` sintaksisi qulay va oddiy holatlarda kodni ixchamroq qiladi, to'liqroq trait bound sintaksisi esa boshqa holatlarda ko'proq murakkablikni ifodalay oladi. Masalan, `Summary` ni implement qiladigan ikkita parametrimiz bo'lishi mumkin. Buni `impl Trait` sintaksisi bilan quyidagicha qilamiz:

```rust,ignore
pub fn notify(item1: &impl Summary, item2: &impl Summary) {
```

Bu funksiya `item1` va `item2` ning turlari har xil bo'lishiga ruxsat berishini xohlasak, `impl Trait` ishlatish mos keladi (ikkala tur ham `Summary` ni implement qilsa bo'ldi). Biroq ikkala parametrni bir xil turda bo'lishga majburlamoqchi bo'lsak, trait bounddan foydalanishimiz shart, mana bunday:

```rust,ignore
pub fn notify<T: Summary>(item1: &T, item2: &T) {
```

`item1` va `item2` parametrlarining turi sifatida ko'rsatilgan `T` generic turi funksiyani shunday cheklaydiki, `item1` va `item2` uchun argument sifatida berilgan qiymatlarning aniq turi bir xil bo'lishi shart.

### `+` sintaksisi bilan bir nechta trait bound

Birdan ortiq trait bound ham ko'rsatishimiz mumkin. `notify` `item` da `summarize` bilan birga ekranga chiqarish formatlashidan ham foydalanishini xohladik deylik: `notify` ta'rifida `item` `Display` ni ham, `Summary` ni ham implement qilishi shartligini ko'rsatamiz. Buni `+` sintaksisi yordamida qilish mumkin:

```rust,ignore
pub fn notify(item: &(impl Summary + Display)) {
```

`+` sintaksisi generic turlardagi trait boundlar bilan ham ishlaydi:

```rust,ignore
pub fn notify<T: Summary + Display>(item: &T) {
```

Ikkita trait bound ko'rsatilgani bilan, `notify` tanasi `summarize` ni chaqira oladi va `item` ni formatlash uchun `{}` dan foydalana oladi.

### `where` bilan tushunarliroq trait boundlar

Juda ko'p trait bound ishlatishning kamchiliklari bor. Har bir genericning o'z trait boundlari bor, shuning uchun bir nechta generic tur parametri bor funksiyalarda funksiya nomi bilan parametrlar ro'yxati orasida ko'p trait bound ma'lumoti bo'lishi va funksiya signaturasini o'qish qiyinlashishi mumkin. Shu sababli Rustda trait boundlarni funksiya signaturasidan keyin `where` bandi ichida ko'rsatadigan muqobil sintaksis bor. Shunday qilib, buni yozish o'rniga:

```rust,ignore
fn some_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {
```

`where` bandidan foydalanishimiz mumkin, mana bunday:

```rust,ignore
fn some_function<T, U>(t: &T, u: &U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
```

Bu funksiyaning signaturasi tartibliroq: funksiya nomi, parametrlar ro'yxati va qaytarish turi, ko'p trait boundlari yo'q funksiyadagi kabi, bir-biriga yaqin turibdi.

## Trait implement qilgan turlarni qaytarish

Traitni implement qiladigan biror turdagi qiymatni qaytarish uchun `impl Trait` sintaksisini qaytarish o'rnida ham ishlatishimiz mumkin, bu yerda ko'rsatilganidek:

```rust,ignore
fn returns_summarizable() -> impl Summary {
    SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from(
            "of course, as you probably already know, people",
        ),
        reply: false,
        repost: false,
    }
}
```

Qaytarish turi uchun `impl Summary` ishlatib, `returns_summarizable` funksiyasi `Summary` traitini implement qiladigan biror turni qaytarishini aniq turni aytmasdan ko'rsatamiz. Bu holda `returns_summarizable` `SocialPost` qaytaradi, lekin bu funksiyani chaqiradigan kod buni bilishi shart emas.

Qaytarish turini faqat u implement qiladigan trait bilan ko'rsatish imkoniyati 13-bobda ko'rib chiqadigan closurelar va iteratorlarda ayniqsa foydali. Closurelar va iteratorlar faqat kompilyator biladigan yoki yozish juda uzun bo'lgan turlarni yaratadi. `impl Trait` sintaksisi funksiya `Iterator` traitini implement qiladigan biror turni qaytarishini juda uzun turni yozib o'tirmasdan ixcham ko'rsatish imkonini beradi.

Biroq `impl Trait` dan faqat bitta turni qaytarayotgan bo'lsangiz foydalanish mumkin. Masalan, qaytarish turi `impl Summary` deb ko'rsatilgan va `NewsArticle` yoki `SocialPost` qaytaradigan mana bu kod ishlamaydi:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn returns_summarizable(switch: bool) -> impl Summary {
    if switch {
        NewsArticle {
            headline: String::from(
                "Penguins win the Stanley Cup Championship!",
            ),
            location: String::from("Pittsburgh, PA, USA"),
            author: String::from("Iceburgh"),
            content: String::from(
                "The Pittsburgh Penguins once again are the best \
                 hockey team in the NHL.",
            ),
        }
    } else {
        SocialPost {
            username: String::from("horse_ebooks"),
            content: String::from(
                "of course, as you probably already know, people",
            ),
            reply: false,
            repost: false,
        }
    }
}
```

`impl Trait` sintaksisi kompilyatorda qanday implement qilingani bilan bog'liq cheklovlar tufayli `NewsArticle` yoki `SocialPost` qaytarishga ruxsat yo'q. Bunday xatti-harakatli funksiyani qanday yozishni 18-bobning [“Umumiy xatti-harakatni trait objectlar bilan abstraksiyalash”][trait-objects] bo'limida ko'rib chiqamiz.

## Trait boundlar bilan metodlarni shartli implement qilish

Generic tur parametrlaridan foydalanadigan `impl` blokida trait bound ishlatib, metodlarni ko'rsatilgan traitlarni implement qiladigan turlar uchun shartli implement qilishimiz mumkin. Masalan, 10-15-listingdagi `Pair<T>` turi `Pair<T>` ning yangi instanceini qaytaradigan `new` funksiyasini har doim implement qiladi (5-bobning [“Metod sintaksisi”][methods] bo'limidan eslang, `Self` `impl` bloki turining taxallusi, bu holda u `Pair<T>`). Lekin keyingi `impl` blokida `Pair<T>` `cmp_display` metodini faqat uning ichki `T` turi solishtirish imkonini beradigan `PartialOrd` traitini *va* chiqarish imkonini beradigan `Display` traitini implement qilsagina implement qiladi.

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::fmt::Display;

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}
```

*10-15-listing: Trait boundlarga qarab generic turda metodlarni shartli implement qilish*

Boshqa traitni implement qiladigan istalgan tur uchun ham traitni shartli implement qilishimiz mumkin. Trait boundlarni qanoatlantiradigan istalgan tur uchun trait implementatsiyalari *blanket implementatsiyalar* (blanket implementations) deb ataladi va Rust standart kutubxonasida keng ishlatiladi. Masalan, standart kutubxona `ToString` traitini `Display` traitini implement qiladigan istalgan tur uchun implement qiladi. Standart kutubxonadagi `impl` bloki mana bu kodga o'xshaydi:

```rust,ignore
impl<T: Display> ToString for T {
    // --snip--
}
```

Standart kutubxonada bu blanket implementatsiya bo'lgani uchun `ToString` traiti aniqlagan `to_string` metodini `Display` traitini implement qiladigan istalgan turda chaqira olamiz. Masalan, butun sonlarni mos `String` qiymatlariga quyidagicha aylantirishimiz mumkin, chunki butun sonlar `Display` ni implement qiladi:

```rust
let s = 3.to_string();
```

Blanket implementatsiyalar trait hujjatlarining “Implementors” bo'limida ko'rsatiladi.

Traitlar va trait boundlar takrorlanishni kamaytirish uchun generic tur parametrlaridan foydalanadigan kod yozish imkonini beradi, lekin shu bilan birga kompilyatorga generic turda ma'lum xatti-harakat bo'lishini xohlashimizni ham bildiradi. Keyin kompilyator trait bound ma'lumotidan foydalanib, kodimizda ishlatilgan hamma aniq turlar to'g'ri xatti-harakatni ta'minlashini tekshira oladi. Dinamik tipli tillarda metod aniqlanmagan turda metodni chaqirsak, ishlash vaqtida xato olardik. Lekin Rust bu xatolarni kompilyatsiya vaqtiga ko'chiradi, shuning uchun kodimiz hali ishga tushmasdan oldin muammolarni tuzatishga majbur bo'lamiz. Bundan tashqari, xatti-harakatni ishlash vaqtida tekshiradigan kod yozishimiz shart emas, chunki uni kompilyatsiya vaqtida allaqachon tekshirganmiz. Bu genericlarning moslashuvchanligidan voz kechmasdan tezlikni oshiradi.

[trait-objects]: ch18-02-trait-objects.md#using-trait-objects-to-abstract-over-shared-behavior
[methods]: ch05-03-method-syntax.md#method-syntax

---

[← 10.1. Generic ma'lumot turlari](ch10-01-syntax.md) | [Mundarija](README.md) | [10.3. Referencelarni lifetimelar bilan tekshirish →](ch10-03-lifetime-syntax.md)
