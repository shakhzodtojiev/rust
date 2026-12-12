# Fayl nomlash qoidalari va best practice'lar

Bu hujjat repodagi fayl va papkalarni qanday nomlashni tushuntiradi: Markdown hujjatlari, maxsus fayllar va Rust kodi uchun.

## Qisqacha

| Nima | Uslub | Misol |
|---|---|---|
| Markdown hujjatlar (`docs/`) | kebab-case (chiziqcha) | `rust-uzbek-resources.md` |
| Papkalar | kebab-case, kichik harf | `docs/`, `getting-started/` |
| Maxsus fayllar (repo ildizida) | KATTA HARF | `README.md`, `LICENSE` |
| Rust kod fayllari | snake_case (pastki chiziq) | `src/file_reader.rs` |
| Cargo paket (crate) nomi | kebab-case yoki snake_case (qat'iy qoida yo'q) | `rust-starter` |
| Rasmlar va boshqa fayllar | kebab-case | `ownership-diagram.png` |

## 1. Markdown fayllar: nega chiziqcha (-)?

**Qoida:** hujjat fayllari kichik harflarda, so'zlar chiziqcha bilan ajratiladi.

```
docs/rust-uzbek-resources.md     ✅
docs/file-naming.md              ✅
docs/rust_uzbek_resources.md     ❌ pastki chiziq
docs/RustUzbekResources.md       ❌ CamelCase
docs/rust uzbek resources.md     ❌ bo'sh joy
```

Sabablari:

1. **URL'da o'qilishi oson.** Fayl GitHub'da `.../docs/rust-uzbek-resources.md` manzilida ochiladi. Chiziqcha so'zlarni aniq ajratadi.
2. **Havolada yo'qolmaydi.** Havola tagiga chizilganda pastki chiziq (`_`) chiziq ichida ko'rinmay qoladi, chiziqcha esa ko'rinadi.
3. **Qidiruv tizimlari shunday tushunadi.** Google'ning hujjat yozish qo'llanmasiga ko'ra, qidiruv tizimlari chiziqchani so'zlar orasidagi bo'sh joy deb tushunadi, pastki chiziqni esa odatda tanimaydi.
4. **Markdown bilan to'qnashmaydi.** Markdown'da `_matn_` qiya (kursiv) yozuvni bildiradi. Fayl nomi matnda yozilganda pastki chiziq ba'zan formatni buzadi.
5. **Ko'pchilik shunday qiladi.** Masalan, Google hujjatlari va Rust kitobi (`ch03-02-data-types.html`) fayllarida kebab-case ishlatiladi.

## 2. Umumiy qoidalar

- **Faqat kichik harf.** macOS va Windows `Readme.md` bilan `readme.md` ni bir fayl deb biladi, Linux esa ikki xil fayl deb biladi. Kichik harf bunday xatolarning oldini oladi.
- **Faqat lotin harflari, raqamlar, `-` va `.`.** O'zbekcha `o'`, `g'` belgilari, bo'sh joy va boshqa belgilardan qoching: ular URL'da `%27`, `%20` ga aylanadi.
  - `o'rganish-rejasi.md` ❌ → `organish-rejasi.md` yoki `learning-plan.md` ✅
- **Qisqa va ma'noli.** Nomdan fayl nima haqida ekanini tushunish kerak: `notes.md` emas, `ownership-notes.md`.
- **Kengaytma doim `.md`.** `.markdown` ham ishlaydi, lekin `.md` umumqabul qilingan.
- **Ketma-ketlik muhim bo'lsa, raqam bilan boshlang.** Ikki xonali raqam ishlating, shunda tartib buzilmaydi:

```
docs/
├── 01-ornatish.md
├── 02-birinchi-dastur.md
├── 03-ozgaruvchilar.md
└── 10-ownership.md
```

- **Sanali yozuvlar uchun ISO formati:** `2026-12-13-rust-boshladim.md` (yil-oy-kun). Bunday nomlar o'z-o'zidan to'g'ri tartiblanadi.
- **Bir repoda bitta uslub.** Qaysi uslubni tanlasangiz ham, hamma joyda bir xil bo'lsin.

## 3. Maxsus fayllar: KATTA HARF

