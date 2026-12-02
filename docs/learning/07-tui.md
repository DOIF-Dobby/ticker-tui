# 7단계: TUI 화면 (ratatui, 채널)

6단계에서 만든 비동기 조회를 터미널 화면 (TUI)에 붙였다. `--tui` 옵션을 주면 시세 표가 주기적으로 갱신되고, 키로 정렬을 바꾸고, 조회 실패가 화면에 표시된다. 개념은 먼저 `examples/`에서 실험했다.

| 과제 | 파일                    | 한 것                                            |
|------|-------------------------|--------------------------------------------------|
| 7-1  | examples/tui_hello.rs   | ratatui 기본 루프: draw → poll → 반복            |
| 7-2  | examples/channel.rs     | mpsc 채널, 보내는 쪽이 다 사라지면 채널이 닫힌다 |
| 7-2  | examples/tui_channel.rs | 비동기 작업 → 채널 → `spawn_blocking` 화면       |
| 7-3  | src/quote.rs            | `print()` 대신 `Display` 구현                    |
| 7-3  | src/tui.rs, main.rs     | `--tui`: 표, 색, 키 정렬, 에러 표시              |

```bash
cargo add ratatui
cargo run -- --tui -e all -w 1
```

## 7-1: ratatui 기본 루프

```rust
ratatui::run( | terminal| {
let mut count = 0;
loop {
count += 1;
terminal.draw( | frame| {
let text = Paragraph::new(format ! ("count: {count}"))
.block(Block::bordered().title("ticker-tui"));
frame.render_widget(text, frame.area());
}) ?;

if event::poll(Duration::from_millis(250)) ?
& & let Event::Key(key) = event::read() ?
& & key.code == KeyCode::Char('q')
{
break Ok(());
}
}
})
```

- `ratatui::run`: 터미널을 TUI 모드로 바꾸고, 클로저가 끝나면 **원래대로 되돌린다**. crossterm은 `ratatui::crossterm`으로 다시 내보내 주므로 따로 추가하지 않는다.
- **즉시 모드 (immediate mode)**: 매 회차 화면 전체를 처음부터 다시 그린다. 이전 화면과의 차이는 ratatui가 계산해서 바뀐 칸만 출력한다. React가 매번 컴포넌트를 다시 렌더하고 DOM 차이만 반영하는 것과 같다.
- `event::read()`: 키가 눌릴 때까지 **멈춘다**. 그래서 혼자 쓰면 키를 누르기 전에는 화면이 갱신되지 않는다.
- `event::poll(시간)`: 최대 그 시간만큼 기다리고, 그 사이에 이벤트가 오면 `true`, 안 오면 `false`. `poll`이 `true`일 때만 `read()`하면 **멈추지 않는** 반복문이 된다. 아무 키도 안 누르면 0.25초마다 한 바퀴 돈다.

### `loop`는 값을 돌려줄 수 있다

```rust
break Ok(());   // loop 식의 값이 Ok(()) → 클로저의 반환값
```

- `loop`는 식이라서 `break 값`으로 그 값을 돌려준다. 클로저의 마지막 식이 `loop`이니 그대로 `ratatui::run`의 결과가 된다.
- `?`는 **가장 가까운 함수나 클로저**에서 에러를 return한다. `terminal.draw(...)?`의 `?`는 바깥 `main`이 아니라 `ratatui::run`에 넘긴 클로저를 빠져나간다.

## 7-2: 채널로 작업 간에 데이터 보내기

```rust
let (tx, mut rx) = tokio::sync::mpsc::channel::<u64>(10);   // 크기 10짜리 대기열

let tx2 = tx.clone();                    // 보내는 쪽은 여러 개 가능 (mpsc = multi-producer, single-consumer)
tokio::spawn( async move {
for i in 0..3 { tx.send(i).await.unwrap(); }
});

drop(tx2);                               // 안 쓰는 보내는 쪽은 버린다
while let Some(msg) = rx.recv().await {  // 채널이 닫히면 None → 반복 끝
println!("{msg}");
}
```

