# 6단계: 비동기 (async/await, tokio)

`reqwest::blocking`으로 한 번 조회하고 끝나던 ticker-tui를 async로 바꿔서, **여러 거래소를 동시에 조회**하고 **주기적으로 갱신**하게 만들었다. 개념은 먼저 `examples/`에서 실험했다.

| 과제 | 파일                    | 한 것                                                  |
|------|-------------------------|--------------------------------------------------------|
| 6-1  | examples/async_basic.rs | `.await`, `join!`, Future는 게으르다                   |
| 6-2  | src/                    | 트레잇의 async와 dyn 문제, blocking 제거               |
| 6-3  | src/main.rs             | `-e all`: 두 거래소 동시 조회                          |
| 6-4  | src/main.rs, cli.rs     | `-w N`: 주기적 갱신, 반복문 안의 move                  |
| 6-5  | examples/spawn.rs       | `tokio::spawn`, `'static`, `async move`, `Send`, `Arc` |

## tokio: async를 실행하는 런타임

```bash
cargo add tokio --features full
```

```rust
#[tokio::main]
async fn main() { ... }
```

- Rust 언어에는 `async`/`.await` **문법**과 `Future` **트레잇**만 있다. 그걸 실제로 실행하는 엔진 (런타임)은 들어 있지 않다.
- `#[tokio::main]`: 런타임을 켜고 async `main`을 실행한다. **main이 끝나면 런타임도 꺼진다.**
- 런타임을 바꿔도 `async fn`, `.await`는 그대로다. 바뀌는 건 `spawn`, `sleep`, 네트워크 같은 런타임 기능이다. 다만 `reqwest` 등 주요 라이브러리가 tokio 기반이라 사실상 tokio가 표준이다.
- Kotlin으로 치면 `suspend`는 언어 기능, `launch`/`delay`는 kotlinx.coroutines 라이브러리 기능인 것과 같다.

## 6-1: async 기초

```rust
async fn fetch(name: &str, secs: u64) -> String {
    println!("{name} 시작");
    tokio::time::sleep(Duration::from_secs(secs)).await;
    println!("{name} 끝");
    format!("{name} 결과")
}
```

- `{name}`: 변수 이름을 `{}` 안에 바로 쓰는 포맷 방식.
- `.await`는 TypeScript처럼 앞 (`await x`)이 아니라 **뒤에** 붙는다. 그래서 메서드 체인에 자연스럽게 끼어든다.

### `.await`를 차례로 쓰면 순서대로 기다린다

```rust
let a = fetch("업비트", 2).await;     // 2초 기다림
let b = fetch("바이낸스", 1).await;   // 그다음 1초
// 총 3초
```

**async라고 저절로 동시에 실행되지 않는다.** TypeScript의 `await a(); await b();`도 마찬가지다.

### `tokio::join!`으로 동시에 기다린다

```rust
let (a, b) = tokio::join!(fetch("업비트", 2), fetch("바이낸스", 1));
// 총 2초. 결과는 넣은 순서대로 (끝난 순서와 무관)
```

- TypeScript의 `Promise.all`과 같다. 매크로라서 `.await`를 따로 붙이지 않는다.
- 스레드를 새로 만들지 않는다. **같은 자리에서 번갈아** 진행한다.
- `.await`는 "여기서 기다린다"인 동시에 **"기다리는 동안 다른 작업에 자리를 양보한다"**는 지점이다. 그래서 네트워크 요청처럼 대부분의 시간을 기다리는 작업에 잘 맞는다.

### Future는 게으르다

```rust
let f = fetch("코인원", 1);   // 아무것도 실행 안 됨. "코인원 시작"도 안 찍힘
println!("f를 만들었음");
let c = f.await;              // 여기서 실행 시작
```

|                     | TypeScript `Promise` | Rust `Future`                    |
|---------------------|----------------------|----------------------------------|
| `fetchX()` 호출하면 | 바로 시작            | **계획서만 만듦**                |
| 언제 실행되나       | 만들자마자           | `.await`, `join!`, `spawn` 할 때 |
| 그냥 버리면         | 요청은 이미 나감     | 아무 일도 없음                   |

