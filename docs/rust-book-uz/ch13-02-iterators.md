# 13.2. Elementlar ketma-ketligini iteratorlar bilan qayta ishlash

Iterator patterni elementlar ketma-ketligi ustida navbat bilan biror vazifani bajarish imkonini beradi. Iterator har bir elementni aylanib chiqish va ketma-ketlik qachon tugaganini aniqlash mantig'i uchun javobgar. Iteratorlardan foydalansangiz, bu mantiqni o'zingiz qayta yozishingiz shart emas.

Rustda iteratorlar *dangasa* (lazy), ya'ni iteratorni ishlatib tugatadigan metodlarni chaqirmaguningizcha ular hech narsa qilmaydi. Masalan, 13-10-listingdagi kod `Vec<T>` da aniqlangan `iter` metodini chaqirib, `v1` vectoridagi elementlar ustida iterator yaratadi. Bu kodning o'zi hech qanday foydali ish qilmaydi.

**Fayl nomi: src/main.rs**

```rust
    let v1 = vec![1, 2, 3];

    let v1_iter = v1.iter();
```

*13-10-listing: Iterator yaratish*

Iterator `v1_iter` o'zgaruvchisida saqlanadi. Iterator yaratganimizdan keyin undan turli usullarda foydalana olamiz. 3-5-listingda har bir elementi ustida biror kodni bajarish uchun massivni `for` sikli yordamida aylanib chiqqan edik. Ichkarida bu yashirincha iterator yaratib, keyin uni ishlatib tugatgan, lekin bu aynan qanday ishlashi haqida shu paytgacha batafsil to'xtalmagan edik.

13-11-listingdagi misolda iterator yaratishni iteratordan `for` siklida foydalanishdan ajratamiz. `for` sikli `v1_iter` dagi iterator bilan chaqirilganda, iteratordagi har bir element siklning bitta takrorlanishida ishlatiladi va sikl har bir qiymatni chiqaradi.

**Fayl nomi: src/main.rs**

```rust
    let v1 = vec![1, 2, 3];

    let v1_iter = v1.iter();

    for val in v1_iter {
        println!("Got: {val}");
    }
```

*13-11-listing: `for` siklida iteratordan foydalanish*

Standart kutubxonasida iteratorlar yo'q tillarda xuddi shu funksionallikni, ehtimol, o'zgaruvchini 0-indeksdan boshlab, shu o'zgaruvchi bilan vectorga indeks orqali murojaat qilib qiymat olib va siklda o'zgaruvchi qiymatini vectordagi elementlar umumiy soniga yetguncha oshirib yozgan bo'lardingiz.

Iteratorlar bu mantiqning hammasini siz uchun bajaradi va xato qilib qo'yishingiz mumkin bo'lgan takroriy kodni kamaytiradi. Iteratorlar bir xil mantiqni faqat vectorlar kabi indeks bilan murojaat qilish mumkin bo'lgan ma'lumot tuzilmalari bilan emas, ko'plab har xil ketma-ketliklar bilan ishlatish uchun ko'proq moslashuvchanlik beradi. Iteratorlar buni qanday qilishini ko'rib chiqamiz.

<a id="the-iterator-trait-and-the-next-method"></a>

## `Iterator` traiti va `next` metodi

Hamma iteratorlar standart kutubxonada aniqlangan `Iterator` nomli traitni implement qiladi. Traitning ta'rifi quyidagicha ko'rinadi:

```rust
pub trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;

    // standart implementatsiyali metodlar tushirib qoldirilgan
}
```

E'tibor bering, bu ta'rifda yangi sintaksis ishlatilgan: `type Item` va `Self::Item`, ular bu trait bilan bog'langan turni aniqlaydi. Bog'langan turlar haqida 20-bobda chuqur gaplashamiz. Hozircha shuni bilishingiz kifoya: bu kod `Iterator` traitini implement qilish uchun `Item` turini ham aniqlashingiz kerakligini aytadi va bu `Item` turi `next` metodining qaytarish turida ishlatiladi. Boshqacha aytganda, `Item` turi iteratordan qaytariladigan tur bo'ladi.

`Iterator` traiti implement qiluvchilardan faqat bitta metodni, `next` metodini aniqlashni talab qiladi. U har safar iteratorning bitta elementini `Some` ga o'ralgan holda qaytaradi, aylanib chiqish tugaganda esa `None` qaytaradi.

Iteratorlarda `next` metodini to'g'ridan-to'g'ri chaqirishimiz mumkin: 13-12-listing vectordan yaratilgan iteratorda `next` ni takroriy chaqirishdan qanday qiymatlar qaytishini ko'rsatadi.

**Fayl nomi: src/lib.rs**

```rust,ignore
    #[test]
    fn iterator_demonstration() {
        let v1 = vec![1, 2, 3];

        let mut v1_iter = v1.iter();

        assert_eq!(v1_iter.next(), Some(&1));
        assert_eq!(v1_iter.next(), Some(&2));
        assert_eq!(v1_iter.next(), Some(&3));
        assert_eq!(v1_iter.next(), None);
    }
```

