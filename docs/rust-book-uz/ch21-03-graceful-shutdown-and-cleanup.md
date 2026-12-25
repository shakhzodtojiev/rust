# 21.3. Ohista to'xtatish (graceful shutdown) va tozalash

21-20-listingdagi kod, mo'ljallaganimizdek, thread pool yordamida so'rovlarga asinxron javob beryapti. Bevosita foydalanmayotgan `workers`, `id` va `thread` maydonlarimiz haqida ba'zi ogohlantirishlar olamiz, ular hech narsani tozalamayotganimizni eslatadi. Asosiy threadni to'xtatish uchun unchalik chiroyli bo'lmagan <kbd>ctrl</kbd>-<kbd>C</kbd> usulidan foydalanganimizda, boshqa hamma threadlar ham, hatto so'rovga xizmat ko'rsatishning o'rtasida bo'lsa ham, darhol to'xtatiladi.

Shuning uchun endi pooldagi har bir threadda `join` ni chaqirish uchun `Drop` traitini implement qilamiz, shunda ular yopilishdan oldin ishlayotgan so'rovlarini tugata oladi. Keyin threadlarga yangi so'rovlarni qabul qilishni to'xtatib, ishni yakunlash kerakligini aytish usulini implement qilamiz. Bu kodni amalda ko'rish uchun serverimizni thread poolini ohista to'xtatishdan oldin faqat ikkita so'rov qabul qiladigan qilib o'zgartiramiz.

Davom etar ekanmiz, bitta narsaga e'tibor bering: bularning hech biri kodning closurelarni bajaradigan qismlariga ta'sir qilmaydi, shuning uchun async runtime uchun thread pooldan foydalanganimizda ham bu yerdagi hamma narsa xuddi shunday bo'lardi.

## `ThreadPool` uchun `Drop` traitini implement qilish

Thread poolimizda `Drop` ni implement qilishdan boshlaymiz. Pool drop qilinganda, threadlarimiz ishini tugatishini ta'minlash uchun ularning hammasi join qilinishi kerak. 21-22-listingda `Drop` implementatsiyasiga birinchi urinish ko'rsatilgan; bu kod hali to'liq ishlamaydi.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/does-not-compile.svg" width="50" alt="Ferris"> *Bu kod kompilyatsiya bo'lmaydi!*

```rust,ignore
impl Drop for ThreadPool {
    fn drop(&mut self) {
        for worker in &mut self.workers {
            println!("Shutting down worker {}", worker.id);

            worker.thread.join().unwrap();
        }
    }
}
```

*21-22-listing: Thread pool scopedan chiqqanda har bir threadni join qilish*

Avval thread poolning har bir `workers` elementini sikl bilan aylanib chiqamiz. Buning uchun `&mut` dan foydalanamiz, chunki `self` o'zgaruvchan reference va `worker` ni o'zgartira olishimiz ham kerak. Har bir `worker` uchun aynan shu `Worker` instancei to'xtayotgani haqida xabar chiqaramiz va keyin shu `Worker` instanceining threadida `join` ni chaqiramiz. `join` chaqiruvi muvaffaqiyatsiz bo'lsa, Rust panic qilib, ohista bo'lmagan to'xtashga o'tishi uchun `unwrap` dan foydalanamiz.

Bu kodni kompilyatsiya qilganimizda mana bu xatoni olamiz:

```console
$ cargo check
    Checking hello v0.1.0 (file:///projects/hello)
error[E0507]: cannot move out of `worker.thread` which is behind a mutable reference
  --> src/lib.rs:52:13
   |
52 |             worker.thread.join().unwrap();
   |             ^^^^^^^^^^^^^ ------ `worker.thread` moved due to this method call
   |             |
   |             move occurs because `worker.thread` has type `JoinHandle<()>`, which does not implement the `Copy` trait
   |
note: `std::thread::JoinHandle::<T>::join` takes ownership of the receiver `self`, which moves `worker.thread`
  --> /rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/std/src/thread/join_handle.rs:149:16

For more information about this error, try `rustc --explain E0507`.
error: could not compile `hello` (lib) due to 1 previous error
```

