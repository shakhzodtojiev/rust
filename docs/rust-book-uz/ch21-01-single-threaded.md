# 21.1. Bitta threadli veb-server yaratish

Avval bitta threadli veb-serverni ishlaydigan qilamiz. Boshlashdan oldin veb-serverlar yaratishda qatnashadigan protokollarni qisqacha ko'rib chiqamiz. Bu protokollarning tafsilotlari kitob doirasidan tashqarida, lekin qisqacha tanishuv sizga kerakli ma'lumotni beradi.

Veb-serverlarda qatnashadigan ikkita asosiy protokol *Hypertext Transfer Protocol* *(HTTP)* va *Transmission Control Protocol* *(TCP)*. Ikkala protokol ham *so'rov-javob* (request-response) protokoli, ya'ni *klient* so'rov yuboradi, *server* esa so'rovlarni tinglaydi va klientga javob beradi. Bu so'rov va javoblarning mazmuni protokollarda belgilangan.

TCP ma'lumot bir serverdan boshqasiga qanday yetib borishi tafsilotlarini tasvirlaydigan, lekin bu ma'lumot nima ekanini belgilamaydigan pastroq darajadagi protokol. HTTP so'rov va javoblarning mazmunini belgilab, TCP ustiga quriladi. Texnik jihatdan HTTPdan boshqa protokollar bilan ham foydalanish mumkin, lekin hollarning mutlaq ko'pchiligida HTTP o'z ma'lumotini TCP orqali yuboradi. Biz TCP va HTTP so'rov va javoblarining xom baytlari bilan ishlaymiz.

## TCP ulanishini tinglash

Veb-serverimiz TCP ulanishini tinglashi kerak, shuning uchun birinchi bo'lib shu qism ustida ishlaymiz. Standart kutubxonada buni qilish imkonini beradigan `std::net` moduli bor. Odatdagidek yangi loyiha yaratamiz:

```console
$ cargo new hello
     Created binary (application) `hello` project
$ cd hello
```

Endi boshlash uchun 21-1-listingdagi kodni *src/main.rs* ga kiriting. Bu kod `127.0.0.1:7878` lokal manzilida kiruvchi TCP streamlarni tinglaydi. Kiruvchi stream kelganda u `Connection established!` ni chiqaradi.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        println!("Connection established!");
    }
}
```

*21-1-listing: Kiruvchi streamlarni tinglash va stream kelganda xabar chiqarish*

`TcpListener` yordamida `127.0.0.1:7878` manzilida TCP ulanishlarini tinglay olamiz. Manzilda ikki nuqtadan oldingi qism kompyuteringizni ifodalaydigan IP manzil (u har bir kompyuterda bir xil va aynan mualliflarning kompyuterini ifodalamaydi), `7878` esa port. Bu portni ikki sababga ko'ra tanladik: odatda bu portda HTTP qabul qilinmaydi, shuning uchun serverimiz kompyuteringizda ishlayotgan boshqa veb-server bilan to'qnashib qolishi ehtimoldan yiroq, bundan tashqari 7878 telefon tugmalarida terilgan *rust* so'zi.

Bu holda `bind` funksiyasi `new` funksiyasi kabi ishlaydi: u yangi `TcpListener` instanceini qaytaradi. Funksiya `bind` deb ataladi, chunki tarmoqlarda tinglash uchun portga ulanish “portga bog'lanish” (binding to a port) deyiladi.

`bind` funksiyasi `Result<T, E>` qaytaradi, bu bog'lanish muvaffaqiyatsiz bo'lishi mumkinligini bildiradi, masalan, dasturimizning ikkita nusxasini ishga tushirsak va shu tariqa ikkita dastur bir xil portni tinglasa. Oddiy serverni faqat o'rganish maqsadida yozayotganimiz uchun, bunday xatolarni qayta ishlash haqida qayg'urmaymiz; buning o'rniga xato yuz bersa, dasturni to'xtatish uchun `unwrap` dan foydalanamiz.

`TcpListener` dagi `incoming` metodi bizga streamlar ketma-ketligini (aniqrog'i, `TcpStream` turidagi streamlarni) beradigan iterator qaytaradi. Bitta *stream* klient va server orasidagi ochiq ulanishni ifodalaydi. *Ulanish* (connection) klient serverga ulanadigan, server javob hosil qiladigan va server ulanishni yopadigan to'liq so'rov va javob jarayonining nomi. Demak, klient nima yuborganini ko'rish uchun `TcpStream` dan o'qiymiz va keyin klientga ma'lumot qaytarish uchun javobimizni streamga yozamiz. Umuman olganda, bu `for` sikli har bir ulanishni navbat bilan qayta ishlaydi va biz ishlaydigan bir qator streamlarni hosil qiladi.

Hozircha stream bilan ishlashimiz streamda xato bo'lsa, dasturimizni to'xtatish uchun `unwrap` ni chaqirishdan iborat; xato bo'lmasa, dastur xabar chiqaradi. Keyingi listingda muvaffaqiyatli holat uchun ko'proq funksionallik qo'shamiz. Klient serverga ulanganda `incoming` metodidan xato olishimiz mumkinligining sababi shuki, aslida ulanishlarni aylanib chiqmayapmiz. Buning o'rniga *ulanishga urinishlarni* aylanib chiqyapmiz. Ulanish bir qancha sabablarga ko'ra muvaffaqiyatsiz bo'lishi mumkin, ularning ko'pi operatsion tizimga bog'liq. Masalan, ko'p operatsion tizimlarda bir vaqtda ochiq turishi mumkin bo'lgan ulanishlar soni cheklangan; bu sondan oshgan yangi ulanishga urinishlar ochiq ulanishlarning ba'zilari yopilmaguncha xato beradi.

Bu kodni ishga tushirib ko'ramiz! Terminalda `cargo run` ni ishga tushiring va keyin veb-brauzerda *127.0.0.1:7878* ni oching. Brauzer “Connection reset” kabi xato xabarini ko'rsatishi kerak, chunki server hozircha hech qanday ma'lumot qaytarmayapti. Lekin terminalga qarasangiz, brauzer serverga ulanganda chiqarilgan bir nechta xabarni ko'rasiz!

```text
     Running `target/debug/hello`
