# 11단계: 공유 상태와 WebSocket 실시간 시세

`--tui`는 3초마다 REST로 **물어보는**(polling) 방식이었다. 업비트 WebSocket을 붙여서 가격이 바뀔 때마다 서버가 **알려 주는**(push) 방식으로 바꿨다. 그 전에 "여러 task가 같은 값을 함께 쓰는 법"(`Arc`, `Mutex`)을 작은 예제로 익히고, 채널과 락 중 무엇을 쓸지 정했다.

| 과제        | 파일                                   | 한 것                                                     |
|-------------|----------------------------------------|-----------------------------------------------------------|
| 11-1 ~ 11-3 | examples/shared_counter.rs             | `move`와 Copy, E0382, `Arc`만으로는 못 고침(E0596)        |
| 11-4 ~ 11-7 | examples/shared_counter.rs             | `Arc<Mutex<T>>`, `.await` 너머의 guard, std vs tokio Mutex |
| 11-8        | (설계)                                 | 채널 vs 락, `RwLock`, 받는 쪽 자료구조                    |
| 11-9, 11-10 | tui.rs, quote.rs                       | `HashMap`으로 종목별 최신값, 부분 이동                    |
| 11-11       | Cargo.toml, examples/upbit_ws.rs       | tokio-tungstenite, futures-util, binary 프레임            |
| 11-12       | examples/upbit_ws.rs                   | serde_json으로 파싱, 모르는 필드는 무시                   |
| 11-13       | source/upbit.rs                        | `#[serde(alias)]`로 REST/WebSocket 구조체 하나로          |
| 11-14       | source/upbit.rs, source.rs             | `UpbitTicker`, `subscribe`, private 필드 = 팩토리         |
| 11-15       | source/upbit.rs, examples/upbit_ticker.rs | `next()`: `Option`에 쓰는 `?`, `&mut self`             |
| 11-16       | main.rs, tui.rs                        | TUI 연결, task 종료 경로, `let _ =`                       |
| 덤          | .cargo/config.toml                     | cargo alias (`cargo tui`, `cargo lint`)                   |

## 11-1: `i32`를 `move`하면 복사된다

```rust
let mut count = 0;
for _ in 0..10 {
    handles.push(tokio::spawn(async move {
        count += 1;
    }));
}
// ... 모두 await
println!("count = {count}"); // count = 0
```

- 컴파일이 되고 **0**이 찍힌다.
- `move`는 "블록 안으로 가져가라"는 뜻인데, **가져가는 방식은 타입이 정한다.** `i32`는 `Copy`라서 task마다 **복사본**이 들어간다. 10개 task가 각자 자기 복사본을 1로 만들고 버린다. main의 `count`는 아무도 건드리지 않았다.
- `let b = a;`에서 `a`를 계속 쓸 수 있던 것(3단계)과 같은 규칙이다. `move`도 대입과 똑같이 동작한다.
- Java에서 `int`를 메서드 인자로 넘기고 안에서 `++` 해도 바깥이 그대로인 것과 비슷하다.

| 타입                         | `move`할 때 | 원래 변수 |
|------------------------------|-------------|-----------|
| `i32`, `f64`, `bool` (Copy)  | 복사        | 계속 쓸 수 있음 |
| `String`, `Vec` (Copy 아님)  | 소유권 이동 | 더는 못 씀 |

## 11-2: `String`이면 E0382

```rust
let mut count = String::new();
for _ in 0..10 {
    handles.push(tokio::spawn(async move {
        count.push('a');
    }));
}
println!("count = {count}");
```

```
error[E0382]: borrow of moved value: `count`
 7 |   handles.push(tokio::spawn(async move {
   |                             ---------- value moved here, in previous iteration of loop
16 |   println!("count = {count}")
   |                      ^^^^^ value borrowed here after move
```

- 첫 바퀴에서 `count`의 소유권이 task 1로 **이동**한다. 두 번째 바퀴에서 이미 이동된 값을 또 넘기려 해서 막힌다.
- "해제됐다"가 아니라 "이동됐다"이다. String은 task 1 안에서 아직 살아 있을 수 있다. 문제는 main이 더는 주인이 아니라는 것이다.
- 문제가 두 군데(반복문 2바퀴째, 마지막 `println!`)인데 컴파일러는 **변수 하나당 대표 에러 하나**만 보여 준다. 반복문 쪽은 `in previous iteration of loop`라는 **설명**으로만 붙었다. `println!`을 지우니 반복문 쪽이 에러로 나왔다.

### `cargo build`는 예제를 빌드하지 않는다

이 코드로 `cargo build`를 돌리니 성공했다. 예제가 **컴파일 대상이 아니었기** 때문이다.

| 대상                           | `cargo build` | 포함하려면                          |
|--------------------------------|---------------|-------------------------------------|
| `src/lib.rs`, `src/main.rs`    | 함            |                                     |
| `examples/*.rs`                | **안 함**     | `--examples`, `--example 이름`, `--all-targets` |
| 테스트                         | 안 함         | `--all-targets`, `cargo test`       |

