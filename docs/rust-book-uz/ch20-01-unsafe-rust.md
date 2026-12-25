# 20.1. Unsafe Rust

Shu paytgacha muhokama qilgan hamma kodimizda Rustning xotira xavfsizligi kafolatlari kompilyatsiya vaqtida ta'minlangan edi. Biroq Rust ichida bu xotira xavfsizligi kafolatlarini ta'minlamaydigan ikkinchi til yashiringan: u *unsafe Rust* deb ataladi va oddiy Rust kabi ishlaydi, lekin bizga qo'shimcha super imkoniyatlar beradi.

Unsafe Rust mavjudligining sababi shuki, statik tahlil tabiatan ehtiyotkor. Kompilyator kod kafolatlarga amal qiladimi-yo'qmi, aniqlashga harakat qilganda, ba'zi yaroqsiz dasturlarni qabul qilgandan ko'ra, ba'zi yaroqli dasturlarni rad etgani yaxshiroq. Kod to'g'ri bo'lishi *mumkin* bo'lsa ham, Rust kompilyatorida ishonch hosil qilish uchun yetarli ma'lumot bo'lmasa, u kodni rad etadi. Bunday hollarda kompilyatorga “Menga ishon, nima qilayotganimni bilaman” deyish uchun unsafe koddan foydalanishingiz mumkin. Biroq ogohlantiramiz, unsafe Rustdan foydalanish xavfi o'z zimmangizda: unsafe koddan noto'g'ri foydalansangiz, xotira xavfsizligi buzilishi, masalan, null pointerni dereference qilish sababli muammolar yuzaga kelishi mumkin.

Rustning unsafe “ikkinchi qiyofasi” borligining yana bir sababi shuki, kompyuter uskunasining o'zi tabiatan xavfsiz emas. Rust unsafe amallarni bajarishingizga yo'l qo'ymaganida, ba'zi vazifalarni bajara olmas edingiz. Rust past darajadagi tizim dasturlash bilan, masalan, operatsion tizim bilan to'g'ridan-to'g'ri ishlash yoki hatto o'z operatsion tizimingizni yozish bilan shug'ullanish imkonini berishi kerak. Past darajadagi tizim dasturlash bilan ishlash tilning maqsadlaridan biri. Unsafe Rust bilan nima qila olishimizni va buni qanday qilishni ko'rib chiqamiz.

## Unsafe super imkoniyatlari

Unsafe Rustga o'tish uchun `unsafe` kalit so'zini yozing va keyin unsafe kod joylashadigan yangi blok boshlang. Unsafe Rustda xavfsiz Rustda qila olmaydigan beshta amalni bajara olasiz, ularni *unsafe super imkoniyatlar* deb ataymiz. Bu super imkoniyatlar mana bular:

1. Raw pointerni dereference qilish.
1. Unsafe funksiya yoki metodni chaqirish.
1. O'zgaruvchan static o'zgaruvchini o'qish yoki o'zgartirish.
1. Unsafe traitni implement qilish.
1. `union` larning maydonlariga murojaat qilish.

`unsafe` borrow checkerni o'chirmasligini va Rustning boshqa xavfsizlik tekshiruvlarini bekor qilmasligini tushunish muhim: unsafe kodda referencedan foydalansangiz, u baribir tekshiriladi. `unsafe` kalit so'zi sizga faqat kompilyator xotira xavfsizligi bo'yicha tekshirmaydigan shu beshta imkoniyatdan foydalanishga ruxsat beradi. Unsafe blok ichida ham ma'lum darajadagi xavfsizlik saqlanadi.

Bundan tashqari, `unsafe` so'zi blok ichidagi kod albatta xavfli yoki unda aniq xotira xavfsizligi muammolari bo'ladi degani emas: maqsad shuki, siz dasturchi sifatida `unsafe` blok ichidagi kod xotiraga to'g'ri murojaat qilishini ta'minlaysiz.

Hamma xato qilishi mumkin, lekin bu beshta unsafe amal `unsafe` bilan belgilangan bloklar ichida bo'lishi talab qilingani uchun, xotira xavfsizligiga oid har qanday xato `unsafe` blok ichida ekanini bilasiz. `unsafe` bloklarni kichik saqlang; keyinroq xotira buglarini tekshirayotganda bundan xursand bo'lasiz.

Unsafe kodni imkon qadar ajratib qo'yish uchun bunday kodni xavfsiz abstraksiya ichiga joylab, xavfsiz API taqdim etgan ma'qul, buni bobda keyinroq unsafe funksiyalar va metodlarni ko'rib chiqqanimizda muhokama qilamiz. Standart kutubxonaning ba'zi qismlari tekshiruvdan o'tgan unsafe kod ustidagi xavfsiz abstraksiyalar sifatida yozilgan. `unsafe` kod bilan yozilgan funksionallikdan siz yoki foydalanuvchilaringiz ko'p joyda foydalanmoqchi bo'lishi mumkin. Uni xavfsiz abstraksiyaga o'rasangiz, `unsafe` shu joylarning hammasiga tarqalib ketmaydi, chunki xavfsiz abstraksiyadan foydalanish xavfsiz.

Beshta unsafe super imkoniyatning har birini navbat bilan ko'rib chiqamiz. Unsafe kodga xavfsiz interfeys beradigan ba'zi abstraksiyalarni ham ko'ramiz.