- 변수에 담지도 않고 `fetch(...);`만 쓰면 컴파일러가 "futures do nothing unless you `.await` or poll them" 경고를 낸다.

### `.await`는 소유권을 가져간다

```rust
let c = f.await;
let c2 = f.await;   // error[E0382]: use of moved value: `f`
```

다 실행된 계획서는 다시 쓸 수 없으니 소유권을 가져가서 막는다. 다시 하려면 `fetch(...)`로 새로 만든다.

### async/await는 코루틴이다

컴파일러는 `async fn`을 **상태 기계 (enum)**로 바꾼다.

```rust
// 컴파일러가 속으로 만드는 것 (개념)
enum FetchFuture {
    시작전 { name: &str, secs: u64 },
    sleep_기다리는중 { name: &str, sleep: Sleep },   // 다시 시작할 때 필요한 지역 변수 보관
    끝남,
}
```

- 런타임이 Future에게 "진행해 봐" (**poll**)라고 묻는다.
- Future는 `.await` 지점에서 더 진행할 수 없으면 상태를 저장하고 "아직이야" (**Pending**)라고 답하고 리턴한다. 스레드는 런타임에게 돌아간다.
- 기다리던 일이 끝나면 (**waker**가 알림) 런타임이 다시 poll하고, 저장된 상태에서 이어서 진행해 결과 (**Ready**)를 돌려준다.
- Kotlin의 `suspend`도 같은 방식 (stackless 코루틴)이다. 차이는 Rust의 Future는 **크기가 컴파일할 때 정해져서** 꼭 힙에 둘 필요가 없다는 점이다.

## 6-2: ticker-tui를 async로

### 트레잇에 async를 붙이면 dyn을 쓸 수 없다

```rust
pub trait QuoteSource {
    async fn fetch_quotes(&self, symbols: &[&str]) -> anyhow::Result<Vec<Quote>>;
}

let exchange: Box<dyn QuoteSource> =...;   // error[E0038]: the trait `QuoteSource` is not dyn compatible
```

```
note: for a trait to be dyn compatible it needs to allow building a vtable
    async fn fetch_quotes(...)
             ^^^^^^^^^^^^ ...because method `fetch_quotes` is `async`
```

- `dyn`은 실행 중에 **vtable** (구현체별 함수 주소 표)에서 함수를 찾아 호출한다. 그러려면 표에 든 함수들의 **반환 타입이 같아야** 한다.
- `async fn`은 함수마다 **모양과 크기가 다른 Future (상태 enum)**를 돌려준다. 그래서 같은 표에 넣을 수 없다.
- 4단계에서 구현체 크기가 달라서 `Box`가 필요했던 것과 같은 문제가 **반환값**에서 생긴 것이다.

### 해결: enum + match

컴파일러 제안대로 dyn 대신 enum으로 고른다. 거래소는 컴파일할 때 이미 다 알고 있다.

```rust
let mut quotes = match cli.exchange {
Exchange::Upbit => Upbit.fetch_quotes( & search_symbols).await,
Exchange::Binance => Binance.fetch_quotes( & search_symbols).await,
}
.context("Failed to fetch quotes") ?;
```

`Box`도 vtable도 없이, 어느 함수를 부를지 컴파일할 때 정해진다 (정적 디스패치).

### async 안에서 blocking 코드를 쓰면 안 된다

`async fn` 안에서 `reqwest::blocking::get`을 그대로 쓰면 컴파일은 되지만 실행 중에 패닉이 난다.

```
Cannot drop a runtime in a context where blocking is not allowed.
```

- blocking 코드는 **스레드를 붙잡고 멈춘다.** 양보를 안 하니 같은 스레드의 다른 async 작업이 모두 멈춘다.
- `reqwest::blocking`은 내부에서 자기 런타임을 따로 만든다. 런타임 안에서 런타임을 만들고 정리하려다 tokio가 막았다.
- 이건 타입 규칙이 아니라 실행 환경 문제라 **컴파일러가 못 잡는다.**

