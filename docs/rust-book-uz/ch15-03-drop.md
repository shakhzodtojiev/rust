# 15.3. Tozalash paytida `Drop` traiti bilan kod bajarish

Smart pointer patterni uchun muhim bo'lgan ikkinchi trait `Drop`, u qiymat scopedan chiqay deb turganda nima bo'lishini moslashtirish imkonini beradi. `Drop` traitining implementatsiyasini istalgan tur uchun berishingiz mumkin va bu koddan fayllar yoki tarmoq ulanishlari kabi resurslarni bo'shatish uchun foydalansa bo'ladi.

`Drop` ni smart pointerlar bilan birga tanishtiryapmiz, chunki `Drop` traitining funksionalligi smart pointerni implement qilganda deyarli har doim ishlatiladi. Masalan, `Box<T>` drop qilinganda, u box heapda ko'rsatayotgan joyni bo'shatadi.

Ba'zi tillarda ayrim turlar uchun dasturchi shu turlarning instanceidan foydalanib bo'lgan har safar xotira yoki resurslarni bo'shatadigan kodni chaqirishi shart. Bunga fayl handlelari, socketlar va qulflar misol bo'ladi. Dasturchi buni unutsa, tizim haddan tashqari yuklanib, ishdan chiqishi mumkin. Rustda qiymat scopedan chiqqan har safar ma'lum kod ishga tushirilishini ko'rsatishingiz mumkin va kompilyator bu kodni avtomatik qo'yadi. Natijada ma'lum turning instancei ishini tugatgan dasturning har bir joyiga tozalash kodini qo'yishga ehtiyot bo'lib yurishingiz shart emas, resurslar baribir sizib ketmaydi!

Qiymat scopedan chiqqanda ishga tushiriladigan kodni `Drop` traitini implement qilib ko'rsatasiz. `Drop` traiti sizdan `self` ga o'zgaruvchan reference oladigan `drop` nomli bitta metodni yozishni talab qiladi. Rust `drop` ni qachon chaqirishini ko'rish uchun hozircha `drop` ni `println!` statementlari bilan yozamiz.

15-14-listingda Rust `drop` metodini qachon ishga tushirishini ko'rsatish uchun instance scopedan chiqqanda `Dropping CustomSmartPointer!` ni chiqarishdan boshqa maxsus funksionalligi yo'q `CustomSmartPointer` structi ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust
struct CustomSmartPointer {
    data: String,
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("Dropping CustomSmartPointer with data `{}`!", self.data);
    }
}