- 9단계에서 `cargo clippy`가 테스트 코드를 검사하지 않았던 것과 같은 이유다. 그래서 `cargo clippy --workspace --all-targets`를 쓴다.
- `cargo test`는 예제도 빌드한다. 깨진 예제가 있으면 테스트가 실패한다.
- 소유권 에러는 전부 **컴파일할 때** 잡힌다. "컴파일은 되는데 실행하다 소유권 때문에 죽는" 경우는 없다.

### IDE에 빨간 줄이 안 뜰 때

- RustRover의 **내장 분석**은 이름, 타입 오류는 잘 잡지만 borrow checker는 일부만 흉내 낸다. `async move`, 반복문, 매크로가 얽히면 놓친다.
- **External Linter**(Settings → Rust → External Linters)를 Clippy로, "Run external linter on the fly"를 켜고, 인자에 `--all-targets`를 주면 진짜 컴파일러 결과가 에디터에 뜬다.
- 최종 판단은 언제나 컴파일러다. 빨간 줄이 없다고 컴파일된다는 보장은 없다 (10단계의 rust-analyzer처럼 반대도 있다).

## 11-3: `Arc`: 주인을 여럿 두기

하나의 값을 여럿이 고치려면 두 가지 문제가 있다.

| 문제                                     | 해결                         |
|------------------------------------------|------------------------------|
| ① 주인이 하나뿐이라 나눠 줄 수 없다      | `Arc`: 주인을 여럿 둔다      |
| ② 여러 곳에서 동시에 고치면 값이 꼬인다  | `Mutex`: 한 번에 한 곳만 고친다 |

```rust
use std::sync::Arc;

let count = Arc::new(String::new());
for _ in 0..10 {
    let count = Arc::clone(&count); // task마다 손잡이 하나씩
    handles.push(tokio::spawn(async move {
        count.push('a');
    }));
}
```

```
error[E0596]: cannot borrow data in an `Arc` as mutable
11 |             count.push('a');
   |             ^^^^^ cannot borrow as mutable
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<String>`
```

- **Arc** = **A**tomic **R**eference **C**ounted. `Arc::clone`은 데이터를 복사하지 않고 **카운트만 1 올린** 손잡이를 만든다. 마지막 손잡이가 drop되어 카운트가 0이 되는 **그 순간** 데이터가 해제된다. Java는 GC가 나중에 판단하고, Arc는 즉시 해제한다.
- 카운트를 여러 스레드가 안전하게 올리고 내리도록 원자적 연산(`AtomicInteger` 같은)을 쓴다. 그래서 이름에 Atomic이 붙는다.
- E0382는 사라졌다. ①번은 해결.
- E0596: **Arc는 `&`만 준다.** 주인이 여럿인데 아무나 `&mut`를 얻으면 동시에 고쳐서 꼬인다. 4단계 빌림 규칙(`&` 여러 개 또는 `&mut` 하나)을 지키려면 읽기만 허용할 수밖에 없다. ②번이 남았다.

### 섀도잉 `let count = Arc::clone(&count);`

- 반복문 안의 `count`는 원본과 **다른 새 변수**다. 이름을 `task_count`로 바꿔 보면 분명해진다.
- `move`는 **블록 안에서 쓰는 변수만** 가져간다. 블록은 새 손잡이만 쓰니 원본 `count`는 main에 남는다.
- 매 바퀴 **새 변수**를 만들어 한 번씩 이동하니, "이전 바퀴에서 이미 이동됨"이 생길 수 없다.
- 원본 열쇠는 내가 갖고, 사람마다 복사 열쇠를 깎아 주는 것과 같다. 이 섀도잉은 Rust에서 관례처럼 쓴다.

## 11-4: `Arc<Mutex<T>>`

```rust
use std::sync::{Arc, Mutex};

let count = Arc::new(Mutex::new(String::new()));
for _ in 0..10 {
    let count = Arc::clone(&count);
    handles.push(tokio::spawn(async move {
        count.lock().unwrap().push('a');
    }));
}
// ...
println!("count = {}", count.lock().unwrap()); // count = aaaaaaaaaa
```

- `lock()`은 잠금을 얻을 때까지 기다렸다가 **`MutexGuard`**를 준다. guard를 통해 `&mut`처럼 쓸 수 있다.
- guard가 drop되면 **자동으로 잠금이 풀린다.** 7단계의 Drop(RAII)이다. `unlock()`을 잊을 수가 없다.
- `lock()`이 `Result`인 이유: 잠금을 쥔 채 다른 스레드가 panic하면 데이터가 반쯤 고쳐져 있을 수 있다(**poisoning**). 지금은 `unwrap()`.
- `Mutex`는 `Display`가 아니라서 출력할 때 `lock()`으로 꺼내야 한다.

Java와의 차이:

```java
// Java: 락과 데이터가 따로 있다. lock 없이 list를 건드려도 컴파일된다
synchronized (lock) { list.add("a"); }
```
```rust
// Rust: 데이터가 Mutex "안에" 있다. lock() 없이는 꺼낼 방법이 없다
count.lock().unwrap().push('a');
```

| 과제 | 코드                   | 결과     | 이유                                 |
|------|------------------------|----------|--------------------------------------|
| 11-1 | `i32` + `move`         | 0        | task마다 복사본을 고침               |
| 11-2 | `String` + `move`      | E0382    | 두 번째 바퀴에서 이미 이동된 값      |
| 11-3 | `Arc<String>`          | E0596    | 주인이 여럿이면 읽기만               |
| 11-4 | `Arc<Mutex<String>>`   | a 10개   | 여럿이 소유(Arc), 한 번에 한 명(Mutex) |

## 11-5: guard를 쥔 채로 `.await` 하면

```rust
handles.push(tokio::spawn(async move {
    let mut guard = count.lock().unwrap();
    tokio::time::sleep(Duration::from_millis(10)).await; // 잠금 쥔 채로 기다림
    guard.push('a');
}));
```

```
(에러 메시지 요약)
error: future cannot be sent between threads safely
  ... `Send` is not implemented for `std::sync::MutexGuard<'_, String>`
