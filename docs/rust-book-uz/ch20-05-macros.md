<a id="macros"></a>

# 20.5. Makrolar

Kitob davomida `println!` kabi makrolardan foydalandik, lekin makro nima va u qanday ishlashini to'liq ko'rib chiqmadik. *Makro* atamasi Rustdagi bir oila imkoniyatlarni bildiradi: `macro_rules!` bilan yoziladigan deklarativ makrolar va uch turdagi protsedurali makrolar:

- Structlar va enumlarda ishlatiladigan `derive` atributi bilan qo'shiladigan kodni belgilaydigan maxsus `#[derive]` makrolari
- Istalgan elementda ishlatish mumkin bo'lgan maxsus atributlarni aniqlaydigan atributga o'xshash makrolar
- Funksiya chaqiruviga o'xshaydigan, lekin argument sifatida ko'rsatilgan tokenlar ustida ishlaydigan funksiyaga o'xshash makrolar

Ularning har biri haqida navbat bilan gaplashamiz, lekin avval funksiyalar bor bo'la turib, makrolar nega kerakligini ko'rib chiqamiz.

## Makro va funksiya orasidagi farq

Aslida makrolar boshqa kod yozadigan kod yozish usuli, bu *metadasturlash* deb ataladi. C ilovada siz uchun turli traitlarning implementatsiyasini hosil qiladigan `derive` atributini muhokama qilamiz. Kitob davomida `println!` va `vec!` makrolaridan ham foydalandik. Bu makrolarning hammasi *yoyilib* (expand), siz qo'lda yozgan koddan ko'proq kod hosil qiladi.

Metadasturlash yozishingiz va saqlab borishingiz kerak bo'lgan kod miqdorini kamaytirish uchun foydali, bu funksiyalarning ham vazifalaridan biri. Biroq makrolarda funksiyalarda yo'q ba'zi qo'shimcha imkoniyatlar bor.

Funksiya signaturasi funksiya parametrlarining soni va turini e'lon qilishi shart. Makrolar esa o'zgaruvchan sondagi parametrlarni qabul qila oladi: `println!("hello")` ni bitta argument bilan yoki `println!("hello {}", name)` ni ikkita argument bilan chaqira olamiz. Shuningdek, makrolar kompilyator kodning ma'nosini talqin qilishidan oldin yoyiladi, shuning uchun makro, masalan, berilgan tur uchun traitni implement qila oladi. Funksiya buni qila olmaydi, chunki u ishlash vaqtida chaqiriladi, trait esa kompilyatsiya vaqtida implement qilinishi kerak.

Funksiya o'rniga makro yozishning kamchiligi shuki, makro ta'riflari funksiya ta'riflaridan murakkabroq, chunki Rust kodi yozadigan Rust kodini yozasiz. Shu bilvositalik tufayli makro ta'riflarini o'qish, tushunish va saqlab borish odatda funksiya ta'riflariga qaraganda qiyinroq.

Makrolar va funksiyalar orasidagi yana bir muhim farq shuki, makrolarni faylda chaqirishdan *oldin* aniqlashingiz yoki scopega olib kirishingiz shart, funksiyalarni esa istalgan joyda aniqlab, istalgan joyda chaqirishingiz mumkin.

<a id="declarative-macros-with-macro_rules-for-general-metaprogramming"></a>

## Umumiy metadasturlash uchun deklarativ makrolar

Rustda makrolarning eng ko'p ishlatiladigan shakli *deklarativ makro*. Ularni ba'zan “macros by example” (misol orqali makrolar), “`macro_rules!` makrolari” yoki shunchaki “makrolar” deb ham atashadi. Mohiyatan, deklarativ makrolar Rustning `match` ifodasiga o'xshash narsa yozish imkonini beradi. 6-bobda muhokama qilinganidek, `match` ifodalari ifoda oladigan, ifodaning natijaviy qiymatini patternlar bilan taqqoslaydigan va keyin mos kelgan pattern bilan bog'liq kodni ishga tushiradigan boshqaruv tuzilmalari. Makrolar ham qiymatni ma'lum kod bilan bog'liq patternlar bilan taqqoslaydi: bu vaziyatda qiymat makroga berilgan Rust manba kodining aynan o'zi; patternlar shu manba kodning tuzilishi bilan taqqoslanadi; pattern mos kelganda esa unga bog'liq kod makroga berilgan kodning o'rnini egallaydi. Bularning hammasi kompilyatsiya vaqtida sodir bo'ladi.

