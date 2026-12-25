# 4.1. Ownership nima?

*Ownership* (egalik) Rust dasturi xotirani qanday boshqarishini belgilaydigan qoidalar to'plami. Hamma dasturlar ishlash davomida kompyuter xotirasidan foydalanishni boshqarishi kerak. Ba'zi tillarda garbage collection bor: dastur ishlayotganda u endi ishlatilmayotgan xotirani muntazam qidirib turadi. Boshqa tillarda dasturchi xotirani o'zi ochiq ajratishi va bo'shatishi kerak. Rust uchinchi yondashuvdan foydalanadi: xotira kompilyator tekshiradigan qoidalar to'plamiga ega ownership tizimi orqali boshqariladi. Qoidalarning birortasi buzilsa, dastur kompilyatsiya bo'lmaydi. Ownershipning hech bir imkoniyati dastur ishlayotganda uni sekinlashtirmaydi.

Ownership ko'plab dasturchilar uchun yangi tushuncha bo'lgani sababli, unga ko'nikish biroz vaqt oladi. Yaxshi tomoni shundaki, Rust va ownership tizimi qoidalari bo'yicha tajribangiz ortgani sari xavfsiz va samarali kod yozish sizga shunchalik tabiiy va oson bo'lib boradi. Bo'shashmang!

Ownershipni tushunganingizda, Rustni o'ziga xos qiladigan imkoniyatlarni tushunish uchun mustahkam poydevorga ega bo'lasiz. Bu bobda ownershipni juda keng tarqalgan ma'lumot tuzilmasi, ya'ni stringlar atrofidagi bir nechta misol orqali o'rganasiz.

