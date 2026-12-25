# B ilova: operatorlar va belgilar

Bu ilovada Rust sintaksisining lug'ati bor, unda operatorlar va yakka o'zi yoki yo'llar, genericlar, trait boundlar, makrolar, atributlar, izohlar, tuplelar va qavslar kontekstida uchraydigan boshqa belgilar keltirilgan.

## Operatorlar

B-1-jadvalda Rustdagi operatorlar, operator kontekstda qanday ko'rinishiga misol, qisqa tushuntirish va shu operatorni qayta yuklash mumkin yoki mumkin emasligi keltirilgan. Operatorni qayta yuklash mumkin bo'lsa, buning uchun ishlatiladigan tegishli trait ko'rsatilgan.

*B-1-jadval: operatorlar*

| Operator | Misol | Tushuntirish | Qayta yuklash mumkinmi? |
| ------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------- | -------------- |
| `!` | `ident!(...)`, `ident!{...}`, `ident![...]` | Makroni yoyish | |
| `!` | `!expr` | Bitlar bo'yicha yoki mantiqiy inkor | `Not` |
| `!=` | `expr != expr` | Teng emaslikka solishtirish | `PartialEq` |
| `%` | `expr % expr` | Arifmetik qoldiq | `Rem` |
| `%=` | `var %= expr` | Arifmetik qoldiq va qiymat berish | `RemAssign` |
| `&` | `&expr`, `&mut expr` | Borrow qilish | |
| `&` | `&type`, `&mut type`, `&'a type`, `&'a mut type` | Borrow qilingan pointer turi | |
| `&` | `expr & expr` | Bitlar bo'yicha AND (va) | `BitAnd` |
| `&=` | `var &= expr` | Bitlar bo'yicha AND va qiymat berish | `BitAndAssign` |
| `&&` | `expr && expr` | Mantiqiy AND, natija aniq bo'lishi bilan hisoblash to'xtaydi (short-circuiting) | |
| `*` | `expr * expr` | Arifmetik ko'paytirish | `Mul` |
| `*=` | `var *= expr` | Arifmetik ko'paytirish va qiymat berish | `MulAssign` |
| `*` | `*expr` | Dereference qilish | `Deref` |
| `*` | `*const type`, `*mut type` | Raw pointer | |
| `+` | `trait + trait`, `'a + trait` | Qo'shma tur cheklovi | |
| `+` | `expr + expr` | Arifmetik qo'shish | `Add` |
| `+=` | `var += expr` | Arifmetik qo'shish va qiymat berish | `AddAssign` |
| `,` | `expr, expr` | Argumentlar va elementlarni ajratish | |
| `-` | `- expr` | Arifmetik inkor (ishorani almashtirish) | `Neg` |
| `-` | `expr - expr` | Arifmetik ayirish | `Sub` |
| `-=` | `var -= expr` | Arifmetik ayirish va qiymat berish | `SubAssign` |
| `->` | `fn(...) -> type`, <code>&vert;...&vert; -> type</code> | Funksiya va closurening qaytarish turi | |
| `.` | `expr.ident` | Maydonga murojaat | |
| `.` | `expr.ident(expr, ...)` | Metod chaqiruvi | |
| `.` | `expr.0`, `expr.1` va hokazo | Tuple elementiga indeks bo'yicha murojaat | |
| `..` | `..`, `expr..`, `..expr`, `expr..expr` | O'ng chegarasi kirmaydigan oraliq literali | `PartialOrd` |
| `..=` | `..=expr`, `expr..=expr` | O'ng chegarasi kiradigan oraliq literali | `PartialOrd` |
| `..` | `..expr` | Struct literalini yangilash sintaksisi | |
| `..` | `variant(x, ..)`, `struct_type { x, .. }` | “Va qolgani” pattern bog'lanishi | |
| `...` | `expr...expr` | (Eskirgan, o'rniga `..=` dan foydalaning) Patternda: chegaralari kiradigan oraliq patterni | |
| `/` | `expr / expr` | Arifmetik bo'lish | `Div` |
| `/=` | `var /= expr` | Arifmetik bo'lish va qiymat berish | `DivAssign` |
| `:` | `pat: type`, `ident: type` | Cheklovlar | |
| `:` | `ident: expr` | Struct maydoniga boshlang'ich qiymat berish | |
| `:` | `'a: loop {...}` | Sikl yorlig'i | |
| `;` | `expr;` | Statement va elementni yakunlash | |
| `;` | `[...; len]` | O'lchami belgilangan massiv sintaksisining qismi | |
| `<<` | `expr << expr` | Chapga surish | `Shl` |
| `<<=` | `var <<= expr` | Chapga surish va qiymat berish | `ShlAssign` |
| `<` | `expr < expr` | “Kichik” solishtiruvi | `PartialOrd` |
| `<=` | `expr <= expr` | “Kichik yoki teng” solishtiruvi | `PartialOrd` |
| `=` | `var = expr`, `ident = type` | Qiymat berish/ekvivalentlik | |
| `==` | `expr == expr` | Tenglikka solishtirish | `PartialEq` |
| `=>` | `pat => expr` | Match tarmog'i sintaksisining qismi | |
| `>` | `expr > expr` | “Katta” solishtiruvi | `PartialOrd` |
| `>=` | `expr >= expr` | “Katta yoki teng” solishtiruvi | `PartialOrd` |
| `>>` | `expr >> expr` | O'ngga surish | `Shr` |
| `>>=` | `var >>= expr` | O'ngga surish va qiymat berish | `ShrAssign` |
| `@` | `ident @ pat` | Pattern bog'lanishi | |
| `^` | `expr ^ expr` | Bitlar bo'yicha istisnoli OR (XOR) | `BitXor` |
| `^=` | `var ^= expr` | Bitlar bo'yicha istisnoli OR va qiymat berish | `BitXorAssign` |
| <code>&vert;</code> | <code>pat &vert; pat</code> | Muqobil patternlar | |
| <code>&vert;</code> | <code>expr &vert; expr</code> | Bitlar bo'yicha OR (yoki) | `BitOr` |
| <code>&vert;=</code> | <code>var &vert;= expr</code> | Bitlar bo'yicha OR va qiymat berish | `BitOrAssign` |
| <code>&vert;&vert;</code> | <code>expr &vert;&vert; expr</code> | Mantiqiy OR, natija aniq bo'lishi bilan hisoblash to'xtaydi (short-circuiting) | |
| `?` | `expr?` | Xatoni yuqoriga uzatish | |

## Operator bo'lmagan belgilar

Quyidagi jadvallarda operator vazifasini bajarmaydigan, ya'ni funksiya yoki metod chaqiruvi kabi ishlamaydigan hamma belgilar keltirilgan.

B-2-jadvalda yakka o'zi keladigan va turli joylarda ishlatish mumkin bo'lgan belgilar ko'rsatilgan.

*B-2-jadval: mustaqil sintaksis*

| Belgi | Tushuntirish |
| ---------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `'ident` | Nomlangan lifetime yoki sikl yorlig'i |
| Ortidan bevosita `u8`, `i32`, `f64`, `usize` va hokazo keladigan raqamlar | Ma'lum turdagi son literali |
| `"..."` | String literal |
| `r"..."`, `r#"..."#`, `r##"..."##` va hokazo | Raw string literal; escape belgilar qayta ishlanmaydi |
| `b"..."` | Bayt string literal; string o'rniga baytlar massivini hosil qiladi |
| `br"..."`, `br#"..."#`, `br##"..."##` va hokazo | Raw bayt string literal; raw va bayt string literallarning birikmasi |
| `'...'` | Belgi literali |
| `b'...'` | ASCII bayt literali |
| <code>&vert;...&vert; expr</code> | Closure |
| `!` | Diverging funksiyalar uchun har doim bo'sh bo'lgan tur (bottom type) |
| `_` | “E'tiborsiz qoldiriladigan” pattern bog'lanishi; butun son literallarini o'qishni osonlashtirish uchun ham ishlatiladi |

B-3-jadvalda modullar ierarxiyasi orqali elementgacha bo'lgan yo'l kontekstida uchraydigan belgilar ko'rsatilgan.

*B-3-jadval: yo'llarga oid sintaksis*

| Belgi | Tushuntirish |
| --------------------------------------- | -------------------------------------------------------------------------------------------------------------|
| `ident::ident` | Nomlar fazosi (namespace) yo'li |
| `::path` | Crate ildiziga nisbatan yo'l (ya'ni ochiq ko'rsatilgan mutlaq yo'l) |
| `self::path` | Joriy modulga nisbatan yo'l (ya'ni ochiq ko'rsatilgan nisbiy yo'l) |
| `super::path` | Joriy modulning ota moduliga nisbatan yo'l |
| `type::ident`, `<type as trait>::ident` | Bog'langan konstantalar, funksiyalar va turlar |
| `<type>::...` | To'g'ridan-to'g'ri nomlab bo'lmaydigan turning bog'langan elementi (masalan, `<&T>::...`, `<[T]>::...` va hokazo) |
| `trait::method(...)` | Metodni aniqlaydigan traitni ko'rsatib, metod chaqiruvidagi noaniqlikni bartaraf qilish |
| `type::method(...)` | Metod aniqlangan turni ko'rsatib, metod chaqiruvidagi noaniqlikni bartaraf qilish |
| `<type as trait>::method(...)` | Trait va turni ko'rsatib, metod chaqiruvidagi noaniqlikni bartaraf qilish |