note: future is not `Send` as this value is used across an await
```

```
스레드 A: Future 실행 → guard 생성 → .await에서 멈춤
                          │ Future가 통째로 이동 (guard도 Future 안에 들어 있음)
                          ▼
스레드 B: Future 이어서 실행 → guard.push('a') → guard drop(잠금 해제)
```

- tokio는 `.await`에서 멈춘 task를 **다른 워커 스레드**에서 이어 실행할 수 있다. 그래서 `tokio::spawn`은 Future가 `Send`이기를 요구한다 (10-2).
- 소유권은 스레드가 아니라 **Future**에 있다. Future가 B로 가면 안의 값도 같이 간다. `String`이었다면 문제없다.
- 진짜 이유는 **std의 `MutexGuard`가 `Send`가 아니라서**다. 운영체제 잠금은 대부분 "잠근 스레드가 풀어야" 한다. A가 잠그고 B가 풀면 안 되니 다른 스레드로 옮기지 못하게 막아 두었다.
- `.await` 지점에서 Future 안에 `Send`가 아닌 값이 **살아 있으면** Future 전체가 `Send`가 아니다. `.await` 전에 guard가 drop됐다면 문제없다 (11-4가 그래서 통과했다).

| 타입                               | Send? |
|------------------------------------|-------|
| `String`, `Vec`, `Arc<Mutex<T>>`   | O     |
| `std::sync::MutexGuard`            | **X** |
| `Rc`                               | X (6단계) |

## 11-6: tokio의 Mutex

```rust
use std::sync::Arc;
use tokio::sync::Mutex;