> async 함수 안에서는 스레드를 붙잡는 코드 (blocking I/O, 긴 계산, `std::thread::sleep`)를 쓰지 않는다.

### reqwest async 버전

|                      | blocking                      | async                                      |
|----------------------|-------------------------------|--------------------------------------------|
| 요청                 | `reqwest::blocking::get(url)` | `reqwest::get(url).await`                  |
| JSON 파싱            | `.json::<T>()`                | `.json::<T>().await`                       |
| `error_for_status()` | 그대로                        | 그대로 (네트워크를 안 타서 기다릴 게 없음) |

```rust
let response = reqwest::get(url)
.await                       // Future → Result
.context("요청 실패") ?
.error_for_status()
.context("응답 status 오류") ?
.json::<Vec<TickerResponse> > ()
.await
.context("Json 파싱 실패") ?;
```

- `.context()`는 `Result`에 붙는 메서드라 Future에는 못 붙인다. 순서는 **`.await` → `.context()` → `?`**.
- TypeScript였다면 `(await (await fetch(url)).json())`처럼 괄호가 쌓인다. 뒤에 붙는 `.await`가 이걸 피한다.
- blocking을 다 걷어낸 뒤 `Cargo.toml`에서 `"blocking"` 기능을 뺐다.

### Cargo.toml을 고친 뒤

- `cargo build`/`run`이 알아서 바뀐 기능을 반영하고 `Cargo.lock`을 고친다. 따로 할 일은 없다.
- `cargo update`는 다른 일이다. 모든 의존성을 **허용 범위 안의 최신 버전**으로 올린다. `version = "0.13.5"`는 "0.13.5 이상 0.14 미만"이라는 뜻이고, 실제로 쓸 버전은 `Cargo.lock`이 고정한다. npm의 `package.json`/`package-lock.json`/`npm update`와 같은 관계다.

## 6-3: 두 거래소 동시 조회 (`-e all`)

```rust
Exchange::All => {
let (upbit_result, binance_result) = tokio::join! (
Upbit.fetch_quotes(search_symbols),
Binance.fetch_quotes(search_symbols)
);

let mut upbit_quotes = upbit_result.context("Failed to fetch quotes from Upbit") ?;
let binance_quotes = binance_result.context("Failed to fetch quotes from Binance") ?;

upbit_quotes.extend(binance_quotes);   // binance_quotes는 move되어 소모됨
Ok(upbit_quotes)
}
```

- `let`에도 패턴을 쓸 수 있다. 튜플을 `.0`, `.1`로 꺼내지 말고 받을 때 바로 푼다.
- `a.extend(b)`: `b`의 원소들이 복사 없이 `a` 뒤로 옮겨 간다. `a`는 바뀌니 `mut`이 필요하다.
- 지금은 하나라도 실패하면 전체가 실패한다. 계속 보여 주는 화면이라면 되는 쪽만 보여 주는 설계가 낫다 (7단계에서 다룸).
- `join!`은 그 자리에서 다 끝나야 다음 줄로 가니, **빌린 값 (`search_symbols`)을 넘겨도 된다.**

## 6-4: 주기적 갱신 (`-w N`)

```rust
/// N초마다 시세를 갱신합니다
#[arg(short, long, value_parser = clap::value_parser!(u64).range(1..))]
pub watch: Option<u64>,
```

```rust
match cli.watch {
Some(secs) => {
let mut interval = tokio::time::interval(Duration::from_secs(secs));
loop {
interval.tick().await;            // 첫 번째는 바로 통과
print_quotes(& cli, & search_symbols).await ?;
println ! ("----------------------------");
}
}
None => {
print_quotes( & cli, & search_symbols).await?;
Ok(())
}
}

async fn print_quotes(cli: &Cli, search_symbols: &[&str]) -> anyhow::Result<()> { ... }
```

