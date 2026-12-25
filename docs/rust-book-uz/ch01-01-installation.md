<a id="installation"></a>

# 1.1. O'rnatish

Birinchi qadam: Rustni o'rnatish. Rustni `rustup` orqali yuklab olamiz. Bu Rust versiyalari va ular bilan bog'liq vositalarni boshqaradigan buyruqlar qatori vositasi. Yuklab olish uchun internet kerak bo'ladi.

> Eslatma: agar biror sababga ko'ra `rustup` dan foydalanishni istamasangiz, boshqa variantlarni [Rustni o'rnatishning boshqa usullari sahifasida][otherinstall] ko'ring.

Quyidagi qadamlar Rust kompilyatorining eng so'nggi barqaror versiyasini o'rnatadi. Rustning barqarorlik kafolatlari kitobdagi kompilyatsiya bo'ladigan hamma misollar Rustning yangiroq versiyalarida ham kompilyatsiya bo'lishini ta'minlaydi. Chiqadigan natija versiyalar orasida biroz farq qilishi mumkin, chunki Rust xato va ogohlantirish xabarlarini tez-tez yaxshilab turadi. Boshqacha aytganda, shu qadamlar bilan o'rnatgan har qanday yangi barqaror Rust versiyasi bu kitobdagi material bilan kutilganidek ishlashi kerak.

> ## Buyruqlar qatori yozuvi
>
> Bu bobda va butun kitob davomida terminalda ishlatiladigan ba'zi buyruqlarni ko'rsatamiz. Terminalga yozishingiz kerak bo'lgan qatorlarning hammasi `$` bilan boshlanadi. `$` belgisini yozish shart emas: u har bir buyruq boshlanishini bildirish uchun ko'rsatiladigan buyruqlar qatori belgisi. `$` bilan boshlanmaydigan qatorlar odatda oldingi buyruqning natijasini ko'rsatadi. Bundan tashqari, faqat PowerShellga tegishli misollarda `$` o'rniga `>` ishlatiladi.

## Linux yoki macOS tizimida `rustup` ni o'rnatish

Linux yoki macOSdan foydalanayotgan bo'lsangiz, terminalni oching va quyidagi buyruqni kiriting:

```console
$ curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
```

Bu buyruq skriptni yuklab oladi va `rustup` vositasini o'rnatishni boshlaydi, u esa Rustning eng so'nggi barqaror versiyasini o'rnatadi. Sizdan parol so'ralishi mumkin. O'rnatish muvaffaqiyatli tugasa, quyidagi qator chiqadi:

```text
Rust is installed now. Great!
```

Sizga *linker* ham kerak bo'ladi. Bu Rust kompilyatsiya natijalarini bitta faylga birlashtirish uchun ishlatadigan dastur. U sizda allaqachon bo'lishi ehtimoli katta. Agar linker xatolari chiqsa, C kompilyatorini o'rnating, uning ichida odatda linker ham bo'ladi. C kompilyatori yana shuning uchun foydaliki, ba'zi keng tarqalgan Rust paketlari C kodga tayanadi va ularga C kompilyatori kerak bo'ladi.

macOSda C kompilyatorini quyidagi buyruq bilan olish mumkin:

```console
$ xcode-select --install
```

Linux foydalanuvchilari odatda o'z distributivining hujjatlariga ko'ra GCC yoki Clangni o'rnatishi kerak. Masalan, Ubuntudan foydalansangiz, `build-essential` paketini o'rnatishingiz mumkin.

## Windows tizimida `rustup` ni o'rnatish