Makro aniqlash uchun `macro_rules!` konstruksiyasidan foydalanasiz. `vec!` makrosi qanday aniqlanganiga qarab, `macro_rules!` dan qanday foydalanishni ko'rib chiqamiz. 8-bobda ma'lum qiymatlari bor yangi vector yaratish uchun `vec!` makrosidan qanday foydalanishni ko'rib chiqqan edik. Masalan, mana bu makro ichida uchta butun son bor yangi vector yaratadi:

```rust
let v: Vec<u32> = vec![1, 2, 3];
```

`vec!` makrosidan ikkita butun sondan iborat vector yoki beshta string slicedan iborat vector yaratish uchun ham foydalanishimiz mumkin. Buni funksiya bilan qila olmasdik, chunki qiymatlarning soni yoki turini oldindan bilmasdik.

20-35-listingda `vec!` makrosining biroz soddalashtirilgan ta'rifi ko'rsatilgan.

**Fayl nomi: src/lib.rs**

```rust,ignore
#[macro_export]
macro_rules! vec {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}
```

*20-35-listing: `vec!` makrosi ta'rifining soddalashtirilgan versiyasi*

> Eslatma: standart kutubxonadagi `vec!` makrosining haqiqiy ta'rifida kerakli miqdordagi xotirani oldindan ajratadigan kod ham bor. Bu kod optimallashtirish bo'lib, misol soddaroq bo'lishi uchun uni bu yerga qo'shmadik.

`#[macro_export]` annotatsiyasi makro aniqlangan crate scopega olib kirilganda shu makrodan ham foydalanish mumkin bo'lishi kerakligini bildiradi. Bu annotatsiyasiz makroni scopega olib kirib bo'lmaydi.

Keyin makro ta'rifini `macro_rules!` va aniqlayotgan makromizning undov belgisi *yo'q* nomi bilan boshlaymiz. Bu holda nom `vec`, undan keyin makro ta'rifining tanasini bildiradigan jingalak qavslar keladi.

`vec!` tanasidagi tuzilma `match` ifodasining tuzilishiga o'xshaydi. Bu yerda bitta tarmog'imiz bor: avval `( $( $x:expr ),* )` patterni, keyin `=>` va shu pattern bilan bog'liq kod bloki yozilgan. Pattern mos kelsa, unga bog'liq kod bloki hosil qilinadi. Bu makroda yagona pattern shu bo'lgani uchun, mos kelishning faqat bitta yaroqli usuli bor; boshqa har qanday pattern xatoga olib keladi. Murakkabroq makrolarda bittadan ko'p tarmoq bo'ladi.