> <a id="the-stack-and-the-heap"></a>
>
> ## Stack va heap
>
> Ko'plab dasturlash tillari sizdan stack va heap haqida tez-tez o'ylashni talab qilmaydi. Lekin Rust kabi tizimli dasturlash tilida qiymat stackda yoki heapda turishi til qanday ishlashiga va nega ma'lum qarorlar qabul qilishingiz kerakligiga ta'sir qiladi. Bu bobning keyingi qismida ownershipning ayrim jihatlari stack va heapga bog'lab tasvirlanadi, shuning uchun tayyorgarlik sifatida qisqacha tushuntirish beramiz.
>
> Stack ham, heap ham kodingiz ishlash vaqtida foydalana oladigan xotira qismlari, lekin ular har xil tuzilgan. Stack qiymatlarni qanday tartibda olsa, shu tartibda saqlaydi va teskari tartibda olib tashlaydi. Bu *oxirgi kelgan birinchi ketadi* (last in, first out, LIFO) deb ataladi. Taxlangan likopchalarni tasavvur qiling: yangi likopcha qo'shsangiz, uni uyumning ustiga qo'yasiz, likopcha kerak bo'lsa, ustidan olasiz. O'rtasidan yoki tagidan qo'shish yoki olish bunchalik qulay bo'lmasdi! Ma'lumot qo'shish *stackka qo'yish* (push), ma'lumotni olib tashlash esa *stackdan olish* (pop) deb ataladi. Stackda saqlanadigan hamma ma'lumotning o'lchami ma'lum va o'zgarmas bo'lishi kerak. Kompilyatsiya vaqtida o'lchami noma'lum yoki o'lchami o'zgarishi mumkin bo'lgan ma'lumot esa heapda saqlanishi kerak.
>
> Heap kamroq tartibli: heapga ma'lumot qo'yganingizda, ma'lum miqdorda joy so'raysiz. Xotira ajratuvchi (memory allocator) heapdan yetarlicha katta bo'sh joy topadi, uni band deb belgilaydi va o'sha joyning manzili bo'lgan *pointerni* qaytaradi. Bu jarayon *heapda xotira ajratish* (allocating on the heap) deb ataladi, ba'zan qisqacha *ajratish* deyiladi (qiymatni stackka qo'yish xotira ajratish hisoblanmaydi). Heapga ko'rsatuvchi pointerning o'lchami ma'lum va o'zgarmas bo'lgani uchun uni stackda saqlash mumkin, lekin haqiqiy ma'lumot kerak bo'lganda pointer ko'rsatgan joyga borish kerak. Restoranga kirganingizni tasavvur qiling. Kirganda nechta odam ekaningizni aytasiz, mezbon hammangiz sig'adigan bo'sh stol topib, sizni o'sha yerga boshlab boradi. Guruhingizdan kimdir kechikib kelsa, sizni topish uchun qayerga o'tqazilganingizni so'rashi mumkin.
>
> Stackka qo'yish heapda xotira ajratishdan tezroq, chunki ajratuvchi yangi ma'lumotni saqlash uchun hech qachon joy qidirmaydi: bu joy har doim stackning tepasida. Heapda joy ajratish esa ko'proq ish talab qiladi, chunki ajratuvchi avval ma'lumot sig'adigan yetarlicha katta joy topishi, keyin navbatdagi ajratishga tayyorlanish uchun hisob-kitobni yuritishi kerak.
>
> Heapdagi ma'lumotga murojaat qilish odatda stackdagi ma'lumotga murojaat qilishdan sekinroq, chunki unga borish uchun pointer ortidan yurish kerak. Zamonaviy protsessorlar xotirada kamroq sakrasa, tezroq ishlaydi. O'xshatishni davom ettirsak, restoranda ko'p stoldan buyurtma olayotgan ofitsiantni tasavvur qiling. Bitta stoldagi hamma buyurtmalarni olib, keyin navbatdagi stolga o'tish eng samarali yo'l. A stoldan bitta buyurtma, keyin B stoldan bitta, keyin yana A dan, keyin yana B dan bittadan olish ancha sekin jarayon bo'lardi. Xuddi shuningdek, protsessor ham uzoqdagi (heapda bo'lishi mumkin bo'lganidek) ma'lumot bilan emas, bir-biriga yaqin turgan (stackda bo'lganidek) ma'lumot bilan ishlasa, odatda ishini yaxshiroq bajaradi.
>
> Kodingiz funksiyani chaqirganda, funksiyaga berilgan qiymatlar (jumladan heapdagi ma'lumotga ko'rsatuvchi pointerlar ham bo'lishi mumkin) va funksiyaning lokal o'zgaruvchilari stackka qo'yiladi. Funksiya tugaganda bu qiymatlar stackdan olib tashlanadi.
>
> Kodning qaysi qismlari heapdagi qaysi ma'lumotdan foydalanayotganini kuzatish, heapda takrorlanadigan ma'lumot miqdorini kamaytirish va joy tugab qolmasligi uchun heapdagi ishlatilmayotgan ma'lumotni tozalash: bularning hammasi ownership hal qiladigan muammolar. Ownershipni tushunganingizdan keyin stack va heap haqida tez-tez o'ylashingiz kerak bo'lmaydi. Lekin ownershipning asosiy maqsadi heapdagi ma'lumotni boshqarish ekanini bilish uning nega aynan shunday ishlashini tushunishga yordam beradi.

## Ownership qoidalari

Avval ownership qoidalarini ko'rib chiqamiz. Ularni ko'rsatib beradigan misollar ustida ishlayotganda bu qoidalarni yodda tuting:

- Rustdagi har bir qiymatning *egasi* (owner) bor.
- Bir vaqtning o'zida faqat bitta ega bo'lishi mumkin.
- Ega scopedan chiqqanda, qiymat drop qilinadi (tashlab yuboriladi).

## O'zgaruvchining ko'rinish sohasi (scope)

Rustning asosiy sintaksisidan o'tib oldik, endi misollarga har safar `fn main() {` kodini qo'shmaymiz. Shuning uchun birga yozib borayotgan bo'lsangiz, quyidagi misollarni `main` funksiyasi ichiga o'zingiz joylang. Natijada misollarimiz biroz ixchamroq bo'ladi va biz shablon kodga emas, muhim tafsilotlarga e'tibor bera olamiz.

Ownershipning birinchi misoli sifatida ba'zi o'zgaruvchilarning scopeini ko'rib chiqamiz. *Scope* (ko'rinish sohasi) dasturda biror element yaroqli bo'lgan oraliq. Mana bu o'zgaruvchini olaylik:

```rust
let s = "hello";
```

`s` o'zgaruvchisi string literalga ishora qiladi, bunda string qiymati dasturimiz matniga qotirib yozilgan. O'zgaruvchi e'lon qilingan joyidan joriy scope oxirigacha yaroqli. 4-1-listingda `s` o'zgaruvchisi qayerda yaroqli bo'lishini izohlarda ko'rsatgan dastur berilgan.

```rust
    {                      // s bu yerda yaroqsiz, chunki u hali e'lon qilinmagan
        let s = "hello";   // s shu joydan boshlab yaroqli

        // s bilan biror ish qilamiz
    }                      // bu scope tugadi va s endi yaroqsiz
```

*4-1-listing: O'zgaruvchi va u yaroqli bo'lgan scope*

Boshqacha aytganda, bu yerda ikkita muhim payt bor:

- `s` scopega *kirganda* yaroqli bo'ladi.
- U scopedan *chiqquncha* yaroqli bo'lib qoladi.

Hozircha scope va o'zgaruvchilar qachon yaroqli bo'lishi orasidagi bog'liqlik boshqa dasturlash tillaridagiga o'xshaydi. Endi bu tushunchaning ustiga `String` turini qo'shamiz.

## `String` turi

Ownership qoidalarini ko'rsatish uchun 3-bobning [“Ma'lumot turlari”][data-types] bo'limida ko'rganlarimizdan murakkabroq ma'lumot turi kerak. Avval ko'rgan turlarning o'lchami ma'lum, ularni stackda saqlash va scopei tugaganda stackdan olib tashlash mumkin. Kodning boshqa qismi shu qiymatni boshqa scopeda ishlatishi kerak bo'lsa, ularni tez va oson nusxalab, yangi, mustaqil instance hosil qilsa bo'ladi. Lekin biz heapda saqlanadigan ma'lumotni ko'rib chiqmoqchimiz va Rust bu ma'lumotni qachon tozalashni qanday bilishini o'rganmoqchimiz, `String` turi esa bunga ajoyib misol.

E'tiborni `String` ning ownershipga aloqador qismlariga qaratamiz. Bu jihatlar standart kutubxona taqdim etgan yoki siz yaratgan boshqa murakkab ma'lumot turlariga ham tegishli. `String` ning ownershipga aloqasi yo'q jihatlarini [8-bobda][ch8] muhokama qilamiz.

String literallarni allaqachon ko'rdik, ularda string qiymati dasturimizga qotirib yozilgan bo'ladi. String literallar qulay, lekin matn ishlatmoqchi bo'lgan har qanday vaziyatga mos kelavermaydi. Buning bir sababi, ular o'zgarmas. Yana bir sababi, kodni yozayotganimizda hamma string qiymatlari ham ma'lum bo'lavermaydi: masalan, foydalanuvchi kiritgan ma'lumotni olib, saqlamoqchi bo'lsak-chi? Aynan shunday vaziyatlar uchun Rustda `String` turi bor. Bu tur heapda ajratilgan ma'lumotni boshqaradi, shuning uchun kompilyatsiya vaqtida hajmi bizga noma'lum bo'lgan matnni saqlay oladi. `from` funksiyasi yordamida string literaldan `String` yaratish mumkin, mana bunday:

```rust
let s = String::from("hello");
```

Qo'sh ikki nuqta `::` operatori bu `from` funksiyasini `string_from` kabi nom bilan atash o'rniga, uni `String` turining nomlar fazosiga (namespace) joylash imkonini beradi. Bu sintaksisni 5-bobning [“Metodlar”][methods] bo'limida hamda modullardagi nomlar fazosi haqida gaplashganda 7-bobning [“Modul daraxtidagi elementga murojaat qilish yo'llari”][paths-module-tree] bo'limida batafsilroq muhokama qilamiz.