B-4-jadvalda generic tur parametrlaridan foydalanish kontekstida uchraydigan belgilar ko'rsatilgan.

*B-4-jadval: genericlar*

| Belgi | Tushuntirish |
| ------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `path<...>` | Tur ichida generic tur parametrlarini ko'rsatadi (masalan, `Vec<u8>`) |
| `path::<...>`, `method::<...>` | Ifoda ichida generic tur, funksiya yoki metod parametrlarini ko'rsatadi; ko'pincha *turbofish* deb ataladi (masalan, `"42".parse::<i32>()`) |
| `fn ident<...> ...` | Generic funksiyani aniqlash |
| `struct ident<...> ...` | Generic structni aniqlash |
| `enum ident<...> ...` | Generic enumni aniqlash |
| `impl<...> ...` | Generic implementatsiyani aniqlash |
| `for<...> type` | Yuqori tartibli (higher ranked) lifetime boundlari |
| `type<ident=type>` | Bir yoki bir nechta bog'langan turi aniq belgilangan generic tur (masalan, `Iterator<Item=T>`) |

B-5-jadvalda generic tur parametrlarini trait boundlar bilan cheklash kontekstida uchraydigan belgilar ko'rsatilgan.

*B-5-jadval: trait bound cheklovlari*

| Belgi | Tushuntirish |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `T: U` | `T` generic parametri `U` ni implement qiladigan turlar bilan cheklangan |
| `T: 'a` | `T` generic turi `'a` lifetimeidan uzoqroq yashashi kerak (ya'ni tur ichida, hatto bilvosita ham, lifetimei `'a` dan qisqa bo'lgan referencelar bo'lishi mumkin emas) |
| `T: 'static` | `T` generic turida `'static` bo'lmagan borrow qilingan referencelar yo'q |
| `'b: 'a` | `'b` generic lifetimei `'a` lifetimeidan uzoqroq yashashi kerak |
| `T: ?Sized` | Generic tur parametri o'lchami dinamik tur bo'lishiga ruxsat berish |
| `'a + trait`, `trait + trait` | Qo'shma tur cheklovi |

B-6-jadvalda makrolarni chaqirish yoki aniqlash va elementga atribut berish kontekstida uchraydigan belgilar ko'rsatilgan.

*B-6-jadval: makrolar va atributlar*

| Belgi | Tushuntirish |
| ------------------------------------------- | ------------------ |
| `#[meta]` | Tashqi atribut |
| `#![meta]` | Ichki atribut |
| `$ident` | Makrodagi almashtirish |
| `$ident:kind` | Makro metao'zgaruvchisi |
| `$(...)...` | Makrodagi takrorlanish |
| `ident!(...)`, `ident!{...}`, `ident![...]` | Makro chaqiruvi |

B-7-jadvalda izoh hosil qiladigan belgilar ko'rsatilgan.

*B-7-jadval: izohlar*

| Belgi | Tushuntirish |
| ---------- | ----------------------- |
| `//` | Qator izohi |
| `//!` | Ichki hujjat izohi, qator shaklida |
| `///` | Tashqi hujjat izohi, qator shaklida |
| `/*...*/` | Blok izohi |
| `/*!...*/` | Ichki hujjat izohi, blok shaklida |
| `/**...*/` | Tashqi hujjat izohi, blok shaklida |

B-8-jadvalda oddiy qavslar ishlatiladigan kontekstlar ko'rsatilgan.

*B-8-jadval: oddiy qavslar*

| Belgi | Tushuntirish |
| ------------------------ | ------------------------------------------------------------------------------------------- |
| `()` | Bo'sh tuple (ya'ni unit), ham literal, ham tur |
| `(expr)` | Qavs ichidagi ifoda |
| `(expr,)` | Bitta elementli tuple ifodasi |
| `(type,)` | Bitta elementli tuple turi |
| `(expr, ...)` | Tuple ifodasi |
| `(type, ...)` | Tuple turi |
| `expr(expr, ...)` | Funksiya chaqiruvi ifodasi; tuple `struct` larni va tuple `enum` variantlarini initsializatsiya qilish uchun ham ishlatiladi |

