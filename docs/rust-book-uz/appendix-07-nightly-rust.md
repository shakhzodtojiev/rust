# G ilova: Rust qanday yaratiladi va “nightly Rust”

Bu ilova Rust qanday yaratilishi va bu Rust dasturchisi sifatida sizga qanday ta'sir qilishi haqida.

## Turg'unliksiz barqarorlik

Til sifatida Rust kodingizning barqarorligi haqida *juda* qayg'uradi. Biz Rust siz suyana oladigan mustahkam poydevor bo'lishini xohlaymiz, hamma narsa doim o'zgarib turganida esa buning iloji bo'lmasdi. Shu bilan birga, yangi imkoniyatlar bilan tajriba o'tkaza olmasak, muhim kamchiliklarni ular chiqqandan keyin, endi hech narsani o'zgartirib bo'lmaydigan paytda bilib qolishimiz mumkin.

Bu muammoga yechimimizni “turg'unliksiz barqarorlik” deb ataymiz va asosiy tamoyilimiz mana bu: barqaror Rustning yangi versiyasiga o'tishdan hech qachon qo'rqmasligingiz kerak. Har bir yangilanish qiyinchiliksiz o'tishi, shu bilan birga sizga yangi imkoniyatlar, kamroq bug va tezroq kompilyatsiya olib kelishi kerak.

## Chux-chux! Reliz kanallari va poyezdga chiqish

Rustni ishlab chiqish *poyezdlar jadvali* (train schedule) asosida ishlaydi. Ya'ni butun ishlab chiqish Rust repozitoriysining main branchida bajariladi. Relizlar Cisco IOS va boshqa dasturiy ta'minot loyihalarida ishlatilgan reliz poyezdi modeliga amal qiladi. Rustda uchta *reliz kanali* bor:

- Nightly
- Beta
- Stable (barqaror)

Ko'pchilik Rust dasturchilari asosan stable kanalidan foydalanadi, lekin eksperimental yangi imkoniyatlarni sinab ko'rmoqchi bo'lganlar nightly yoki betadan foydalanishi mumkin.

Ishlab chiqish va reliz jarayoni qanday ishlashiga misol: faraz qilaylik, Rust jamoasi Rust 1.5 relizi ustida ishlayapti. Bu reliz 2015-yil dekabrda chiqqan, lekin u bizga haqiqiy versiya raqamlarini beradi. Rustga yangi imkoniyat qo'shiladi: main branchga yangi commit tushadi. Har kecha Rustning yangi nightly versiyasi chiqariladi. Har kun reliz kuni va bu relizlarni reliz infratuzilmamiz avtomatik yaratadi. Shunday qilib, vaqt o'tishi bilan relizlarimiz har kecha bir marta mana bunday chiqadi:

```text
nightly: * - - * - - *
```

Har olti haftada yangi reliz tayyorlash vaqti keladi! Rust repozitoriysining `beta` branchi nightly ishlatadigan main branchdan ajralib chiqadi. Endi ikkita reliz bor:

```text
nightly: * - - * - - *
                     |
beta:                *
```

Ko'pchilik Rust foydalanuvchilari beta relizlardan faol foydalanmaydi, lekin Rustga ehtimoliy regressiyalarni topishda yordam berish uchun o'z CI tizimida beta bilan test qiladi. Shu orada nightly reliz har kecha chiqishda davom etadi:

```text
nightly: * - - * - - * - - * - - *
                     |
beta:                *
```

Aytaylik, regressiya topildi. Regressiya barqaror relizga o'tib ketishidan oldin beta relizni sinab ko'rishga vaqtimiz bo'lgani yaxshi bo'ldi! Tuzatish main branchga qo'llanadi, shunda nightly tuzaladi, keyin tuzatish `beta` branchiga ham ko'chiriladi va betaning yangi relizi chiqariladi:

```text
nightly: * - - * - - * - - * - - * - - *
                     |
beta:                * - - - - - - - - *
```

Birinchi beta yaratilganidan olti hafta o'tgach, barqaror reliz vaqti keladi! `stable` branchi `beta` branchidan yaratiladi:

```text
nightly: * - - * - - * - - * - - * - - * - * - *
                     |
beta:                * - - - - - - - - *
                                       |
stable:                                *
```

Ura! Rust 1.5 tayyor! Biroq bitta narsani unutdik: olti hafta o'tgani uchun bizga Rustning *keyingi* versiyasi, ya'ni 1.6 uchun ham yangi beta kerak. Shuning uchun `stable` branchi `beta` dan ajralib chiqqach, `beta` ning keyingi versiyasi yana `nightly` dan ajralib chiqadi:

```text
nightly: * - - * - - * - - * - - * - - * - * - *
                     |                         |
beta:                * - - - - - - - - *       *
                                       |
stable:                                *
```

Bu “poyezd modeli” deb ataladi, chunki har olti haftada reliz “stansiyadan jo'naydi”, lekin barqaror reliz sifatida yetib kelishidan oldin u hali beta kanali bo'ylab yo'l bosib o'tishi kerak.

Rust har olti haftada soat kabi aniq reliz chiqaradi. Bitta Rust relizining sanasini bilsangiz, keyingisining sanasini ham bilasiz: u olti haftadan keyin bo'ladi. Relizlar har olti haftaga rejalashtirilgani shunisi bilan yaxshiki, keyingi poyezd tez orada keladi. Biror imkoniyat ma'lum relizga ulgurmay qolsa, xavotirlanishga hojat yo'q: yana bittasi tez orada chiqadi! Bu reliz muddati yaqinlashganda hali yetarlicha sayqallanmagan imkoniyatlarni shoshilib kiritib yuborish bosimini kamaytiradi.

Bu jarayon tufayli har doim Rustning keyingi buildini sinab ko'rib, unga o'tish oson ekaniga o'zingiz ishonch hosil qilishingiz mumkin: beta reliz kutilganidek ishlamasa, bu haqda jamoaga xabar berishingiz mumkin va u keyingi barqaror reliz chiqishidan oldin tuzatiladi! Beta relizda biror narsa buzilishi nisbatan kam uchraydi, lekin `rustc` ham dasturiy ta'minot, unda ham buglar bo'ladi.

## Qo'llab-quvvatlash muddati

Rust loyihasi eng so'nggi barqaror versiyani qo'llab-quvvatlaydi. Yangi barqaror versiya chiqqanda eski versiyaning qo'llab-quvvatlash muddati tugaydi (EOL, end of life). Demak, har bir versiya olti hafta davomida qo'llab-quvvatlanadi.

<a id="unstable-features"></a>

## Barqaror bo'lmagan imkoniyatlar

Bu reliz modelining yana bir nozik tomoni bor: barqaror bo'lmagan imkoniyatlar. Rust ma'lum relizda qaysi imkoniyatlar yoqilganini belgilash uchun “feature flaglar” deb ataladigan usuldan foydalanadi. Yangi imkoniyat faol ishlab chiqilayotgan bo'lsa, u main branchga, demak, nightlyga ham tushadi, lekin *feature flag* ortida turadi. Foydalanuvchi sifatida hali ishlab chiqilayotgan imkoniyatni sinab ko'rmoqchi bo'lsangiz, buni qila olasiz, lekin buning uchun Rustning nightly relizidan foydalanishingiz va imkoniyatni yoqish uchun manba kodingizni tegishli flag bilan belgilashingiz kerak.

Rustning beta yoki stable relizidan foydalanayotgan bo'lsangiz, hech qanday feature flagdan foydalana olmaysiz. Yangi imkoniyatlarni abadiy barqaror deb e'lon qilishimizdan oldin ularni amalda sinab ko'rishimizga imkon beradigan asosiy narsa shu. Eng so'nggi yangiliklarni sinab ko'rmoqchi bo'lganlar buni qila oladi, mustahkam barqarorlik xohlaganlar esa stableda qolib, kodi buzilmasligiga ishona oladi. Turg'unliksiz barqarorlik.

Bu kitobda faqat barqaror imkoniyatlar haqida ma'lumot bor, chunki ishlab chiqilayotgan imkoniyatlar hali o'zgarib turadi va kitob yozilgan payt bilan ular barqaror buildlarda yoqilgan payt orasida albatta farq qiladi. Faqat nightlyda mavjud imkoniyatlarning hujjatlarini internetdan topishingiz mumkin.