let start = std::time::Instant::now();
// task 안:
let mut guard = count.lock().await;
tokio::time::sleep(Duration::from_millis(10)).await;
guard.push('a');
// ...
println!("걸린 시간: {:?}", start.elapsed()); // 약 120ms
```

|                       | `std::sync::Mutex`        | `tokio::sync::Mutex`            |
|-----------------------|---------------------------|---------------------------------|
| 잠그기                | `lock().unwrap()`         | `lock().await`                  |
| 잠금을 기다리는 동안  | **스레드**가 멈춤         | task만 멈추고 스레드는 다른 일  |
| guard가 Send?         | X (`.await` 못 넘김)      | **O**                           |
| poisoning             | 있음                      | 없음                            |
| 속도                  | 빠름                      | 조금 느림                       |

- 잠금 때문에 task 10개가 **한 줄로 서서** 차례로 잤다. 10ms × 10 = 100ms 이상.

### 100ms가 아니라 120ms인 이유

`sleep(10ms)` 한 번을 따로 재 보니 실제로는 약 12ms였다.

```
tokio sleep(10ms) -> 12.13ms
std   sleep(10ms) -> 11.55ms
```

- `sleep`의 약속은 "**최소** 10ms 뒤에 깨운다"이다. 정확히 10ms가 아니다.
- OS가 시간이 된 스레드를 다시 실행시키기까지 지연이 있다. macOS는 전력을 아끼려고 비슷한 시점의 타이머를 모아서 깨우기도 한다. `std::thread::sleep`도 똑같이 늦으니 대부분 OS 쪽 지연이다.
- tokio 타이머는 1ms 단위이고, 일찍 깨우지 않도록 **올림**한다.
- 잠금을 주고받는 비용은 마이크로초 수준이라 거의 영향이 없다.
- 한 줄로 서서 잤기 때문에 이 오차가 **10번 쌓였다.**

## 11-7: 잠금은 짧게

```rust
handles.push(tokio::spawn(async move {
    tokio::time::sleep(Duration::from_millis(10)).await; // 잠금 없이 기다림
    count.lock().unwrap().push('a');                     // 쓰는 순간만 잠금
}));
// 걸린 시간: 약 12ms
```

- 10개가 **동시에** 자고, 잠금은 `push`하는 순간만 잡으니 거의 겹치지 않는다.
- **std Mutex로 되돌려도 컴파일된다.** guard는 `.await` **뒤에** 만들어지고 같은 줄에서 drop된다. 멈추는 지점에 guard가 없으니 Future는 `Send`다.
- "std Mutex는 스레드를 멈춘다"는 맞지만, 멈추는 건 **잠금을 기다릴 때뿐**이다. 앞사람이 마이크로초 만에 풀면 기다릴 일이 거의 없다. 이 경우 std Mutex가 더 가볍고, tokio 문서도 std를 권한다.

고르는 기준:
- 잠금을 쥔 채 **`.await`를 해야 한다** → `tokio::sync::Mutex`
- 잠금 안에서 **값만 잠깐 고친다** → `std::sync::Mutex` (기본)
- 가장 좋은 건 **잠금을 쥔 채 기다리지 않도록 짜는 것**

## 11-8: 채널이냐 락이냐

```
채널:      [fetch task] ──Message──▶ [채널] ──▶ [UI 스레드: 데이터를 혼자 소유]
공유 상태: [fetch task] ──lock 후 쓰기──▶ Arc<Mutex<..>> ◀──lock 후 읽기── [UI]
```

|                  | 채널                          | 공유 상태 (`Arc<Mutex<T>>`)           |
|------------------|-------------------------------|---------------------------------------|
| 데이터의 주인    | 한 곳(받는 쪽)                | 여럿                                  |
| 전달되는 것      | "이런 일이 생겼다" (**사건**) | "지금 값은 이렇다" (**현재 상태**)    |
| 잠금             | 필요 없음                     | 필요                                  |
| 실수하기 쉬운 점 | 메시지가 쌓임                 | 잠금을 오래 쥠, 교착(deadlock)        |
| 잘 맞는 경우     | 사건, 순서, 작업 요청         | 여러 곳이 최신값만 자주 읽음 (설정, 캐시) |

- "메모리를 공유해서 통신하지 말고, 통신해서 메모리를 공유하라" (Go 격언). Rust도 기본은 채널 쪽이다.
- **채널을 유지했다.** 가격 수신은 **사건**이고, UI가 데이터의 유일한 주인이라 잠금이 필요 없다.

### RwLock

```rust
let config = Arc::new(RwLock::new(cfg));
config.read().unwrap()   // 여럿이 동시에
config.write().unwrap()  // 혼자만
```

- `Mutex`는 읽기든 쓰기든 한 번에 한 명. `RwLock`은 **읽기는 여럿, 쓰기는 혼자**. 빌림 규칙을 실행 중에 지키는 셈이다. 읽기가 압도적으로 많을 때 쓴다.

### 받는 쪽 자료구조

- WebSocket은 **종목 하나씩** 온다. UI는 **종목별 최신값**만 있으면 된다.
- `Map<String, Quote>`: 같은 키로 넣으면 덮어써져서 최신값만 남는다.
- `Map<String, List<Quote>>`는 이력이 쌓이는 구조다. 화면은 마지막 것만 쓰고, 1초에 여러 번 오는 데이터가 끝없이 쌓인다. 이력이 필요하면(그래프 등) 개수를 정한 **`VecDeque`**(Java `ArrayDeque`)에 `push_back`/`pop_front`로 관리한다.

| Java      | Rust                          | 순서            |
|-----------|-------------------------------|-----------------|
| `HashMap` | `std::collections::HashMap`   | 없음            |
| `TreeMap` | `std::collections::BTreeMap`  | 키 순서로 정렬  |

## 11-9, 11-10: UI의 저장소를 `HashMap`으로

```rust
let mut latest = HashMap::<String, Quote>::new();
let mut list = Vec::<Quote>::new();

while let Ok(message) = rx.try_recv() {
    match message {
        Message::Quotes(quotes) => {
            for quote in quotes {
                latest.insert(quote.name.clone(), quote);
            }
            error = None;
        }
        // ...
    }
    list = latest.values().cloned().collect();
}
```

- `insert(키, 값)`: 같은 키면 덮어쓰고 이전 값을 `Option`으로 돌려준다. `values()`: `&Quote` 반복자.
- 정렬은 `&mut [Quote]`에 하므로 그릴 때 `Vec<Quote>`가 필요하다. `cloned()`는 `&Quote`를 복제해 `Quote`로 만든다. 그러려면 `Quote`에 `#[derive(Debug, Clone)]`.
- `list`를 `while let` 안에서 만들어서, 메시지가 **왔을 때만** 다시 만든다.

### 필요 없는 clone 줄이기와 부분 이동

처음 코드:
```rust
for quote in &quotes {                               // 빌려서 돌면 quote: &Quote
    latest.insert(quote.name.clone(), quote.clone()); // Quote 전체를 복제해야 함
}
```

`quotes`는 다시 안 쓰니 소유권째로 꺼내면 된다. 그런데:

```rust
for quote in quotes {
    latest.insert(quote.name, quote); // ✗ E0382
}
```

- 인자는 **왼쪽부터** 계산된다. `quote.name`이 먼저 빠져나가면 `quote`는 "이름이 빠진 구조체"가 된다(**부분 이동**). 그런 구조체는 통째로 넘길 수 없다.
- `quote.name.clone()`이면 ① 이름을 복제해 키를 만들고(`quote`는 온전) ② 온전한 `quote`를 이동한다. clone은 String 하나뿐이다.

## 덤: cargo alias

`.cargo/config.toml` (`Cargo.toml`이 아니다):

```toml
[alias]
tui = "run -p ticker-tui -- --tui"
lint = "clippy --workspace --all-targets"
```

```bash
cargo tui            # cargo run -p ticker-tui -- --tui
cargo tui BTC ETH    # 뒤 인자는 끝에 붙는다
cargo lint
```