## Raw pointerni dereference qilish

4-bobning [“Osilib qolgan (dangling) referencelar”][dangling-references] bo'limida kompilyator referencelar har doim yaroqli bo'lishini ta'minlashini aytgan edik. Unsafe Rustda referencelarga o'xshaydigan, *raw pointerlar* deb ataladigan ikkita yangi tur bor. Referencelar kabi, raw pointerlar ham o'zgarmas yoki o'zgaruvchan bo'lishi mumkin va mos ravishda `*const T` va `*mut T` deb yoziladi. Yulduzcha dereference operatori emas; u tur nomining qismi. Raw pointerlar kontekstida *o'zgarmas* so'zi pointer dereference qilingandan keyin unga to'g'ridan-to'g'ri qiymat berib bo'lmasligini anglatadi.

Referencelar va smart pointerlardan farqli ravishda, raw pointerlar:

- Bir xil joyga ham o'zgarmas, ham o'zgaruvchan pointer yoki bir nechta o'zgaruvchan pointer bo'lib, borrowing qoidalariga amal qilmasligi mumkin
- Yaroqli xotirani ko'rsatishi kafolatlanmagan
- Null bo'lishi mumkin
- Hech qanday avtomatik tozalashni implement qilmaydi

Rust bu kafolatlarni ta'minlashidan voz kechsangiz, kafolatlangan xavfsizlik evaziga ko'proq tezlikka yoki Rustning kafolatlari amal qilmaydigan boshqa til yoki uskuna bilan ishlash imkoniyatiga ega bo'lasiz.

20-1-listingda o'zgarmas va o'zgaruvchan raw pointerni qanday yaratish ko'rsatilgan.

```rust
    let mut num = 5;

    let r1 = &raw const num;
    let r2 = &raw mut num;
```

*20-1-listing: Raw borrow operatorlari bilan raw pointerlar yaratish*

E'tibor bering, bu kodda `unsafe` kalit so'zini ishlatmadik. Raw pointerlarni xavfsiz kodda yarata olamiz; birozdan keyin ko'radiganingizdek, faqat ularni unsafe blokdan tashqarida dereference qila olmaymiz.

Raw pointerlarni raw borrow operatorlari yordamida yaratdik: `&raw const num` ifodasi `*const i32` turidagi o'zgarmas raw pointerni, `&raw mut num` ifodasi esa `*mut i32` turidagi o'zgaruvchan raw pointerni yaratadi. Ularni to'g'ridan-to'g'ri lokal o'zgaruvchidan yaratganimiz uchun, aynan shu raw pointerlar yaroqli ekanini bilamiz, lekin har qanday raw pointer haqida bunday deb taxmin qila olmaymiz.

Buni ko'rsatish uchun endi yaroqliligiga unchalik ishona olmaydigan raw pointerimizni yaratamiz, buning uchun raw borrow operatoridan foydalanish o'rniga qiymatni `as` kalit so'zi bilan boshqa turga o'tkazamiz. 20-2-listingda xotiradagi ixtiyoriy joyga raw pointer qanday yaratilishi ko'rsatilgan. Ixtiyoriy xotiradan foydalanishga urinish aniqlanmagan xatti-harakat: u manzilda ma'lumot bo'lishi ham, bo'lmasligi ham mumkin, kompilyator kodni xotiraga murojaat bo'lmaydigan qilib optimallashtirishi mumkin yoki dastur segmentatsiya xatosi (segmentation fault) bilan to'xtashi mumkin. Odatda bunday kod yozishga jiddiy sabab yo'q, ayniqsa buning o'rniga raw borrow operatoridan foydalanish mumkin bo'lgan hollarda, lekin bunday yozish mumkin.

```rust
    let address = 0x012345usize;
    let r = address as *const i32;
```

*20-2-listing: Ixtiyoriy xotira manziliga raw pointer yaratish*

Eslang, raw pointerlarni xavfsiz kodda yarata olamiz, lekin raw pointerlarni dereference qilib, ular ko'rsatadigan ma'lumotni o'qiy olmaymiz. 20-3-listingda raw pointerga dereference operatori `*` ni qo'llaymiz, buning uchun `unsafe` blok kerak.

```rust
    let mut num = 5;

    let r1 = &raw const num;
    let r2 = &raw mut num;

    unsafe {
        println!("r1 is: {}", *r1);
        println!("r2 is: {}", *r2);
    }
```

*20-3-listing: `unsafe` blok ichida raw pointerlarni dereference qilish*

Pointer yaratishning zarari yo'q; faqat u ko'rsatadigan qiymatga murojaat qilishga harakat qilganimizda yaroqsiz qiymatga duch kelib qolishimiz mumkin.

Yana e'tibor bering, 20-1 va 20-3-listinglarda bir xil xotira joyini, ya'ni `num` saqlanadigan joyni ko'rsatadigan `*const i32` va `*mut i32` raw pointerlarini yaratdik. Buning o'rniga `num` ga o'zgarmas va o'zgaruvchan reference yaratishga harakat qilganimizda, kod kompilyatsiya bo'lmasdi, chunki Rustning ownership qoidalari o'zgaruvchan reference biror o'zgarmas reference bilan bir vaqtda bo'lishiga yo'l qo'ymaydi. Raw pointerlar bilan bir xil joyga o'zgaruvchan va o'zgarmas pointer yaratib, ma'lumotni o'zgaruvchan pointer orqali o'zgartirishimiz va shu bilan data race keltirib chiqarishimiz mumkin. Ehtiyot bo'ling!