- Java의 `BlockingQueue`, Kotlin의 `Channel`과 같다.
- `recv().await`는 값이 없으면 기다린다. **모든 `Sender`가 사라지면** 채널이 닫히고 `None`을 돌려준다.
- **`tx2`를 drop하지 않으면 영원히 끝나지 않는다.** 작업 안의 `tx`는 끝났지만 main의 `tx2`가 살아 있어서, 받는 쪽은 "아직 누가 보낼 수도 있다"고 보고 계속 기다린다.
- 채널이 닫히는 건 `Sender`의 `Drop` 구현이 하는 일이다. 값이 스코프를 벗어날 때 자동으로 정리 코드가 실행되는 방식을 **RAII**라고 한다. Java의 `try-with-resources`를 모든 값에 항상 적용하는 것과 같다.

### Rust에는 "객체"라는 말 대신 "값"이 있다

- Java는 힙에 있는 것을 객체라 부르고, 변수는 항상 참조다. Rust는 struct도 그냥 **값**이고, 기본적으로 **스택**에 놓인다.
- `Sender`, `Receiver`처럼 실제 자원은 다른 곳에 있고 그걸 가리키는 작은 값은 **핸들 (handle)**이라고 부른다.

| struct                       | 크기        | 스택     | 힙     |
|------------------------------|-------------|----------|--------|
| `Quote { String, f64, f64 }` | 40바이트    | 40바이트 | 글자들 |
| `Price { f64, f64 }`         | 16바이트    | 16바이트 | 없음   |
| `Upbit` (필드 없음)          | **0바이트** | 없음     | 없음   |

- 힙을 가리키는 필드가 없으면 `#[derive(Clone, Copy)]`를 붙일 수 있다. 해제할 게 없으니 복사해도 안전하다.
- 필드가 없는 struct는 **ZST (Zero-Sized Type)**다. `Box::new(Upbit)`도 실제로는 할당하지 않는다.

### 비동기 작업 + 화면 (`examples/tui_channel.rs`)

```rust
tokio::spawn( async move {                       // 보내는 작업: 1초마다 숫자
let mut n = 0;
loop {
tokio::time::sleep(Duration::from_secs(1)).await;
n += 1;
if tx.send(n).await.is_err() { break; } // 받는 쪽이 사라지면 그만
}
});

tokio::task::spawn_blocking(move | | {           // 화면: 스레드를 붙잡는 코드
ratatui::run( | terminal | {
let mut latest = 0;
loop {
while let Ok(n) = rx.try_recv() {   // 와 있는 값만 꺼내고, 없으면 바로 넘어감
latest = n;
}
// draw, poll ...
}
})
})
.await?
```

- 화면 반복문의 `poll`은 async가 아니라 **스레드를 붙잡고 기다린다**. tokio 작업 안에서 이러면 그 스레드의 다른 작업이 멈춘다. 그래서 **`spawn_blocking`**으로 블로킹 전용 스레드에서 돌린다.
- **화면 반복문에서는 무엇도 오래 기다리면 안 된다.** `recv`로 값을 기다리면 그동안 그리기도, 키 확인도 못 해서 `q`가 안 먹힌다. 그래서 `try_recv()`를 쓴다.
- `.await?`: 결과가 두 겹이다. 바깥 `JoinError` (작업이 panic/취소됐나)는 `?`가 처리한다. tokio에 `impl From<JoinError> for io::Error`가 있어서 가능하다. 안쪽 `io::Result`는 그대로 `main`의 반환값이 된다.

`q`를 누르면 정리되는 순서:

```
loop break → ratatui::run 끝 (터미널 복구)
→ 클로저 끝 → rx drop (move로 클로저 안에 들어가 있었음)
→ main 반환 → 런타임 종료 → 남은 작업 (sleep 중인 보내는 작업)을 drop → tx drop
```

