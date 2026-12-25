# 18.3. Obyektga yo'naltirilgan dizayn patternini yozish

*State pattern* (holat patterni) obyektga yo'naltirilgan dizayn patterni. Uning mohiyati shundaki, qiymat ichkarida ega bo'lishi mumkin bo'lgan holatlar to'plamini aniqlaymiz. Holatlar *holat obyektlari* (state objects) to'plami bilan ifodalanadi va qiymatning xatti-harakati uning holatiga qarab o'zgaradi. Blog posti structi misolini ko'rib chiqamiz: unda o'z holatini saqlaydigan maydon bo'ladi, bu holat “draft” (qoralama), “review” (tekshiruv) yoki “published” (e'lon qilingan) to'plamidagi holat obyekti bo'ladi.

Holat obyektlari umumiy funksionallikka ega: Rustda, albatta, obyektlar va vorislik o'rniga structlar va traitlardan foydalanamiz. Har bir holat obyekti o'z xatti-harakatiga va qachon boshqa holatga o'tishi kerakligini boshqarishga mas'ul. Holat obyektini saqlaydigan qiymat holatlarning har xil xatti-harakati haqida ham, holatlar orasida qachon o'tish haqida ham hech narsa bilmaydi.

State patterndan foydalanishning afzalligi shundaki, dasturning biznes talablari o'zgarganda holatni saqlaydigan qiymatning kodini yoki shu qiymatdan foydalanadigan kodni o'zgartirishimiz kerak bo'lmaydi. Faqat holat obyektlaridan birining ichidagi kodni yangilab, uning qoidalarini o'zgartirishimiz yoki, ehtimol, yana holat obyektlari qo'shishimiz kerak bo'ladi.

Avval state patternni an'anaviyroq obyektga yo'naltirilgan usulda implement qilamiz. Keyin Rust uchun biroz tabiiyroq bo'lgan yondashuvdan foydalanamiz. State pattern yordamida blog posti ish jarayonini bosqichma-bosqich implement qilishga kirishamiz.

Yakuniy funksionallik mana bunday bo'ladi:

1. Blog posti bo'sh qoralama sifatida boshlanadi.
1. Qoralama tayyor bo'lgach, postni tekshirish so'raladi.
1. Post tasdiqlangach, u e'lon qilinadi.
1. Faqat e'lon qilingan blog postlari chiqarish uchun matn qaytaradi, shunda tasdiqlanmagan postlar tasodifan e'lon qilinib qolmaydi.

Postni boshqacha o'zgartirishga har qanday urinish hech qanday ta'sir qilmasligi kerak. Masalan, tekshiruv so'ramasdan oldin qoralama blog postini tasdiqlashga harakat qilsak, post e'lon qilinmagan qoralama bo'lib qolishi kerak.

## An'anaviy obyektga yo'naltirilgan uslubda yozib ko'rish

Bir xil muammoni hal qilish uchun kodni tuzishning cheksiz usullari bor va ularning har birining yutuq va kamchiliklari har xil. Bu bo'limdagi implementatsiya ko'proq an'anaviy obyektga yo'naltirilgan uslubda, uni Rustda yozish mumkin, lekin u Rustning ba'zi kuchli tomonlaridan foydalanmaydi. Keyinroq boshqa yechimni ko'rsatamiz: u ham obyektga yo'naltirilgan dizayn patternidan foydalanadi, lekin tuzilishi obyektga yo'naltirilgan dasturlashda tajribasi bor dasturchilarga kamroq tanish ko'rinishi mumkin. Rust kodini boshqa tillardagi koddan boshqacha loyihalashning yutuq va kamchiliklarini his qilish uchun ikkala yechimni taqqoslaymiz.

18-11-listingda bu ish jarayoni kod ko'rinishida ko'rsatilgan: bu `blog` nomli kutubxona crateida implement qiladigan APImizdan foydalanish misoli. Bu hali kompilyatsiya bo'lmaydi, chunki `blog` crateini hali implement qilmaganmiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use blog::Post;