|                     | npm scripts       | Cargo alias                       |
|---------------------|-------------------|-----------------------------------|
| 위치                | `package.json`    | `.cargo/config.toml`              |
| 실행할 수 있는 것   | 아무 셸 명령, `&&` | **cargo 하위 명령 하나**         |
| 기본 명령 덮어쓰기  | 가능              | 불가 (`build`, `run` 등)          |

- 여러 단계 스크립트가 필요하면 `just`(justfile) 같은 도구를 쓴다.
- `[workspace]`에 `default-members = ["crates/ticker-tui"]`를 넣으면 `-p` 없이 실행되지만, `cargo test`도 그 멤버만 대상으로 해서 `--workspace`를 잊기 쉽다. alias만 쓰기로 했다.

## 11-11: WebSocket 연결

### 의존성

| 크레이트             | 역할                                                                 | 비유                         |
|----------------------|----------------------------------------------------------------------|------------------------------|
| `tokio-tungstenite`  | WebSocket 클라이언트. `tungstenite`(프로토콜 구현)를 tokio async로 감쌈 | OkHttp `WebSocket`, Spring `WebSocketClient` |
| `futures-util`       | `StreamExt`(`next`, `map`...), `SinkExt`(`send`) 확장 메서드          | Kotlin `Flow` 연산자 확장 함수 |

- 표준 라이브러리에는 `Future`(값 하나)만 있고 **`Stream`(값 여러 개)은 아직 없다.** 그래서 `futures` 계열 크레이트가 채운다.
- TLS(`wss://`)는 `native-tls` 기능을 썼다(macOS 내장 보안 기능). `rustls` 기능은 암호화 엔진을 따로 지정하지 않으면 실행 중 panic이 났다.
- `SinkExt`는 futures-util의 `sink` 기능이 필요하다. 기본으로 꺼져 있다. 빼도 tokio-tungstenite가 내부에서 켜 줘서 **우연히** 동작하지만, 직접 쓰는 기능은 직접 켠다. `cargo tree -p ticker-core -e features -i futures-util`로 누가 켰는지 볼 수 있다.

```toml
# 루트 Cargo.toml [workspace.dependencies]
futures-util = { version = "0.3.34", features = ["sink"] }
tokio-tungstenite = { version = "0.30.0", features = ["native-tls"] }
```

### cargo 명령으로 의존성 관리

```bash
cargo add -p ticker-core futures-util tokio-tungstenite   # workspace에 있으면 .workspace = true로 들어감
cargo remove -p ticker-core --dev tokio                   # dev-dependency 제거
cargo tree -p ticker-core -i futures-util                 # 누가 이 크레이트를 끌어오나
```

- `cargo add`는 `[workspace.dependencies]`에 직접 쓰지는 못한다. 루트에 손으로 적고, 멤버에는 `cargo add -p`로 넣는다.
- `Cargo.toml` 정렬은 cargo에 기본 기능이 없다. `cargo install cargo-sort` 후 `cargo sort --workspace` (`--check`는 CI용). `cargo-xxx` 실행 파일은 `cargo xxx`로 부를 수 있다.

### 연결과 구독

```rust
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message};

let (mut ws, _) = connect_async("wss://api.upbit.com/websocket/v1").await?;
let request = r#"[{"ticket":"ticker-tui"},{"type":"ticker","codes":["KRW-BTC","KRW-ETH"]}]"#;
ws.send(Message::text(request)).await?;

while let Some(message) = ws.next().await {
    match message? {
        Message::Text(text) => println!("text: {text}"),
        Message::Binary(bytes) => println!("binary: {}", String::from_utf8_lossy(&bytes)),
        _ => {}
    }
}
```

- `ws`는 **Stream**이다. Iterator의 async 버전. `next().await`로 하나씩 꺼내고, 연결이 끝나면 `None`.
- `next`, `send`는 `StreamExt`, `SinkExt`가 덧붙여 주는 메서드라 `use`가 없으면 찾을 수 없다.
- `r#"..."#`: raw string. 안의 `"`를 이스케이프하지 않는다.
- **업비트는 JSON을 binary 프레임으로 보낸다.** 프레임의 text/binary 표시는 내용과 별개로 보내는 쪽이 정한다. text만 처리했다면 `_ => {}`로 빠져서 아무것도 안 찍혔을 것이다. 짐작보다 찍어 보는 게 확실하다.
- `from_utf8_lossy`: UTF-8이 아닌 바이트는 에러 대신 `�`로 바꾼다.

## 11-12: serde_json으로 파싱

```rust
#[derive(Deserialize, Debug)]
struct Ticker {
    code: String,
    trade_price: f64,
    signed_change_rate: f64,
}

Message::Binary(bytes) => {
    let ticker: Ticker = serde_json::from_slice(&bytes)?; // 바이트에서 바로
    println!("{ticker:?}");
}
```

- 업비트 JSON은 필드가 20개가 넘는데 구조체에는 3개만 적었다. **serde는 모르는 필드를 조용히 무시한다.** Jackson은 기본값에서 `UnrecognizedPropertyException`을 던진다. 엄격하게 하려면 `#[serde(deny_unknown_fields)]`.
- 반대로 구조체에 있는 필드가 JSON에 **없으면** `missing field` 에러.
- 필드를 `{:?}`로만 쓰면 `field ... is never read` 경고가 난다. 컴파일러는 Debug 출력을 "읽었다"로 치지 않는다. 예제에서는 `#[allow(dead_code)]`.