Shuncha xavfi bo'lsa, raw pointerlardan nega umuman foydalaniladi? Asosiy foydalanish holatlaridan biri C kodi bilan ishlash, buni keyingi bo'limda ko'rasiz. Yana bir holat borrow checker tushunmaydigan xavfsiz abstraksiyalar qurish. Avval unsafe funksiyalar bilan tanishamiz, keyin unsafe koddan foydalanadigan xavfsiz abstraksiyaga misol ko'ramiz.

## Unsafe funksiya yoki metodni chaqirish

Unsafe blokda bajara oladigan ikkinchi turdagi amal unsafe funksiyalarni chaqirish. Unsafe funksiyalar va metodlar ko'rinishidan oddiy funksiyalar va metodlarning o'zi, lekin ta'rifning qolgan qismidan oldin qo'shimcha `unsafe` turadi. Bu kontekstda `unsafe` kalit so'zi funksiyaning uni chaqirganda biz amal qilishimiz kerak bo'lgan talablari borligini bildiradi, chunki Rust bu talablarni bajarganimizni kafolatlay olmaydi. Unsafe funksiyani `unsafe` blok ichida chaqirib, shu funksiyaning hujjatini o'qib chiqqanimizni va uning shartnomalariga amal qilish mas'uliyatini o'z zimmamizga olishimizni bildiramiz.

Mana tanasida hech narsa qilmaydigan `dangerous` nomli unsafe funksiya:

```rust
    unsafe fn dangerous() {}

    unsafe {
        dangerous();
    }
```

`dangerous` funksiyasini alohida `unsafe` blok ichida chaqirishimiz shart. `dangerous` ni `unsafe` bloksiz chaqirishga harakat qilsak, xato olamiz:

```console
$ cargo run
   Compiling unsafe-example v0.1.0 (file:///projects/unsafe-example)
error[E0133]: call to unsafe function `dangerous` is unsafe and requires unsafe block
 --> src/main.rs:4:5
  |
4 |     dangerous();
  |     ^^^^^^^^^^^ call to unsafe function
  |
  = note: consult the function's documentation for information on how to avoid undefined behavior

For more information about this error, try `rustc --explain E0133`.
error: could not compile `unsafe-example` (bin "unsafe-example") due to 1 previous error
```

`unsafe` blok bilan Rustga funksiya hujjatini o'qib chiqqanimizni, undan qanday to'g'ri foydalanishni tushunishimizni va funksiya shartnomasini bajarayotganimizni tekshirganimizni aytamiz.

`unsafe` funksiya tanasida unsafe amallarni bajarish uchun, oddiy funksiyadagi kabi, baribir `unsafe` blokdan foydalanishingiz kerak va unutsangiz, kompilyator sizni ogohlantiradi. Bu `unsafe` bloklarni imkon qadar kichik saqlashga yordam beradi, chunki unsafe amallar funksiya tanasining hammasida kerak bo'lmasligi mumkin.

### Unsafe kod ustiga xavfsiz abstraksiya qurish

Funksiyada unsafe kod borligi butun funksiyani unsafe deb belgilashimiz kerak degani emas. Aslida, unsafe kodni xavfsiz funksiyaga o'rash keng tarqalgan abstraksiya. Misol sifatida standart kutubxonadagi `split_at_mut` funksiyasini o'rganamiz, unga biroz unsafe kod kerak. Uni qanday implement qilishimiz mumkinligini ko'rib chiqamiz. Bu xavfsiz metod o'zgaruvchan slicelarda aniqlangan: u bitta slice oladi va uni argument sifatida berilgan indeksda bo'lib, ikkita slice qiladi. 20-4-listingda `split_at_mut` dan qanday foydalanish ko'rsatilgan.

```rust
    let mut v = vec![1, 2, 3, 4, 5, 6];

    let r = &mut v[..];

    let (a, b) = r.split_at_mut(3);

    assert_eq!(a, &mut [1, 2, 3]);
    assert_eq!(b, &mut [4, 5, 6]);
```

*20-4-listing: Xavfsiz `split_at_mut` funksiyasidan foydalanish*