Bunday stringni o'zgartirish *mumkin*:

```rust
    let mut s = String::from("hello");

    s.push_str(", world!"); // push_str() Stringga literal qo'shadi

    println!("{s}"); // bu `hello, world!` ni chiqaradi
```

Xo'sh, bu yerda qanday farq bor? Nega `String` ni o'zgartirish mumkin-u, literallarni yo'q? Farq bu ikki tur xotira bilan qanday ishlashida.

## Xotira va uni ajratish

String literal holatida uning tarkibini kompilyatsiya vaqtida bilamiz, shuning uchun matn to'g'ridan-to'g'ri yakuniy bajariladigan faylga qotirib yoziladi. String literallar shuning uchun tez va samarali. Lekin bu xususiyatlar faqat string literalning o'zgarmasligidan kelib chiqadi. Afsuski, kompilyatsiya vaqtida o'lchami noma'lum bo'lgan va dastur ishlayotganda o'lchami o'zgarishi mumkin bo'lgan har bir matn uchun binary faylga bir bo'lak xotira joylab qo'yolmaymiz.

`String` turida esa o'zgaruvchan, uzayadigan matnni qo'llab-quvvatlash uchun uning tarkibini saqlash maqsadida heapda kompilyatsiya vaqtida noma'lum bo'lgan miqdorda xotira ajratishimiz kerak. Bu shuni anglatadi:

- Xotira ishlash vaqtida xotira ajratuvchidan so'ralishi kerak.
- `String` bilan ishimiz tugaganda bu xotirani ajratuvchiga qaytarish yo'li kerak.