Connection established!
Connection established!
Connection established!
```

Ba'zan bitta brauzer so'rovi uchun bir nechta xabar chiqqanini ko'rasiz; buning sababi brauzer sahifani so'rash bilan birga boshqa resurslarni, masalan, brauzer yorlig'ida ko'rinadigan *favicon.ico* ikonkasini ham so'rayotgani bo'lishi mumkin.

Yana bir sababi shuki, server hech qanday ma'lumot bilan javob bermagani uchun brauzer unga bir necha marta ulanishga harakat qilayotgan bo'lishi mumkin. `stream` scopedan chiqib, sikl oxirida drop qilinganda, ulanish `drop` implementatsiyasining qismi sifatida yopiladi. Brauzerlar ulanish yopilib qolsa, ba'zan qayta urinib ko'radi, chunki muammo vaqtinchalik bo'lishi mumkin.

Brauzerlar ba'zan hech qanday so'rov yubormasdan serverga bir nechta ulanish ham ochadi, shunda ular keyinroq so'rov *yuborsa*, bu so'rovlar tezroq bajarilishi mumkin bo'ladi. Bunday bo'lganda serverimiz har bir ulanishni, u orqali so'rov kelgan-kelmaganidan qat'i nazar, ko'radi. Masalan, Chrome asosidagi brauzerlarning ko'p versiyalari shunday qiladi; bu optimallashtirishni maxfiy ko'rish rejimidan yoki boshqa brauzerdan foydalanib o'chirib qo'yishingiz mumkin.

Muhimi shuki, TCP ulanishining handleini muvaffaqiyatli oldik!

Kodning ma'lum versiyasini ishga tushirib bo'lgach, <kbd>ctrl</kbd>-<kbd>C</kbd> ni bosib dasturni to'xtatishni unutmang. Keyin kodga har safar o'zgartirish kiritganingizda eng yangi kod ishlayotganiga ishonch hosil qilish uchun `cargo run` buyrug'i bilan dasturni qayta ishga tushiring.

## So'rovni o'qish

Brauzerdan so'rovni o'qish funksionalligini implement qilamiz! Avval ulanishni olish va keyin ulanish bilan biror amal bajarish vazifalarini ajratish uchun ulanishlarni qayta ishlaydigan yangi funksiya boshlaymiz. Bu yangi `handle_connection` funksiyasida TCP streamdan ma'lumotni o'qiymiz va brauzerdan yuborilayotgan ma'lumotni ko'rishimiz uchun uni chiqaramiz. Kodni 21-2-listingdagidek o'zgartiring.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::{
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    println!("Request: {http_request:#?}");
}
```