Bu funksiyani faqat xavfsiz Rust yordamida implement qila olmaymiz. Bunga urinib ko'rsak, 20-5-listingdagiga o'xshash kod chiqadi, u kompilyatsiya bo'lmaydi. Soddalik uchun `split_at_mut` ni metod emas, funksiya sifatida va generic `T` turi uchun emas, faqat `i32` qiymatlari slicelari uchun implement qilamiz.

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();

    assert!(mid <= len);

    (&mut values[..mid], &mut values[mid..])
}
```

*20-5-listing: Faqat xavfsiz Rust yordamida `split_at_mut` ni implement qilishga urinish*

Bu funksiya avval slicening umumiy uzunligini oladi. Keyin parametr sifatida berilgan indeks uzunlikdan kichik yoki unga teng ekanini tekshirib, u slice ichida ekanini tasdiqlaydi. Bu tasdiq tufayli sliceni bo'lish uchun uzunlikdan katta indeks bersak, funksiya shu indeksdan foydalanishga urinishdan oldin panic qiladi.

Keyin tupleda ikkita o'zgaruvchan slice qaytaramiz: biri asl slicening boshidan `mid` indeksigacha, ikkinchisi `mid` dan slicening oxirigacha.

20-5-listingdagi kodni kompilyatsiya qilishga harakat qilsak, xato olamiz:

```console
$ cargo run
   Compiling unsafe-example v0.1.0 (file:///projects/unsafe-example)
error[E0499]: cannot borrow `*values` as mutable more than once at a time
 --> src/main.rs:6:31
  |
1 | fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
  |                         - let's call the lifetime of this reference `'1`
...
6 |     (&mut values[..mid], &mut values[mid..])
  |     --------------------------^^^^^^--------
  |     |     |                   |
  |     |     |                   second mutable borrow occurs here
  |     |     first mutable borrow occurs here
  |     returning this value requires that `*values` is borrowed for `'1`
  |
  = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices

For more information about this error, try `rustc --explain E0499`.
error: could not compile `unsafe-example` (bin "unsafe-example") due to 1 previous error
```

Rustning borrow checkeri slicening har xil qismlarini borrow qilayotganimizni tushuna olmaydi; u faqat bir xil slicedan ikki marta borrow qilayotganimizni biladi. Slicening har xil qismlarini borrow qilish aslida to'g'ri, chunki ikkita slice ustma-ust tushmaydi, lekin Rust buni bilish uchun yetarlicha aqlli emas. Kod to'g'riligini biz bilsagu, Rust bilmasa, unsafe kodga murojaat qilish vaqti keladi.

20-6-listingda `split_at_mut` implementatsiyasi ishlashi uchun `unsafe` blok, raw pointer va unsafe funksiyalarning ba'zi chaqiruvlaridan qanday foydalanish ko'rsatilgan.

```rust
use std::slice;

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();

    assert!(mid <= len);

    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
```

*20-6-listing: `split_at_mut` funksiyasi implementatsiyasida unsafe koddan foydalanish*

4-bobning [“Slice turi”][the-slice-type] bo'limidan eslang, slice biror ma'lumotga pointer va slicening uzunligidan iborat. Slicening uzunligini olish uchun `len` metodidan, slicening raw pointerini olish uchun `as_mut_ptr` metodidan foydalanamiz. Bu holda bizda `i32` qiymatlarining o'zgaruvchan slicei bo'lgani uchun, `as_mut_ptr` metodi `*mut i32` turidagi raw pointer qaytaradi, uni `ptr` o'zgaruvchisiga saqladik.

`mid` indeksi slice ichida ekani haqidagi tasdiqni saqlab qolamiz. Keyin unsafe kodga yetib kelamiz: `slice::from_raw_parts_mut` funksiyasi raw pointer va uzunlik oladi va slice yaratadi. Bu funksiyadan `ptr` dan boshlanadigan va uzunligi `mid` ta element bo'lgan slice yaratish uchun foydalanamiz. Keyin `mid` dan boshlanadigan raw pointer olish uchun `ptr` da `add` metodini `mid` argumenti bilan chaqiramiz va shu pointerdan va uzunlik sifatida `mid` dan keyin qolgan elementlar sonidan foydalanib slice yaratamiz.

`slice::from_raw_parts_mut` funksiyasi unsafe, chunki u raw pointer oladi va bu pointer yaroqli ekaniga ishonishi shart. Raw pointerlardagi `add` metodi ham unsafe, chunki u siljitilgan joy ham yaroqli pointer ekaniga ishonishi shart. Shuning uchun `slice::from_raw_parts_mut` va `add` ni chaqira olishimiz uchun chaqiruvlarimizni `unsafe` blok bilan o'rashimiz kerak bo'ldi. Kodga qarab va `mid` ning qiymati `len` dan kichik yoki unga teng bo'lishi shart degan tasdiqni qo'shib, `unsafe` blok ichida ishlatilgan hamma raw pointerlar slice ichidagi ma'lumotga yaroqli pointerlar bo'lishini ayta olamiz. Bu `unsafe` dan maqbul va o'rinli foydalanish.

E'tibor bering, natijadagi `split_at_mut` funksiyasini `unsafe` deb belgilashimiz shart emas va bu funksiyani xavfsiz Rustdan chaqira olamiz. `unsafe` koddan xavfsiz foydalanadigan funksiya implementatsiyasi bilan unsafe kodga xavfsiz abstraksiya yaratdik, chunki bu implementatsiya funksiya murojaat qila oladigan ma'lumotdan faqat yaroqli pointerlar yaratadi.

Bundan farqli ravishda, 20-7-listingda `slice::from_raw_parts_mut` dan foydalanish slice ishlatilganda dasturni katta ehtimol bilan ishdan chiqaradi. Bu kod ixtiyoriy xotira joyini oladi va uzunligi 10 000 element bo'lgan slice yaratadi.

```rust
    use std::slice;

    let address = 0x01234usize;
    let r = address as *mut i32;

    let values: &[i32] = unsafe { slice::from_raw_parts_mut(r, 10000) };
```

*20-7-listing: Ixtiyoriy xotira joyidan slice yaratish*

Bu ixtiyoriy joydagi xotiraga egalik qilmaymiz va bu kod yaratadigan sliceda yaroqli `i32` qiymatlari borligiga hech qanday kafolat yo'q. `values` dan u go'yo yaroqli slicedek foydalanishga urinish aniqlanmagan xatti-harakatga olib keladi.

### Tashqi kodni `extern` funksiyalar bilan chaqirish

Ba'zan Rust kodingiz boshqa tilda yozilgan kod bilan ishlashi kerak bo'lishi mumkin. Buning uchun Rustda *Foreign Function Interface (FFI)*, ya'ni tashqi funksiyalar interfeysini yaratish va undan foydalanishni osonlashtiradigan `extern` kalit so'zi bor. FFI dasturlash tilida funksiyalarni aniqlash va boshqa (tashqi) dasturlash tiliga shu funksiyalarni chaqirish imkonini berish usuli.

20-8-listingda C standart kutubxonasidagi `abs` funksiyasi bilan integratsiyani qanday sozlash ko'rsatilgan. `extern` bloklari ichida e'lon qilingan funksiyalarni Rust kodidan chaqirish odatda unsafe, shuning uchun `extern` bloklari ham `unsafe` deb belgilanishi shart. Sababi shuki, boshqa tillar Rustning qoidalari va kafolatlarini ta'minlamaydi va Rust ularni tekshira olmaydi, shuning uchun xavfsizlikni ta'minlash mas'uliyati dasturchining zimmasiga tushadi.

**Fayl nomi: src/main.rs**

```rust
unsafe extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    unsafe {
        println!("Absolute value of -3 according to C: {}", abs(-3));
    }
}
```

*20-8-listing: Boshqa tilda aniqlangan `extern` funksiyani e'lon qilish va chaqirish*

`unsafe extern "C"` bloki ichida biz chaqirmoqchi bo'lgan boshqa tildagi tashqi funksiyalarning nomlari va signaturalarini sanab o'tamiz. `"C"` qismi tashqi funksiya qaysi *application binary interface (ABI)* dan foydalanishini belgilaydi: ABI funksiyani assembler darajasida qanday chaqirishni belgilaydi. `"C"` ABIsi eng keng tarqalgani va C dasturlash tilining ABIsiga amal qiladi. Rust qo'llab-quvvatlaydigan hamma ABIlar haqida ma'lumot [Rust ma'lumotnomasida][ABI] bor.

`unsafe extern` bloki ichida e'lon qilingan har bir element yashirin tarzda unsafe hisoblanadi. Biroq ba'zi FFI funksiyalarini chaqirish *xavfsiz*. Masalan, C standart kutubxonasidagi `abs` funksiyasida xotira xavfsizligiga oid hech qanday masala yo'q va uni istalgan `i32` bilan chaqirish mumkinligini bilamiz. Bunday hollarda, funksiya `unsafe extern` blokida bo'lsa ham, aynan uni chaqirish xavfsizligini aytish uchun `safe` kalit so'zidan foydalana olamiz. 20-9-listingda ko'rsatilganidek, shu o'zgartirishdan keyin uni chaqirish uchun endi `unsafe` blok kerak bo'lmaydi.

**Fayl nomi: src/main.rs**

```rust
unsafe extern "C" {
    safe fn abs(input: i32) -> i32;
}