Birinchi qismini o'zimiz bajaramiz: `String::from` ni chaqirganimizda, uning implementatsiyasi o'ziga kerakli xotirani so'raydi. Bu dasturlash tillarida deyarli hamma joyda shunday.

Ikkinchi qismi esa boshqacha. *Garbage collector (GC)* bor tillarda GC endi ishlatilmayotgan xotirani kuzatib boradi va tozalaydi, biz bu haqda o'ylashimiz shart emas. GC bo'lmagan aksariyat tillarda esa xotira endi ishlatilmayotganini aniqlash va xuddi uni so'raganimizdek, uni ochiq bo'shatadigan kodni chaqirish bizning mas'uliyatimiz. Buni to'g'ri bajarish tarixan qiyin dasturlash muammosi bo'lib kelgan. Unutsak, xotirani isrof qilamiz. Juda erta qilsak, yaroqsiz o'zgaruvchiga ega bo'lamiz. Ikki marta qilsak, bu ham bug. Aynan bitta `allocate` ni aynan bitta `free` bilan juftlashimiz kerak.

Rust boshqa yo'ldan boradi: xotiraga egalik qiladigan o'zgaruvchi scopedan chiqishi bilan xotira avtomatik qaytariladi. 4-1-listingdagi scope misolining string literal o'rniga `String` ishlatilgan versiyasi:

```rust
    {
        let s = String::from("hello"); // s shu joydan boshlab yaroqli

        // s bilan biror ish qilamiz
    }                                  // bu scope tugadi va s endi
                                       // yaroqsiz
```

`String` ga kerak bo'lgan xotirani ajratuvchiga qaytarishimiz mumkin bo'lgan tabiiy payt bor: `s` scopedan chiqqanda. O'zgaruvchi scopedan chiqqanda, Rust biz uchun maxsus funksiyani chaqiradi. Bu funksiya `drop` deb ataladi va `String` muallifi xotirani qaytaradigan kodni shu yerga joylashi mumkin. Rust `drop` ni yopuvchi jingalak qavsda avtomatik chaqiradi.

> Eslatma: C++ da elementning hayoti oxirida resurslarni bo'shatishning bu patterni ba'zan *Resource Acquisition Is Initialization (RAII)* deb ataladi. RAII patternlaridan foydalangan bo'lsangiz, Rustdagi `drop` funksiyasi sizga tanish tuyuladi.

Bu pattern Rust kodi yozilishiga chuqur ta'sir ko'rsatadi. Hozir u oddiy ko'rinishi mumkin, lekin heapda ajratgan ma'lumotimizdan bir nechta o'zgaruvchi foydalanishini xohlagan murakkabroq vaziyatlarda kodning xatti-harakati kutilmagan bo'lishi mumkin. Hozir shunday vaziyatlarning ba'zilarini ko'rib chiqamiz.

<a id="variables-and-data-interacting-with-move"></a>

### O'zgaruvchi va ma'lumotlar: ko'chirish (move)

Rustda bir nechta o'zgaruvchi bir xil ma'lumot bilan har xil usulda ishlashi mumkin. 4-2-listingda butun son bilan misol ko'rsatilgan.

```rust
    let x = 5;
    let y = x;
```

*4-2-listing: `x` o'zgaruvchisidagi butun son qiymatini `y` ga berish*

Bu nima qilishini taxmin qila olsak kerak: “`5` qiymatini `x` ga bog'la, keyin `x` dagi qiymatdan nusxa olib, uni `y` ga bog'la”. Endi bizda `x` va `y` degan ikkita o'zgaruvchi bor va ikkalasi ham `5` ga teng. Haqiqatan ham shunday bo'ladi, chunki butun sonlar o'lchami ma'lum va o'zgarmas oddiy qiymatlar va bu ikkita `5` qiymati stackka qo'yiladi.

Endi `String` li versiyani ko'ramiz:

```rust
    let s1 = String::from("hello");
    let s2 = s1;
```

Bu juda o'xshash ko'rinadi, shuning uchun u ham xuddi shunday ishlaydi, ya'ni ikkinchi qator `s1` dagi qiymatdan nusxa olib, uni `s2` ga bog'laydi deb o'ylashimiz mumkin. Lekin aslida unchalik ham bunday emas.