## 11-13: 구조체 하나로 REST와 WebSocket 둘 다

| | 종목 필드 |
|-|-----------|
| REST | `"market": "KRW-BTC"` |
| WebSocket | `"code": "KRW-BTC"` |

```rust
#[derive(Deserialize, Debug)]
struct TickerResponse {
    #[serde(alias = "code")]   // market으로 와도, code로 와도 됨
    market: String,
    trade_price: f64,
    signed_change_rate: f64,
}

#[test]
fn parse_websocket_ticker() {
    let json = r#"{"type":"ticker","code":"KRW-BTC","trade_price":64540000.0,"signed_change_rate":0.0162}"#;
    let ticker: TickerResponse = serde_json::from_str(json).unwrap();
    let quote = Quote::from(ticker);
    assert_eq!(quote.name, "BTC/KRW");
}
```

- alias 없이 먼저 테스트를 돌리면 `missing field \`market\``으로 실패한다. 실패를 확인하고 고쳤다.
- Jackson의 `@JsonAlias`와 같다. 이미 있는 `From<TickerResponse> for Quote`를 그대로 쓸 수 있다.

## 11-14: 연결을 들고 있는 구조체

REST는 "요청 → 응답 → 끝"이었고, WebSocket은 **연결을 계속 들고 있어야** 한다.

```rust
pub struct UpbitTicker {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl Upbit {
    pub async fn subscribe(&self, symbols: &[&str]) -> Result<UpbitTicker, FetchError> {
        let (mut ws, _) = connect_async("wss://api.upbit.com/websocket/v1").await?;
        let codes = normalize_symbols(symbols); // Vec<String> → JSON 배열

        let request = serde_json::json!([
            {"ticket": "ticker-tui"},
            {"type": "ticker", "codes": codes}
        ]);
        ws.send(Message::text(request.to_string())).await?;

        Ok(UpbitTicker { ws })
    }
}
```

```rust
// source.rs: FetchError에 추가
#[error("웹소켓 통신 실패")]
WebSocket(#[from] tokio_tungstenite::tungstenite::Error),
```

- 타입 이름에 `tokio::net::TcpStream`이 들어가서 `tokio`를 dev-dependency에서 일반 의존성으로 옮겼다.
- `json!` 매크로: JSON을 코드처럼 쓴다. `Vec<String>`을 넣으면 배열이 된다.
- `lib.rs`: `pub use source::upbit::{Upbit, UpbitTicker};`

### private 필드 = 정해진 생성 경로

- `ws`가 private이라 크레이트 밖에서는 `UpbitTicker { ws: .. }`로 만들 수 없다. **`subscribe`로만** 얻는다. Java의 private 생성자 + static 팩토리.
- 그래서 "`UpbitTicker`가 있으면 반드시 구독까지 끝난 연결"이라는 규칙을 타입이 보장한다.

### 실수: 업비트는 거절을 일반 메시지로 보낸다

| 실수                               | 업비트 응답                                                    |
|------------------------------------|----------------------------------------------------------------|
| `"ticker"` (→ `"ticket"` 오타)      | `{"error":{"name":"NO_TYPE","message":"type 필드가 존재하지 않습니다."}}` |
| `codes`에 `join(",")`한 문자열     | `{"error":{"name":"WRONG_FORMAT","message":"Format 이 맞지 않습니다."}}` |

- REST에서는 URL에 넣으려고 `join(",")`이 필요했지만, 여기서는 배열이어야 한다.
- 두 경우 모두 **`subscribe`는 `Ok`**다. 연결과 전송은 성공했고, 거절은 **메시지를 읽을 때** 보인다.
- 없는 종목은 더 조용하다. `["FOO"]`는 에러도 없이 아무것도 안 오고, `["BTC","FOO"]`는 BTC만 온다. REST의 404(`UnknownSymbol`)처럼 잡을 수 없다. (알려진 한계)

## 11-15: 하나씩 꺼내는 `next()`

```rust
impl UpbitTicker {
    pub async fn next(&mut self) -> Option<Result<Quote, FetchError>> {
        loop {
            let message = self.ws.next().await?; // None이면 바로 return None
            match message {
                Ok(Message::Binary(bytes)) => {
                    let result = serde_json::from_slice::<TickerResponse>(&bytes)
                        .map(Quote::from)
                        .map_err(FetchError::Invalid);
                    return Some(result);
                }
                Ok(_) => {}                                  // Ping, Close 등: 다음 메시지
                Err(e) => return Some(Err(FetchError::from(e))),
            }
        }
    }
}
```

```rust
// FetchError에 추가
#[error("잘못된 응답")]
Invalid(#[from] serde_json::error::Error),
```

| 반환값             | 뜻                                      |
|--------------------|-----------------------------------------|
| `Some(Ok(quote))`  | 시세 하나 도착                          |
| `Some(Err(e))`     | 이번 메시지 실패 (파싱, 업비트 에러 등) |
| `None`             | 연결이 끝나서 더 받을 게 없음           |

