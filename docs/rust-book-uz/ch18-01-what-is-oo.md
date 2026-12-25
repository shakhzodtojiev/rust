# 18.1. Obyektga yo'naltirilgan tillarning xususiyatlari

Til obyektga yo'naltirilgan deb hisoblanishi uchun unda qanday imkoniyatlar bo'lishi kerakligi haqida dasturlash hamjamiyatida yagona fikr yo'q. Rustga ko'p dasturlash paradigmalari, jumladan OOP ta'sir ko'rsatgan; masalan, funksional dasturlashdan kelgan imkoniyatlarni 13-bobda o'rgandik. OOP tillarining ma'lum umumiy xususiyatlari bor deyish mumkin, aniqrog'i, obyektlar, inkapsulyatsiya va vorislik (inheritance). Bu xususiyatlarning har biri nimani anglatishini va Rust ularni qo'llab-quvvatlaydimi-yo'qmi, ko'rib chiqamiz.

## Obyektlarda ma'lumot va xatti-harakat bor

Erich Gamma, Richard Helm, Ralph Johnson va John Vlissides yozgan *Design Patterns: Elements of Reusable Object-Oriented Software* kitobi (Addison-Wesley, 1994), so'zlashuvda *The Gang of Four* (“To'rtlik to'dasi”) kitobi, obyektga yo'naltirilgan dizayn patternlarining katalogi. U OOPni mana bunday ta'riflaydi:

> Obyektga yo'naltirilgan dasturlar obyektlardan tashkil topadi. **Obyekt** ham ma'lumotni, ham shu ma'lumot ustida ishlaydigan protseduralarni o'zida jamlaydi. Protseduralar odatda **metodlar** yoki **amallar** deb ataladi.

Bu ta'rifga ko'ra, Rust obyektga yo'naltirilgan: structlar va enumlarda ma'lumot bor, `impl` bloklari esa structlar va enumlarga metodlar beradi. Metodlari bor structlar va enumlar obyekt deb *atalmasa* ham, “To'rtlik to'dasi” obyektlarga bergan ta'rifga ko'ra, ular aynan shu funksionallikni beradi.

<a id="encapsulation-that-hides-implementation-details"></a>

## Implementatsiya tafsilotlarini yashiradigan inkapsulyatsiya

OOP bilan ko'pincha bog'lanadigan yana bir jihat *inkapsulyatsiya* g'oyasi, u obyektning implementatsiya tafsilotlariga shu obyektdan foydalanadigan kod murojaat qila olmasligini anglatadi. Shuning uchun obyekt bilan ishlashning yagona yo'li uning public APIsi; obyektdan foydalanadigan kod obyektning ichki qismlariga kirib, ma'lumot yoki xatti-harakatni to'g'ridan-to'g'ri o'zgartira olmasligi kerak. Bu dasturchiga obyektdan foydalanadigan kodni o'zgartirmasdan, obyektning ichki qismlarini o'zgartirish va refaktoring qilish imkonini beradi.