fn main() {
    let mut post = Post::new();

    post.add_text("I ate a salad for lunch today");
    assert_eq!("", post.content());

    post.request_review();
    assert_eq!("", post.content());

    post.approve();
    assert_eq!("I ate a salad for lunch today", post.content());
}
```

*18-11-listing: `blog` crateimizda bo'lishini xohlagan xatti-harakatni ko'rsatadigan kod*

Foydalanuvchiga `Post::new` bilan yangi qoralama blog posti yaratish imkonini bermoqchimiz. Blog postiga matn qo'shishga ham ruxsat bermoqchimiz. Post matnini darhol, tasdiqlashdan oldin olishga harakat qilsak, hech qanday matn olmasligimiz kerak, chunki post hali qoralama. Ko'rsatish maqsadida kodga `assert_eq!` qo'shdik. Buning uchun qoralama blog posti `content` metodidan bo'sh string qaytarishini tasdiqlaydigan unit test juda mos bo'lardi, lekin bu misol uchun testlar yozmaymiz.

Keyin postni tekshirishni so'rash imkonini bermoqchimiz va tekshiruvni kutayotganda `content` bo'sh string qaytarishini xohlaymiz. Post tasdiqlanganda u e'lon qilinishi kerak, ya'ni `content` chaqirilganda postning matni qaytariladi.

E'tibor bering, cratedan foydalanayotgan yagona turimiz `Post`. Bu tur state patterndan foydalanadi va post bo'lishi mumkin bo'lgan har xil holatlarni, ya'ni qoralama, tekshiruv yoki e'lon qilinganni ifodalaydigan uchta holat obyektidan birini saqlaydi. Bir holatdan boshqasiga o'tish `Post` turining ichida boshqariladi. Holatlar kutubxonamiz foydalanuvchilari `Post` instanceida chaqirgan metodlarga javoban o'zgaradi, lekin ular holat o'zgarishlarini to'g'ridan-to'g'ri boshqarishi shart emas. Bundan tashqari, foydalanuvchilar holatlar bilan xato qila olmaydi, masalan, postni tekshirilmasdan oldin e'lon qilib yubora olmaydi.

### `Post` ni aniqlash va yangi instance yaratish

Kutubxona implementatsiyasini boshlaymiz! Bizga matnni saqlaydigan public `Post` structi kerakligini bilamiz, shuning uchun 18-12-listingda ko'rsatilganidek, structning ta'rifi va `Post` instanceini yaratadigan bog'langan public `new` funksiyasidan boshlaymiz. `Post` ning hamma holat obyektlarida bo'lishi shart bo'lgan xatti-harakatni belgilaydigan private `State` traitini ham yaratamiz.

Keyin `Post` holat obyektini saqlash uchun `state` nomli private maydonda `Option<T>` ichida `Box<dyn State>` trait objectini saqlaydi. `Option<T>` nega kerakligini birozdan keyin ko'rasiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct Post {
    state: Option<Box<dyn State>>,
    content: String,
}

impl Post {
    pub fn new() -> Post {
        Post {
            state: Some(Box::new(Draft {})),
            content: String::new(),
        }
    }
}

trait State {}

struct Draft {}

impl State for Draft {}
```

*18-12-listing: `Post` structi va yangi `Post` instanceini yaratadigan `new` funksiyasining ta'rifi, `State` traiti va `Draft` structi*

`State` traiti postning har xil holatlariga umumiy bo'lgan xatti-harakatni belgilaydi. Holat obyektlari `Draft`, `PendingReview` va `Published`, ularning hammasi `State` traitini implement qiladi. Hozircha traitda hech qanday metod yo'q va faqat `Draft` holatini aniqlashdan boshlaymiz, chunki post shu holatdan boshlanishini xohlaymiz.

Yangi `Post` yaratganimizda uning `state` maydoniga ichida `Box` bor `Some` qiymatini beramiz. Bu `Box` esa `Draft` structining yangi instanceini ko'rsatadi. Bu har safar yangi `Post` instanceini yaratganimizda u qoralama sifatida boshlanishini ta'minlaydi. `Post` ning `state` maydoni private bo'lgani uchun, `Post` ni boshqa holatda yaratishning hech qanday yo'li yo'q! `Post::new` funksiyasida `content` maydoniga yangi, bo'sh `String` beramiz.

### Post matnini saqlash