*21-2-listing: `TcpStream` dan o'qish va ma'lumotni chiqarish*

Streamdan o'qish va unga yozish imkonini beradigan traitlar va turlardan foydalanish uchun `std::io::BufReader` va `std::io::prelude` ni scopega olib kiramiz. `main` funksiyasidagi `for` siklida ulanish hosil qilganimiz haqida xabar chiqarish o'rniga, endi yangi `handle_connection` funksiyasini chaqiramiz va unga `stream` ni beramiz.

`handle_connection` funksiyasida `stream` ga referenceni o'raydigan yangi `BufReader` instanceini yaratamiz. `BufReader` biz uchun `std::io::Read` traiti metodlarining chaqiruvlarini boshqarib, buferlashni qo'shadi.

Brauzer serverimizga yuborgan so'rovning qatorlarini yig'ish uchun `http_request` nomli o'zgaruvchi yaratamiz. `Vec<_>` tur annotatsiyasini qo'shib, bu qatorlarni vectorga yig'moqchi ekanimizni bildiramiz.

`BufReader` turi `std::io::BufRead` traitini implement qiladi, bu trait `lines` metodini taqdim etadi. `lines` metodi yangi qator baytini ko'rgan har bir joyda ma'lumot streamini bo'lib, `Result<String, std::io::Error>` iteratorini qaytaradi. Har bir `String` ni olish uchun har bir `Result` ga `map` va `unwrap` ni qo'llaymiz. Ma'lumot yaroqli UTF-8 bo'lmasa yoki streamdan o'qishda muammo bo'lsa, `Result` xato bo'lishi mumkin. Yana aytamiz, haqiqiy production dasturi bu xatolarni yumshoqroq qayta ishlashi kerak, lekin biz soddalik uchun xato holatida dasturni to'xtatishni tanlaymiz.

Brauzer HTTP so'rovi tugaganini ketma-ket ikkita yangi qator belgisi yuborib bildiradi, shuning uchun streamdan bitta so'rov olish uchun bo'sh string bo'lgan qatorga yetguncha qatorlarni olamiz. Qatorlarni vectorga yig'gach, veb-brauzer serverimizga yuborayotgan ko'rsatmalarni ko'rishimiz uchun ularni chiroyli debug formatida chiqaramiz.

Bu kodni sinab ko'ramiz! Dasturni ishga tushiring va veb-brauzerda yana so'rov yuboring. E'tibor bering, brauzerda hali ham xato sahifasini ko'ramiz, lekin dasturimizning terminaldagi natijasi endi mana bunga o'xshaydi:

```console
$ cargo run
   Compiling hello v0.1.0 (file:///projects/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s
     Running `target/debug/hello`
Request: [
    "GET / HTTP/1.1",
    "Host: 127.0.0.1:7878",
    "User-Agent: Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:99.0) Gecko/20100101 Firefox/99.0",
    "Accept: text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8",
    "Accept-Language: en-US,en;q=0.5",
    "Accept-Encoding: gzip, deflate, br",
    "DNT: 1",
    "Connection: keep-alive",
    "Upgrade-Insecure-Requests: 1",
    "Sec-Fetch-Dest: document",
    "Sec-Fetch-Mode: navigate",
    "Sec-Fetch-Site: none",
    "Sec-Fetch-User: ?1",
    "Cache-Control: max-age=0",
]
```