- **`&mut self`**: 꺼내면 스트림의 상태(어디까지 읽었나)가 바뀐다. Iterator의 `next`도 `&mut self`.
- 처음에는 `.map(|result: TickerResponse| Quote::from(result))`로 클로저 인자에 타입을 적었다. 터보피시로 `from_slice::<TickerResponse>`에 타입을 정하면 `.map(Quote::from)`으로 함수를 바로 넘길 수 있다.

### `?`의 정체

| 대상    | `x?`가 하는 일                                                |
|---------|---------------------------------------------------------------|
| Result  | `match x { Ok(v) => v, Err(e) => return Err(From::from(e)) }` |
| Option  | `match x { Some(v) => v, None => return None }`               |

- `.await?`는 ① `.await`로 결과를 받고 ② `?`로 꺼내거나 return 한다. `.await??`는 두 겹을 차례로 벗긴다 (7단계).
- **짝이 맞아야 한다.** `next()`는 `Option`을 돌려주니 `ws.next().await?`(Option)에는 쓸 수 있지만, 파싱 결과(Result)에는 못 쓴다. 그래서 `map`, `map_err`.
- `#[from]`이 만든 `From`은 `?` 안에서도, `FetchError::from(e)`나 `e.into()`로 직접도 쓸 수 있다.

### 연결이 끊기면

| 끊기는 방식                                 | `ws.next()`                      | 우리 `next()`                   |
|---------------------------------------------|----------------------------------|---------------------------------|
| 정상 종료 (서버가 Close 프레임을 보내고 닫음) | `Some(Ok(Close))` 다음 `None`    | Close는 흘려보내고 `None`       |
| 비정상 종료 (네트워크 끊김, 리셋)           | `Some(Err(..))`                  | `Some(Err(FetchError::WebSocket))` |
| TCP가 아무 신호도 못 받음                   | 계속 기다림                      | 계속 기다림 (타임아웃, ping 필요) |

- "정상적으로 끝났다"는 `None`, "문제가 생겼다"는 `Err`. Iterator가 끝나면 `None`인 것과 같은 약속이다.

### 예제가 짧아졌다

```rust
// examples/upbit_ticker.rs
use ticker_core::Upbit;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ticker = Upbit.subscribe(&["BTC", "ETH"]).await?;
    while let Some(quote) = ticker.next().await {
        println!("{}", quote?);
    }
    Ok(())
}
```

연결, 요청 형식, binary, JSON은 전부 `ticker-core` 안에 숨었다.

## 11-16: TUI에 연결

```rust
// tui.rs
pub enum Message {
    Quotes(Vec<Quote>),
    Quote(Quote),   // WebSocket은 하나씩
    Error(String),
}
// run(): Message::Quote(quote) => { latest.insert(quote.name.clone(), quote); error = None; }
```

```rust
// main.rs: spawn한 task 안
let search_symbols = symbols(&cli);

if matches!(cli.exchange, Exchange::Upbit) {
    let mut ticker = match Upbit.subscribe(&search_symbols).await {
        Ok(value) => value,
        Err(e) => {
            let _ = tx
                .send(Message::Error(format!("{:#}", anyhow::Error::from(e))))
                .await;
            return;
        }
    };

    while let Some(result) = ticker.next().await {
        let message = match result {
            Ok(quote) => Message::Quote(quote),
            Err(e) => Message::Error(format!("{:#}", anyhow::Error::from(e))),
        };

        if tx.send(message).await.is_err() {
            return; // (A) UI가 닫힘
        }
    }

    // (B) 연결이 끝남
    let _ = tx
        .send(Message::Error("연결이 종료되었습니다".to_string()))
        .await;
    return;
}

let mut interval = tokio::time::interval(Duration::from_secs(secs));
loop { /* Binance, All: 기존 REST 폴링 */ }
```

- Upbit(기본값)일 때만 WebSocket, Binance와 All은 REST 그대로다.
- `match`를 **값을 만드는 식**으로 써서 `send`를 한 번만 쓴다.
- `FetchError`를 `{e:#}`로 찍으면 자기 메시지만 나온다. `anyhow::Error::from(e)`로 감싸야 원인까지 나온다 (8단계). REST 쪽은 `e`가 이미 `anyhow::Error`라 `{e:#}`로 충분하다.

### task와 그 결과

```rust
let handle = tokio::spawn(async move { // ┐ 이 블록 전체 = task 하나
    ...                                //  │
    return; // 이 task만 끝남           //  │
});                                    // ┘
```

| Rust                   | Java                  |
|------------------------|-----------------------|
| `async move { .. }`    | `Callable` 람다       |
| `tokio::spawn(..)`     | `executor.submit(..)` |
| `JoinHandle`           | `Future<T>`           |
| `handle.await`         | `future.get()`        |

- 처음에는 구독 실패를 `return Err(e)`로 처리했고, 타입을 맞추느라 REST 쪽도 `break Ok(())`가 됐다. 컴파일은 되지만 task의 반환값은 **`JoinHandle`을 await 하는 쪽만** 받는다. 아무도 await 하지 않으니 에러가 **조용히 사라지고** UI는 빈 화면만 보인다. `submit()`하고 `get()`을 안 하면 예외가 묻히는 Java와 같다.
- UI에 알리는 통로는 **채널뿐**이다. 에러는 보내고, task는 `return;`.