Xato bizga `join` ni chaqira olmasligimizni aytadi, chunki bizda har bir `worker` ning faqat o'zgaruvchan borrowi bor, `join` esa o'z argumentining ownershipini oladi. Bu masalani hal qilish uchun threadni `thread` ga ega bo'lgan `Worker` instanceidan ko'chirib chiqarishimiz kerak, shunda `join` threadni iste'mol qila oladi. Buning bir usuli 18-15-listingdagi yondashuvdan foydalanish. `Worker` da `Option<thread::JoinHandle<()>>` saqlanganida, qiymatni `Some` variantidan ko'chirib chiqarib, uning o'rnida `None` variantini qoldirish uchun `Option` da `take` metodini chaqira olardik. Boshqacha aytganda, ishlayotgan `Worker` ning `thread` maydonida `Some` varianti bo'lardi, `Worker` ni tozalamoqchi bo'lganimizda esa `Worker` da ishga tushiriladigan thread qolmasligi uchun `Some` ni `None` bilan almashtirardik.

Biroq bu *faqat* `Worker` ni drop qilganda kerak bo'lardi. Buning evaziga `worker.thread` ga murojaat qilgan har bir joyda `Option<thread::JoinHandle<()>>` bilan ishlashimizga to'g'ri kelardi. Rustda `Option` dan ancha ko'p foydalaniladi, lekin har doim mavjud bo'lishini bilgan narsangizni shunday chetlab o'tish yo'li sifatida `Option` ga o'rayotganingizni ko'rsangiz, kodingizni tozaroq va xatoga kamroq moyil qilish uchun muqobil yondashuvlarni izlagan ma'qul.

Bu holda yaxshiroq muqobil bor: `Vec::drain` metodi. U vectordan qaysi elementlarni olib tashlashni ko'rsatadigan oraliq parametrini qabul qiladi va shu elementlarning iteratorini qaytaradi. `..` oraliq sintaksisini bersak, vectordan *har bir* qiymat olib tashlanadi.

Shunday qilib, `ThreadPool` ning `drop` implementatsiyasini mana bunday yangilashimiz kerak:

**Fayl nomi: src/lib.rs**

```rust,ignore
impl Drop for ThreadPool {
    fn drop(&mut self) {
        for worker in self.workers.drain(..) {
            println!("Shutting down worker {}", worker.id);

            worker.thread.join().unwrap();
        }
    }
}
```

Bu kompilyator xatosini hal qiladi va kodimizga boshqa hech qanday o'zgartirish talab qilmaydi. E'tibor bering, drop panic paytida ham chaqirilishi mumkinligi uchun, unwrap ham panic qilib, ikki karra panicga sabab bo'lishi mumkin, bu esa dasturni darhol ishdan chiqaradi va boshlangan har qanday tozalashni to'xtatadi. Misol dastur uchun bu yetarli, lekin production kod uchun tavsiya etilmaydi.

## Threadlarga ish kutishni to'xtatish signalini berish

Kiritgan hamma o'zgartirishlarimiz bilan kodimiz hech qanday ogohlantirishsiz kompilyatsiya bo'ladi. Biroq yomon xabar shuki, bu kod hali biz xohlagandek ishlamaydi. Sababi `Worker` instancelarining threadlari bajaradigan closurelardagi mantiqda: hozircha `join` ni chaqiramiz, lekin bu threadlarni to'xtatmaydi, chunki ular ish izlab cheksiz `loop` qiladi. `ThreadPool` imizni hozirgi `drop` implementatsiyamiz bilan drop qilishga harakat qilsak, asosiy thread birinchi thread tugashini kutib, abadiy bloklanib qoladi.

Bu muammoni tuzatish uchun `ThreadPool` ning `drop` implementatsiyasini, keyin esa `Worker` siklini o'zgartirishimiz kerak bo'ladi.

Avval `ThreadPool` ning `drop` implementatsiyasini threadlar tugashini kutishdan oldin `sender` ni ochiq drop qiladigan qilib o'zgartiramiz. 21-23-listingda `sender` ni ochiq drop qilish uchun `ThreadPool` ga kiritilgan o'zgartirishlar ko'rsatilgan. Threaddan farqli ravishda, bu yerda `sender` ni `Option::take` bilan `ThreadPool` dan ko'chirib chiqara olish uchun `Option` dan foydalanishimiz *kerak*.