Brauzeringizga qarab biroz boshqacha natija olishingiz mumkin. Endi so'rov ma'lumotini chiqarayotganimiz uchun, so'rovning birinchi qatoridagi `GET` dan keyingi yo'lga qarab, nega bitta brauzer so'rovidan bir nechta ulanish olayotganimizni ko'ra olamiz. Takroriy ulanishlarning hammasi */* ni so'rayotgan bo'lsa, brauzer dasturimizdan javob olmayotgani uchun */* ni qayta-qayta olishga harakat qilayotganini bilamiz.

Brauzer dasturimizdan nima so'rayotganini tushunish uchun bu so'rov ma'lumotini qismlarga ajratamiz.

## HTTP so'rovga yaqinroqdan nazar

HTTP matnga asoslangan protokol va so'rov mana bu formatda bo'ladi:

```text
Method Request-URI HTTP-Version CRLF
headers CRLF
message-body
```

Birinchi qator klient nima so'rayotgani haqida ma'lumot saqlaydigan *so'rov qatori* (request line). So'rov qatorining birinchi qismi ishlatilayotgan metodni, masalan, `GET` yoki `POST` ni bildiradi, u klient bu so'rovni qanday yuborayotganini tasvirlaydi. Klientimiz `GET` so'rovidan foydalandi, demak, u ma'lumot so'rayapti.

So'rov qatorining keyingi qismi */*, u klient so'rayotgan *uniform resource identifier* *(URI)* ni bildiradi: URI *uniform resource locator* *(URL)* bilan deyarli bir xil, lekin to'liq emas. URIlar va URLlar orasidagi farq bu bobdagi maqsadlarimiz uchun muhim emas, lekin HTTP spetsifikatsiyasida *URI* atamasi ishlatiladi, shuning uchun bu yerda *URI* o'rniga xayolan *URL* ni qo'yib o'qishimiz mumkin.

Oxirgi qism klient foydalanadigan HTTP versiyasi, keyin so'rov qatori CRLF ketma-ketligi bilan tugaydi. (*CRLF* inglizcha *carriage return* (karetkani qaytarish) va *line feed* (qatorni surish) so'zlarining qisqartmasi, bular yozuv mashinkasi davridan qolgan atamalar!) CRLF ketma-ketligini `\r\n` deb ham yozish mumkin, bu yerda `\r` karetkani qaytarish, `\n` esa qatorni surish. *CRLF ketma-ketligi* so'rov qatorini so'rovning qolgan ma'lumotidan ajratadi. E'tibor bering, CRLF chiqarilganda `\r\n` emas, yangi qator boshlanganini ko'ramiz.