18-11-listingda `add_text` nomli metodni chaqirib, unga `&str` bera olishni xohlashimizni ko'rdik, bu string keyin blog postining matniga qo'shiladi. `content` maydonini `pub` qilib ochib qo'yish o'rniga buni metod sifatida implement qilamiz, shunda keyinroq `content` maydonidagi ma'lumot qanday o'qilishini boshqaradigan metodni implement qila olamiz. `add_text` metodi ancha sodda, shuning uchun 18-13-listingdagi implementatsiyani `impl Post` blokiga qo'shamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
impl Post {
    // --snip--
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }
}
```

*18-13-listing: Postning `content` maydoniga matn qo'shish uchun `add_text` metodini implement qilish*

`add_text` metodi `self` ga o'zgaruvchan reference oladi, chunki biz `add_text` ni chaqirayotgan `Post` instanceini o'zgartiryapmiz. Keyin `content` dagi `String` da `push_str` ni chaqiramiz va saqlangan `content` ga qo'shish uchun `text` argumentini beramiz. Bu xatti-harakat post qaysi holatda ekaniga bog'liq emas, shuning uchun u state patternning qismi emas. `add_text` metodi `state` maydoni bilan umuman ishlamaydi, lekin u biz qo'llab-quvvatlamoqchi bo'lgan xatti-harakatning qismi.

### Qoralama post matni bo'sh bo'lishini ta'minlash

`add_text` ni chaqirib, postimizga matn qo'shganimizdan keyin ham, `content` metodi bo'sh string slice qaytarishini xohlaymiz, chunki 18-11-listingdagi birinchi `assert_eq!` ko'rsatganidek, post hali qoralama holatida. Hozircha `content` metodini shu talabni bajaradigan eng sodda usulda implement qilamiz: u har doim bo'sh string slice qaytaradi. Postni e'lon qilish uchun uning holatini o'zgartirish imkonini implement qilgach, buni o'zgartiramiz. Hozircha postlar faqat qoralama holatida bo'la oladi, shuning uchun post matni har doim bo'sh bo'lishi kerak. 18-14-listingda bu vaqtinchalik implementatsiya ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
impl Post {
    // --snip--
    pub fn content(&self) -> &str {
        ""
    }
}
```

*18-14-listing: `Post` dagi `content` metodi uchun har doim bo'sh string slice qaytaradigan vaqtinchalik implementatsiya qo'shish*

Shu `content` metodi qo'shilgach, 18-11-listingdagi birinchi `assert_eq!` gacha hamma narsa mo'ljallanganidek ishlaydi.

### Tekshiruv so'rash post holatini o'zgartiradi

Keyin postni tekshirishni so'rash funksionalligini qo'shishimiz kerak, u postning holatini `Draft` dan `PendingReview` ga o'zgartirishi kerak. 18-15-listingda bu kod ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
impl Post {
    // --snip--
    pub fn request_review(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review())
        }
    }
}

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
}

struct Draft {}

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        Box::new(PendingReview {})
    }
}

struct PendingReview {}

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }
}
```

*18-15-listing: `Post` da va `State` traitida `request_review` metodlarini implement qilish*

`Post` ga `self` ga o'zgaruvchan reference oladigan `request_review` nomli public metod beramiz. Keyin `Post` ning joriy holatida ichki `request_review` metodini chaqiramiz va bu ikkinchi `request_review` metodi joriy holatni iste'mol qilib, yangi holat qaytaradi.

`request_review` metodini `State` traitiga qo'shamiz; endi traitni implement qiladigan hamma turlar `request_review` metodini implement qilishi kerak bo'ladi. E'tibor bering, metodning birinchi parametri `self`, `&self` yoki `&mut self` emas, `self: Box<Self>`. Bu sintaksis metodni faqat shu turni saqlaydigan `Box` da chaqirish mumkinligini bildiradi. Bu sintaksis `Box<Self>` ning ownershipini oladi va eski holatni yaroqsiz qiladi, shunda `Post` ning holat qiymati yangi holatga aylana oladi.

Eski holatni iste'mol qilish uchun `request_review` metodi holat qiymatining ownershipini olishi kerak. `Post` ning `state` maydonidagi `Option` aynan shu yerda kerak bo'ladi: `state` maydonidan `Some` qiymatini olib, uning o'rnida `None` qoldirish uchun `take` metodini chaqiramiz, chunki Rust structlarda to'ldirilmagan maydonlar bo'lishiga yo'l qo'ymaydi. Shunda `state` qiymatini `Post` dan borrow qilish o'rniga ko'chirib ola olamiz. Keyin postning `state` qiymatiga shu amalning natijasini beramiz.

`state` qiymatining ownershipini olish uchun uni `self.state = self.state.request_review();` kabi kod bilan to'g'ridan-to'g'ri o'zgartirish o'rniga, `state` ga vaqtincha `None` berishimiz kerak. Bu eski `state` qiymatini yangi holatga aylantirganimizdan keyin `Post` undan foydalana olmasligini ta'minlaydi.

`Draft` dagi `request_review` metodi yangi `PendingReview` structining Boxga joylangan yangi instanceini qaytaradi, bu struct post tekshiruvni kutayotgan holatni ifodalaydi. `PendingReview` structi ham `request_review` metodini implement qiladi, lekin hech narsani o'zgartirmaydi. Aksincha, u o'zini qaytaradi, chunki allaqachon `PendingReview` holatidagi postni tekshirishni so'raganimizda, u `PendingReview` holatida qolishi kerak.

Endi state patternning afzalliklarini ko'ra boshlaymiz: `Post` dagi `request_review` metodi uning `state` qiymati qanday bo'lishidan qat'i nazar bir xil. Har bir holat o'z qoidalariga o'zi mas'ul.

`Post` dagi `content` metodini borligicha, bo'sh string slice qaytaradigan holda qoldiramiz. Endi bizda `Draft` holatidagi `Post` dan tashqari `PendingReview` holatidagisi ham bo'lishi mumkin, lekin `PendingReview` holatida ham o'sha xatti-harakatni xohlaymiz. 18-11-listing endi ikkinchi `assert_eq!` chaqiruvigacha ishlaydi!

### `content` ning xatti-harakatini o'zgartirish uchun `approve` qo'shish

`approve` metodi `request_review` metodiga o'xshash bo'ladi: 18-16-listingda ko'rsatilganidek, u `state` ga holat tasdiqlangandan keyin bo'lishi kerak bo'lgan qiymatni beradi, bu qiymatni esa joriy holatning o'zi belgilaydi.

**Fayl nomi: src/lib.rs**

```rust,ignore
impl Post {
    // --snip--
    pub fn approve(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.approve())
        }
    }
}

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
}