fn main() {
    let c = CustomSmartPointer {
        data: String::from("my stuff"),
    };
    let d = CustomSmartPointer {
        data: String::from("other stuff"),
    };
    println!("CustomSmartPointers created");
}
```

*15-14-listing: `Drop` traitini implement qiladigan, tozalash kodimiz qo'yiladigan `CustomSmartPointer` structi*

`Drop` traiti preludega kiritilgan, shuning uchun uni scopega olib kirishimiz shart emas. `Drop` traitini `CustomSmartPointer` uchun implement qilamiz va `drop` metodiga `println!` ni chaqiradigan implementatsiya beramiz. `drop` metodining tanasiga turingizning instancei scopedan chiqqanda ishga tushirmoqchi bo'lgan har qanday mantiqni joylaysiz. Rust `drop` ni qachon chaqirishini ko'rgazmali ko'rsatish uchun bu yerda biror matn chiqaryapmiz.

`main` da `CustomSmartPointer` ning ikkita instanceini yaratamiz va keyin `CustomSmartPointers created` ni chiqaramiz. `main` oxirida `CustomSmartPointer` instancelarimiz scopedan chiqadi va Rust `drop` metodiga qo'ygan kodimizni chaqirib, oxirgi xabarimizni chiqaradi. E'tibor bering, `drop` metodini ochiq chaqirishimiz shart bo'lmadi.

Bu dasturni ishga tushirsak, quyidagi natijani ko'ramiz:

```console
$ cargo run
   Compiling drop-example v0.1.0 (file:///projects/drop-example)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.60s
     Running `target/debug/drop-example`
CustomSmartPointers created
Dropping CustomSmartPointer with data `other stuff`!
Dropping CustomSmartPointer with data `my stuff`!
```

Instancelarimiz scopedan chiqqanda Rust biz uchun `drop` ni avtomatik chaqirdi va biz ko'rsatgan kodni ishga tushirdi. O'zgaruvchilar yaratilish tartibiga teskari tartibda drop qilinadi, shuning uchun `d` `c` dan oldin drop qilindi. Bu misolning maqsadi `drop` metodi qanday ishlashini ko'rgazmali ko'rsatish. Odatda xabar chiqarish o'rniga turingizga kerakli tozalash kodini yozasiz.

Afsuski, avtomatik `drop` funksionalligini o'chirib qo'yish oson emas. `drop` ni o'chirish odatda zarur ham emas: `Drop` traitining butun ma'nosi u haqda avtomatik g'amxo'rlik qilinishida. Biroq ba'zan qiymatni erta tozalashni xohlashingiz mumkin. Bunga misol qulflarni boshqaradigan smart pointerlardan foydalanish: xuddi shu scopedagi boshqa kod qulfni ola olishi uchun qulfni bo'shatadigan `drop` metodini majburan ishga tushirishni xohlashingiz mumkin. Rust `Drop` traitining `drop` metodini qo'lda chaqirishga yo'l qo'ymaydi. Buning o'rniga, qiymatni scopei tugashidan oldin majburan drop qilmoqchi bo'lsangiz, standart kutubxona taqdim etadigan `std::mem::drop` funksiyasini chaqirishingiz kerak.

15-15-listingda ko'rsatilganidek, 15-14-listingdagi `main` funksiyasini o'zgartirib, `Drop` traitining `drop` metodini qo'lda chaqirishga urinish ishlamaydi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
fn main() {
    let c = CustomSmartPointer {
        data: String::from("some data"),
    };
    println!("CustomSmartPointer created");
    c.drop();
    println!("CustomSmartPointer dropped before the end of main");
}
```

*15-15-listing: Erta tozalash uchun `Drop` traitining `drop` metodini qo'lda chaqirishga urinish*

Bu kodni kompilyatsiya qilishga urinsak, mana bu xatoni olamiz:

```console
$ cargo run
   Compiling drop-example v0.1.0 (file:///projects/drop-example)
error[E0040]: explicit use of destructor method
  --> src/main.rs:16:7
   |
16 |     c.drop();
   |       ^^^^ explicit destructor calls not allowed
   |
help: consider using `drop` function
   |
16 -     c.drop();
16 +     drop(c);
   |

For more information about this error, try `rustc --explain E0040`.
error: could not compile `drop-example` (bin "drop-example") due to 1 previous error
```

Bu xato xabari `drop` ni ochiq chaqirishga ruxsat yo'qligini aytadi. Xato xabarida *destructor* (destruktor) atamasi ishlatilgan, bu instanceni tozalaydigan funksiya uchun dasturlashdagi umumiy atama. *Destruktor* instance yaratadigan *konstruktorga* o'xshash tushuncha. Rustdagi `drop` funksiyasi destruktorlardan biri.

Rust `drop` ni ochiq chaqirishga yo'l qo'ymaydi, chunki Rust baribir `main` oxirida qiymatda `drop` ni avtomatik chaqiradi. Bu xotirani ikki marta bo'shatish (double free) xatosiga olib kelardi, chunki Rust bir qiymatni ikki marta tozalashga uringan bo'lardi.

Qiymat scopedan chiqqanda `drop` ning avtomatik qo'yilishini o'chira olmaymiz va `drop` metodini ochiq chaqira olmaymiz. Shuning uchun qiymatni majburan erta tozalash kerak bo'lsa, `std::mem::drop` funksiyasidan foydalanamiz.

`std::mem::drop` funksiyasi `Drop` traitidagi `drop` metodidan farq qiladi. Uni majburan drop qilmoqchi bo'lgan qiymatimizni argument sifatida berib chaqiramiz. Funksiya preludeda bor, shuning uchun 15-16-listingda ko'rsatilganidek, 15-15-listingdagi `main` ni `drop` funksiyasini chaqiradigan qilib o'zgartirishimiz mumkin.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let c = CustomSmartPointer {
        data: String::from("some data"),
    };
    println!("CustomSmartPointer created");
    drop(c);
    println!("CustomSmartPointer dropped before the end of main");
}
```

*15-16-listing: Qiymatni scopedan chiqishidan oldin ochiq drop qilish uchun `std::mem::drop` ni chaqirish*

Bu kodni ishga tushirish quyidagini chiqaradi:

```console
$ cargo run
   Compiling drop-example v0.1.0 (file:///projects/drop-example)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.73s
     Running `target/debug/drop-example`
CustomSmartPointer created
Dropping CustomSmartPointer with data `some data`!
CustomSmartPointer dropped before the end of main
```

``Dropping CustomSmartPointer with data `some data`!`` matni `CustomSmartPointer created` va `CustomSmartPointer dropped before the end of main` matnlari orasida chiqariladi, bu shu nuqtada `c` ni drop qilish uchun `drop` metodining kodi chaqirilganini ko'rsatadi.

`Drop` traiti implementatsiyasida ko'rsatilgan koddan tozalashni qulay va xavfsiz qilish uchun ko'p usulda foydalanishingiz mumkin: masalan, undan o'z xotira ajratuvchingizni yaratish uchun foydalansangiz bo'ladi! `Drop` traiti va Rustning ownership tizimi bilan tozalashni yodda tutishingiz shart emas, chunki Rust buni avtomatik qiladi.

Hali ishlatilayotgan qiymatlarni tasodifan tozalab yuborishdan kelib chiqadigan muammolar haqida ham tashvishlanishingiz shart emas: referencelar har doim yaroqli bo'lishini ta'minlaydigan ownership tizimi qiymat endi ishlatilmaydigan bo'lganda `drop` faqat bir marta chaqirilishini ham ta'minlaydi.

Endi `Box<T>` ni va smart pointerlarning ba'zi xususiyatlarini ko'rib chiqqanimizdan keyin, standart kutubxonada aniqlangan yana bir nechta smart pointerni ko'ramiz.

---

[← 15.2. Smart pointerlardan oddiy reference kabi foydalanish](ch15-02-deref.md) | [Mundarija](README.md) | [15.4. `Rc<T>`: referencelarni sanaydigan smart pointer →](ch15-04-rc.md)