Ichkarida `String` bilan nima sodir bo'layotganini ko'rish uchun 4-1-rasmga qarang. `String` chap tomonda ko'rsatilgan uch qismdan iborat: string tarkibi saqlanadigan xotiraga ko'rsatuvchi pointer, uzunlik va sig'im. Bu ma'lumotlar guruhi stackda saqlanadi. O'ng tomonda heapdagi string tarkibi saqlanadigan xotira turibdi.

<img src="img/trpl04-01.svg" width="50%" alt="Ikki jadval: birinchi jadvalda s1 ning stackdagi ko'rinishi bor, u uzunlik (5), sig'im (5) va ikkinchi jadvaldagi birinchi qiymatga ko'rsatuvchi pointerdan iborat. Ikkinchi jadvalda string ma'lumotining heapdagi ko'rinishi baytma-bayt berilgan.">

*4-1-rasm: `s1` ga bog'langan `"hello"` qiymatli `String` ning xotiradagi ko'rinishi*

Uzunlik `String` tarkibi hozir necha bayt xotira ishlatayotganini bildiradi. Sig'im esa `String` ajratuvchidan jami necha bayt xotira olganini bildiradi. Uzunlik va sig'im orasidagi farq muhim, lekin bu yerda emas, shuning uchun hozircha sig'imga e'tibor bermasangiz ham bo'ladi.

`s1` ni `s2` ga berganimizda, `String` ma'lumoti nusxalanadi, ya'ni stackda turgan pointer, uzunlik va sig'imdan nusxa olamiz. Pointer ko'rsatayotgan heapdagi ma'lumotdan nusxa olmaymiz. Boshqacha aytganda, ma'lumotning xotiradagi ko'rinishi 4-2-rasmdagidek bo'ladi.

<img src="img/trpl04-02.svg" width="50%" alt="Uch jadval: s1 va s2 jadvallari mos ravishda shu stringlarning stackdagi ko'rinishini ifodalaydi va ikkalasi ham heapdagi bir xil string ma'lumotiga ko'rsatib turibdi.">

*4-2-rasm: `s1` ning pointeri, uzunligi va sig'imidan nusxa olgan `s2` o'zgaruvchisining xotiradagi ko'rinishi*

Xotira 4-3-rasmdagidek *ko'rinmaydi*. Rust heapdagi ma'lumotdan ham nusxa olganida, xotira o'sha rasmdagidek bo'lardi. Rust shunday qilganida va heapdagi ma'lumot katta bo'lganida, `s2 = s1` amali ishlash vaqtidagi tezlik jihatidan juda qimmatga tushishi mumkin edi.

<img src="img/trpl04-03.svg" width="50%" alt="To'rt jadval: ikkitasi s1 va s2 ning stackdagi ma'lumotini ifodalaydi va har biri heapdagi string ma'lumotining o'z nusxasiga ko'rsatadi.">

*4-3-rasm: Rust heapdagi ma'lumotdan ham nusxa olganida, `s2 = s1` qilishi mumkin bo'lgan boshqa variant*

Avvalroq o'zgaruvchi scopedan chiqqanda Rust avtomatik ravishda `drop` funksiyasini chaqirishini va o'sha o'zgaruvchining heapdagi xotirasini tozalashini aytgan edik. Lekin 4-2-rasmda ikkala ma'lumot pointeri ham bir joyga ko'rsatib turibdi. Bu muammo: `s2` va `s1` scopedan chiqqanda, ikkalasi ham bir xil xotirani bo'shatishga urinadi. Bu *ikki marta bo'shatish* (double free) xatosi deb ataladi va oldin aytib o'tgan xotira xavfsizligi buglaridan biri. Xotirani ikki marta bo'shatish xotira buzilishiga olib kelishi mumkin, bu esa xavfsizlik zaifliklarini keltirib chiqarishi mumkin.