- `loop`: 무한 반복 (Java의 `while (true)`). 절대 끝나지 않는 걸 컴파일러가 알아서, 그 갈래에는 반환값이 필요 없다.
- `tokio::time::interval`은 0초 간격이면 패닉이 난다. clap의 `value_parser!(u64).range(1..)`로 **입력 단계에서** 막는다.
- 여러 번 호출하는 함수에는 소유권을 넘기지 말고 **빌려준다** (`&Cli`).
- 매개변수는 `&Vec<&str>`보다 `&[&str]`. `&Vec<T>`는 `&[T]`로 자동 변환된다 (`&String` → `&str`과 같은 원리).
- 이미 참조인 값에 `&`를 또 붙이면 `&&T`가 된다 (clippy `needless_borrow`).

### 반복문 안의 move

```rust
loop {
if let Some(sort_type) = cli.sort { ... }   // error[E0382]: value moved here, in previous iteration of loop
}
```

`Some(x) = cli.sort`는 안의 값을 **꺼내서 옮긴다.** 반복문이 아니면 한 번이라 괜찮았지만, 두 번째 반복에서는 이미 비어 있다. 해결 방법은 셋이다.

```rust
if let Some(sort_type) = & cli.sort { ... }       // 1. 빌려서 패턴 매칭 (요즘 흔한 방식)
if let Some( ref sort_type) = cli.sort { ... }    // 2. ref: 꺼내지 말고 빌려라
#[derive(Clone, Copy, ValueEnum)]                // 3. 단순한 enum이면 Copy로 만들기
```

## 6-5: `tokio::spawn`

|                 | `join!`                   | `tokio::spawn`                                           |
|-----------------|---------------------------|----------------------------------------------------------|
| 어디서 진행되나 | 호출한 그 자리에서 번갈아 | tokio에게 맡긴 **독립된 작업** (다른 스레드일 수도 있음) |
| Kotlin          | `coroutineScope` 안에서   | `launch { }`                                             |

```rust
let handle = tokio::spawn( async {     // async 블록: 이름 없는 async 함수 (결과는 Future)
tokio::time::sleep(Duration::from_secs(1)).await;
42
});
let result = handle.await;            // Ok(42)
```

- **`.await`하지 않아도 실행된다.** Future가 게으른 건 그대로지만, `spawn`이 tokio에게 넘겨서 **tokio가 poll**하기 때문이다. `handle` (`JoinHandle`)은 결과를 받는 **교환권**일 뿐이다.
- 맡긴 작업은 `spawn`하는 순간 시작되니, 그 사이 main이 다른 일을 하는 시간도 같이 흐른다.
- 출력 순서는 실행할 때마다 다를 수 있다 (여러 스레드).

### main이 먼저 끝나면 작업은 버려진다

런타임이 꺼지면서 남은 작업은 에러 없이 **조용히 사라진다.** 결과가 중요하면 `handle.await`로 기다린다.

|                                     | main이 끝나면 띄운 작업은? |
|-------------------------------------|----------------------------|
| Java 일반 스레드                    | JVM이 기다려 줌            |
| Kotlin `runBlocking { launch { } }` | 기다려 줌 (구조적 동시성)  |
| Go 고루틴, Rust `tokio::spawn`      | **버려짐**                 |

### `handle.await`는 Result다

`Result<T, JoinError>`. 작업이 **패닉**나거나 **취소** (`handle.abort()`)될 수 있기 때문이다. 작업 안의 패닉은 main을 죽이지 않고 `Err`로 돌아온다. Java `Future.get()`의 `ExecutionException`과 비슷하다.

### `spawn`의 조건: `'static + Send`

```rust
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
```

**`'static`: 빌린 걸 들고 갈 수 없다**

```rust
let name = String::from("업비트");
tokio::spawn( async {
println!("{name}");   // error[E0373]: async block may outlive the current function, but it borrows `name`
});
```

- 작업은 main보다 오래 살 수 있다. main이 먼저 끝나면 `name`이 해제되어 댕글링 참조가 된다 (5-4).
- 뒤에서 `handle.await`로 기다리더라도 에러다. 컴파일러는 실행해 보지 않고 **시그니처만 본다** (5-6).
- 해결: **`async move`**로 소유권을 작업 안으로 옮긴다.
- main도 계속 써야 하면 **spawn 전에 바깥에서** `clone`한다. 블록 안에서 clone하면 이미 원본이 옮겨진 뒤라 소용없다.