Inkapsulyatsiyani qanday boshqarishni 7-bobda muhokama qildik: kodimizdagi qaysi modullar, turlar, funksiyalar va metodlar public bo'lishi kerakligini hal qilish uchun `pub` kalit so'zidan foydalana olamiz, standart holatda esa qolgan hamma narsa private. Masalan, `i32` qiymatlari vectori saqlanadigan maydoni bor `AveragedCollection` structini aniqlashimiz mumkin. Structda vectordagi qiymatlarning o'rtachasini saqlaydigan maydon ham bo'lishi mumkin, shunda o'rtacha qiymatni u kimgadir kerak bo'lgan har safar hisoblash shart bo'lmaydi. Boshqacha aytganda, `AveragedCollection` hisoblangan o'rtacha qiymatni biz uchun keshlaydi. 18-1-listingda `AveragedCollection` structining ta'rifi berilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub struct AveragedCollection {
    list: Vec<i32>,
    average: f64,
}
```

*18-1-listing: Butun sonlar ro'yxatini va to'plamdagi elementlarning o'rtachasini saqlaydigan `AveragedCollection` structi*

Struct boshqa kod undan foydalana olishi uchun `pub` deb belgilangan, lekin struct ichidagi maydonlar private qoladi. Bu holda bu muhim, chunki ro'yxatga qiymat qo'shilgan yoki undan olib tashlangan har safar o'rtacha qiymat ham yangilanishini ta'minlamoqchimiz. Buning uchun 18-2-listingda ko'rsatilganidek, structda `add`, `remove` va `average` metodlarini implement qilamiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
impl AveragedCollection {
    pub fn add(&mut self, value: i32) {
        self.list.push(value);
        self.update_average();
    }

    pub fn remove(&mut self) -> Option<i32> {
        let result = self.list.pop();
        match result {
            Some(value) => {
                self.update_average();
                Some(value)
            }
            None => None,
        }
    }

    pub fn average(&self) -> f64 {
        self.average
    }

    fn update_average(&mut self) {
        let total: i32 = self.list.iter().sum();
        self.average = total as f64 / self.list.len() as f64;
    }
}
```

*18-2-listing: `AveragedCollection` dagi `add`, `remove` va `average` public metodlarining implementatsiyalari*

Public `add`, `remove` va `average` metodlari `AveragedCollection` instanceidagi ma'lumotga murojaat qilish yoki uni o'zgartirishning yagona yo'li. `list` ga `add` metodi yordamida element qo'shilganda yoki `remove` metodi yordamida element olib tashlanganda, ularning har birining implementatsiyasi `average` maydonini ham yangilaydigan private `update_average` metodini chaqiradi.

`list` va `average` maydonlarini private qoldiramiz, shunda tashqi kod `list` maydoniga to'g'ridan-to'g'ri element qo'sha olmaydi yoki undan olib tashlay olmaydi; aks holda `list` o'zgarganda `average` maydoni unga mos kelmay qolishi mumkin edi. `average` metodi `average` maydonidagi qiymatni qaytaradi, bu tashqi kodga `average` ni o'qish, lekin uni o'zgartirmaslik imkonini beradi.

`AveragedCollection` structining implementatsiya tafsilotlarini inkapsulyatsiya qilganimiz uchun, kelajakda uning ba'zi jihatlarini, masalan, ma'lumot tuzilmasini oson o'zgartira olamiz. Aytaylik, `list` maydoni uchun `Vec<i32>` o'rniga `HashSet<i32>` dan foydalanishimiz mumkin. `add`, `remove` va `average` public metodlarining signaturalari o'zgarmasa, `AveragedCollection` dan foydalanadigan kodni o'zgartirish kerak bo'lmaydi. Buning o'rniga `list` ni public qilganimizda, bunday bo'lmasligi mumkin edi: `HashSet<i32>` va `Vec<i32>` da elementlarni qo'shish va olib tashlash uchun har xil metodlar bor, shuning uchun `list` ni to'g'ridan-to'g'ri o'zgartirayotgan tashqi kodni, ehtimol, o'zgartirish kerak bo'lardi.

Til obyektga yo'naltirilgan deb hisoblanishi uchun inkapsulyatsiya zarur bo'lsa, Rust bu talabga javob beradi. Kodning har xil qismlarida `pub` dan foydalanish yoki foydalanmaslik imkoniyati implementatsiya tafsilotlarini inkapsulyatsiya qilishga imkon beradi.

## Vorislik: turlar tizimi va kodni bo'lishish usuli

*Vorislik* bu obyekt boshqa obyektning ta'rifidan elementlarni meros qilib olishi mumkin bo'lgan mexanizm, shunda u ota obyektning ma'lumoti va xatti-harakatiga siz ularni qayta aniqlamasangiz ham ega bo'ladi.

Til obyektga yo'naltirilgan bo'lishi uchun unda vorislik bo'lishi shart bo'lsa, Rust bunday til emas. Makrodan foydalanmasdan ota structning maydonlari va metod implementatsiyalarini meros qilib oladigan structni aniqlashning yo'li yo'q.