Windowsda [https://www.rust-lang.org/tools/install][install] sahifasiga kiring va Rustni o'rnatish ko'rsatmalariga amal qiling. O'rnatishning bir bosqichida sizga Visual Studioni o'rnatish taklif qilinadi. U linker va dasturlarni kompilyatsiya qilish uchun kerakli nativ kutubxonalarni beradi. Bu qadamda qo'shimcha yordam kerak bo'lsa, [https://rust-lang.github.io/rustup/installation/windows-msvc.html][msvc] sahifasini ko'ring.

Kitobning qolgan qismida ham *cmd.exe*, ham PowerShellda ishlaydigan buyruqlar ishlatiladi. Farq bo'lsa, qaysi birini ishlatish kerakligini tushuntiramiz.

<a id="troubleshooting"></a>

## Muammolarni bartaraf etish

Rust to'g'ri o'rnatilganini tekshirish uchun shell oching va quyidagi qatorni kiriting:

```console
$ rustc --version
```

Chiqarilgan eng so'nggi barqaror versiyaning raqami, commit hash qiymati va commit sanasini quyidagi formatda ko'rishingiz kerak:

```text
rustc x.y.z (abcabcabc yyyy-mm-dd)
```

Shu ma'lumotni ko'rsangiz, Rust muvaffaqiyatli o'rnatilgan! Ko'rmasangiz, Rust `%PATH%` tizim o'zgaruvchisida bor-yo'qligini quyidagicha tekshiring.

Windows CMDda:

```console
> echo %PATH%
```

PowerShellda:

```powershell
> echo $env:Path
```

Linux va macOSda:

```console
$ echo $PATH
```

Agar bularning hammasi to'g'ri bo'lsa-yu, Rust baribir ishlamasa, yordam olish mumkin bo'lgan bir nechta joy bor. Boshqa Rustaceanlar (biz o'zimizni shunday hazil laqab bilan ataymiz) bilan qanday bog'lanishni [hamjamiyat sahifasidan][community] bilib oling.

## Yangilash va o'chirish

Rust `rustup` orqali o'rnatilgach, yangi chiqqan versiyaga yangilash oson. Shellda quyidagi yangilash skriptini ishga tushiring:

```console
$ rustup update
```

Rust va `rustup` ni o'chirish uchun shellda quyidagi o'chirish skriptini ishga tushiring:

```console
$ rustup self uninstall
```

## Lokal hujjatlarni o'qish

Rust bilan birga hujjatlarning lokal nusxasi ham o'rnatiladi, shuning uchun ularni oflayn o'qiy olasiz. Lokal hujjatlarni brauzerda ochish uchun `rustup doc` buyrug'ini bering.

Standart kutubxonadagi biror tur yoki funksiya nima qilishini yoki undan qanday foydalanishni bilmasangiz, javobni dasturlash interfeysi (API) hujjatlaridan qidiring!

## Matn muharrirlari va IDElardan foydalanish

Bu kitob Rust kodini qaysi vositalarda yozishingiz haqida hech narsani shart qilib qo'ymaydi. Deyarli har qanday matn muharriri bu ishga yaraydi! Shunday bo'lsa-da, ko'plab matn muharrirlari va integratsiyalashgan dasturlash muhitlarida (IDE) Rust uchun tayyor qo'llab-quvvatlash bor. Muharrir va IDElarning ancha yangi ro'yxatini Rust saytidagi [vositalar sahifasidan][tools] topishingiz mumkin.

## Bu kitob bilan oflayn ishlash

Bir nechta misolda standart kutubxonadan tashqaridagi Rust paketlaridan foydalanamiz. Ular ustida ishlash uchun internet bo'lishi yoki bu bog'liqliklar oldindan yuklab olingan bo'lishi kerak. Bog'liqliklarni oldindan yuklab olish uchun quyidagi buyruqlarni bering. (`cargo` nima ekanini va bu buyruqlarning har biri nima qilishini keyinroq batafsil tushuntiramiz.)

```console
$ cargo new get-dependencies
$ cd get-dependencies
$ cargo add rand@0.10.1 trpl@0.2.0
```

Bu buyruqlar shu paketlarni keshga yuklab qo'yadi, keyin ularni qayta yuklab olish shart bo'lmaydi. Buyruq bajarilgandan keyin `get-dependencies` papkasini saqlab qo'yishning hojati yo'q. Bu buyruqni bajargan bo'lsangiz, kitobning qolgan qismidagi hamma `cargo` buyruqlariga `--offline` flagini qo'shib, tarmoqqa murojaat qilish o'rniga keshdagi versiyalardan foydalanishingiz mumkin.

[otherinstall]: https://forge.rust-lang.org/infra/other-installation-methods.html
[install]: https://www.rust-lang.org/tools/install
[msvc]: https://rust-lang.github.io/rustup/installation/windows-msvc.html
[community]: https://www.rust-lang.org/community
[tools]: https://www.rust-lang.org/tools

---

[← 1-bob. Ishni boshlash](ch01-00-getting-started.md) | [Mundarija](README.md) | [1.2. Hello, World! →](ch01-02-hello-world.md)