B-9-jadvalda jingalak qavslar ishlatiladigan kontekstlar ko'rsatilgan.

*B-9-jadval: jingalak qavslar*

| Kontekst | Tushuntirish |
| ------------ | ---------------- |
| `{...}` | Blok ifodasi |
| `Type {...}` | Struct literali |

B-10-jadvalda kvadrat qavslar ishlatiladigan kontekstlar ko'rsatilgan.

*B-10-jadval: kvadrat qavslar*

| Kontekst | Tushuntirish |
| -------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `[...]` | Massiv literali |
| `[expr; len]` | `expr` ning `len` ta nusxasidan iborat massiv literali |
| `[type; len]` | `type` turining `len` ta instanceidan iborat massiv turi |
| `expr[expr]` | To'plam elementiga indeks bo'yicha murojaat; qayta yuklash mumkin (`Index`, `IndexMut`) |
| `expr[..]`, `expr[a..]`, `expr[..b]`, `expr[a..b]` | “Indeks” sifatida `Range`, `RangeFrom`, `RangeTo` yoki `RangeFull` ishlatiladigan, to'plamdan slice olishga o'xshab ko'rinadigan indeks bo'yicha murojaat |

---

[← A ilova: kalit so'zlar](appendix-01-keywords.md) | [Mundarija](README.md) | [C ilova: derive qilinadigan traitlar →](appendix-03-derivable-traits.md)