fn main() {
    println!("Absolute value of -3 according to C: {}", abs(-3));
}
```

*20-9-listing: `unsafe extern` bloki ichida funksiyani ochiq `safe` deb belgilash va uni xavfsiz chaqirish*

Funksiyani `safe` deb belgilash uni o'z-o'zidan xavfsiz qilmaydi! Aksincha, bu Rustga u xavfsiz deb berayotgan va'dangizga o'xshaydi. Shu va'daning bajarilishini ta'minlash baribir sizning mas'uliyatingiz!

### Rust funksiyalarini boshqa tillardan chaqirish

Boshqa tillarga Rust funksiyalarini chaqirish imkonini beradigan interfeys yaratish uchun ham `extern` dan foydalana olamiz. Butun `extern` bloki yaratish o'rniga, tegishli funksiyaning `fn` kalit so'zidan oldin `extern` kalit so'zini qo'shamiz va foydalaniladigan ABIni ko'rsatamiz. Rust kompilyatoriga bu funksiyaning nomini mangle qilmaslikni aytish uchun `#[unsafe(no_mangle)]` annotatsiyasini ham qo'shishimiz kerak. *Mangling* bu kompilyator biz funksiyaga bergan nomni boshqa nomga o'zgartirishi, yangi nomda kompilyatsiya jarayonining boshqa qismlari uchun ko'proq ma'lumot bo'ladi, lekin uni odam o'qishi qiyinroq. Har bir dasturlash tilining kompilyatori nomlarni biroz boshqacha mangle qiladi, shuning uchun boshqa tillar Rust funksiyasini nomi bilan chaqira olishi uchun Rust kompilyatorining nomlarni mangle qilishini o'chirishimiz shart. Bu unsafe, chunki kompilyator bajaradigan manglingsiz kutubxonalar orasida nomlar to'qnashib qolishi mumkin, shuning uchun tanlagan nomimizni manglingsiz eksport qilish xavfsizligini ta'minlash bizning mas'uliyatimiz.

