# 8-bob. Keng tarqalgan to'plamlar

Rust standart kutubxonasida *to'plamlar* (collections) deb ataladigan bir qator juda foydali ma'lumot tuzilmalari bor. Boshqa ma'lumot turlarining aksariyati bitta aniq qiymatni ifodalaydi, to'plamlarda esa bir nechta qiymat bo'lishi mumkin. Tilga o'rnatilgan massiv va tuple turlaridan farqli ravishda, bu to'plamlar ko'rsatadigan ma'lumot heapda saqlanadi. Demak, ma'lumot miqdori kompilyatsiya vaqtida ma'lum bo'lishi shart emas va dastur ishlayotganda u ko'payishi yoki kamayishi mumkin. Har bir to'plam turining imkoniyatlari va xarajatlari har xil, hozirgi vaziyatingizga mosini tanlash esa vaqt o'tishi bilan rivojlanadigan mahorat. Bu bobda Rust dasturlarida juda ko'p ishlatiladigan uchta to'plamni muhokama qilamiz:

- *Vector* o'zgaruvchan sondagi qiymatlarni yonma-yon saqlash imkonini beradi.
- *String* belgilar to'plami. `String` turini oldin aytib o'tganmiz, lekin bu bobda u haqda chuqur gaplashamiz.
- *Hash map* qiymatni ma'lum kalit bilan bog'lash imkonini beradi. U *map* deb ataladigan umumiyroq ma'lumot tuzilmasining aniq bir implementatsiyasi.

Standart kutubxona taqdim etgan boshqa to'plam turlari haqida bilish uchun [hujjatlarga][collections] qarang.

Vectorlar, stringlar va hash maplarni qanday yaratish va yangilashni, shuningdek har birini nima o'ziga xos qilishini muhokama qilamiz.

[collections]: https://doc.rust-lang.org/std/collections/index.html

---

[← 7.5. Modullarni alohida fayllarga ajratish](ch07-05-separating-modules-into-different-files.md) | [Mundarija](README.md) | [8.1. Qiymatlar ro'yxatini vectorlarda saqlash →](ch08-01-vectors.md)