- 이 예제에서는 `is_err()`에 도달하기 전에 작업이 통째로 버려질 가능성이 크다. 그래도 **프로그램은 살아 있는데 받는 쪽만 사라지는** 구조에서는 이 체크가 없으면 작업이 혼자 영원히 돈다.

## 7-3: ticker-tui에 적용

### `Display`: 출력하지 않고 글자로 만들기

```rust
impl fmt::Display for Quote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:>10} ({}{:.2}%)", self.name, self.price, sign, fluctuation_rate)
    }
}

println!("{quote}");            // {}는 Display, {:?}는 Debug
let s = quote.to_string();      // 만든 적 없는데 된다
```

- Java의 `toString()` 오버라이드와 같은 역할이다. TUI에서는 `println!`을 쓸 수 없으니 문자열이 필요했다.
- `to_string()`은 표준 라이브러리의 **blanket impl** 덕분이다.

```rust
impl<T: Display + ?Sized> ToString for T { ... }
```

- "`Display`를 구현한 **모든** 타입에 `ToString`을 준다." Java는 `Object`에서 상속받지만, Rust는 상속 대신 "이 트레잇이 있으면 저 트레잇도 준다"는 규칙으로 기능을 붙인다.

### 대입하면 이전 값은 drop, 새 값은 move

```rust
while let Ok(quotes) = rx.try_recv() {
latest = quotes;
}
```

- 대입하는 순간 **이전 `latest`의 Vec이 drop**된다 (안의 `Quote`, `name` 문자열까지).
- `quotes`는 해제되는 게 아니라 `latest`로 **move**된다. 힙 데이터는 그대로이고 스택의 24바이트 (포인터, 길이, 용량)만 옮겨진다. 이후 `quotes`를 쓰면 "해제됨"이 아니라 E0382 use of moved value다.
- `for quote in quotes`도 `quotes`를 **소비**한다. 각 `quote`는 매 반복 끝에, Vec은 for문이 끝날 때 drop된다. 계속 쓰려면 `for quote in &quotes`.

### `collect::<Vec<_>>()`: turbofish

```rust
latest.iter().map( | q| q.to_string()).collect::<Vec<_ > > ().join("\n")
```

- `collect`는 **반환 타입이 제네릭**이다. 같은 `String`들을 `Vec`, `HashSet`, `String` (그냥 이어 붙임) 등 무엇으로든 모을 수 있으니, 그릇을 알려 줘야 한다. `_`는 "안의 타입은 추론해"라는 뜻이다.
- 뒤의 `.join`을 보고 거꾸로 추론하지는 않는다. 메서드를 찾으려면 타입이 먼저 정해져 있어야 한다.
- 변수에 `let lines: Vec<String> = ...collect();`로 적어도 된다.
- `::<>`는 **turbofish**라고 부른다. 식 안에서 그냥 `<`를 쓰면 비교 연산자와 헷갈리므로 `::`를 붙인다. `"42".parse::<i32>()`, `Vec::<Quote>::new()`, `channel::<Message>(10)`.
- Java Stream의 `Collectors.toList()` / `toSet()` / `joining()`을 Rust는 **타입**으로 고른다.

### `::`와 `.`

```rust
tui::run(rx, sort)          // 경로: tui 모듈 안의 run
Duration::from_secs(3)      // 타입에 딸린 연관 함수 (self 없음) = Java static
quote.to_string()           // 메서드 (self 있음) = Java 인스턴스 메서드
```

- `::`는 **이름을 찾아가는 경로**, `.`는 **이미 있는 값에 대한 호출**이다. Java는 셋 다 `.`를 쓴다.
- `quote.to_string()`은 `ToString::to_string(&quote)`의 줄임말이다. `.`를 쓰면 컴파일러가 `&`/`&mut`를 자동으로 붙여 준다. `rx.try_recv()`가 `&mut rx`를 안 적어도 되는 이유다 (대신 `rx`는 `mut`여야 한다).

### `--tui`: 주인과 빌리는 쪽을 함께 작업 안으로