*13-12-listing: Iteratorda `next` metodini chaqirish*

E'tibor bering, `v1_iter` ni o'zgaruvchan qilishimiz kerak edi: iteratorda `next` metodini chaqirish iterator ketma-ketlikning qayerida ekanini kuzatib borish uchun ishlatadigan ichki holatni o'zgartiradi. Boshqacha aytganda, bu kod iteratorni *iste'mol qiladi* (consume), ya'ni ishlatib tugatadi. `next` ning har bir chaqiruvi iteratordan bitta elementni sarflaydi. `for` siklidan foydalanganimizda `v1_iter` ni o'zgaruvchan qilishimiz shart emas edi, chunki sikl `v1_iter` ning ownershipini olgan va uni ichkarida o'zi o'zgaruvchan qilgan.

Yana e'tibor bering, `next` chaqiruvlaridan oladigan qiymatlarimiz vectordagi qiymatlarga o'zgarmas referencelar. `iter` metodi o'zgarmas referencelar ustida iterator hosil qiladi. `v1` ownershipini oladigan va o'zi egalik qiladigan qiymatlarni qaytaradigan iterator yaratmoqchi bo'lsak, `iter` o'rniga `into_iter` ni chaqirishimiz mumkin. Xuddi shunga o'xshab, o'zgaruvchan referencelar ustida aylanib chiqmoqchi bo'lsak, `iter` o'rniga `iter_mut` ni chaqirishimiz mumkin.

## Iteratorni sarflaydigan metodlar

`Iterator` traitida standart kutubxona bergan standart implementatsiyali bir qancha turli metodlar bor. Bu metodlar haqida standart kutubxona API hujjatlarining `Iterator` traiti qismidan bilib olishingiz mumkin. Bu metodlarning ba'zilari ta'rifida `next` metodini chaqiradi, shuning uchun `Iterator` traitini implement qilganda `next` metodini yozishingiz talab qilinadi.

`next` ni chaqiradigan metodlar *iste'mol qiluvchi adapterlar* (consuming adapters) deb ataladi, chunki ularni chaqirish iteratorni ishlatib tugatadi. Misollardan biri `sum` metodi: u iteratorning ownershipini oladi va `next` ni takroriy chaqirib elementlarni aylanib chiqadi, shu bilan iteratorni iste'mol qiladi. Aylanib chiqish davomida u har bir elementni yig'indiga qo'shib boradi va aylanib chiqish tugaganda yig'indini qaytaradi. 13-13-listingda `sum` metodidan foydalanishni ko'rsatadigan test bor.

**Fayl nomi: src/lib.rs**

```rust,ignore
    #[test]
    fn iterator_sum() {
        let v1 = vec![1, 2, 3];

        let v1_iter = v1.iter();

        let total: i32 = v1_iter.sum();

        assert_eq!(total, 6);
    }
```

*13-13-listing: Iteratordagi hamma elementlar yig'indisini olish uchun `sum` metodini chaqirish*

`sum` chaqiruvidan keyin `v1_iter` dan foydalana olmaymiz, chunki `sum` o'zi chaqirilgan iteratorning ownershipini oladi.

## Boshqa iterator hosil qiladigan metodlar

*Iterator adapterlari* `Iterator` traitida aniqlangan va iteratorni iste'mol qilmaydigan metodlar. Buning o'rniga ular asl iteratorning biror jihatini o'zgartirib, boshqa iteratorlar hosil qiladi.

13-14-listingda `map` iterator adapteri metodini chaqirishga misol ko'rsatilgan, u elementlar aylanib chiqilayotganda har bir element ustida chaqiriladigan closureni oladi. `map` metodi o'zgartirilgan elementlarni beradigan yangi iterator qaytaradi. Bu yerdagi closure vectorning har bir elementi 1 ga oshiriladigan yangi iterator yaratadi.

**Fayl nomi: src/main.rs**

<img src="img/ferris/not-desired-behavior.svg" width="50" alt="Ferris"> *Bu kod kutilgan natijani bermaydi.*

```rust
    let v1: Vec<i32> = vec![1, 2, 3];

    v1.iter().map(|x| x + 1);
```

*13-14-listing: Yangi iterator yaratish uchun `map` iterator adapterini chaqirish*

Biroq bu kod ogohlantirish beradi:

```console
$ cargo run
   Compiling iterators v0.1.0 (file:///projects/iterators)
warning: unused `Map` that must be used
 --> src/main.rs:4:5
  |
4 |     v1.iter().map(|x| x + 1);
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: iterators are lazy and do nothing unless consumed
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
  |
4 |     let _ = v1.iter().map(|x| x + 1);
  |     +++++++

warning: `iterators` (bin "iterators") generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.47s
     Running `target/debug/iterators`
```

13-14-listingdagi kod hech narsa qilmaydi: biz ko'rsatgan closure hech qachon chaqirilmaydi. Ogohlantirish buning sababini eslatadi: iterator adapterlari dangasa va bu yerda iteratorni iste'mol qilishimiz kerak.