Shu paytgacha dasturimizni ishga tushirib olgan so'rov qatori ma'lumotiga qarasak, `GET` metod, */* so'rov URIsi va `HTTP/1.1` versiya ekanini ko'ramiz.

So'rov qatoridan keyin `Host:` dan boshlab qolgan qatorlar headerlar. `GET` so'rovlarida tana bo'lmaydi.

So'rov ma'lumoti qanday o'zgarishini ko'rish uchun boshqa brauzerdan so'rov yuborib yoki boshqa manzilni, masalan, *127.0.0.1:7878/test* ni so'rab ko'ring.

Endi brauzer nima so'rayotganini bilganimiz uchun, unga biror ma'lumot qaytaramiz!

## Javob yozish

Klient so'roviga javoban ma'lumot yuborishni implement qilamiz. Javoblarning formati mana bunday:

```text
HTTP-Version Status-Code Reason-Phrase CRLF
headers CRLF
message-body
```

Birinchi qator *holat qatori* (status line), unda javobda ishlatilgan HTTP versiyasi, so'rov natijasini qisqacha bildiradigan sonli holat kodi va holat kodining matnli tavsifini beradigan sabab iborasi (reason phrase) bor. CRLF ketma-ketligidan keyin headerlar (bo'lsa), yana bir CRLF ketma-ketligi va javobning tanasi keladi.

Mana HTTPning 1.1 versiyasidan foydalanadigan, holat kodi 200, sabab iborasi OK bo'lgan, headerlari va tanasi yo'q javobga misol:

```text
HTTP/1.1 200 OK\r\n\r\n
```

200 holat kodi standart muvaffaqiyat javobi. Bu matn juda kichik muvaffaqiyatli HTTP javobi. Buni muvaffaqiyatli so'rovga javobimiz sifatida streamga yozamiz! `handle_connection` funksiyasidan so'rov ma'lumotini chiqarayotgan `println!` ni olib tashlang va uning o'rniga 21-3-listingdagi kodni yozing.

**Fayl nomi: src/main.rs**

```rust,ignore
fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    let response = "HTTP/1.1 200 OK\r\n\r\n";

    stream.write_all(response.as_bytes()).unwrap();
}
```

*21-3-listing: Streamga juda kichik muvaffaqiyatli HTTP javobini yozish*

Birinchi yangi qator muvaffaqiyat xabari ma'lumotini saqlaydigan `response` o'zgaruvchisini aniqlaydi. Keyin string ma'lumotini baytlarga aylantirish uchun `response` imizda `as_bytes` ni chaqiramiz. `stream` dagi `write_all` metodi `&[u8]` oladi va bu baytlarni to'g'ridan-to'g'ri ulanish orqali yuboradi. `write_all` amali muvaffaqiyatsiz bo'lishi mumkin, shuning uchun avvalgidek har qanday xato natijasida `unwrap` dan foydalanamiz. Yana aytamiz, haqiqiy ilovada bu yerga xatolarni qayta ishlashni qo'shgan bo'lardingiz.

Shu o'zgartirishlar bilan kodimizni ishga tushirib, so'rov yuboramiz. Endi terminalga hech qanday ma'lumot chiqarmayapmiz, shuning uchun Cargoning natijasidan boshqa hech narsa ko'rmaymiz. Veb-brauzerda *127.0.0.1:7878* ni ochsangiz, xato o'rniga bo'sh sahifa ko'rasiz. HTTP so'rovini qabul qilish va javob yuborishni hozirgina qo'lda yozdingiz!

## Haqiqiy HTML qaytarish

Bo'sh sahifadan ko'proq narsa qaytarish funksionalligini implement qilamiz. *src* papkasida emas, loyiha papkangizning ildizida yangi *hello.html* faylini yarating. Unga xohlagan HTMLingizni yozishingiz mumkin; 21-4-listingda bitta variant ko'rsatilgan.

**Fayl nomi: hello.html**

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <title>Hello!</title>
  </head>
  <body>
    <h1>Hello!</h1>
    <p>Hi from Rust</p>
  </body>
</html>
```

*21-4-listing: Javobda qaytarish uchun namuna HTML fayl*

Bu sarlavhasi va biroz matni bor eng kichik HTML5 hujjati. So'rov kelganda buni serverdan qaytarish uchun 21-5-listingda ko'rsatilganidek, `handle_connection` ni HTML faylni o'qiydigan, uni javobga tana sifatida qo'shadigan va yuboradigan qilib o'zgartiramiz.

**Fayl nomi: src/main.rs**

```rust,ignore
use std::{
    fs,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};
// --snip--

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    let status_line = "HTTP/1.1 200 OK";
    let contents = fs::read_to_string("hello.html").unwrap();
    let length = contents.len();

    let response =
        format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    stream.write_all(response.as_bytes()).unwrap();
}
```

*21-5-listing: _hello.html_ tarkibini javob tanasi sifatida yuborish*

Standart kutubxonaning fayl tizimi modulini scopega olib kirish uchun `use` statementiga `fs` ni qo'shdik. Fayl tarkibini stringga o'qish kodi tanish ko'rinishi kerak; undan 12-4-listingda I/O loyihamiz uchun fayl tarkibini o'qiganimizda foydalanganmiz.

Keyin fayl tarkibini muvaffaqiyat javobining tanasi sifatida qo'shish uchun `format!` dan foydalanamiz. HTTP javobi yaroqli bo'lishini ta'minlash uchun javob tanamizning o'lchamiga, bu holda `hello.html` ning o'lchamiga teng qilib belgilangan `Content-Length` headerini qo'shamiz.

Bu kodni `cargo run` bilan ishga tushiring va brauzeringizda *127.0.0.1:7878* ni oching; HTMLingiz ko'rsatilganini ko'rasiz!

Hozircha `http_request` dagi so'rov ma'lumotini e'tiborsiz qoldirib, HTML fayl tarkibini shunchaki shartsiz qaytaryapmiz. Demak, brauzeringizda *127.0.0.1:7878/something-else* ni so'rab ko'rsangiz ham, xuddi shu HTML javobini olasiz. Ayni paytda serverimiz juda cheklangan va ko'pchilik veb-serverlar qiladigan ishni qilmaydi. Javoblarimizni so'rovga qarab moslashtirmoqchimiz va HTML faylni faqat */* ga to'g'ri tuzilgan so'rov uchun qaytarmoqchimiz.