처음 작성한 코드는 컴파일되지 않았다.

```rust
let search_symbols = symbols( & cli);     // cli.names를 빌리는 Vec<&str>
tokio::spawn( async move {               // cli를 작업 안으로 move
get_quotes( & cli, & search_symbols)   // E0505: 빌려준 상태에서 move
});                                     // E0597: spawn은 'static이 필요한데 main의 cli를 가리킴
```

빌리는 코드도 작업 **안**으로 옮기면 해결된다. 주인 (`cli`)과 빌리는 쪽 (`search_symbols`)이 같은 Future 안에서 함께 살고 함께 죽기 때문이다.

```rust
if cli.tui {
let secs = cli.watch.unwrap_or(3);
let (tx, rx) = tokio::sync::mpsc::channel::< Message >(10);
let sort = cli.sort.clone();                 // 화면 쪽 몫은 spawn 전에 복제

tokio::spawn(async move {
let search_symbols = symbols( & cli);      // 작업 안에서 빌림
let mut interval = tokio::time::interval(Duration::from_secs(secs));
loop {
interval.tick().await;               // 첫 tick은 바로 끝남
let message = match get_quotes( & cli, & search_symbols).await {
Ok(quotes) => Message::Quotes(quotes),
Err(e) => Message::Error(format ! ("{e:#}")),   // {:#}: anyhow의 context 사슬을 한 줄로
};
if tx.send(message).await.is_err() {
break;
}
}
});

tokio::task::spawn_blocking( move || tui::run(rx, sort)).await ? ?;
return Ok(());
}

let search_symbols = symbols( & cli);   // 여기는 cli를 그대로 쓸 수 있다
match cli.watch { ... }
```

```rust
fn symbols(cli: &Cli) -> Vec<&str> { ... }   // 입력 참조가 하나 → 반환은 cli에서 빌린 것 (lifetime elision)
```

- **`.await??`**: 첫 `?`는 `JoinError`, 둘째 `?`는 `io::Error`.
- **작업 안에서 `?`를 못 쓰는 이유**: `async move { loop { ... } }` 블록의 반환 타입이 `()`라서 에러를 돌려줄 곳이 없다. `expect`도 안 된다. 네트워크가 한 번 끊기면 작업이 panic으로 죽고 화면이 멈춘다.
- **`let-else`**: `let Ok(x) = 식 else { continue; };` 패턴이 맞으면 꺼내고, 안 맞으면 `else`를 실행한다. `else`는 반드시 `continue`/`break`/`return`으로 빠져나가야 한다.

### 흐름 분석과 early return

`if cli.tui` 안에서 `cli`가 move되는데, 아래 `match cli.watch`에서 `cli`를 또 쓸 수 있다.

- 컴파일러는 move를 **코드가 실제로 흘러갈 수 있는 경로**마다 추적한다. `if` 블록은 반드시 `return`으로 끝나므로, `match`까지 오는 경로에서는 `cli`가 move된 적이 없다.
- `return`을 지우면 "if에 들어가서 move된 뒤 내려오는" 경로가 생겨서 에러가 난다.
- `return`이 필요한 이유: 세미콜론 없는 마지막 식은 **자신을 감싼 블록**의 값이다. `if` 안의 `Ok(())`는 `if` 식의 값일 뿐 함수를 빠져나가지 않는다 (게다가 `else` 없는 `if`의 값은 `()`여야 해서 E0308).
- `return` 없이 `if { ...; Ok(()) } else { ... match ... }`로 써서 `if-else` 전체를 함수의 마지막 식으로 만들어도 된다. 지금처럼 특수한 경우를 먼저 처리하고 빠져나가는 스타일을 **가드 절 (guard clause)**이라고 한다.

### 부분 이동 (partial move)

```rust
let sort = cli.sort;           // ❌ sort 필드만 밖으로 move → cli는 구멍 난 상태
tokio::spawn( async move { symbols( & cli)... });   // E0382: use of partially moved value

let sort = cli.sort.clone();   // ✅ 복제본을 화면 쪽이 갖고, 원본은 cli에 그대로
```