Repo ildizidagi standart fayllar katta harf bilan yoziladi. GitHub ularni avtomatik taniydi va alohida ko'rsatadi.

| Fayl | Vazifasi |
|---|---|
| `README.md` | Loyiha haqida asosiy ma'lumot, birinchi ko'rinadigan sahifa |
| `LICENSE` | Litsenziya (kengaytmasiz yoki `LICENSE.md`) |
| `CHANGELOG.md` | Versiyalardagi o'zgarishlar ro'yxati |
| `CONTRIBUTING.md` | Loyihaga qanday hissa qo'shish |
| `CODE_OF_CONDUCT.md` | Hamjamiyat xulq-atvor qoidalari |
| `SECURITY.md` | Xavfsizlik muammosini qanday xabar qilish |

Bu fayllarda pastki chiziq (`CODE_OF_CONDUCT.md`) odatiy hol, chunki bu umumqabul qilingan nom.

## 4. Rust fayllari: snake_case

Rust'da qoida boshqacha. Kod fayllari **pastki chiziq** bilan nomlanadi, chunki fayl nomi modul nomiga aylanadi, Rust modul nomlarida esa chiziqcha bo'lishi mumkin emas.

```
src/
├── main.rs
├── lib.rs
├── file_reader.rs     ✅  mod file_reader;
└── file-reader.rs     ❌  bunday modul yozib bo'lmaydi
```

Rust'ning boshqa nomlash qoidalari (RFC 430):

| Nima | Uslub | Misol |
|---|---|---|
| Modul, funksiya, o'zgaruvchi | snake_case | `read_file`, `user_name` |
| Struct, enum, trait | UpperCamelCase | `FileReader`, `Color` |
| Konstanta, static | SCREAMING_SNAKE_CASE | `MAX_SIZE` |
| Crate nomi (`Cargo.toml`) | kebab-case yoki snake_case | `rust-starter` |

Crate nomlari uchun Rust qo'llanmasida qat'iy qoida yo'q, ikkalasi ham ishlatiladi. Crate nomidagi chiziqcha kodda avtomatik pastki chiziqqa aylanadi: `rust-starter` → `use rust_starter;`.

Crate nomiga `-rs` yoki `-rust` qo'shmang: qo'llanma aytganidek, har bir crate baribir Rust'da yozilgan.

`cargo fmt` kod formatini, `cargo clippy` esa nomlash xatolarini ham tekshiradi.

## 5. Markdown yozish bo'yicha best practice'lar

- **Bitta `#` sarlavha.** Har bir faylda bitta asosiy sarlavha bo'lsin, qolganlari `##`, `###`.
- **Sarlavhalar tartibi.** `##` dan keyin to'g'ridan-to'g'ri `####` ga o'tmang.
- **Kod bloklarida til nomi.** ` ```rust `, ` ```bash ` yozing, shunda kod rangli ko'rinadi.
- **Nisbiy havolalar.** Repo ichidagi fayllarga `[Manbalar](rust-uzbek-resources.md)` ko'rinishida havola bering, to'liq URL bilan emas. Shunda havola boshqa branch va fork'larda ham ishlaydi.
- **Bo'sh qator.** Sarlavha, ro'yxat va kod blokidan oldin va keyin bitta bo'sh qator qoldiring.
- **Uzun qatorlar.** Har bir gapni yangi qatordan yozish `git diff` ni o'qishni osonlashtiradi.
- **Rasmlar alohida papkada.** `docs/images/` yoki `docs/assets/`, nomlari kebab-case.
- **Tekshiruvchi vosita.** `markdownlint` kabi vositalar Markdown yozuvidagi xatolarni topadi.

## 6. Shu repodagi tuzilma

```
rust/
├── README.md                     # loyiha haqida
├── Cargo.toml                    # paket sozlamalari
├── Cargo.lock
├── .gitignore
├── src/
│   └── main.rs                   # Rust kodi (snake_case)
└── docs/
    ├── file-naming.md            # shu hujjat (kebab-case)
    └── rust-uzbek-resources.md   # o'zbekcha o'quv manbalari
```

## Manbalar

- Google developer hujjatlari uslubi, fayl nomlari: https://developers.google.com/style/filenames
- Rust nomlash qoidalari (API Guidelines): https://rust-lang.github.io/api-guidelines/naming.html