Xotira xavfsizligini ta'minlash uchun `let s2 = s1;` qatoridan keyin Rust `s1` ni endi yaroqli deb hisoblamaydi. Shuning uchun `s1` scopedan chiqqanda Rust hech narsani bo'shatishi shart emas. `s2` yaratilgandan keyin `s1` dan foydalanmoqchi bo'lsangiz nima bo'lishiga qarang, bu ishlamaydi:

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
```

Quyidagiga o'xshash xato olasiz, chunki Rust yaroqsiz bo'lgan o'zgaruvchidan foydalanishingizga yo'l qo'ymaydi:

```console
$ cargo run
   Compiling ownership v0.1.0 (file:///projects/ownership)
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:5:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `ownership` (bin "ownership") due to 1 previous error
```

Boshqa tillar bilan ishlaganda *sayoz nusxa* (shallow copy) va *chuqur nusxa* (deep copy) atamalarini eshitgan bo'lsangiz, ma'lumotning o'zidan nusxa olmasdan pointer, uzunlik va sig'imdan nusxa olish sayoz nusxa olishga o'xshab tuyulsa kerak. Lekin Rust birinchi o'zgaruvchini yaroqsiz ham qilgani uchun bu sayoz nusxa emas, *ko'chirish* (move) deb ataladi. Bu misolda `s1` `s2` ga *ko'chirildi* deymiz. Demak, aslida sodir bo'ladigan narsa 4-4-rasmda ko'rsatilgan.

<img src="img/trpl04-04.svg" width="50%" alt="Uch jadval: s1 va s2 jadvallari mos ravishda shu stringlarning stackdagi ko'rinishini ifodalaydi va ikkalasi ham heapdagi bir xil string ma'lumotiga ko'rsatib turibdi. s1 jadvali kulrang qilib qo'yilgan, chunki s1 endi yaroqli emas, heapdagi ma'lumotga faqat s2 orqali murojaat qilish mumkin.">

*4-4-rasm: `s1` yaroqsiz qilingandan keyin xotiradagi ko'rinish*

Bu muammomizni hal qiladi! Faqat `s2` yaroqli bo'lgani uchun u scopedan chiqqanda xotirani yolg'iz o'zi bo'shatadi va ish tamom.

Bundan tashqari, bundan dizayndagi bir qaror ham kelib chiqadi: Rust hech qachon ma'lumotingizdan avtomatik ravishda “chuqur” nusxa olmaydi. Shuning uchun har qanday *avtomatik* nusxalashni ishlash vaqtidagi tezlik jihatidan arzon deb hisoblash mumkin.

### Scope va qiymat berish

Scope, ownership va xotirani `drop` funksiyasi orqali bo'shatish orasidagi bog'liqlikda buning teskarisi ham to'g'ri. Mavjud o'zgaruvchiga butunlay yangi qiymat berganingizda, Rust `drop` ni chaqiradi va asl qiymatning xotirasini darhol bo'shatadi. Masalan, mana bu kodni ko'ring:

```rust
    let mut s = String::from("hello");
    s = String::from("ahoy");

    println!("{s}, world!");
```

Avval `s` o'zgaruvchisini e'lon qilib, uni `"hello"` qiymatli `String` ga bog'laymiz. Keyin darhol `"ahoy"` qiymatli yangi `String` yaratib, uni `s` ga beramiz. Shu paytda heapdagi asl qiymatga hech narsa ishora qilmaydi. 4-5-rasm endi stack va heapdagi ma'lumotni ko'rsatadi:

<img src="img/trpl04-05.svg" width="50%" alt="Bitta jadval stackdagi string qiymatini ifodalaydi va heapdagi ikkinchi string ma'lumotiga (ahoy) ko'rsatadi. Asl string ma'lumoti (hello) kulrang qilib qo'yilgan, chunki unga endi murojaat qilib bo'lmaydi.">

*4-5-rasm: boshlang'ich qiymat butunlay almashtirilgandan keyin xotiradagi ko'rinish*

Shunday qilib, asl string darhol scopedan chiqadi. Rust u uchun `drop` funksiyasini ishga tushiradi va uning xotirasi shu zahoti bo'shatiladi. Oxirida qiymatni chiqarsak, u `"ahoy, world!"` bo'ladi.

<a id="variables-and-data-interacting-with-clone"></a>

### O'zgaruvchi va ma'lumotlar: klonlash (clone)

Agar chindan ham `String` ning faqat stackdagi ma'lumotidan emas, heapdagi ma'lumotidan ham *chuqur nusxa* olmoqchi bo'lsak, `clone` deb ataladigan keng tarqalgan metoddan foydalanishimiz mumkin. Metod sintaksisini 5-bobda muhokama qilamiz, lekin metodlar ko'plab dasturlash tillarida uchraydigan imkoniyat bo'lgani uchun ularni oldin ko'rgan bo'lsangiz kerak.

`clone` metodining amaldagi misoli:

```rust
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
```

Bu bemalol ishlaydi va 4-3-rasmda ko'rsatilgan xatti-harakatni ochiq hosil qiladi, bunda heapdagi ma'lumot haqiqatan ham *nusxalanadi*.

`clone` chaqiruvini ko'rganingizda, qandaydir kod bajarilayotganini va u qimmatga tushishi mumkinligini bilasiz. Bu shu yerda boshqacha narsa sodir bo'layotganining ko'rinadigan belgisi.

<a id="stack-only-data-copy"></a>

### Faqat stackdagi ma'lumotlar: nusxalash (copy)

Hali gapirmagan yana bir nozik jihat bor. Butun sonlardan foydalanadigan mana bu kod (bir qismi 4-2-listingda ko'rsatilgan) ishlaydi va to'g'ri:

```rust
    let x = 5;
    let y = x;

    println!("x = {x}, y = {y}");
```

Lekin bu kod hozirgina o'rganganimizga zid keladigandek: `clone` ni chaqirmadik, lekin `x` hali ham yaroqli va `y` ga ko'chirilmadi.

Buning sababi shuki, butun sonlar kabi kompilyatsiya vaqtida o'lchami ma'lum turlar to'liq stackda saqlanadi, shuning uchun haqiqiy qiymatlardan nusxa olish tez bajariladi. Demak, `y` o'zgaruvchisini yaratganimizdan keyin `x` ning yaroqli bo'lishiga to'sqinlik qilishning sababi yo'q. Boshqacha aytganda, bu yerda chuqur va sayoz nusxa orasida farq yo'q, shuning uchun `clone` ni chaqirish odatdagi sayoz nusxalashdan boshqacha ish qilmaydi va uni yozmasak ham bo'ladi.

Rustda `Copy` traiti deb ataladigan maxsus annotatsiya bor. Uni butun sonlar kabi stackda saqlanadigan turlarga qo'yish mumkin (traitlar haqida [10-bobda][traits] batafsilroq gaplashamiz). Tur `Copy` traitini implement qilsa, undan foydalanadigan o'zgaruvchilar ko'chirilmaydi, balki oddiygina nusxalanadi, shuning uchun boshqa o'zgaruvchiga berilgandan keyin ham yaroqli bo'lib qoladi.

Turning o'zi yoki uning biror qismi `Drop` traitini implement qilgan bo'lsa, Rust turga `Copy` annotatsiyasini qo'yishga ruxsat bermaydi. Qiymat scopedan chiqqanda turga maxsus biror ish kerak bo'lsa-yu, biz unga `Copy` annotatsiyasini qo'shsak, kompilyatsiya xatosini olamiz. Traitni implement qilish uchun turingizga `Copy` annotatsiyasini qanday qo'shishni C ilovadagi [“Derive qilinadigan traitlar”][derivable-traits] bo'limidan bilib oling.

Xo'sh, qaysi turlar `Copy` traitini implement qiladi? Ishonch hosil qilish uchun tegishli turning hujjatlarini tekshirish mumkin, lekin umumiy qoida shunday: oddiy skalyar qiymatlarning har qanday guruhi `Copy` ni implement qilishi mumkin, xotira ajratishni talab qiladigan yoki biror resurs hisoblangan hech narsa esa `Copy` ni implement qila olmaydi. `Copy` ni implement qiladigan turlarning ba'zilari:

- `u32` kabi hamma butun son turlari.
- `true` va `false` qiymatlari bor mantiqiy tur `bool`.
- `f64` kabi hamma suzuvchi nuqtali turlar.
- Belgi turi `char`.
- Tuplelar, agar ularda faqat o'zi ham `Copy` ni implement qiladigan turlar bo'lsa. Masalan, `(i32, i32)` `Copy` ni implement qiladi, `(i32, String)` esa yo'q.

## Ownership va funksiyalar

Funksiyaga qiymat berish mexanikasi o'zgaruvchiga qiymat berishga o'xshaydi. Funksiyaga o'zgaruvchi berilganda, xuddi qiymat berishdagi kabi, u ko'chiriladi yoki nusxalanadi. 4-3-listingda o'zgaruvchilar qayerda scopega kirishi va undan chiqishini ko'rsatadigan izohlar bilan misol berilgan.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let s = String::from("hello");  // s scopega kiradi

    takes_ownership(s);             // s ning qiymati funksiyaga ko'chadi...
                                    // ... va shuning uchun bu yerda endi yaroqsiz

    let x = 5;                      // x scopega kiradi

    makes_copy(x);                  // i32 Copy traitini implement qilgani uchun
                                    // x funksiyaga KO'CHMAYDI,
                                    // demak, undan keyin ham foydalanish mumkin.

} // Bu yerda x, keyin s scopedan chiqadi. Biroq s ning qiymati ko'chirilgani
  // uchun hech qanday alohida narsa bo'lmaydi.

fn takes_ownership(some_string: String) { // some_string scopega kiradi
    println!("{some_string}");
} // Bu yerda some_string scopedan chiqadi va `drop` chaqiriladi. Uning
  // xotirasi bo'shatiladi.

fn makes_copy(some_integer: i32) { // some_integer scopega kiradi
    println!("{some_integer}");
} // Bu yerda some_integer scopedan chiqadi. Alohida narsa bo'lmaydi.
```

*4-3-listing: Ownership va scope izohlar bilan ko'rsatilgan funksiyalar*

`takes_ownership` chaqiruvidan keyin `s` dan foydalanmoqchi bo'lsak, Rust kompilyatsiya xatosini beradi. Bu statik tekshiruvlar bizni xatolardan himoya qiladi. `main` ga `s` va `x` dan foydalanadigan kod qo'shib, ularni qayerda ishlatish mumkinligini va ownership qoidalari qayerda bunga to'sqinlik qilishini ko'rib chiqing.

## Qaytariladigan qiymatlar va scope

Qiymat qaytarish ham ownershipni uzatishi mumkin. 4-4-listingda 4-3-listingdagiga o'xshash izohlar bilan biror qiymat qaytaradigan funksiya misoli ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let s1 = gives_ownership();        // gives_ownership qaytaradigan
                                       // qiymatini s1 ga ko'chiradi

    let s2 = String::from("hello");    // s2 scopega kiradi

    let s3 = takes_and_gives_back(s2); // s2 takes_and_gives_back ga
                                       // ko'chiriladi, u esa qaytaradigan
                                       // qiymatini s3 ga ko'chiradi
} // Bu yerda s3 scopedan chiqadi va drop qilinadi. s2 ko'chirilgan, unga
  // hech narsa bo'lmaydi. s1 scopedan chiqadi va drop qilinadi.