**Fayl nomi: src/lib.rs**

<img src="img/ferris/not-desired-behavior.svg" width="50" alt="Ferris"> *Bu kod kutilgan natijani bermaydi.*

```rust,ignore
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}
// --snip--
impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        // --snip--

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in self.workers.drain(..) {
            println!("Shutting down worker {}", worker.id);

            worker.thread.join().unwrap();
        }
    }
}
```

*21-23-listing: `Worker` threadlarini join qilishdan oldin `sender` ni ochiq drop qilish*

`sender` ni drop qilish kanalni yopadi, bu boshqa xabar yuborilmasligini bildiradi. Shunday bo'lganda, `Worker` instancelari cheksiz siklda bajaradigan hamma `recv` chaqiruvlari xato qaytaradi. 21-24-listingda `Worker` siklini shu holda sikldan ohista chiqadigan qilib o'zgartiramiz, demak, `ThreadPool` ning `drop` implementatsiyasi threadlarda `join` ni chaqirganda ular ishini tugatadi.

**Fayl nomi: src/lib.rs**

```rust,ignore
impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                let message = receiver.lock().unwrap().recv();

                match message {
                    Ok(job) => {
                        println!("Worker {id} got a job; executing.");

                        job();
                    }
                    Err(_) => {
                        println!("Worker {id} disconnected; shutting down.");
                        break;
                    }
                }
            }
        });

        Worker { id, thread }
    }
}
```

*21-24-listing: `recv` xato qaytarganda sikldan ochiq chiqish*

Bu kodni amalda ko'rish uchun 21-25-listingda ko'rsatilganidek, `main` ni serverni ohista to'xtatishdan oldin faqat ikkita so'rov qabul qiladigan qilib o'zgartiramiz.

**Fayl nomi: src/main.rs**

```rust,ignore
fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);

    for stream in listener.incoming().take(2) {
        let stream = stream.unwrap();

        pool.execute(|| {
            handle_connection(stream);
        });
    }

    println!("Shutting down.");
}
```

*21-25-listing: Ikkita so'rovga xizmat ko'rsatgandan keyin sikldan chiqib, serverni to'xtatish*

Haqiqiy veb-server faqat ikkita so'rovga xizmat ko'rsatgandan keyin to'xtashini xohlamagan bo'lardingiz. Bu kod faqat ohista to'xtatish va tozalash ishlayotganini ko'rsatadi.

`take` metodi `Iterator` traitida aniqlangan va aylanib chiqishni ko'pi bilan birinchi ikkita element bilan cheklaydi. `main` oxirida `ThreadPool` scopedan chiqadi va `drop` implementatsiyasi ishga tushadi.

Serverni `cargo run` bilan ishga tushiring va uchta so'rov yuboring. Uchinchi so'rov xato berishi kerak va terminalingizda mana bunga o'xshash natijani ko'rishingiz kerak:

```console
$ cargo run
   Compiling hello v0.1.0 (file:///projects/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.41s
     Running `target/debug/hello`
Worker 0 got a job; executing.
Shutting down.
Shutting down worker 0
Worker 3 got a job; executing.
Worker 1 disconnected; shutting down.
Worker 2 disconnected; shutting down.
Worker 3 disconnected; shutting down.
Worker 0 disconnected; shutting down.
Shutting down worker 1
Shutting down worker 2
Shutting down worker 3
```

`Worker` IDlari va chiqarilgan xabarlarning boshqacha tartibini ko'rishingiz mumkin. Bu kod qanday ishlashini xabarlardan ko'ra olamiz: 0 va 3-raqamli `Worker` instancelari birinchi ikkita so'rovni oldi. Server ikkinchi ulanishdan keyin ulanishlarni qabul qilishni to'xtatdi va `Worker 3` hatto o'z ishini boshlashidan oldin `ThreadPool` dagi `Drop` implementatsiyasi bajarila boshlaydi. `sender` ni drop qilish hamma `Worker` instancelarini uzadi va ularga to'xtashni aytadi. `Worker` instancelarining har biri uzilganda xabar chiqaradi, keyin thread pool har bir `Worker` threadi tugashini kutish uchun `join` ni chaqiradi.