```rust
let task_name = name.clone();          // 바깥에서 복사본
tokio::spawn( async move {
println ! ("{task_name}");           // 복사본만 가져감
});
println!("{name}");                     // 원본은 main에
```

**`Send`: 다른 스레드로 옮겨도 안전해야 한다**

- 메서드가 없는 **마커 트레잇**이다 (`Copy`처럼). 직접 구현하지 않고, 필드가 모두 `Send`면 컴파일러가 **자동으로** 붙인다. `String`, `Vec`, `Quote` 모두 `Send`다.

### `Rc`와 `Arc`: 복사 없이 함께 소유하기

```rust
let name = Rc::new(String::from("업비트"));
let task_name = Rc::clone( & name);     // 힙은 복사 안 함. 주인 수만 1 → 2
```

- 힙 데이터 옆에 **주인 수 (참조 카운트)**를 두고, 주인이 사라질 때마다 줄이다가 **0이 되면 해제**한다. GC 대신 숫자를 세는 방식이다.
- `Rc`를 spawn에 넘기면 에러: `` `Rc<String>` cannot be sent between threads safely ``.
- 이유: 주인 수를 올리는 "읽기 → 더하기 → 쓰기"가 두 스레드에서 동시에 일어나면 숫자가 틀어진다 (**데이터 레이스**). 주인이 남았는데 0이 되어 해제되면 use-after-free다. Java에서 여러 스레드가 `count++`를 하는 것과 같은 문제인데, Rust는 컴파일할 때 막는다.
- **`Arc`** (Atomically Reference Counted): CPU의 원자적 명령어로 숫자를 바꾼다 (Java `AtomicInteger`와 같은 원리). 그래서 `Send`다. 조금 느려서, 스레드 하나에서만 쓸 거면 `Rc`를 쓴다.

```rust
use std::sync::Arc;

let name = Arc::new(String::from("업비트"));
let task_name = Arc::clone( & name);
tokio::spawn( async move { println ! ("{task_name}"); });
println!("{name}");
```

```
스택 (main)       name      = [주소] ──┐
작업 (tokio가 힙에 보관) task_name = [주소] ──┤
                                        ▼
힙 ① Arc 블록   { 주인 수: 2, String { ptr, len, cap } }
                                        ▼
힙 ② 문자열     [업][비][트]  (UTF-8 한글은 글자당 3바이트)
```

- `Arc::ptr_eq(&a, &b)`: 같은 곳을 가리키는지, `Arc::strong_count(&a)`: 주인 수.
- `async move`로 옮겨진 `task_name`은 main의 스택이 아니라 **Future (상태 enum) 안**에 있고, `spawn`이 그 Future를 힙에 보관한다. 작업이 끝나면 drop되어 주인 수가 1로 줄어든다.

## 정리: Java/Kotlin/TypeScript와 비교

|                  | Java/Kotlin/TS                                          | Rust                                            |
|------------------|---------------------------------------------------------|-------------------------------------------------|
| async 런타임     | 언어/플랫폼에 포함 (JS 이벤트 루프, kotlinx.coroutines) | 별도 크레이트 (tokio)                           |
| 비동기 함수 호출 | TS Promise는 바로 시작                                  | Future는 `.await`/`spawn` 전까지 아무것도 안 함 |
| 동시에 기다리기  | `Promise.all`, `awaitAll`                               | `tokio::join!`                                  |
| 백그라운드 작업  | `launch`, 스레드                                        | `tokio::spawn` (main 끝나면 버려짐)             |
| 스레드 안전성    | 실행해 봐야 앎                                          | `Send`, `'static`으로 컴파일할 때 검사          |
| 공유 소유        | 참조 + GC                                               | `Rc` (단일 스레드), `Arc` (여러 스레드)         |