Makro ta'riflaridagi yaroqli pattern sintaksisi 19-bobda ko'rib chiqilgan pattern sintaksisidan farq qiladi, chunki makro patternlari qiymatlarga emas, Rust kodining tuzilishiga solishtiriladi. 20-35-listingdagi pattern qismlari nimani anglatishini qadamma-qadam ko'rib chiqamiz; makro patternlarining to'liq sintaksisi uchun [Rust ma'lumotnomasiga][ref] qarang.

Avval butun patternni o'rab olish uchun oddiy qavslardan foydalanamiz. Makro tizimida patternga mos kelgan Rust kodini saqlaydigan o'zgaruvchini e'lon qilish uchun dollar belgisidan (`$`) foydalanamiz. Dollar belgisi bu oddiy Rust o'zgaruvchisi emas, makro o'zgaruvchisi ekanini aniq ko'rsatadi. Keyin o'rnini bosuvchi kodda foydalanish uchun qavslar ichidagi patternga mos keladigan qiymatlarni ushlab oladigan qavslar keladi. `$()` ichida `$x:expr` bor, u istalgan Rust ifodasiga mos keladi va ifodaga `$x` nomini beradi.

`$()` dan keyingi vergul `$()` ichidagi kodga mos keladigan kodning har bir nusxasi orasida aynan vergul belgisi bo'lishi shartligini bildiradi. `*` esa pattern `*` dan oldin turgan narsaning nol yoki undan ko'p nusxasiga mos kelishini ko'rsatadi.

Bu makroni `vec![1, 2, 3];` bilan chaqirganimizda, `$x` patterni uchta ifoda, ya'ni `1`, `2` va `3` bilan uch marta mos keladi.

Endi shu tarmoq bilan bog'liq kod tanasidagi patternni ko'rib chiqamiz: `$()*` ichidagi `temp_vec.push()` patterndagi `$()` ga mos keladigan har bir qism uchun, pattern necha marta mos kelishiga qarab, nol yoki undan ko'p marta hosil qilinadi. `$x` o'rniga mos kelgan har bir ifoda qo'yiladi. Bu makroni `vec![1, 2, 3];` bilan chaqirganimizda, shu makro chaqiruvi o'rniga hosil qilinadigan kod mana bunday bo'ladi:

```rust,ignore
{
    let mut temp_vec = Vec::new();
    temp_vec.push(1);
    temp_vec.push(2);
    temp_vec.push(3);
    temp_vec
}
```

Istalgan turdagi va istalgan sondagi argumentlarni oladigan hamda ko'rsatilgan elementlari bor vector yaratadigan kodni hosil qila oladigan makro aniqladik.

Makrolar yozish haqida ko'proq o'rganish uchun onlayn hujjatlarga yoki boshqa manbalarga, masalan, Daniel Keep boshlagan va Lukas Wirth davom ettirgan [“The Little Book of Rust Macros”][tlborm] kitobiga murojaat qiling.

## Atributlardan kod hosil qiladigan protsedurali makrolar

Makrolarning ikkinchi shakli protsedurali makro, u ko'proq funksiyaga o'xshab ishlaydi (va protseduraning bir turi). Deklarativ makrolar patternlarga solishtirib, kodni boshqa kod bilan almashtiradi, *protsedurali makrolar* esa kirish sifatida biror kodni qabul qiladi, shu kod ustida ishlaydi va chiqish sifatida biror kod hosil qiladi. Protsedurali makrolarning uch turi bor: maxsus `derive`, atributga o'xshash va funksiyaga o'xshash makrolar, ularning hammasi o'xshash tarzda ishlaydi.

Protsedurali makrolar yaratganda ularning ta'riflari maxsus crate turiga ega o'z crateida joylashishi shart. Buning murakkab texnik sabablari bor, kelajakda bu cheklovni yo'qotishga umid qilamiz. 20-36-listingda protsedurali makroni qanday aniqlash ko'rsatilgan, unda `some_attribute` ma'lum makro turidan foydalanish uchun o'rinbosar.

**Fayl nomi: src/lib.rs**

```rust,ignore
use proc_macro::TokenStream;

#[some_attribute]
pub fn some_name(input: TokenStream) -> TokenStream {
}
```

*20-36-listing: Protsedurali makro aniqlash misoli*

Protsedurali makroni aniqlaydigan funksiya kirish sifatida `TokenStream` oladi va chiqish sifatida `TokenStream` hosil qiladi. `TokenStream` turi Rust bilan birga keladigan `proc_macro` crateida aniqlangan va tokenlar ketma-ketligini ifodalaydi. Makroning mohiyati shu: makro ishlayotgan manba kod kirish `TokenStream` ini tashkil qiladi, makro hosil qiladigan kod esa chiqish `TokenStream` i bo'ladi. Funksiyaga qanday turdagi protsedurali makro yaratayotganimizni ko'rsatadigan atribut ham biriktirilgan. Bitta crateda bir nechta turdagi protsedurali makrolar bo'lishi mumkin.

Protsedurali makrolarning har xil turlarini ko'rib chiqamiz. Maxsus `derive` makrosidan boshlaymiz, keyin boshqa shakllarni farqlaydigan kichik tafovutlarni tushuntiramiz.

<a id="custom-derive-macros"></a>

## Maxsus `derive` makrolari

`hello_macro` nomli crate yaratamiz, unda bitta `hello_macro` nomli bog'langan funksiyasi bor `HelloMacro` nomli trait aniqlanadi. Foydalanuvchilarimizni har bir turi uchun `HelloMacro` traitini implement qilishga majburlash o'rniga, protsedurali makro taqdim etamiz, shunda foydalanuvchilar `hello_macro` funksiyasining standart implementatsiyasini olish uchun o'z turini `#[derive(HelloMacro)]` bilan annotatsiya qila oladi. Standart implementatsiya `Hello, Macro! My name is TypeName!` ni chiqaradi, bu yerda `TypeName` shu trait aniqlangan turning nomi. Boshqacha aytganda, boshqa dasturchiga crateimiz yordamida 20-37-listingdagi kabi kod yozish imkonini beradigan crate yozamiz.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use hello_macro::HelloMacro;
use hello_macro_derive::HelloMacro;

#[derive(HelloMacro)]
struct Pancakes;

fn main() {
    Pancakes::hello_macro();
}
```

*20-37-listing: Crateimiz foydalanuvchisi protsedurali makromizdan foydalanib yoza oladigan kod*

Ishni tugatganimizda bu kod `Hello, Macro! My name is Pancakes!` ni chiqaradi. Birinchi qadam yangi kutubxona crate yaratish, mana bunday:

```console
$ cargo new hello_macro --lib
```

Keyin 20-38-listingda `HelloMacro` traitini va uning bog'langan funksiyasini aniqlaymiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub trait HelloMacro {
    fn hello_macro();
}
```

*20-38-listing: `derive` makrosi bilan foydalanadigan sodda traitimiz*

Trait va uning funksiyasi tayyor. Shu bosqichda crateimiz foydalanuvchisi kerakli funksionallikka erishish uchun 20-39-listingdagi kabi traitni implement qilishi mumkin edi.

**Fayl nomi: src/main.rs**

```rust,ignore
use hello_macro::HelloMacro;

struct Pancakes;

impl HelloMacro for Pancakes {
    fn hello_macro() {
        println!("Hello, Macro! My name is Pancakes!");
    }
}

fn main() {
    Pancakes::hello_macro();
}
```

*20-39-listing: Foydalanuvchilar `HelloMacro` traitining implementatsiyasini qo'lda yozganida, u qanday ko'rinardi*

Biroq ular `hello_macro` bilan foydalanmoqchi bo'lgan har bir tur uchun implementatsiya blokini yozishi kerak bo'lardi; biz ularni bu ishdan qutqarmoqchimiz.

Bundan tashqari, `hello_macro` funksiyasi uchun trait implement qilingan turning nomini chiqaradigan standart implementatsiyani hali taqdim eta olmaymiz: Rustda reflection (dasturning o'z tuzilishini ko'rishi) imkoniyatlari yo'q, shuning uchun u turning nomini ishlash vaqtida topa olmaydi. Bizga kompilyatsiya vaqtida kod hosil qiladigan makro kerak.

Keyingi qadam protsedurali makroni aniqlash. Bu kitob yozilayotgan paytda protsedurali makrolar o'z crateida bo'lishi kerak. Oxir-oqibat bu cheklov olib tashlanishi mumkin. Cratelar va makro cratelarini tashkil qilishda qabul qilingan odat shunday: `foo` nomli crate uchun maxsus `derive` protsedurali makro crateining nomi `foo_derive` bo'ladi. `hello_macro` loyihamiz ichida `hello_macro_derive` nomli yangi crate boshlaymiz:

```console
$ cargo new hello_macro_derive --lib
```

Ikkita crateimiz bir-biri bilan chambarchas bog'liq, shuning uchun protsedurali makro crateini `hello_macro` crateimiz papkasi ichida yaratamiz. `hello_macro` dagi trait ta'rifini o'zgartirsak, `hello_macro_derive` dagi protsedurali makro implementatsiyasini ham o'zgartirishimiz kerak bo'ladi. Ikkita crateni alohida e'lon qilish kerak bo'ladi va bu cratelardan foydalanadigan dasturchilar ikkalasini ham bog'liqlik sifatida qo'shib, ikkalasini ham scopega olib kirishi kerak bo'ladi. Buning o'rniga `hello_macro` crateini `hello_macro_derive` dan bog'liqlik sifatida foydalanadigan va protsedurali makro kodini qayta eksport qiladigan qilishimiz mumkin edi. Biroq loyihani shunday tashkil qilganimiz tufayli, dasturchilar `derive` funksionalligini xohlamasa ham, `hello_macro` dan foydalana oladi.

`hello_macro_derive` crateini protsedurali makro crate deb e'lon qilishimiz kerak. Birozdan keyin ko'radiganingizdek, bizga `syn` va `quote` cratelarining funksionalligi ham kerak bo'ladi, shuning uchun ularni bog'liqlik sifatida qo'shishimiz kerak. `hello_macro_derive` ning *Cargo.toml* fayliga mana buni qo'shing:

**Fayl nomi: hello_macro_derive/Cargo.toml**

```toml
[lib]
proc-macro = true

[dependencies]
syn = "2.0"
quote = "1.0"
```

Protsedurali makroni aniqlashni boshlash uchun 20-40-listingdagi kodni `hello_macro_derive` crateining *src/lib.rs* fayliga joylang. E'tibor bering, `impl_hello_macro` funksiyasining ta'rifini qo'shmagunimizcha bu kod kompilyatsiya bo'lmaydi.

**Fayl nomi: hello_macro_derive/src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
use proc_macro::TokenStream;
use quote::quote;

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
    // Rust kodini biz boshqara oladigan sintaksis daraxti
    // ko'rinishida ifodalaymiz.
    let ast = syn::parse(input).unwrap();

    // Trait implementatsiyasini tuzamiz.
    impl_hello_macro(&ast)
}
```

*20-40-listing: Ko'p protsedurali makro cratelariga Rust kodini qayta ishlash uchun kerak bo'ladigan kod*

E'tibor bering, kodni `TokenStream` ni parse qilishga mas'ul `hello_macro_derive` funksiyasiga va sintaksis daraxtini o'zgartirishga mas'ul `impl_hello_macro` funksiyasiga ajratdik: bu protsedurali makro yozishni qulayroq qiladi. Tashqi funksiyadagi kod (bu holda `hello_macro_derive`) siz ko'radigan yoki yaratadigan deyarli har bir protsedurali makro crateida bir xil bo'ladi. Ichki funksiya (bu holda `impl_hello_macro`) tanasida yozadigan kodingiz esa protsedurali makrongizning maqsadiga qarab har xil bo'ladi.

Uchta yangi crate kiritdik: `proc_macro`, [`syn`][syn] va [`quote`][quote]. `proc_macro` cratei Rust bilan birga keladi, shuning uchun uni *Cargo.toml* dagi bog'liqliklarga qo'shishimiz shart bo'lmadi. `proc_macro` cratei kompilyatorning APIsi bo'lib, kodimizdan Rust kodini o'qish va o'zgartirish imkonini beradi.

`syn` cratei Rust kodini stringdan biz ustida amallar bajara oladigan ma'lumot tuzilmasiga parse qiladi. `quote` cratei `syn` ma'lumot tuzilmalarini yana Rust kodiga aylantiradi. Bu cratelar biz ishlamoqchi bo'lishimiz mumkin bo'lgan har qanday Rust kodini parse qilishni ancha soddalashtiradi: Rust kodi uchun to'liq parser yozish oson ish emas.

`hello_macro_derive` funksiyasi kutubxonamiz foydalanuvchisi turda `#[derive(HelloMacro)]` ni ko'rsatganda chaqiriladi. Buning sababi shuki, bu yerda `hello_macro_derive` funksiyasini `proc_macro_derive` bilan annotatsiya qildik va trait nomimizga mos `HelloMacro` nomini ko'rsatdik; ko'p protsedurali makrolar shu odatga amal qiladi.