struct Draft {}

impl State for Draft {
    // --snip--
    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }
}

struct PendingReview {}

impl State for PendingReview {
    // --snip--
    fn approve(self: Box<Self>) -> Box<dyn State> {
        Box::new(Published {})
    }
}

struct Published {}

impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }

    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }
}
```

*18-16-listing: `Post` da va `State` traitida `approve` metodini implement qilish*

`State` traitiga `approve` metodini qo'shamiz va `State` ni implement qiladigan yangi struct, ya'ni `Published` holatini qo'shamiz.

`PendingReview` dagi `request_review` kabi, `Draft` da `approve` metodini chaqirsak, u hech qanday ta'sir qilmaydi, chunki `approve` metodi `self` ni qaytaradi. `PendingReview` da `approve` ni chaqirganimizda u `Published` structining Boxga joylangan yangi instanceini qaytaradi. `Published` structi `State` traitini implement qiladi va ham `request_review`, ham `approve` metodida o'zini qaytaradi, chunki bu hollarda post `Published` holatida qolishi kerak.

Endi `Post` dagi `content` metodini yangilashimiz kerak. `content` dan qaytariladigan qiymat `Post` ning joriy holatiga bog'liq bo'lishini xohlaymiz, shuning uchun 18-17-listingda ko'rsatilganidek, `Post` ishni `state` da aniqlangan `content` metodiga topshiradi.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
impl Post {
    // --snip--
    pub fn content(&self) -> &str {
        self.state.as_ref().unwrap().content(self)
    }
    // --snip--
}
```

*18-17-listing: `Post` dagi `content` metodini ishni `State` dagi `content` metodiga topshiradigan qilib yangilash*

Maqsad bu qoidalarning hammasini `State` ni implement qiladigan structlar ichida saqlash bo'lgani uchun, `state` dagi qiymatda `content` metodini chaqiramiz va argument sifatida post instanceini (ya'ni `self` ni) beramiz. Keyin `state` qiymatida `content` metodini chaqirib olingan qiymatni qaytaramiz.

`Option` da `as_ref` metodini chaqiramiz, chunki bizga `Option` ichidagi qiymatning ownershipi emas, unga reference kerak. `state` ning turi `Option<Box<dyn State>>` bo'lgani uchun, `as_ref` ni chaqirganimizda `Option<&Box<dyn State>>` qaytariladi. `as_ref` ni chaqirmasak, xato olardik, chunki `state` ni funksiya parametridagi borrow qilingan `&self` dan ko'chirib ola olmaymiz.