- `SortType`은 필드 없는 enum이라 `#[derive(Clone, Copy, ValueEnum)]`으로 `Copy`를 붙여도 된다. 그러면 첫 줄도 복사가 되어 문제없다.

### 공개 범위는 모듈 단위

`tui.rs`에서 `quote.price`를 쓰자 E0616 `field price of struct Quote is private`.

- 같은 `quote.rs` 안의 `Display` 구현에서는 쓸 수 있었다. Rust의 private은 **모듈 (파일)** 단위다. Java는 클래스 단위다.

```rust
pub price: f64,                            // 읽기·쓰기 공개 (선택한 방법)
pub(crate) price: f64,                     // 이 크레이트 안에서만
pub fn price(&self) -> f64 { self.price }  // getter
```

- Java는 습관적으로 private + getter를 쓰지만, Rust는 데이터만 담는 struct면 필드를 그냥 공개하는 경우가 많다. 값을 바꾸려면 어차피 `&mut`가 필요해서 몰래 바뀔 걱정이 적다.

### 표와 색: `match` 가드

```rust
let rows = latest.iter().map( | quote| {
let color = match quote.fluctuation_rate {
r if r > 0.0 => Color::Red,
r if r < 0.0 => Color::Blue,
_ => Color::Reset,
};
Row::new(vec ! [
quote.name.clone(),
format ! ("{:.2}", quote.price),
format ! ("{:+.2}%", quote.fluctuation_rate),   // +는 양수에도 부호 표시
])
.style(Style::new().fg(color))
});

let table = Table::new(rows, [Constraint::Length(12), Constraint::Length(14), Constraint::Length(10)])
.header(Row::new(vec!["종목", "가격", "변동률"]))
.block(block);
```

- `r if 조건 =>`: 값을 `r`로 받고 조건이 참일 때만 이 갈래.
- 마지막 갈래를 `r if r == 0.0`으로 바꾸면 **컴파일되지 않는다**. 컴파일러는 가드를 "실패할 수도 있는 조건"으로만 보고, 빠짐없음 (exhaustiveness)은 **패턴**만 검사한다.
- 실제로도 셋이 전부가 아니다. **`NaN`**은 `> 0.0`, `< 0.0`, `== 0.0`이 모두 `false`다 (6단계에서 `total_cmp`를 쓴 이유와 같다).
- 정수는 패턴만으로 다 덮을 수 있다: `i32::MIN..=-1`, `0`, `1..=i32::MAX`면 `_` 없이 통과한다.

### 키로 정렬: 화면이 상태를 소유한다

```rust
pub fn run(mut rx: mpsc::Receiver<Message>, mut sort: Option<SortType>) -> std::io::Result<()> {
    // ...
    if let Some(sort_type) = &sort {
        sort_type.sort(&mut latest);
    }
    // draw ...
    if event::poll(Duration::from_millis(250))?
        && let Event::Key(key) = event::read()?
    {
        match key.code {
            KeyCode::Char('q') => break Ok(()),
            KeyCode::Char('c') => sort = Some(SortType::Change),
            KeyCode::Char('n') => sort = Some(SortType::Name),
            _ => {}
        }
    }
}
```

- 정렬 상태는 화면 스레드가 소유하고, 조회 작업과 공유하지 않는다. 공유하지 않으니 `Arc`나 잠금이 필요 없다.
- 알려진 한계: 조회 작업이 `-r`로 역순 정렬해서 보내도 화면이 다시 정렬하므로 **`--tui`에서는 `-r`이 덮인다**.

### 데이터를 담는 enum으로 에러 전달

```rust
pub enum Message {
    Quotes(Vec<Quote>),
    Error(String),
}
```

- Java enum은 상수 목록이지만, Rust enum은 **갈래마다 다른 데이터**를 담는다. TypeScript의 `{ type: "quotes", data } | { type: "error", message }` 유니온과 같다. `Option`과 `Result`도 이렇게 만든 enum이다.