Bu ogohlantirishni tuzatish va iteratorni iste'mol qilish uchun 12-1-listingda `env::args` bilan ishlatgan `collect` metodidan foydalanamiz. Bu metod iteratorni iste'mol qiladi va hosil bo'lgan qiymatlarni to'plam ma'lumot turiga yig'adi.

13-15-listingda `map` chaqiruvidan qaytarilgan iteratorni aylanib chiqish natijalarini vectorga yig'amiz. Natijada bu vectorda asl vectorning har bir elementi 1 ga oshirilgan holda bo'ladi.

**Fayl nomi: src/main.rs**

```rust
    let v1: Vec<i32> = vec![1, 2, 3];

    let v2: Vec<_> = v1.iter().map(|x| x + 1).collect();

    assert_eq!(v2, vec![2, 3, 4]);
```

*13-15-listing: Yangi iterator yaratish uchun `map` metodini chaqirish, keyin yangi iteratorni iste'mol qilib, vector yaratish uchun `collect` metodini chaqirish*

`map` closure olgani uchun, har bir element ustida bajarmoqchi bo'lgan istalgan amalni ko'rsatishimiz mumkin. Bu closurelar `Iterator` traiti beradigan aylanib chiqish xatti-harakatidan qayta foydalanib, ba'zi xatti-harakatni moslashtirish imkonini berishiga ajoyib misol.

Murakkab amallarni o'qishga qulay tarzda bajarish uchun iterator adapterlarining bir nechta chaqiruvini zanjir qilib ulashingiz mumkin. Lekin hamma iteratorlar dangasa bo'lgani uchun, iterator adapterlari chaqiruvlaridan natija olishda iste'mol qiluvchi adapter metodlaridan birini chaqirishingiz shart.

## O'z muhitini ushlaydigan closurelar

Ko'p iterator adapterlari argument sifatida closurelarni oladi va odatda iterator adapterlariga argument sifatida ko'rsatadigan closurelarimiz o'z muhitini ushlab oladigan closurelar bo'ladi.

Bu misolda closure oladigan `filter` metodidan foydalanamiz. Closure iteratordan element oladi va `bool` qaytaradi. Closure `true` qaytarsa, qiymat `filter` hosil qilgan iteratorga kiritiladi. Closure `false` qaytarsa, qiymat kiritilmaydi.

13-16-listingda `Shoe` struct instancelari to'plamini aylanib chiqish uchun muhitidan `shoe_size` o'zgaruvchisini ushlab oladigan closure bilan `filter` dan foydalanamiz. U faqat ko'rsatilgan o'lchamdagi poyabzallarni qaytaradi.

**Fayl nomi: src/lib.rs**

```rust,ignore
#[derive(PartialEq, Debug)]
struct Shoe {
    size: u32,
    style: String,
}

fn shoes_in_size(shoes: Vec<Shoe>, shoe_size: u32) -> Vec<Shoe> {
    shoes.into_iter().filter(|s| s.size == shoe_size).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_by_size() {
        let shoes = vec![
            Shoe {
                size: 10,
                style: String::from("sneaker"),
            },
            Shoe {
                size: 13,
                style: String::from("sandal"),
            },
            Shoe {
                size: 10,
                style: String::from("boot"),
            },
        ];

        let in_my_size = shoes_in_size(shoes, 10);

        assert_eq!(
            in_my_size,
            vec![
                Shoe {
                    size: 10,
                    style: String::from("sneaker")
                },
                Shoe {
                    size: 10,
                    style: String::from("boot")
                },
            ]
        );
    }
}
```

*13-16-listing: `shoe_size` ni ushlab oladigan closure bilan `filter` metodidan foydalanish*

`shoes_in_size` funksiyasi parametr sifatida poyabzallar vectorining ownershipini va poyabzal o'lchamini oladi. U faqat ko'rsatilgan o'lchamdagi poyabzallar bor vectorni qaytaradi.

`shoes_in_size` tanasida vector ownershipini oladigan iterator yaratish uchun `into_iter` ni chaqiramiz. Keyin bu iteratorni faqat closure `true` qaytaradigan elementlar bor yangi iteratorga moslashtirish uchun `filter` ni chaqiramiz.

Closure muhitdan `shoe_size` parametrini ushlab oladi va qiymatni har bir poyabzalning o'lchami bilan solishtirib, faqat ko'rsatilgan o'lchamdagi poyabzallarni qoldiradi. Oxirida `collect` ni chaqirish moslashtirilgan iterator qaytargan qiymatlarni funksiya qaytaradigan vectorga yig'adi.

Test `shoes_in_size` ni chaqirganimizda faqat biz ko'rsatgan qiymat bilan bir xil o'lchamdagi poyabzallarni olishimizni ko'rsatadi.

---

[← 13.1. Closurelar](ch13-01-closures.md) | [Mundarija](README.md) | [13.3. I/O loyihamizni yaxshilash →](ch13-03-improving-our-io-project.md)