Mana bu misolda `call_from_c` funksiyasini, u shared library (umumiy kutubxona) qilib kompilyatsiya qilinib, C bilan bog'langandan keyin, C kodidan chaqirish mumkin bo'ladigan qilamiz:

```rust,ignore
#[unsafe(no_mangle)]
pub extern "C" fn call_from_c() {
    println!("Just called a Rust function from C!");
}
```

`extern` dan bunday foydalanganda `unsafe` faqat atributda kerak bo'ladi, `extern` blokida emas.

## O'zgaruvchan static o'zgaruvchini o'qish yoki o'zgartirish

Bu kitobda hali global o'zgaruvchilar haqida gaplashmadik, Rust ularni qo'llab-quvvatlaydi, lekin ular Rustning ownership qoidalari bilan muammoli bo'lishi mumkin. Ikkita thread bir xil o'zgaruvchan global o'zgaruvchiga murojaat qilsa, bu data racega sabab bo'lishi mumkin.

Rustda global o'zgaruvchilar *static* o'zgaruvchilar deb ataladi. 20-10-listingda qiymati string slice bo'lgan static o'zgaruvchini e'lon qilish va undan foydalanish misoli ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
static HELLO_WORLD: &str = "Hello, world!";

fn main() {
    println!("value is: {HELLO_WORLD}");
}
```

*20-10-listing: O'zgarmas static o'zgaruvchini aniqlash va undan foydalanish*

Static o'zgaruvchilar 3-bobning [“Konstantalarni e'lon qilish”][constants] bo'limida muhokama qilgan konstantalarga o'xshaydi. Static o'zgaruvchilarning nomlari qabul qilingan odatga ko'ra `SCREAMING_SNAKE_CASE` da yoziladi. Static o'zgaruvchilar faqat `'static` lifetimeli referencelarni saqlay oladi, demak, Rust kompilyatori lifetimeni o'zi aniqlay oladi va uni ochiq annotatsiya qilishimiz shart emas. O'zgarmas static o'zgaruvchiga murojaat qilish xavfsiz.

Konstantalar va o'zgarmas static o'zgaruvchilar orasidagi nozik farq shuki, static o'zgaruvchidagi qiymatlarning xotirada qat'iy manzili bor. Qiymatdan foydalanganda har doim bir xil ma'lumotga murojaat qilinadi. Konstantalar esa ishlatilgan har safar o'z ma'lumotini takrorlashi mumkin. Yana bir farq shuki, static o'zgaruvchilar o'zgaruvchan bo'lishi mumkin. O'zgaruvchan static o'zgaruvchilarni o'qish va o'zgartirish *unsafe*. 20-11-listingda `COUNTER` nomli o'zgaruvchan static o'zgaruvchini qanday e'lon qilish, o'qish va o'zgartirish ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
static mut COUNTER: u32 = 0;

/// SAFETY: Buni bir vaqtda bir nechta threaddan chaqirish aniqlanmagan
/// xatti-harakat, shuning uchun uni bir vaqtda faqat bitta threaddan
/// chaqirishingizni kafolatlashingiz *shart*.
unsafe fn add_to_count(inc: u32) {
    unsafe {
        COUNTER += inc;
    }
}

fn main() {
    unsafe {
        // SAFETY: Bu faqat `main` dagi bitta threaddan chaqiriladi.
        add_to_count(3);
        println!("COUNTER: {}", *(&raw const COUNTER));
    }
}
```

*20-11-listing: O'zgaruvchan static o'zgaruvchidan o'qish yoki unga yozish unsafe hisoblanadi.*

Oddiy o'zgaruvchilardagi kabi, o'zgaruvchanlikni `mut` kalit so'zi yordamida ko'rsatamiz. `COUNTER` dan o'qiydigan yoki unga yozadigan har qanday kod `unsafe` blok ichida bo'lishi shart. 20-11-listingdagi kod kompilyatsiya bo'ladi va kutganimizdek `COUNTER: 3` ni chiqaradi, chunki unda bitta thread ishlaydi. `COUNTER` ga bir nechta thread murojaat qilganida, katta ehtimol bilan data race yuzaga kelardi, demak, bu aniqlanmagan xatti-harakat. Shuning uchun butun funksiyani `unsafe` deb belgilashimiz va xavfsizlik cheklovini hujjatlashtirishimiz kerak, shunda funksiyani chaqiradigan har kim nima qilish xavfsiz va nima xavfsiz emasligini biladi.

Unsafe funksiya yozganda `SAFETY` bilan boshlanadigan va funksiyani xavfsiz chaqirish uchun chaqiruvchi nima qilishi kerakligini tushuntiradigan izoh yozish Rustda qabul qilingan. Xuddi shunday, unsafe amal bajarganda ham xavfsizlik qoidalariga qanday amal qilinayotganini tushuntirish uchun `SAFETY` bilan boshlanadigan izoh yozish qabul qilingan.

Bundan tashqari, kompilyator o'zgaruvchan static o'zgaruvchiga reference yaratishga har qanday urinishni standart holatda kompilyator linti orqali rad etadi. Yo `#[allow(static_mut_refs)]` annotatsiyasini qo'shib, shu lint himoyasidan ochiq voz kechishingiz, yoki o'zgaruvchan static o'zgaruvchiga raw borrow operatorlaridan biri bilan yaratilgan raw pointer orqali murojaat qilishingiz shart. Bu reference ko'rinmas tarzda yaratiladigan hollarga ham tegishli, masalan, bu listingdagi `println!` da ishlatilganda. O'zgaruvchan static o'zgaruvchilarga referencelarni raw pointerlar orqali yaratish talabi ulardan foydalanishning xavfsizlik shartlarini aniqroq ko'rsatadi.