Keyin `unwrap` metodini chaqiramiz, u hech qachon panic qilmasligini bilamiz, chunki `Post` dagi metodlar ishini tugatganda `state` da har doim `Some` qiymati bo'lishini ta'minlaydi. Bu 9-bobning [“Siz kompilyatordan ko'proq bilganingizda”][more-info-than-rustc] bo'limida gaplashgan hollarimizdan biri: kompilyator buni tushuna olmasa ham, biz `None` qiymati hech qachon bo'lmasligini bilamiz.

Bu yerda `&Box<dyn State>` da `content` ni chaqirsak, `&` va `Box` ga deref coercion qo'llanadi, shunda `content` metodi oxir-oqibat `State` traitini implement qiladigan turda chaqiriladi. Demak, `State` traiti ta'rifiga `content` ni qo'shishimiz kerak va qaysi holatda qanday matn qaytarish mantig'ini aynan shu yerga yozamiz, bu 18-18-listingda ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
trait State {
    // --snip--
    fn content<'a>(&self, post: &'a Post) -> &'a str {
        ""
    }
}

// --snip--
struct Published {}

impl State for Published {
    // --snip--
    fn content<'a>(&self, post: &'a Post) -> &'a str {
        &post.content
    }
}
```

*18-18-listing: `State` traitiga `content` metodini qo'shish*

`content` metodi uchun bo'sh string slice qaytaradigan standart implementatsiya qo'shamiz. Demak, `Draft` va `PendingReview` structlarida `content` ni implement qilishimiz shart emas. `Published` structi `content` metodini qayta yozadi va `post.content` dagi qiymatni qaytaradi. Bu qulay bo'lsa ham, `State` dagi `content` metodi `Post` ning matnini belgilashi `State` va `Post` mas'uliyatlari orasidagi chegarani xiralashtiradi.

E'tibor bering, 10-bobda muhokama qilganimizdek, bu metodga lifetime annotatsiyalari kerak. Argument sifatida `post` ga reference olib, shu `post` ning bir qismiga reference qaytaryapmiz, shuning uchun qaytarilgan referencening lifetimei `post` argumentining lifetimei bilan bog'liq.

Bo'ldi, endi 18-11-listingning hammasi ishlaydi! State patternni blog posti ish jarayonining qoidalari bilan implement qildik. Qoidalarga oid mantiq butun `Post` bo'ylab sochilib yotmasdan, holat obyektlarida joylashgan.

> ## Nega enum emas?
>
> Nega postning mumkin bo'lgan har xil holatlari variant bo'lgan enumdan foydalanmaganimizni o'ylagan bo'lishingiz mumkin. Albatta, bunday yechim ham bo'lishi mumkin; uni sinab ko'ring va yakuniy natijalarni taqqoslab, qaysi biri sizga ko'proq yoqishini aniqlang! Enumdan foydalanishning bitta kamchiligi shundaki, enum qiymatini tekshiradigan har bir joyda mumkin bo'lgan har bir variantni qayta ishlash uchun `match` ifodasi yoki shunga o'xshash narsa kerak bo'ladi. Bu trait objectli yechimga qaraganda ko'proq takrorlanishga olib kelishi mumkin.

### State patternini baholash

Rustda postning har bir holatdagi har xil xatti-harakatini inkapsulyatsiya qilish uchun obyektga yo'naltirilgan state patternni implement qilish mumkinligini ko'rsatdik. `Post` dagi metodlar bu har xil xatti-harakatlar haqida hech narsa bilmaydi. Kodni shunday tashkil qilganimiz uchun, e'lon qilingan post o'zini qanday tutishi mumkinligini bilish uchun faqat bitta joyga, `Published` structidagi `State` traiti implementatsiyasiga qarashimiz kerak.

State patterndan foydalanmaydigan muqobil implementatsiya yaratganimizda, buning o'rniga `Post` dagi metodlarda yoki hatto postning holatini tekshirib, shu joylarda xatti-harakatni o'zgartiradigan `main` kodida `match` ifodalaridan foydalanishimiz mumkin edi. Unda post e'lon qilingan holatda bo'lishining hamma oqibatlarini tushunish uchun bir nechta joyga qarashimiz kerak bo'lardi.

State pattern bilan `Post` metodlariga va `Post` dan foydalanadigan joylarimizga `match` ifodalari kerak emas va yangi holat qo'shish uchun faqat yangi struct qo'shib, trait metodlarini bitta joyda, shu bitta structda implement qilishimiz kerak bo'ladi.

State patterndan foydalanadigan implementatsiyaga yangi funksionallik qo'shish oson. Bunday kodni saqlab borish qanchalik soddaligini ko'rish uchun mana bu takliflarning bir nechtasini sinab ko'ring:

- Post holatini `PendingReview` dan yana `Draft` ga o'zgartiradigan `reject` metodini qo'shing.
- Holatni `Published` ga o'zgartirishdan oldin `approve` ni ikki marta chaqirishni talab qiling.
- Foydalanuvchilarga matnni faqat post `Draft` holatida bo'lganda qo'shishga ruxsat bering. Maslahat: matnda nima o'zgarishi mumkinligiga holat obyekti mas'ul bo'lsin, lekin `Post` ni o'zgartirishga u mas'ul bo'lmasin.

State patternning bitta kamchiligi shundaki, holatlar orasidagi o'tishlarni holatlarning o'zi implement qilgani uchun, ba'zi holatlar bir-biriga bog'lanib qoladi. `PendingReview` va `Published` orasiga `Scheduled` kabi yana bir holat qo'shsak, `PendingReview` dagi kodni `Scheduled` ga o'tadigan qilib o'zgartirishimiz kerak bo'lardi. Yangi holat qo'shilganda `PendingReview` ni o'zgartirish kerak bo'lmasa, ish kamayardi, lekin buning uchun boshqa dizayn patterniga o'tish kerak.

Yana bir kamchiligi shundaki, ba'zi mantiqni takrorladik. Takrorlanishning bir qismini yo'qotish uchun `State` traitidagi `request_review` va `approve` metodlari uchun `self` ni qaytaradigan standart implementatsiyalar yozib ko'rishimiz mumkin. Biroq bu ishlamaydi: `State` dan trait object sifatida foydalanganda trait aniq `self` nima bo'lishini bilmaydi, shuning uchun qaytarish turi kompilyatsiya vaqtida noma'lum. (Bu avvalroq aytib o'tilgan dyn compatibility qoidalaridan biri.)

Boshqa takrorlanishlarga `Post` dagi `request_review` va `approve` metodlarining o'xshash implementatsiyalari kiradi. Ikkala metod ham `Post` ning `state` maydoni bilan `Option::take` dan foydalanadi va `state` da `Some` bo'lsa, ishni o'ralgan qiymatning shu nomli metodiga topshiradi va natijani `state` maydonining yangi qiymati qilib qo'yadi. `Post` da shu patternga amal qiladigan metodlar ko'p bo'lganida, takrorlanishni yo'qotish uchun makro aniqlashni o'ylab ko'rishimiz mumkin edi (20-bobning [“Makrolar”][macros] bo'limiga qarang).

State patternni aynan obyektga yo'naltirilgan tillar uchun belgilanganidek implement qilsak, Rustning kuchli tomonlaridan imkon boricha to'liq foydalanmayotgan bo'lamiz. `blog` crateiga kiritishimiz mumkin bo'lgan ba'zi o'zgarishlarni ko'ramiz: ular yaroqsiz holatlar va o'tishlarni kompilyatsiya vaqtidagi xatolarga aylantiradi.

<a id="encoding-states-and-behavior-as-types"></a>

## Holat va xatti-harakatni turlar bilan ifodalash

Boshqacha yutuq va kamchiliklarga ega bo'lish uchun state patternni qanday qayta o'ylab chiqishni ko'rsatamiz. Holatlar va o'tishlarni tashqi kod ular haqida hech narsa bilmaydigan qilib to'liq inkapsulyatsiya qilish o'rniga, holatlarni har xil turlar bilan ifodalaymiz. Natijada faqat e'lon qilingan postlarga ruxsat berilgan joylarda qoralama postlardan foydalanishga harakat qilinsa, Rustning turlarni tekshirish tizimi kompilyator xatosi berib, bunga yo'l qo'ymaydi.

18-11-listingdagi `main` ning birinchi qismini ko'rib chiqamiz:

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let mut post = Post::new();

    post.add_text("I ate a salad for lunch today");
    assert_eq!("", post.content());
}
```