Biroq dasturlashda vorislikdan foydalanishga o'rgangan bo'lsangiz, unga aslida nima uchun murojaat qilayotganingizga qarab, Rustda boshqa yechimlardan foydalanishingiz mumkin.

Vorislik ikkita asosiy sabab bilan tanlanadi. Biri koddan qayta foydalanish: bir tur uchun ma'lum xatti-harakatni implement qilasiz va vorislik shu implementatsiyadan boshqa tur uchun qayta foydalanish imkonini beradi. Buni Rust kodida cheklangan tarzda trait metodlarining standart implementatsiyalari yordamida qilishingiz mumkin, ularni 10-14-listingda `Summary` traitidagi `summarize` metodining standart implementatsiyasini qo'shganimizda ko'rgansiz. `Summary` traitini implement qiladigan har qanday turda boshqa hech qanday kodsiz `summarize` metodi mavjud bo'ladi. Bu ota klassda metodning implementatsiyasi bo'lsa, undan meros oladigan bola klassda ham shu implementatsiya bo'lishiga o'xshaydi. `Summary` traitini implement qilganda `summarize` metodining standart implementatsiyasini qayta yozishimiz ham mumkin, bu bola klass ota klassdan meros qilib olingan metod implementatsiyasini qayta yozishiga o'xshaydi.

Vorislikdan foydalanishning yana bir sababi turlar tizimi bilan bog'liq: ota tur ishlatiladigan joylarning o'zida bola turdan ham foydalanish. Bu *polimorfizm* deb ham ataladi, u bir nechta obyekt ma'lum umumiy xususiyatlarga ega bo'lsa, ularni ishlash vaqtida bir-birining o'rniga qo'yish mumkinligini anglatadi.

> ## Polimorfizm
>
> Ko'pchilik uchun polimorfizm vorislikning sinonimi. Lekin u aslida bir nechta turdagi ma'lumotlar bilan ishlay oladigan kodga tegishli umumiyroq tushuncha. Vorislikda bu turlar odatda quyi klasslar (subclass) bo'ladi.
>
> Rust buning o'rniga mumkin bo'lgan har xil turlar bo'yicha abstraksiyalash uchun genericlardan va bu turlar nimalarni ta'minlashi shartligiga cheklovlar qo'yish uchun trait boundlardan foydalanadi. Bu ba'zan *chegaralangan parametrik polimorfizm* (bounded parametric polymorphism) deb ataladi.

Rust vorislikni taklif qilmay, boshqacha murosani tanlagan. Vorislikda ko'pincha kerak bo'lganidan ko'proq kodni bo'lishish xavfi bor. Quyi klasslar har doim ham ota klassining hamma xususiyatlarini olishi kerak emas, lekin vorislikda shunday bo'ladi. Bu dastur dizaynini kamroq moslashuvchan qilishi mumkin. Bu quyi klasslarda ma'nosiz metodlarni yoki shu quyi klassga tegishli bo'lmagani uchun xatolarga sabab bo'ladigan metodlarni chaqirish ehtimolini ham keltirib chiqaradi. Bundan tashqari, ba'zi tillar faqat *yakka vorislikka* (ya'ni quyi klass faqat bitta klassdan meros olishiga) ruxsat beradi, bu dastur dizaynining moslashuvchanligini yanada cheklaydi.

Shu sabablarga ko'ra Rust ishlash vaqtida polimorfizmga erishish uchun vorislik o'rniga trait objectlardan foydalanib, boshqacha yo'l tutadi. Trait objectlar qanday ishlashini ko'ramiz.

---

[← 18-bob. Obyektga yo'naltirilgan dasturlash imkoniyatlari](ch18-00-oop.md) | [Mundarija](README.md) | [18.2. Umumiy xatti-harakatni trait objectlar bilan abstraksiyalash →](ch18-02-trait-objects.md)