Hamma joydan murojaat qilish mumkin bo'lgan o'zgaruvchan ma'lumotda data racelar yo'qligini ta'minlash qiyin, shuning uchun Rust o'zgaruvchan static o'zgaruvchilarni unsafe deb hisoblaydi. Iloji bo'lsa, 16-bobda muhokama qilgan concurrency usullari va threadlar uchun xavfsiz smart pointerlardan foydalangan ma'qul, shunda har xil threadlardan ma'lumotga murojaat xavfsiz ekanini kompilyator tekshiradi.

## Unsafe traitni implement qilish

Unsafe traitni implement qilish uchun `unsafe` dan foydalana olamiz. Traitning kamida bitta metodida kompilyator tekshira olmaydigan biror invariant bo'lsa, trait unsafe hisoblanadi. 20-12-listingda ko'rsatilganidek, `trait` dan oldin `unsafe` kalit so'zini qo'shib, traitni `unsafe` deb e'lon qilamiz va uning implementatsiyasini ham `unsafe` deb belgilaymiz.

```rust
unsafe trait Foo {
    // metodlar shu yerda bo'ladi
}

unsafe impl Foo for i32 {
    // metod implementatsiyalari shu yerda bo'ladi
}
```

*20-12-listing: Unsafe traitni aniqlash va implement qilish*

`unsafe impl` dan foydalanib, kompilyator tekshira olmaydigan invariantlarga amal qilishga va'da beramiz.

Misol sifatida 16-bobning [“`Send` va `Sync` bilan kengaytiriladigan concurrency”][send-and-sync] bo'limida muhokama qilgan `Send` va `Sync` marker traitlarini eslang: turlarimiz butunlay `Send` va `Sync` ni implement qiladigan boshqa turlardan tashkil topgan bo'lsa, kompilyator bu traitlarni avtomatik implement qiladi. Turimiz ichida `Send` yoki `Sync` ni implement qilmaydigan tur, masalan, raw pointer bo'lsa va turimizni `Send` yoki `Sync` deb belgilamoqchi bo'lsak, `unsafe` dan foydalanishimiz shart. Rust turimizni threadlar orasida xavfsiz yuborish yoki unga bir nechta threaddan xavfsiz murojaat qilish mumkinligini tekshira olmaydi; shuning uchun bu tekshiruvlarni qo'lda bajarishimiz va buni `unsafe` bilan bildirishimiz kerak.

## Union maydonlariga murojaat qilish

Faqat `unsafe` bilan ishlaydigan oxirgi amal union maydonlariga murojaat qilish. *Union* `struct` ga o'xshaydi, lekin ma'lum instanceda bir vaqtda e'lon qilingan maydonlarning faqat bittasidan foydalaniladi. Unionlar asosan C kodidagi unionlar bilan ishlash uchun kerak bo'ladi. Union maydonlariga murojaat qilish unsafe, chunki Rust union instanceida hozir saqlanayotgan ma'lumotning turini kafolatlay olmaydi. Unionlar haqida [Rust ma'lumotnomasida][unions] ko'proq o'rganishingiz mumkin.

## Unsafe kodni Miri bilan tekshirish

Unsafe kod yozganda yozganingiz chindan xavfsiz va to'g'ri ekanini tekshirmoqchi bo'lishingiz mumkin. Buning eng yaxshi usullaridan biri Miridan, ya'ni aniqlanmagan xatti-harakatni topadigan rasmiy Rust vositasidan foydalanish. Borrow checker kompilyatsiya vaqtida ishlaydigan *statik* vosita bo'lsa, Miri ishlash vaqtida ishlaydigan *dinamik* vosita. U dasturingizni yoki uning testlar to'plamini ishga tushirib tekshiradi va Rust qanday ishlashi kerakligi haqida o'zi tushunadigan qoidalarni buzganingizni aniqlaydi.

Miridan foydalanish uchun Rustning nightly buildi kerak (u haqda [G ilova: Rust qanday yaratiladi va “nightly Rust”][nightly] bo'limida ko'proq gaplashamiz). `rustup +nightly component add miri` buyrug'i ham Rustning nightly versiyasini, ham Miri vositasini o'rnatadi. Bu loyihangiz Rustning qaysi versiyasidan foydalanishini o'zgartirmaydi; u faqat vositani tizimingizga qo'shadi, shunda undan xohlaganingizda foydalana olasiz. Loyihada Mirini `cargo +nightly miri run` yoki `cargo +nightly miri test` buyrug'i bilan ishga tushirishingiz mumkin.

Bu qanchalik foydali bo'lishi mumkinligiga misol sifatida uni 20-7-listingda ishga tushirsak, nima bo'lishini ko'ring.

```console
$ cargo +nightly miri run
   Compiling unsafe-example v0.1.0 (file:///projects/unsafe-example)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.17s
     Running `file:///home/.rustup/toolchains/nightly/bin/cargo-miri runner target/miri/debug/unsafe-example`