### `while let`이 끝나는 두 길

| 상황                                      | 빠져나가는 곳                             | 그다음                      |
|-------------------------------------------|-------------------------------------------|-----------------------------|
| (A) `q`로 UI 종료 → `send` 실패           | 반복문 안의 `return;`                     | task 종료                   |
| (B) 업비트가 연결 종료 → `next()`가 `None` | `while let` 조건이 거짓 → 반복문 다음 줄 | 아무것도 없으면 아래 REST `loop`로 |

- 처음에는 (B) 뒤에 아무것도 없어서, 연결이 끊기면 **REST 폴링으로 조용히 넘어갔다.** 컴파일러가 잡아 주지 않는 흐름의 문제다. 반복문 뒤에 "연결 종료"를 보내고 `return;`.
- 마지막 `return;`은 if 블록 끝이지만 함수 끝이 아니라 필요하다. clippy도 불필요하다고 하지 않는다.

### task를 일찍 끝내는 방법

| 어디서 | 방법                                                         |
|--------|--------------------------------------------------------------|
| 안에서 | `return;` (async 블록은 함수처럼 동작), 반복문만이면 `break` |
| 밖에서 | `handle.abort()`: 다음 `.await` 지점에서 멈추고 drop (Java `cancel(true)`) |
| 밖에서 | 협력적 종료: `rx`가 drop되면 `send`가 실패 → task가 알아채고 끝냄 (지금 방식) |
| 전체   | main이 끝나면 런타임이 남은 task를 모두 정리 (7단계)         |

### `let _ =`

```rust
tx.send(..).await;          // warning: unused `Result` that must be used
let _ = tx.send(..).await;  // "확인했고, 일부러 버린다"
```

- `Result`에는 `#[must_use]`가 붙어 있어서 그냥 버리면 경고가 난다.
- 여기서 버려도 되는 이유: `send`가 실패하면 UI가 이미 닫힌 것이라 알릴 대상이 없다.
- 같은 효과: `.ok();`(Option은 must_use가 아님, 의도가 덜 드러남), `drop(..)`. `let _ =`가 관례다.

| 코드                          | 값은 언제 drop되나             |
|-------------------------------|--------------------------------|
| `let _ = mutex.lock()..;`     | **즉시** (`_`는 변수가 아님) → 잠금이 바로 풀림 |
| `let _guard = mutex.lock()..;` | 스코프 끝 (진짜 변수, 미사용 경고만 끔) |

RAII 값에 `let _ =`를 쓰면 잡자마자 풀리는 버그가 된다.

### 결과

- 업비트는 체결이 있을 때마다 가격이 바뀐다. 거래가 뜸한 종목은 마지막 값이 그대로 남는다 (HashMap이 최신값을 들고 있으므로).
- `cargo tui -e binance`는 여전히 3초마다 바뀐다.

```
ticker-core 단위 테스트   3 passed
ticker-core 통합 테스트   1 passed
ticker-tui 단위 테스트    4 passed
Doc-tests ticker_core    1 passed
```

### 알려진 한계

- 없는 종목은 WebSocket에서 조용히 무시된다.
- 연결이 끊기면 다시 연결하지 않는다 (재연결은 선택 과제).
- 메시지가 몰려오면 `list`를 메시지마다 다시 만든다.
- 조용한 네트워크 끊김(TCP 신호 없음)은 감지하지 못한다.

## 정리: Java/Kotlin/TypeScript와 비교

|                         | Java/Kotlin/TS                                 | Rust                                                   |
|-------------------------|------------------------------------------------|--------------------------------------------------------|
| 여러 스레드가 값 공유   | 참조를 그냥 넘김 (GC가 관리)                   | `Arc` (참조 카운트, 0이 되는 순간 해제)                |
| 동기화                  | `synchronized(lock)`, 락과 데이터가 따로       | `Mutex<T>`: 데이터가 락 안에, `lock()` 없이 못 꺼냄    |
| 잠금 해제               | `finally { unlock() }`, `synchronized` 블록 끝 | guard drop (RAII)                                      |
| 동기화 실수             | 실행 중 데이터 경쟁                            | 컴파일 에러 (E0596, `Send`)                            |
| 읽기 여럿/쓰기 하나     | `ReentrantReadWriteLock`                       | `RwLock`                                               |
| 코루틴 안전한 락        | Kotlin `Mutex` (`withLock`)                    | `tokio::sync::Mutex` (`lock().await`)                  |
| 작업 제출과 결과        | `executor.submit()`, `Future.get()`            | `tokio::spawn`, `JoinHandle.await`                     |
| WebSocket 클라이언트    | OkHttp, Spring `WebSocketClient`               | `tokio-tungstenite`                                    |
| 값 여러 개를 비동기로   | Kotlin `Flow`, RxJava                          | `Stream` + `StreamExt` (futures)                       |
| JSON 모르는 필드        | Jackson: 기본 예외                             | serde: 기본 무시 (`deny_unknown_fields`로 엄격하게)    |
| JSON 필드 별칭          | `@JsonAlias`                                   | `#[serde(alias = "..")]`                               |
| 스크립트                | `package.json` scripts                         | `.cargo/config.toml` `[alias]`                         |