Aynan shu ishga tushirishning bitta qiziq jihatiga e'tibor bering: `ThreadPool` avval `sender` ni drop qildi va biror `Worker` xato olishidan oldin biz `Worker 0` ni join qilishga harakat qildik. `Worker 0` hali `recv` dan xato olmagan edi, shuning uchun asosiy thread `Worker 0` tugashini kutib bloklandi. Shu orada `Worker 3` ish oldi va keyin hamma threadlar xato oldi. `Worker 0` tugagach, asosiy thread qolgan `Worker` instancelari tugashini kutdi. Shu paytga kelib ularning hammasi o'z siklidan chiqib, to'xtagan edi.

Tabriklaymiz! Loyihamizni tugatdik; endi bizda asinxron javob berish uchun thread pooldan foydalanadigan oddiy veb-server bor. Serverni ohista to'xtata olamiz, bu pooldagi hamma threadlarni tozalaydi.

Ma'lumot uchun to'liq kod mana bunday:

**Fayl nomi: src/main.rs**

```rust,ignore
use hello::ThreadPool;
use std::{
    fs,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);

    for stream in listener.incoming().take(2) {
        let stream = stream.unwrap();

        pool.execute(|| {
            handle_connection(stream);
        });
    }

    println!("Shutting down.");
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let (status_line, filename) = match &request_line[..] {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "hello.html"),
        "GET /sleep HTTP/1.1" => {
            thread::sleep(Duration::from_secs(5));
            ("HTTP/1.1 200 OK", "hello.html")
        }
        _ => ("HTTP/1.1 404 NOT FOUND", "404.html"),
    };

    let contents = fs::read_to_string(filename).unwrap();
    let length = contents.len();

    let response =
        format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    stream.write_all(response.as_bytes()).unwrap();
}
```

**Fayl nomi: src/lib.rs**

```rust,ignore
use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    /// Yangi ThreadPool yaratadi.
    ///
    /// size pooldagi threadlar soni.
    ///
    /// # Panics
    ///
    /// size nol bo'lsa, `new` funksiyasi panic qiladi.
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();

        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in &mut self.workers {
            println!("Shutting down worker {}", worker.id);

            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                let message = receiver.lock().unwrap().recv();

                match message {
                    Ok(job) => {
                        println!("Worker {id} got a job; executing.");

                        job();
                    }
                    Err(_) => {
                        println!("Worker {id} disconnected; shutting down.");
                        break;
                    }
                }
            }
        });

        Worker {
            id,
            thread: Some(thread),
        }
    }
}
```

Bu yerda yana ko'p narsa qilishimiz mumkin! Bu loyihani yaxshilashda davom etmoqchi bo'lsangiz, mana ba'zi g'oyalar:

- `ThreadPool` va uning public metodlariga ko'proq hujjat qo'shing.
- Kutubxona funksionalligi uchun testlar qo'shing.
- `unwrap` chaqiruvlarini xatolarni mustahkamroq qayta ishlashga o'zgartiring.
- Veb-so'rovlarga xizmat ko'rsatishdan boshqa biror vazifani bajarish uchun `ThreadPool` dan foydalaning.
- [crates.io](https://crates.io/) dan thread pool crateini toping va shu cratedan foydalanib, o'xshash veb-server implement qiling. Keyin uning APIsi va mustahkamligini biz implement qilgan thread pool bilan taqqoslang.

## Xulosa

Barakalla! Kitobning oxiriga yetib keldingiz! Rust bo'ylab bu sayohatda bizga qo'shilganingiz uchun rahmat aytmoqchimiz. Endi o'z Rust loyihalaringizni yaratishga va boshqalarning loyihalariga yordam berishga tayyorsiz. Yodda tuting, Rust yo'lingizda duch keladigan har qanday qiyinchilikda sizga jon deb yordam beradigan boshqa Rustaceanlarning mehmondo'st hamjamiyati bor.

---

[← 21.2. Bitta threadli serverdan ko'p threadli serverga](ch21-02-multithreaded.md) | [Mundarija](README.md) | [Ilovalar →](appendix-00.md)