`Post::new` yordamida qoralama holatidagi yangi postlarni yaratish va postga matn qo'shish imkoniyatini saqlab qolamiz. Lekin qoralama postda bo'sh string qaytaradigan `content` metodi bo'lishi o'rniga, qoralama postlarda `content` metodi umuman bo'lmaydigan qilamiz. Shunda qoralama postning matnini olishga harakat qilsak, metod mavjud emasligini aytadigan kompilyator xatosini olamiz. Natijada, qoralama post matnini productionda tasodifan ko'rsatib qo'yishimiz imkonsiz bo'ladi, chunki bunday kod hatto kompilyatsiya ham bo'lmaydi. 18-19-listingda `Post` structi va `DraftPost` structining ta'riflari, shuningdek, ularning har biridagi metodlar ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct Post {
    content: String,
}

pub struct DraftPost {
    content: String,
}

impl Post {
    pub fn new() -> DraftPost {
        DraftPost {
            content: String::new(),
        }
    }

    pub fn content(&self) -> &str {
        &self.content
    }
}

impl DraftPost {
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }
}
```

*18-19-listing: `content` metodi bor `Post` va `content` metodi yo'q `DraftPost`*

`Post` va `DraftPost` structlarining ikkalasida ham blog posti matnini saqlaydigan private `content` maydoni bor. Structlarda endi `state` maydoni yo'q, chunki holatni ifodalashni structlarning turlariga ko'chiryapmiz. `Post` structi e'lon qilingan postni ifodalaydi va unda `content` ni qaytaradigan `content` metodi bor.

Bizda hali ham `Post::new` funksiyasi bor, lekin u `Post` instanceini qaytarish o'rniga `DraftPost` instanceini qaytaradi. `content` private bo'lgani va `Post` qaytaradigan hech qanday funksiya yo'qligi uchun, hozir `Post` instanceini yaratib bo'lmaydi.

`DraftPost` structida `add_text` metodi bor, shuning uchun avvalgidek `content` ga matn qo'sha olamiz, lekin e'tibor bering, `DraftPost` da `content` metodi aniqlanmagan! Shunday qilib, endi dastur hamma postlar qoralama post sifatida boshlanishini va qoralama postlarning matnini ko'rsatib bo'lmasligini ta'minlaydi. Bu cheklovlarni chetlab o'tishga har qanday urinish kompilyator xatosiga olib keladi.

Xo'sh, e'lon qilingan postni qanday olamiz? Qoralama post e'lon qilinishidan oldin tekshirilishi va tasdiqlanishi kerak degan qoidani majburiy qilmoqchimiz. Tekshiruvni kutayotgan holatdagi post ham hech qanday matn ko'rsatmasligi kerak. Bu cheklovlarni implement qilish uchun yana bir struct, `PendingReviewPost` ni qo'shamiz, `DraftPost` da `PendingReviewPost` qaytaradigan `request_review` metodini va `PendingReviewPost` da `Post` qaytaradigan `approve` metodini aniqlaymiz, bu 18-20-listingda ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
impl DraftPost {
    // --snip--
    pub fn request_review(self) -> PendingReviewPost {
        PendingReviewPost {
            content: self.content,
        }
    }
}

pub struct PendingReviewPost {
    content: String,
}

impl PendingReviewPost {
    pub fn approve(self) -> Post {
        Post {
            content: self.content,
        }
    }
}
```