처음에는 채널 결과와 메시지 내용을 한 `match`에 섞어서, 화면에 늘 "receiving on an empty channel"이 떴다.

```rust
// ❌ try_recv()의 Err는 "아직 아무것도 안 옴 (Empty)"이지 조회 실패가 아니다
match rx.try_recv() {
Ok(Message::Quotes(q)) => ...,
Ok(Message::Error(e)) =>...,
Err(e) => error = Some(e.to_string()),
}

// ✅ 겉 (채널 결과)은 while let, 속 (메시지 종류)은 match
while let Ok(message) = rx.try_recv() {
match message {
Message::Quotes(quotes) => {
latest = quotes;
error = None;          // 성공하면 이전 에러 지우기
}
Message::Error(e) => error = Some(e),
}
}
```

| `try_recv()` 결과     | 뜻                  |
|-----------------------|---------------------|
| `Ok(Message::Quotes)` | 시세 도착           |
| `Ok(Message::Error)`  | 조회 실패 소식 도착 |
| `Err(Empty)`          | 아직 아무것도 안 옴 |
| `Err(Disconnected)`   | 보내는 쪽이 사라짐  |

```rust
let mut block = Block::bordered().title("ticker-tui");
if let Some(e) = & error {
block = block.title_bottom(e.as_str());   // 아래쪽 테두리에 에러
}
```

- `match`에서 `Message::Error` 갈래를 빼면 **E0004 non-exhaustive patterns**. TypeScript는 `never` 트릭을 따로 써야 잡히고, Java `switch`는 `default`로 조용히 빠진다. Rust는 항상 강제하므로, 나중에 갈래를 추가하면 처리 안 한 `match`를 컴파일러가 전부 찾아 준다.
- 확인: `cargo run -- --tui FOO` (없는 종목 → 아래쪽에 에러 표시).

## 보충: 빌림 검사기의 역사

- 아이디어는 학계에서 왔다. Cyclone ("안전한 C" 연구 언어)의 **region 기반 메모리 관리**가 lifetime의 뿌리이고, move 규칙은 **선형/아핀 타입** 이론에서 왔다.
- 1.0 (2015) 때는 빌림이 `}`까지 유지됐다. "마지막 사용까지"인 **NLL**은 2018년에 들어왔다.
- 안전한데도 거절되는 코드를 줄이려는 차세대 검사기 **Polonius**가 아직 개발 중이다.
- 컴파일러가 똑똑한 건 move가 일어날 수 있는 모든 경로를 기계적으로 따라가기 때문이다. 사람은 에러 메시지를 읽고 고치는 방식으로 일한다.

## 정리: Java/Kotlin/TypeScript와 비교

|                        | Java/Kotlin/TS                    | Rust                                           |
|------------------------|-----------------------------------|------------------------------------------------|
| 문자열 변환            | `toString()` 오버라이드 (상속)    | `Display` 구현 → `ToString`은 blanket impl     |
| 작업 간 데이터         | `BlockingQueue`, Kotlin `Channel` | `tokio::sync::mpsc`, Sender가 다 사라지면 닫힘 |
| 자원 정리              | `try-with-resources`, `close()`   | `Drop` (RAII), 스코프 끝에서 자동              |
| 컬렉션으로 모으기      | `Collectors.toList()` 인자로 선택 | `collect::<Vec<_>>()` 타입으로 선택            |
| 정적/인스턴스 호출     | 둘 다 `.`                         | `::` (경로, 연관 함수) / `.` (메서드)          |
| private 범위           | 클래스                            | 모듈 (파일)                                    |
| 데이터 있는 분기       | sealed class, TS 판별 유니온      | 데이터를 담는 enum                             |
| 분기 누락              | `default`로 빠지거나 `never` 트릭 | 항상 컴파일 에러 (E0004)                       |
| 중간에 함수 빠져나가기 | `return`                          | `return` (마지막 식은 자동 반환)               |