warning: integer-to-pointer cast
 --> src/main.rs:5:13
  |
5 |     let r = address as *mut i32;
  |             ^^^^^^^^^^^^^^^^^^^ integer-to-pointer cast
  |
  = help: this program is using integer-to-pointer casts or (equivalently) `ptr::with_exposed_provenance`, which means that Miri might miss pointer bugs in this program
  = help: see https://doc.rust-lang.org/nightly/std/ptr/fn.with_exposed_provenance.html for more details on that operation
  = help: to ensure that Miri does not miss bugs in your program, use Strict Provenance APIs (https://doc.rust-lang.org/nightly/std/ptr/index.html#strict-provenance, https://crates.io/crates/sptr) instead
  = help: you can then set `MIRIFLAGS=-Zmiri-strict-provenance` to ensure you are not relying on `with_exposed_provenance` semantics
  = help: alternatively, `MIRIFLAGS=-Zmiri-permissive-provenance` disables this warning

error: Undefined Behavior: constructing invalid value of type &mut [i32]: encountered a dangling reference (0x1234[noalloc] has no provenance)
 --> src/main.rs:7:35
  |
7 |     let values: &[i32] = unsafe { slice::from_raw_parts_mut(r, 10000) };
  |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Undefined Behavior occurred here
  |
  = help: this indicates a bug in the program: it performed an invalid operation, and caused Undefined Behavior
  = help: see https://doc.rust-lang.org/nightly/reference/behavior-considered-undefined.html for further information

note: some details are omitted, run with `MIRIFLAGS=-Zmiri-backtrace=full` for a verbose backtrace

error: aborting due to 1 previous error; 1 warning emitted
```

Miri butun sonni pointerga aylantirayotganimiz haqida to'g'ri ogohlantiradi, bu muammo bo'lishi mumkin, lekin Miri pointer qanday paydo bo'lganini bilmagani uchun muammo bor-yo'qligini aniqlay olmaydi. Keyin Miri 20-7-listingda aniqlanmagan xatti-harakat bo'lgan joyda xato qaytaradi, chunki bizda osilib qolgan pointer bor. Miri tufayli endi aniqlanmagan xatti-harakat xavfi borligini bilamiz va kodni qanday xavfsiz qilish haqida o'ylab ko'rishimiz mumkin. Ba'zi hollarda Miri hatto xatolarni qanday tuzatish bo'yicha tavsiyalar ham bera oladi.

Miri unsafe kod yozganda noto'g'ri qilishingiz mumkin bo'lgan hamma narsani topa olmaydi. Miri dinamik tahlil vositasi, shuning uchun u faqat chindan ishga tushirilgan koddagi muammolarni topadi. Demak, yozgan unsafe kodingizga ishonchingizni oshirish uchun undan yaxshi testlash usullari bilan birga foydalanishingiz kerak bo'ladi. Miri kodingiz noto'g'ri (unsound) bo'lishi mumkin bo'lgan har bir holatni ham qamrab olmaydi.

Boshqacha aytganda: Miri muammoni *topsa*, bug borligini bilasiz, lekin Miri bugni *topmagani* muammo yo'q degani emas. Shunday bo'lsa ham, u ko'p narsani topa oladi. Uni bu bobdagi unsafe kodning boshqa misollarida ishga tushirib, nima deyishini ko'ring!

Miri haqida [uning GitHub repozitoriysida][miri] ko'proq o'rganishingiz mumkin.

## Unsafe koddan to'g'ri foydalanish

Hozirgina muhokama qilingan beshta super imkoniyatdan foydalanish uchun `unsafe` ni ishlatish xato emas va hatto qoralanmaydi ham, lekin `unsafe` kodni to'g'ri yozish qiyinroq, chunki kompilyator xotira xavfsizligini saqlashga yordam bera olmaydi. `unsafe` koddan foydalanishga sababingiz bo'lsa, shunday qilishingiz mumkin va ochiq `unsafe` annotatsiyasi muammolar yuzaga kelganda ularning manbasini topishni osonlashtiradi. Unsafe kod yozganingizda kodingiz Rust qoidalariga amal qilishiga ko'proq ishonch hosil qilish uchun Miridan foydalanishingiz mumkin.

Unsafe Rust bilan samarali ishlashni ancha chuqurroq o'rganish uchun Rustning `unsafe` bo'yicha rasmiy qo'llanmasini, [The Rustonomicon][nomicon] kitobini o'qing.

[dangling-references]: ch04-02-references-and-borrowing.md#dangling-references
[ABI]: https://doc.rust-lang.org/reference/items/external-blocks.html#abi
[constants]: ch03-01-variables-and-mutability.md#declaring-constants
[send-and-sync]: ch16-04-extensible-concurrency-sync-and-send.md
[the-slice-type]: ch04-03-slices.md#the-slice-type
[unions]: https://doc.rust-lang.org/reference/items/unions.html
[miri]: https://github.com/rust-lang/miri
[editions]: appendix-05-editions.md
[nightly]: appendix-07-nightly-rust.md
[nomicon]: https://doc.rust-lang.org/nomicon/

---

[← 20-bob. Ilg'or imkoniyatlar](ch20-00-advanced-features.md) | [Mundarija](README.md) | [20.2. Traitlarning ilg'or imkoniyatlari →](ch20-02-advanced-traits.md)