`hello_macro_derive` funksiyasi avval `input` ni `TokenStream` dan ma'lumot tuzilmasiga aylantiradi, keyin bu tuzilmani talqin qilib, uning ustida amallar bajara olamiz. `syn` aynan shu yerda kerak bo'ladi. `syn` dagi `parse` funksiyasi `TokenStream` oladi va parse qilingan Rust kodini ifodalaydigan `DeriveInput` structini qaytaradi. 20-41-listingda `struct Pancakes;` stringini parse qilib oladigan `DeriveInput` structimizning tegishli qismlari ko'rsatilgan.

```rust,ignore
DeriveInput {
    // --snip--

    ident: Ident {
        ident: "Pancakes",
        span: #0 bytes(95..103)
    },
    data: Struct(
        DataStruct {
            struct_token: Struct,
            fields: Unit,
            semi_token: Some(
                Semi
            )
        }
    )
}
```

*20-41-listing: 20-37-listingdagi makro atributi bor kodni parse qilganda oladigan `DeriveInput` instanceimiz*

Bu structning maydonlari parse qilgan Rust kodimiz `ident` i (*identifikator*, ya'ni nomi) `Pancakes` bo'lgan unit struct ekanini ko'rsatadi. Bu structda Rust kodining har xil turlarini tasvirlaydigan yana ko'p maydonlar bor; ko'proq ma'lumot uchun [`DeriveInput` haqidagi `syn` hujjatlariga][syn-docs] qarang.

Tez orada `impl_hello_macro` funksiyasini aniqlaymiz, qo'shmoqchi bo'lgan yangi Rust kodimizni aynan shu yerda quramiz. Lekin bundan oldin e'tibor bering, `derive` makromizning chiqishi ham `TokenStream`. Qaytarilgan `TokenStream` crateimiz foydalanuvchilari yozgan kodga qo'shiladi, shuning uchun ular o'z crateini kompilyatsiya qilganda o'zgartirilgan `TokenStream` da biz taqdim etgan qo'shimcha funksionallikka ega bo'ladi.

Bu yerda `syn::parse` funksiyasining chaqiruvi muvaffaqiyatsiz bo'lsa, `hello_macro_derive` funksiyasi panic qilishi uchun `unwrap` ni chaqirayotganimizni payqagan bo'lishingiz mumkin. Protsedurali makromiz xatolarda panic qilishi kerak, chunki `proc_macro_derive` funksiyalari protsedurali makro APIsiga mos bo'lishi uchun `Result` emas, `TokenStream` qaytarishi shart. `unwrap` dan foydalanib, bu misolni soddalashtirdik; production kodda `panic!` yoki `expect` yordamida nima noto'g'ri ketgani haqida aniqroq xato xabarlarini berishingiz kerak.

Endi annotatsiya qilingan Rust kodini `TokenStream` dan `DeriveInput` instanceiga aylantiradigan kodimiz bor, 20-42-listingda ko'rsatilganidek, annotatsiya qilingan turda `HelloMacro` traitini implement qiladigan kodni hosil qilamiz.

**Fayl nomi: hello_macro_derive/src/lib.rs**

```rust,ignore
fn impl_hello_macro(ast: &syn::DeriveInput) -> TokenStream {
    let name = &ast.ident;
    let generated = quote! {
        impl HelloMacro for #name {
            fn hello_macro() {
                println!("Hello, Macro! My name is {}!", stringify!(#name));
            }
        }
    };
    generated.into()
}
```

*20-42-listing: Parse qilingan Rust kodidan foydalanib `HelloMacro` traitini implement qilish*

`ast.ident` yordamida annotatsiya qilingan turning nomi (identifikatori) bor `Ident` structi instanceini olamiz. 20-41-listingdagi struct shuni ko'rsatadiki, `impl_hello_macro` funksiyasini 20-37-listingdagi kodda ishga tushirsak, olgan `ident` imizning `ident` maydonida `"Pancakes"` qiymati bo'ladi. Shunday qilib, 20-42-listingdagi `name` o'zgaruvchisida `Ident` structi instancei bo'ladi, uni chiqarganda `"Pancakes"` stringi, ya'ni 20-37-listingdagi structning nomi hosil bo'ladi.

`quote!` makrosi qaytarmoqchi bo'lgan Rust kodimizni aniqlash imkonini beradi. Kompilyator `quote!` makrosi bajarilishining bevosita natijasidan boshqacha narsani kutadi, shuning uchun uni `TokenStream` ga aylantirishimiz kerak. Buni `into` metodini chaqirib bajaramiz, u bu oraliq ko'rinishni iste'mol qilib, kerakli `TokenStream` turidagi qiymatni qaytaradi.

`quote!` makrosida juda ajoyib shablonlash imkoniyatlari ham bor: `#name` deb yozsak, `quote!` uni `name` o'zgaruvchisidagi qiymat bilan almashtiradi. Hatto oddiy makrolardagiga o'xshash takrorlashlarni ham qilishingiz mumkin. Batafsil tanishish uchun [`quote` cratei hujjatlariga][quote-docs] qarang.

Protsedurali makromiz foydalanuvchi annotatsiya qilgan tur uchun `HelloMacro` traitimizning implementatsiyasini hosil qilishini xohlaymiz, turni `#name` yordamida ola olamiz. Trait implementatsiyasida bitta `hello_macro` funksiyasi bor, uning tanasida biz taqdim etmoqchi bo'lgan funksionallik joylashgan: `Hello, Macro! My name is` ni va keyin annotatsiya qilingan turning nomini chiqarish.

Bu yerda ishlatilgan `stringify!` makrosi Rustning o'ziga o'rnatilgan. U `1 + 2` kabi Rust ifodasini oladi va kompilyatsiya vaqtida ifodani `"1 + 2"` kabi string literalga aylantiradi. Bu ifodani hisoblab, natijani `String` ga aylantiradigan `format!` yoki `println!` makrolaridan farq qiladi. `#name` kiritmasi aynan yozilganidek chiqarilishi kerak bo'lgan ifoda bo'lishi mumkin, shuning uchun `stringify!` dan foydalanamiz. `stringify!` dan foydalanish `#name` ni kompilyatsiya vaqtida string literalga aylantirib, xotira ajratishni ham tejaydi.

Shu bosqichda `cargo build` ham `hello_macro` da, ham `hello_macro_derive` da muvaffaqiyatli tugashi kerak. Protsedurali makroni amalda ko'rish uchun bu cratelarni 20-37-listingdagi kodga ulaymiz! *projects* papkangizda `cargo new pancakes` yordamida yangi binary loyiha yarating. `hello_macro` va `hello_macro_derive` ni `pancakes` crateining *Cargo.toml* faylida bog'liqlik sifatida qo'shishimiz kerak. `hello_macro` va `hello_macro_derive` ning o'z versiyalaringizni [crates.io](https://crates.io/) ga e'lon qilayotgan bo'lsangiz, ular oddiy bog'liqliklar bo'ladi; aks holda ularni mana bunday `path` bog'liqliklari sifatida ko'rsatishingiz mumkin:

```toml
[dependencies]
hello_macro = { path = "../hello_macro" }
hello_macro_derive = { path = "../hello_macro/hello_macro_derive" }
```

20-37-listingdagi kodni *src/main.rs* ga joylang va `cargo run` ni ishga tushiring: u `Hello, Macro! My name is Pancakes!` ni chiqarishi kerak. `HelloMacro` traitining protsedurali makrodan kelgan implementatsiyasi `pancakes` cratei uni o'zi implement qilmasdan qo'shildi; trait implementatsiyasini `#[derive(HelloMacro)]` qo'shdi.

Keyin protsedurali makrolarning boshqa turlari maxsus `derive` makrolaridan qanday farq qilishini ko'rib chiqamiz.

## Atributga o'xshash makrolar

Atributga o'xshash makrolar maxsus `derive` makrolariga o'xshaydi, lekin `derive` atributi uchun kod hosil qilish o'rniga, ular yangi atributlar yaratish imkonini beradi. Ular yana moslashuvchanroq ham: `derive` faqat structlar va enumlar uchun ishlaydi; atributlarni esa boshqa elementlarga, masalan, funksiyalarga ham qo'llash mumkin. Atributga o'xshash makrodan foydalanishga misol keltiramiz. Veb-ilova freymvorkidan foydalanganda funksiyalarni annotatsiya qiladigan `route` nomli atributingiz bor, deylik:

```rust,ignore
#[route(GET, "/")]
fn index() {
```

Bu `#[route]` atributini freymvork protsedurali makro sifatida aniqlagan bo'lardi. Makroni aniqlaydigan funksiyaning signaturasi mana bunday ko'rinardi:

```rust,ignore
#[proc_macro_attribute]
pub fn route(attr: TokenStream, item: TokenStream) -> TokenStream {
```

Bu yerda `TokenStream` turidagi ikkita parametrimiz bor. Birinchisi atributning ichidagi narsa uchun: `GET, "/"` qismi. Ikkinchisi atribut biriktirilgan elementning tanasi uchun: bu holda `fn index() {}` va funksiya tanasining qolgan qismi.

Boshqa jihatlardan atributga o'xshash makrolar maxsus `derive` makrolari bilan bir xil ishlaydi: `proc-macro` crate turi bor crate yaratasiz va o'zingizga kerakli kodni hosil qiladigan funksiyani implement qilasiz!

## Funksiyaga o'xshash makrolar

Funksiyaga o'xshash makrolar funksiya chaqiruviga o'xshaydigan makrolarni aniqlaydi. `macro_rules!` makrolari kabi, ular funksiyalardan moslashuvchanroq; masalan, ular noma'lum sondagi argumentlarni olishi mumkin. Biroq `macro_rules!` makrolarini faqat avvalroq [“Umumiy metadasturlash uchun deklarativ makrolar”][decl] bo'limida muhokama qilgan matchga o'xshash sintaksis yordamida aniqlash mumkin. Funksiyaga o'xshash makrolar `TokenStream` parametrini oladi va ularning ta'rifi, protsedurali makrolarning boshqa ikki turi kabi, shu `TokenStream` ni Rust kodi yordamida o'zgartiradi. Funksiyaga o'xshash makroga misol mana bunday chaqirilishi mumkin bo'lgan `sql!` makrosi:

```rust,ignore
let sql = sql!(SELECT * FROM posts WHERE id=1);
```

Bu makro ichidagi SQL so'rovini parse qilib, uning sintaktik to'g'riligini tekshirardi, bu `macro_rules!` makrosi qila oladigan ishdan ancha murakkabroq. `sql!` makrosi mana bunday aniqlangan bo'lardi:

```rust,ignore
#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream {
```

Bu ta'rif maxsus `derive` makrosining signaturasiga o'xshaydi: qavslar ichidagi tokenlarni olamiz va hosil qilmoqchi bo'lgan kodimizni qaytaramiz.

## Xulosa

Uh! Endi asboblar qutingizda ehtimol ko'p ishlatmaydigan, lekin juda aniq vaziyatlarda borligini biladigan ba'zi Rust imkoniyatlari bor. Bir nechta murakkab mavzuni tanishtirdik, shunda ularga xato xabaridagi takliflarda yoki boshqalarning kodida duch kelganingizda bu tushunchalar va sintaksisni taniy olasiz. Bu bobdan sizni yechimlarga yo'naltiradigan ma'lumotnoma sifatida foydalaning.

Keyin kitob davomida muhokama qilgan hamma narsani amalda qo'llab, yana bir loyiha qilamiz!

[ref]: https://doc.rust-lang.org/reference/macros-by-example.html
[tlborm]: https://veykril.github.io/tlborm/
[syn]: https://crates.io/crates/syn
[quote]: https://crates.io/crates/quote
[syn-docs]: https://docs.rs/syn/2.0/syn/struct.DeriveInput.html
[quote-docs]: https://docs.rs/quote
[decl]: #declarative-macros-with-macro_rules-for-general-metaprogramming

---

[← 20.4. Funksiya va closurelarning ilg'or imkoniyatlari](ch20-04-advanced-functions-and-closures.md) | [Mundarija](README.md) | [21-bob. Yakuniy loyiha: ko'p threadli veb-server yaratish →](ch21-00-final-project-a-web-server.md)