*18-20-listing: `DraftPost` da `request_review` ni chaqirib yaratiladigan `PendingReviewPost` va `PendingReviewPost` ni e'lon qilingan `Post` ga aylantiradigan `approve` metodi*

`request_review` va `approve` metodlari `self` ning ownershipini oladi, shu tariqa `DraftPost` va `PendingReviewPost` instancelarini iste'mol qilib, ularni mos ravishda `PendingReviewPost` ga va e'lon qilingan `Post` ga aylantiradi. Shunda `DraftPost` instanceida `request_review` ni chaqirganimizdan keyin undan hech narsa ortib qolmaydi va hokazo. `PendingReviewPost` structida `content` metodi aniqlanmagan, shuning uchun, `DraftPost` dagi kabi, uning matnini o'qishga urinish kompilyator xatosiga olib keladi. `content` metodi aniqlangan, e'lon qilingan `Post` instanceini olishning yagona yo'li `PendingReviewPost` da `approve` metodini chaqirish, `PendingReviewPost` olishning yagona yo'li esa `DraftPost` da `request_review` metodini chaqirish. Shunday qilib, endi blog posti ish jarayonini turlar tizimida ifodaladik.

Lekin `main` ga ham ba'zi kichik o'zgartirishlar kiritishimiz kerak. `request_review` va `approve` metodlari o'zlari chaqirilgan structni o'zgartirish o'rniga yangi instancelarni qaytaradi, shuning uchun qaytarilgan instancelarni saqlash uchun yana `let post =` bilan shadow qilishlarni qo'shishimiz kerak. Shuningdek, qoralama va tekshiruvni kutayotgan postlarning matni bo'sh string ekani haqidagi tasdiqlarni ham qoldira olmaymiz, ular bizga kerak ham emas: bu holatlardagi postlarning matnidan foydalanishga harakat qiladigan kodni endi kompilyatsiya qilib bo'lmaydi. `main` dagi yangilangan kod 18-21-listingda ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
use blog::Post;

