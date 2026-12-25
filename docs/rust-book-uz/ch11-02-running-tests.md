<a id="controlling-how-tests-are-run"></a>

# 11.2. Testlarning ishga tushishini boshqarish

`cargo run` kodingizni kompilyatsiya qilib, keyin hosil bo'lgan binary faylni ishga tushirgani kabi, `cargo test` ham kodingizni test rejimida kompilyatsiya qiladi va hosil bo'lgan test binary faylini ishga tushiradi. `cargo test` yaratgan binary faylning standart xatti-harakati hamma testlarni parallel ishga tushirish va test davomida chiqarilgan matnni ushlab qolish: bu matn ekranga chiqmaydi va test natijalariga tegishli ma'lumotni o'qish osonlashadi. Biroq bu standart xatti-harakatni o'zgartirish uchun buyruqlar qatori opsiyalarini ko'rsatishingiz mumkin.

Ba'zi buyruqlar qatori opsiyalari `cargo test` ga, ba'zilari hosil bo'lgan test binary fayliga beriladi. Bu ikki turdagi argumentlarni ajratish uchun avval `cargo test` ga beriladigan argumentlarni, keyin `--` ajratuvchisini va undan so'ng test binary fayliga beriladiganlarini yozasiz. `cargo test --help` ni ishga tushirish `cargo test` bilan ishlatishingiz mumkin bo'lgan opsiyalarni, `cargo test -- --help` ni ishga tushirish esa ajratuvchidan keyin ishlatishingiz mumkin bo'lgan opsiyalarni ko'rsatadi. Bu opsiyalar [*The `rustc` Book* kitobining “Tests” bo'limida][tests] ham yozilgan.

## Testlarni parallel yoki ketma-ket ishga tushirish

Bir nechta testni ishga tushirganingizda, standart holatda ular threadlar yordamida parallel ishlaydi, ya'ni tezroq tugaydi va natijani tezroq olasiz. Testlar bir vaqtda ishlagani uchun, testlaringiz bir-biriga yoki biror umumiy holatga, jumladan joriy ish papkasi yoki muhit o'zgaruvchilari kabi umumiy muhitga bog'liq emasligiga ishonch hosil qilishingiz shart.

Masalan, testlaringizning har biri diskda *test-output.txt* nomli fayl yaratadigan va shu faylga biror ma'lumot yozadigan kodni ishga tushiradi deylik. Keyin har bir test shu fayldagi ma'lumotni o'qiydi va faylda har bir testda har xil bo'lgan ma'lum qiymat borligini tasdiqlaydi. Testlar bir vaqtda ishlagani uchun, bir test faylga yozib, uni o'qib olguncha boshqa test faylni qayta yozib yuborishi mumkin. Shunda ikkinchi test yiqiladi, lekin bunga sabab kodning noto'g'riligi emas, parallel ishlaganda testlarning bir-biriga xalaqit bergani bo'ladi. Bir yechim har bir test boshqa-boshqa faylga yozishini ta'minlash, boshqa yechim esa testlarni bittadan ishga tushirish.

Testlarni parallel ishga tushirishni xohlamasangiz yoki ishlatiladigan threadlar sonini aniqroq boshqarmoqchi bo'lsangiz, test binary fayliga `--test-threads` flagini va ishlatmoqchi bo'lgan threadlar sonini berishingiz mumkin. Quyidagi misolga qarang:

```console
$ cargo test -- --test-threads=1
```

Test threadlari sonini `1` qilib belgiladik, bu dasturga parallelizmdan foydalanmaslikni aytadi. Testlarni bitta thread bilan ishga tushirish ularni parallel ishga tushirishdan ko'ra ko'proq vaqt oladi, lekin testlar umumiy holatdan foydalansa, bir-biriga xalaqit bermaydi.

## Funksiya chiqargan natijani ko'rsatish

Standart holatda test o'tsa, Rustning test kutubxonasi standart chiqishga chiqarilgan hamma narsani ushlab qoladi. Masalan, testda `println!` ni chaqirsak va test o'tsa, terminalda `println!` natijasini ko'rmaymiz, faqat test o'tganini bildiradigan qatorni ko'ramiz. Test yiqilsa, standart chiqishga chiqarilgan narsani yiqilish xabarining qolgan qismi bilan birga ko'ramiz.