## So'rovni tekshirish va tanlab javob berish

Hozir veb-serverimiz klient nima so'raganidan qat'i nazar fayldagi HTMLni qaytaradi. HTML faylni qaytarishdan oldin brauzer */* ni so'rayotganini tekshiradigan va brauzer boshqa narsa so'rasa, xato qaytaradigan funksionallik qo'shamiz. Buning uchun 21-6-listingda ko'rsatilganidek, `handle_connection` ni o'zgartirishimiz kerak. Bu yangi kod kelgan so'rovning mazmunini */* ga so'rov qanday ko'rinishi haqida bilganlarimiz bilan solishtiradi va so'rovlarga har xil munosabatda bo'lish uchun `if` va `else` bloklarini qo'shadi.

**Fayl nomi: src/main.rs**

```rust,ignore
// --snip--

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    if request_line == "GET / HTTP/1.1" {
        let status_line = "HTTP/1.1 200 OK";
        let contents = fs::read_to_string("hello.html").unwrap();
        let length = contents.len();

        let response = format!(
            "{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}"
        );

        stream.write_all(response.as_bytes()).unwrap();
    } else {
        // boshqa biror so'rov
    }
}
```

*21-6-listing: _/_ ga so'rovlarni boshqa so'rovlardan alohida qayta ishlash*

HTTP so'rovining faqat birinchi qatoriga qaraymiz, shuning uchun butun so'rovni vectorga o'qish o'rniga iteratordan birinchi elementni olish uchun `next` ni chaqiramiz. Birinchi `unwrap` chaqiruvi `Option` bilan ishlaydi va iteratorda elementlar bo'lmasa, dasturni to'xtatadi. Ikkinchi `unwrap` chaqiruvi `Result` ni qayta ishlaydi va 21-2-listingda qo'shilgan `map` dagi `unwrap` bilan bir xil ta'sir qiladi.

Keyin `request_line` qiymati */* yo'liga GET so'rovining so'rov qatoriga teng-teng emasligini tekshiramiz. Teng bo'lsa, `if` bloki HTML faylimizning tarkibini qaytaradi.

`request_line` qiymati */* yo'liga GET so'roviga teng *bo'lmasa*, boshqa biror so'rov kelgan bo'ladi. Boshqa hamma so'rovlarga javob berish uchun birozdan keyin `else` blokiga kod qo'shamiz.

Endi bu kodni ishga tushiring va *127.0.0.1:7878* ni so'rang; *hello.html* dagi HTMLni olishingiz kerak. Boshqa har qanday so'rov yuborsangiz, masalan, *127.0.0.1:7878/something-else*, 21-1-listing va 21-2-listingdagi kodni ishga tushirganda ko'rganingiz kabi ulanish xatosini olasiz.

Endi `else` blokiga 21-7-listingdagi kodni qo'shamiz, u so'ralgan narsa topilmaganini bildiradigan 404 holat kodi bor javobni qaytaradi. Oxirgi foydalanuvchiga javobni ko'rsatish uchun brauzerda ochiladigan sahifaning HTMLini ham qaytaramiz.

**Fayl nomi: src/main.rs**

```rust,ignore
    // --snip--
    } else {
        let status_line = "HTTP/1.1 404 NOT FOUND";
        let contents = fs::read_to_string("404.html").unwrap();
        let length = contents.len();

        let response = format!(
            "{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}"
        );

        stream.write_all(response.as_bytes()).unwrap();
    }
```

*21-7-listing: _/_ dan boshqa narsa so'ralsa, 404 holat kodi va xato sahifasi bilan javob berish*