fn main() {
    let mut post = Post::new();

    post.add_text("I ate a salad for lunch today");

    let post = post.request_review();

    let post = post.approve();

    assert_eq!("I ate a salad for lunch today", post.content());
}
```

*18-21-listing: Blog posti ish jarayonining yangi implementatsiyasidan foydalanish uchun `main` ga kiritilgan o'zgartirishlar*

`post` ga qayta qiymat berish uchun `main` ga kiritishimiz kerak bo'lgan o'zgartirishlar bu implementatsiya endi obyektga yo'naltirilgan state patternga to'liq amal qilmasligini anglatadi: holatlar orasidagi o'tishlar endi `Post` implementatsiyasi ichida to'liq inkapsulyatsiya qilinmagan. Biroq yutug'imiz shuki, turlar tizimi va kompilyatsiya vaqtidagi turlarni tekshirish tufayli yaroqsiz holatlar endi imkonsiz! Bu e'lon qilinmagan post matnini ko'rsatib qo'yish kabi ba'zi buglar productionga yetib bormasdan topilishini ta'minlaydi.

Kodning bu versiyasi dizayni haqida nima deb o'ylashingizni bilish uchun shu bo'lim boshida taklif qilingan vazifalarni 18-21-listingdan keyingi holatidagi `blog` crateida sinab ko'ring. E'tibor bering, vazifalarning ba'zilari bu dizaynda allaqachon bajarilgan bo'lishi mumkin.

Rustda obyektga yo'naltirilgan dizayn patternlarini implement qilish mumkin bo'lsa ham, boshqa patternlar, masalan, holatni turlar tizimida ifodalash ham borligini ko'rdik. Bu patternlarning yutuq va kamchiliklari har xil. Obyektga yo'naltirilgan patternlar bilan juda yaxshi tanish bo'lsangiz ham, Rust imkoniyatlaridan foydalanish uchun muammoni qayta o'ylab chiqish foyda berishi mumkin, masalan, ba'zi buglarning oldini kompilyatsiya vaqtida olasiz. Obyektga yo'naltirilgan tillarda yo'q bo'lgan ownership kabi imkoniyatlar tufayli obyektga yo'naltirilgan patternlar Rustda har doim ham eng yaxshi yechim bo'lavermaydi.

## Xulosa

Bu bobni o'qib chiqqandan keyin Rustni obyektga yo'naltirilgan til deb hisoblaysizmi yoki yo'qmi, endi Rustda ba'zi obyektga yo'naltirilgan imkoniyatlarga ega bo'lish uchun trait objectlardan foydalanish mumkinligini bilasiz. Dinamik dispatch ishlash vaqtidagi tezlikning ozgina qismi evaziga kodingizga biroz moslashuvchanlik berishi mumkin. Bu moslashuvchanlikdan kodingizni saqlab borishni osonlashtiradigan obyektga yo'naltirilgan patternlarni implement qilish uchun foydalanishingiz mumkin. Rustda obyektga yo'naltirilgan tillarda bo'lmagan ownership kabi boshqa imkoniyatlar ham bor. Obyektga yo'naltirilgan pattern har doim ham Rustning kuchli tomonlaridan foydalanishning eng yaxshi yo'li bo'lavermaydi, lekin bunday imkoniyat mavjud.

Keyin patternlarni ko'rib chiqamiz, ular Rustning katta moslashuvchanlik beradigan yana bir imkoniyati. Kitob davomida ularni qisqacha ko'rib o'tdik, lekin to'liq imkoniyatlarini hali ko'rmadik. Boshladik!

[more-info-than-rustc]: ch09-03-to-panic-or-not-to-panic.md#cases-in-which-you-have-more-information-than-the-compiler
[macros]: ch20-05-macros.md#macros

---

[← 18.2. Umumiy xatti-harakatni trait objectlar bilan abstraksiyalash](ch18-02-trait-objects.md) | [Mundarija](README.md) | [19-bob. Patternlar va matching →](ch19-00-patterns.md)