Misol tariqasida, 11-10-listingda parametrining qiymatini chiqaradigan va 10 qaytaradigan oddiygina funksiya, shuningdek, bitta o'tadigan va bitta yiqiladigan test bor.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/panics.svg" width="50" alt="Ferris"> *Bu kod panic qiladi!*

```rust,ignore
fn prints_and_returns_10(a: i32) -> i32 {
    println!("I got the value {a}");
    10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_test_will_pass() {
        let value = prints_and_returns_10(4);
        assert_eq!(value, 10);
    }

    #[test]
    fn this_test_will_fail() {
        let value = prints_and_returns_10(8);
        assert_eq!(value, 5);
    }
}
```

*11-10-listing: `println!` ni chaqiradigan funksiya uchun testlar*

Bu testlarni `cargo test` bilan ishga tushirsak, quyidagi natijani ko'ramiz:

```console
$ cargo test
   Compiling silly-function v0.1.0 (file:///projects/silly-function)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.58s
     Running unittests src/lib.rs (target/debug/deps/silly_function-160869f38cff9166)

running 2 tests
test tests::this_test_will_fail ... FAILED
test tests::this_test_will_pass ... ok

failures:

---- tests::this_test_will_fail stdout ----
I got the value 8

thread 'tests::this_test_will_fail' (6019863) panicked at src/lib.rs:19:9:
assertion `left == right` failed
  left: 10
 right: 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::this_test_will_fail

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

E'tibor bering, bu natijaning hech qayerida o'tadigan test ishlaganda chiqariladigan `I got the value 4` ko'rinmaydi. Bu matn ushlab qolingan. Yiqilgan testning `I got the value 8` matni test xulosasining shu test yiqilishining sababi ham ko'rsatilgan bo'limida paydo bo'ladi.

O'tgan testlar chiqargan qiymatlarni ham ko'rmoqchi bo'lsak, `--show-output` bilan Rustga muvaffaqiyatli testlarning natijasini ham ko'rsatishni aytishimiz mumkin:

```console
$ cargo test -- --show-output
```

11-10-listingdagi testlarni `--show-output` flagi bilan yana ishga tushirsak, quyidagi natijani ko'ramiz:

```console
$ cargo test -- --show-output
   Compiling silly-function v0.1.0 (file:///projects/silly-function)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.60s
     Running unittests src/lib.rs (target/debug/deps/silly_function-160869f38cff9166)

running 2 tests
test tests::this_test_will_fail ... FAILED
test tests::this_test_will_pass ... ok

successes:

---- tests::this_test_will_pass stdout ----
I got the value 4


successes:
    tests::this_test_will_pass

failures:

---- tests::this_test_will_fail stdout ----
I got the value 8

thread 'tests::this_test_will_fail' (6022313) panicked at src/lib.rs:19:9:
assertion `left == right` failed
  left: 10
 right: 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::this_test_will_fail

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

<a id="running-a-subset-of-tests-by-name"></a>

## Testlarning bir qismini nomi bo'yicha ishga tushirish

To'liq testlar to'plamini ishga tushirish ba'zan uzoq vaqt olishi mumkin. Kodning ma'lum qismi ustida ishlayotgan bo'lsangiz, faqat shu kodga tegishli testlarni ishga tushirishni xohlashingiz mumkin. Ishga tushirmoqchi bo'lgan test(lar)ning nomi yoki nomlarini `cargo test` ga argument sifatida berib, qaysi testlarni ishga tushirishni tanlashingiz mumkin.

Testlarning bir qismini qanday ishga tushirishni ko'rsatish uchun, 11-11-listingda ko'rsatilganidek, avval `add_two` funksiyamiz uchun uchta test yaratamiz va qaysilarini ishga tushirishni tanlaymiz.

**Fayl nomi: src/lib.rs**

```rust,ignore
pub fn add_two(a: u64) -> u64 {
    a + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_two_and_two() {
        let result = add_two(2);
        assert_eq!(result, 4);
    }

    #[test]
    fn add_three_and_two() {
        let result = add_two(3);
        assert_eq!(result, 5);
    }

    #[test]
    fn one_hundred() {
        let result = add_two(100);
        assert_eq!(result, 102);
    }
}
```

*11-11-listing: Uch xil nomli uchta test*

Testlarni hech qanday argument bermasdan ishga tushirsak, avval ko'rganimizdek, hamma testlar parallel ishlaydi:

```console
$ cargo test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.62s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 3 tests
test tests::add_three_and_two ... ok
test tests::add_two_and_two ... ok
test tests::one_hundred ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### Bitta testni ishga tushirish

Faqat bitta testni ishga tushirish uchun `cargo test` ga istalgan test funksiyasining nomini berishimiz mumkin:

```console
$ cargo test one_hundred
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.69s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 1 test
test tests::one_hundred ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
```

Faqat `one_hundred` nomli test ishga tushdi, qolgan ikkita test bu nomga mos kelmadi. Test natijasi oxirida `2 filtered out` ni ko'rsatib, ishga tushmagan yana testlar borligini bildiradi.

Bu usulda bir nechta testning nomini ko'rsata olmaymiz: `cargo test` ga berilgan faqat birinchi qiymat ishlatiladi. Lekin bir nechta testni ishga tushirishning yo'li bor.

### Filtr bilan bir nechta testni ishga tushirish

Test nomining bir qismini ko'rsatishimiz mumkin, shunda nomi shu qiymatga mos keladigan istalgan test ishga tushadi. Masalan, testlarimizdan ikkitasining nomida `add` bo'lgani uchun, `cargo test add` ni ishga tushirib, shu ikkitasini ishga tushira olamiz:

```console
$ cargo test add
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.61s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 2 tests
test tests::add_three_and_two ... ok
test tests::add_two_and_two ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s
```

Bu buyruq nomida `add` bor hamma testlarni ishga tushirdi va `one_hundred` nomli testni filtrlab tashladi. Yana e'tibor bering, test joylashgan modul test nomining qismiga aylanadi, shuning uchun modul nomi bo'yicha filtrlab, moduldagi hamma testlarni ishga tushira olamiz.

<a id="ignoring-tests-unless-specifically-requested"></a>

## Alohida so'ralmaguncha testlarni o'tkazib yuborish

Ba'zan bir nechta maxsus test bajarilishi juda ko'p vaqt olishi mumkin, shuning uchun `cargo test` ni ko'p ishga tushirganingizda ularni chiqarib tashlashni xohlashingiz mumkin. Ishga tushirmoqchi bo'lgan hamma testlarni argument sifatida sanab chiqish o'rniga, ko'p vaqt oladigan testlarni chiqarib tashlash uchun `ignore` atributi bilan belgilashingiz mumkin, bu yerda ko'rsatilganidek:

**Fayl nomi: src/lib.rs**

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    #[ignore]
    fn expensive_test() {
        // ishlashi bir soat davom etadigan kod
    }
}
```

Chiqarib tashlamoqchi bo'lgan testimizda `#[test]` dan keyin `#[ignore]` qatorini qo'shamiz. Endi testlarimizni ishga tushirsak, `it_works` ishga tushadi, `expensive_test` esa yo'q:

```console
$ cargo test
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.60s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 2 tests
test tests::expensive_test ... ignored
test tests::it_works ... ok

test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`expensive_test` funksiyasi `ignored` deb ko'rsatilgan. Faqat o'tkazib yuborilgan testlarni ishga tushirmoqchi bo'lsak, `cargo test -- --ignored` dan foydalanishimiz mumkin:

```console
$ cargo test -- --ignored
   Compiling adder v0.1.0 (file:///projects/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.61s
     Running unittests src/lib.rs (target/debug/deps/adder-92948b65e88960b4)

running 1 test
test tests::expensive_test ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s

   Doc-tests adder

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Qaysi testlar ishga tushishini boshqarib, `cargo test` natijalari tez qaytishini ta'minlashingiz mumkin. `ignored` testlarning natijalarini tekshirish mantiqan to'g'ri bo'lgan paytga kelganingizda va natijalarni kutishga vaqtingiz bo'lsa, buning o'rniga `cargo test -- --ignored` ni ishga tushirishingiz mumkin. O'tkazib yuborilgan yoki yo'qligidan qat'i nazar hamma testlarni ishga tushirmoqchi bo'lsangiz, `cargo test -- --include-ignored` ni ishga tushirishingiz mumkin.

[tests]: https://doc.rust-lang.org/rustc/tests/index.html

---

[← 11.1. Testlar qanday yoziladi](ch11-01-writing-tests.md) | [Mundarija](README.md) | [11.3. Testlarni tashkil qilish →](ch11-03-test-organization.md)