## Rustup va Rust nightlyning o'rni

Rustup Rustning har xil reliz kanallari orasida butun tizim bo'yicha yoki har bir loyihada alohida almashishni osonlashtiradi. Standart holatda sizda barqaror Rust o'rnatilgan bo'ladi. Masalan, nightlyni o'rnatish uchun:

```console
$ rustup toolchain install nightly
```

`rustup` bilan o'rnatgan hamma *toolchainlaringizni* (Rust relizlari va ularga tegishli komponentlar) ham ko'rishingiz mumkin. Mana mualliflardan birining Windows kompyuteridagi misol:

```powershell
> rustup toolchain list
stable-x86_64-pc-windows-msvc (default)
beta-x86_64-pc-windows-msvc
nightly-x86_64-pc-windows-msvc
```

Ko'rib turganingizdek, stable toolchain standart qilib belgilangan. Ko'pchilik Rust foydalanuvchilari ko'pincha stabledan foydalanadi. Siz ham ko'pincha stabledan foydalanib, lekin eng yangi imkoniyat kerak bo'lgani uchun ma'lum bir loyihada nightlydan foydalanishni xohlashingiz mumkin. Buning uchun shu loyihaning papkasida `rustup override` dan foydalanib, siz shu papkada bo'lganingizda `rustup` nightly toolchaindan foydalanishini belgilab qo'ya olasiz:

```console
$ cd ~/projects/needs-nightly
$ rustup override set nightly
```

Endi *~/projects/needs-nightly* ichida har safar `rustc` yoki `cargo` ni chaqirganingizda, `rustup` standart barqaror Rustdan emas, nightly Rustdan foydalanayotganingizni ta'minlaydi. Rust loyihalaringiz ko'p bo'lganda bu juda qo'l keladi!

## RFC jarayoni va jamoalar

Xo'sh, bu yangi imkoniyatlar haqida qanday bilib olasiz? Rustni ishlab chiqish modeli *fikr so'rash jarayoniga (RFC, Request For Comments)* amal qiladi. Rustda biror yaxshilanishni xohlasangiz, RFC deb ataladigan taklif yozishingiz mumkin.

Rustni yaxshilash uchun RFCni har kim yozishi mumkin, takliflarni esa mavzular bo'yicha ko'plab kichik jamoalardan tashkil topgan Rust jamoasi ko'rib chiqadi va muhokama qiladi. Jamoalarning to'liq ro'yxati [Rust veb-saytida](https://www.rust-lang.org/governance) bor, unda loyihaning har bir sohasi uchun jamoalar keltirilgan: til dizayni, kompilyator implementatsiyasi, infratuzilma, hujjatlar va boshqalar. Tegishli jamoa taklifni va fikrlarni o'qiydi, o'z fikrlarini yozadi va oxir-oqibat imkoniyatni qabul qilish yoki rad etish bo'yicha umumiy kelishuvga kelinadi.

Imkoniyat qabul qilinsa, Rust repozitoriysida issue ochiladi va kimdir uni implement qilishi mumkin. Uni implement qiladigan odam imkoniyatni dastlab taklif qilgan odam bo'lmasligi ham mumkin! Implementatsiya tayyor bo'lgach, [“Barqaror bo'lmagan imkoniyatlar”](#unstable-features) bo'limida muhokama qilganimizdek, u main branchga feature gate ortida tushadi.

Biroz vaqt o'tib, nightly relizlardan foydalanadigan Rust dasturchilari yangi imkoniyatni sinab ko'rishga ulgurgach, jamoa a'zolari bu imkoniyatni va uning nightlyda qanday ishlaganini muhokama qiladi, keyin u barqaror Rustga kirishi kerak yoki kerak emasligini hal qiladi. Oldinga siljishga qaror qilinsa, feature gate olib tashlanadi va imkoniyat endi barqaror hisoblanadi! U poyezdga chiqib, Rustning yangi barqaror relizida yetib keladi.

---

[← F ilova: kitobning tarjimalari](appendix-06-translation.md) | [Mundarija](README.md)