fn gives_ownership() -> String {       // gives_ownership qaytaradigan
                                       // qiymatini uni chaqirgan
                                       // funksiyaga ko'chiradi

    let some_string = String::from("yours"); // some_string scopega kiradi

    some_string                        // some_string qaytariladi va
                                       // chaqiruvchi funksiyaga
                                       // ko'chib chiqadi
}

// Bu funksiya String oladi va String qaytaradi.
fn takes_and_gives_back(a_string: String) -> String {
    // a_string scopega
    // kiradi

    a_string  // a_string qaytariladi va chaqiruvchi funksiyaga ko'chib chiqadi
}
```

*4-4-listing: Qaytariladigan qiymatlarning ownershipini uzatish*

O'zgaruvchining ownershipi har safar bir xil qoidaga bo'ysunadi: qiymatni boshqa o'zgaruvchiga berish uni ko'chiradi. Heapda ma'lumoti bor o'zgaruvchi scopedan chiqqanda, ma'lumotning ownershipi boshqa o'zgaruvchiga ko'chirilmagan bo'lsa, qiymat `drop` orqali tozalanadi.

Bu ishlasa ham, har bir funksiyada ownershipni olib, keyin qaytarish biroz zerikarli. Funksiya qiymatdan foydalansin, lekin ownershipni olmasin desak-chi? Funksiyaga bergan narsamizni qayta ishlatmoqchi bo'lsak, uni qaytarib olishimiz kerakligi ancha noqulay, ayniqsa funksiya tanasidan chiqqan va qaytarmoqchi bo'lgan boshqa ma'lumotlar ham bo'lsa.

Rust 4-5-listingda ko'rsatilganidek, tuple yordamida bir nechta qiymat qaytarishga imkon beradi.

**Fayl nomi: src/main.rs**

```rust
fn main() {
    let s1 = String::from("hello");

    let (s2, len) = calculate_length(s1);

    println!("The length of '{s2}' is {len}.");
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len(); // len() String uzunligini qaytaradi

    (s, length)
}
```

*4-5-listing: Parametrlarning ownershipini qaytarish*

Lekin bu keng tarqalgan bo'lishi kerak bo'lgan tushuncha uchun ortiqcha rasmiyatchilik va ko'p ish. Baxtimizga, Rustda ownershipni uzatmasdan qiymatdan foydalanish imkoniyati bor: referencelar.

[data-types]: ch03-02-data-types.md#data-types
[ch8]: ch08-02-strings.md
[traits]: ch10-02-traits.md
[derivable-traits]: appendix-03-derivable-traits.md
[methods]: ch05-03-method-syntax.md#methods
[paths-module-tree]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.md

---

[← 4-bob. Ownershipni tushunish](ch04-00-understanding-ownership.md) | [Mundarija](README.md) | [4.2. Referencelar va borrowing →](ch04-02-references-and-borrowing.md)