Bu yerda javobimizda 404 holat kodi va `NOT FOUND` sabab iborasi bor holat qatori bo'ladi. Javobning tanasi *404.html* faylidagi HTML bo'ladi. Xato sahifasi uchun *hello.html* yonida *404.html* faylini yaratishingiz kerak; bu yerda ham xohlagan HTMLingizdan yoki 21-8-listingdagi namuna HTMLdan foydalanishingiz mumkin.

**Fayl nomi: 404.html**

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <title>Hello!</title>
  </head>
  <body>
    <h1>Oops!</h1>
    <p>Sorry, I don't know what you're asking for.</p>
  </body>
</html>
```

*21-8-listing: Har qanday 404 javobi bilan qaytariladigan sahifa uchun namuna*

Shu o'zgartirishlar bilan serveringizni yana ishga tushiring. *127.0.0.1:7878* so'ralganda *hello.html* tarkibi qaytishi kerak, boshqa har qanday so'rov, masalan, *127.0.0.1:7878/foo* esa *404.html* dagi xato HTMLini qaytarishi kerak.

## Refaktoring

Hozircha `if` va `else` bloklarida takrorlanish ko'p: ikkalasi ham fayllarni o'qiydi va fayllarning tarkibini streamga yozadi. Faqat holat qatori va fayl nomi farq qiladi. Bu farqlarni holat qatori va fayl nomining qiymatlarini o'zgaruvchilarga beradigan alohida `if` va `else` qatorlariga ajratib, kodni ixchamroq qilamiz; keyin faylni o'qish va javobni yozish kodida bu o'zgaruvchilardan shartsiz foydalana olamiz. 21-9-listingda katta `if` va `else` bloklari almashtirilgandan keyingi natijaviy kod ko'rsatilgan.

**Fayl nomi: src/main.rs**

```rust,ignore
// --snip--

fn handle_connection(mut stream: TcpStream) {
    // --snip--

    let (status_line, filename) = if request_line == "GET / HTTP/1.1" {
        ("HTTP/1.1 200 OK", "hello.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "404.html")
    };

    let contents = fs::read_to_string(filename).unwrap();
    let length = contents.len();

    let response =
        format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    stream.write_all(response.as_bytes()).unwrap();
}
```

*21-9-listing: `if` va `else` bloklarini faqat ikki holat orasida farq qiladigan kod qoladigan qilib refaktoring qilish*

Endi `if` va `else` bloklari faqat holat qatori va fayl nomiga mos qiymatlarni tupleda qaytaradi; keyin 19-bobda muhokama qilinganidek, `let` statementidagi pattern yordamida destructuringdan foydalanib, bu ikki qiymatni `status_line` va `filename` ga beramiz.

Avval takrorlangan kod endi `if` va `else` bloklaridan tashqarida turibdi hamda `status_line` va `filename` o'zgaruvchilaridan foydalanadi. Bu ikki holat orasidagi farqni ko'rishni osonlashtiradi va faylni o'qish va javobni yozish qanday ishlashini o'zgartirmoqchi bo'lsak, kodni faqat bitta joyda yangilashimiz kerak bo'ladi. 21-9-listingdagi kodning xatti-harakati 21-7-listingdagi kod bilan bir xil bo'ladi.

Ajoyib! Endi bizda taxminan 40 qator Rust kodidan iborat sodda veb-server bor, u bitta so'rovga sahifa bilan, boshqa hamma so'rovlarga esa 404 javobi bilan javob beradi.

Hozircha serverimiz bitta threadda ishlaydi, demak, u bir vaqtda faqat bitta so'rovga xizmat ko'rsata oladi. Ba'zi sekin so'rovlarga taqlid qilib, bu qanday muammo bo'lishi mumkinligini ko'rib chiqamiz. Keyin serverimiz bir vaqtda bir nechta so'rovni qayta ishlay oladigan qilib uni tuzatamiz.

---

[← 21-bob. Yakuniy loyiha: ko'p threadli veb-server yaratish](ch21-00-final-project-a-web-server.md) | [Mundarija](README.md) | [21.2. Bitta threadli serverdan ko'p threadli serverga →](ch21-02-multithreaded.md)
