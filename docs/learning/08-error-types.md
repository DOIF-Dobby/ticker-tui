# 8단계: 에러 타입 직접 만들기 (thiserror)

지금까지 모든 에러는 `anyhow::Error` 하나로 뭉쳐 있었다. 사람이 읽을 메시지는 잘 나오지만 **코드가 에러 종류를 구분할 수 없다**. Java로 치면 모든 예외를 `RuntimeException(message)`로 던지는 셈이다. 그래서 에러도 enum으로 직접 정의했다. 개념은 먼저 `examples/`에서 손으로 만들어 보고, `thiserror`로 줄인 다음, 거래소 코드에 적용했다.

| 과제    | 파일                         | 한 것                                                     |
|---------|------------------------------|-----------------------------------------------------------|
| 8-1     | examples/my_error.rs         | 에러 enum, `Display`, 갈래 이름을 함수로 넘기기           |
| 8-2     | examples/my_error.rs         | `From`과 `?`, `impl Error`                                |
| 8-3     | examples/my_error.rs         | `source()` 에러 사슬, `{:#}`의 정체                       |
| 8-4     | examples/thiserror_error.rs  | `thiserror`로 같은 코드 줄이기                            |
| 8-5~8-8 | src/source.rs, source/       | `FetchError`, `ok_or_else`, 404/400을 `UnknownSymbol`로   |
| 8-9     | src/main.rs                  | `downcast_ref`로 종류 확인, 없는 종목이면 재시도 중단     |

```bash
cargo add thiserror
cargo run --example my_error
cargo run -- --tui FOO
```

## 8-1: 에러 enum 직접 만들기

```rust
#[derive(Debug)]
enum PriceError {
    Empty,                      // 빈 문자열
    Invalid(ParseFloatError),   // 숫자가 아님 (원래 에러를 안에 보관)
}

impl Display for PriceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PriceError::Empty => write!(f, "가격이 비어 있습니다"),
            PriceError::Invalid(_) => write!(f, "가격 형식이 잘못됐습니다"),
        }
    }
}

fn parse_price(s: &str) -> Result<f64, PriceError> {
    if s.is_empty() {
        return Err(PriceError::Empty);
    }
    s.parse().map_err(PriceError::Invalid)
}
```

### enum 갈래는 함수다

- 데이터를 담는 갈래를 정의하면 같은 이름의 함수 `fn Invalid(e: ParseFloatError) -> PriceError`가 생긴다.
- 그래서 `.map_err(|e| PriceError::Invalid(e))` 대신 `.map_err(PriceError::Invalid)`로 쓸 수 있다. 클로저든 함수든 "호출 가능한 것"이면 넘길 수 있다.
- `Some`, `Ok`, `Err`도 같다 (`.map(Some)`). 3·4단계의 `.map(Quote::from)`도 함수 경로를 넘긴 것이다. Java의 메서드 참조 `PriceError::new`와 비슷하다.

### 그 밖에

- `s.parse()`에 turbofish가 없어도 된다. 반환 타입 `Result<f64, _>`와 `Invalid(ParseFloatError)`를 보고 거꾸로 추론한다. **다른 곳에 단서가 있으면** 생략할 수 있다 (7-3의 `collect`와 반대 경우).
- `match self`에서 `Invalid(e)`의 `e`는 `&ParseFloatError`다. `self`가 참조라서 안의 것도 빌려서 꺼낸다.

## 8-2: `From`과 `?`, `impl Error`

```rust
impl From<ParseFloatError> for PriceError {
    fn from(value: ParseFloatError) -> Self {
        PriceError::Invalid(value)
    }
}

impl std::error::Error for PriceError {}

fn parse_price(s: &str) -> Result<f64, PriceError> {
    if s.is_empty() {
        return Err(PriceError::Empty);
    }
    let price = s.parse()?;     // 실패하면 From으로 PriceError로 바꿔서 return
    Ok(price)
}
```

`?`를 풀어 쓰면 이렇다.

```rust
match s.parse::<f64>() {
    Ok(v) => v,
    Err(e) => return Err(From::from(e)),
}
```

`From`이 없으면:

```
error[E0277]: `?` couldn't convert the error to `PriceError`
   the trait `From<ParseFloatError>` is not implemented for `PriceError`
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

- turbofish 없이 `s.parse()?`로 쓰면 엉뚱한 에러가 난다: `E0271 type mismatch resolving <f64 as FromStr>::Err == PriceError`. 타입 정보가 부족하면 컴파일러가 "변환 없이 맞는 경우"부터 추론하다가 엇나간다. **에러 메시지가 이상하면 turbofish로 타입을 박아 보면** 진짜 원인이 드러난다.

### `impl Error`가 비어 있어도 되는 이유

```rust
pub trait Error: Debug + Display {           // 상위 트레잇 (supertrait)
    fn source(&self) -> Option<&(dyn Error + 'static)> { None }   // 기본 구현
    // ...
}
```

- `Error: Debug + Display`: `Error`가 되려면 `Debug`와 `Display`를 **이미** 구현했어야 한다. `#[derive(Debug)]`를 지우면 에러다.
- 메서드에 기본 구현이 있다 (Java 인터페이스의 `default` 메서드).
- 결국 "이 타입은 에러다"라는 **표식**이다. 이게 있어야 `anyhow::Error::from(e)`나 `?`로 anyhow에 담을 수 있다.

## 8-3: `source()`로 에러 사슬 만들기

```rust
impl Error for PriceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            PriceError::Empty => None,
            PriceError::Invalid(e) => Some(e),   // &ParseFloatError → &dyn Error 자동 변환
        }
    }
}

// 사슬 따라가기
let mut current: Option<&dyn Error> = Some(&e);
while let Some(err) = current {
    println!(" - {err}");
    current = err.source();
}
```

- `source()`는 "이 에러를 일으킨 원인"이다. Java의 `getCause()`.
- `dyn Error + 'static`의 `'static`은 "타입 안에 빌린 참조가 없다"는 뜻이다. 참조가 영원히 산다는 뜻이 아니다 (5단계).

### 원인은 `Display`와 `source()` 중 한 곳에서만

처음에는 `Display`에 `{e}`로 원인 메시지를 넣었더니 사슬에 같은 내용이 두 번 나왔다.

```
- 가격 형식이 잘못됐습니다: invalid float literal   ← 자기 Display에 원인을 넣음
- invalid float literal                           ← source()로도 꺼냄
```

- 관례: **원인을 `source()`로 내보낸다면 자기 `Display`에는 원인 메시지를 넣지 않는다.** 각 에러는 자기 층의 이야기만 한다.
- Java로 치면 `new PriceException("가격 형식이 잘못됐습니다", cause)`처럼 메시지와 cause를 따로 두고, 메시지에 `cause.getMessage()`를 다시 붙이지 않는 것이다.
- 에러 메시지는 사슬로 이어 붙여지므로 **끝에 마침표를 찍지 않는다** (`...습니다.: invalid ...`가 된다). 영어면 소문자로 시작한다.

### `{:#}`는 사슬을 보여 달라는 명령이 아니다

`{e:#}`로 바꿔도 `PriceError`는 사슬을 보여 주지 않았다.

- `#`는 **대체 형식 (alternate)** 깃발이다. `fmt` 안에서 `f.alternate()`로 확인할 수 있고, 무엇을 할지는 각 타입이 정한다. 직접 만든 `fmt`는 깃발을 확인하지 않으니 똑같이 나온다.
- main.rs에서 `{e:#}`로 사슬이 나왔던 건 `e`가 `anyhow::Error`였기 때문이다. **anyhow의 `Display`가** 깃발을 보고 `source()`를 따라간다. `{:#?}`가 `Debug`를 줄바꿈해 주는 것도 같은 깃발을 `derive(Debug)`가 그렇게 해석해서다.

```rust
Err(e) => println!("{:#}", anyhow::Error::from(e)),
// 가격 형식이 잘못됐습니다: invalid float literal
```

- 역할 분담: **에러 타입**은 자기 메시지 + `source()`로 원인 연결, **최종 출력하는 곳**은 anyhow로 받아서 `{:#}`로 사슬 전체를 보여 준다.

### Java로 옮기면

Rust enum은 갈래마다 다른 데이터를 담으므로 Java `enum`으로는 표현할 수 없다 (상수는 싱글턴). sealed + 상속이 가장 가깝다.

```java
public abstract sealed class PriceException extends Exception permits EmptyPrice, InvalidPrice {
    PriceException(String message, Throwable cause) { super(message, cause); }
}
final class EmptyPrice extends PriceException {
    EmptyPrice() { super("가격이 비어 있습니다", null); }
}
final class InvalidPrice extends PriceException {
    InvalidPrice(NumberFormatException cause) { super("가격 형식이 잘못됐습니다", cause); }
}
```

| Rust                         | Java                              | 차이                                      |
|------------------------------|-----------------------------------|-------------------------------------------|
| `impl Display`               | `toString()` 오버라이드           | Java는 상속받은 메서드를 덮어씀           |
| `#[derive(Debug)]`           | record, Lombok의 자동 `toString`  |                                           |
| `impl Error`                 | `extends Exception`               | Java는 상속, Rust는 표식 트레잇           |
| `source()`                   | `getCause()`                      |                                           |
| `impl From<ParseFloatError>` | 원인을 받는 생성자                | Java에는 `?`처럼 자동으로 불러 주는 게 없음 |

- `From<A>`와 `From<B>`를 한 타입에 둘 다 구현할 수 있다. Java에서 `implements From<A>, From<B>`는 **타입 소거 (type erasure)** 때문에 컴파일 에러다. Rust는 둘을 완전히 다른 트레잇으로 본다.
- Java는 `implements`를 선언에 전부 써야 하지만, Rust의 `impl` 블록은 따로따로, 나중에, 다른 파일에도 붙일 수 있다.

## 8-4: `thiserror`로 줄이기

손으로 쓴 `Display`, `From`, `Error`, `source()` 약 30줄이 이렇게 된다.

```rust
#[derive(Debug, thiserror::Error)]
enum PriceError {
    #[error("가격이 비어 있습니다")]
    Empty,

    #[error("가격 형식이 잘못됐습니다")]
    Invalid(#[from] ParseFloatError),
}
```

- `#[derive(thiserror::Error)]`: `impl Error`를 만든다.
- `#[error("...")]`: 그 갈래의 `Display`. `{0}`으로 첫 번째 필드를 넣을 수 있다 (원인 에러가 아니라 자기 정보일 때).
- `#[from]`: `From` 구현을 만들고, `source()`가 그 필드를 돌려주게 한다.
- `std::error::Error`를 `use`했다면 이름이 겹치니 `thiserror::Error`는 경로째로 쓴다.

### derive 매크로: 컴파일할 때 코드를 써 주고 사라진다

```
컴파일 중 #[derive(thiserror::Error)] 발견
→ thiserror 매크로가 enum 구조와 #[error], #[from]을 읽음
→ impl Display / From / Error 코드를 생성해서 끼워 넣음
→ 손으로 쓴 것과 사실상 같은 코드로 컴파일
```

- 실행 파일에는 생성된 `impl`만 들어간다. 손으로 쓴 것과 **성능 차이가 없다**.
- Java의 **Lombok** (컴파일할 때 메서드 생성)과 같은 방식이다. Spring `@Transactional`처럼 실행 중에 프록시를 만드는 방식과는 다르다.
- `println!`처럼 `!`가 붙는 건 **선언적 매크로** (`macro_rules!`), `#[derive(...)]`는 **절차적 매크로**다. 절차적 매크로는 코드 조각을 받아 코드를 출력하는 작은 Rust 프로그램이 컴파일러 안에서 도는 것이다.

### 라이브러리는 thiserror, 애플리케이션은 anyhow

- thiserror로 만든 에러는 겉에서 보면 **평범한 enum**이다. 쓰는 사람이 thiserror를 몰라도 되고, `match`로 종류를 나눌 수 있다.
- anyhow는 종류를 지우고 메시지와 사슬만 남긴다. 최종적으로 사람에게 보여 주는 애플리케이션 쪽에 맞다.

## 8-5~8-8: ticker-tui에 적용

```rust
// src/source.rs
pub trait QuoteSource {
    async fn fetch_quotes(&self, symbols: &[&str]) -> Result<Vec<Quote>, FetchError>;
}

#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error("가격 파싱 실패")]
    Parse(#[from] std::num::ParseFloatError),

    #[error("지원하지 않는 심볼: {0}")]
    UnsupportedSymbol(String),

    #[error("거래소 요청 실패")]
    Http(#[from] reqwest::Error),

    #[error("없는 종목: {0}")]
    UnknownSymbol(String),
}
```

### 8-5: 바이낸스 변환부터 (`ok_or_else`)

한 번에 다 바꾸면 에러가 쏟아지니, `fetch_quotes`와 떨어져 있는 `TryFrom`부터 바꿨다. `fetch_quotes`가 아직 `anyhow::Result`여도 `FetchError`가 `Error`를 구현했으니 `?`와 `.context()`가 받아 준다.

```rust
impl TryFrom<TickerResponse> for Quote {
    type Error = FetchError;

    fn try_from(value: TickerResponse) -> Result<Self, Self::Error> {
        let symbol = value
            .symbol
            .strip_suffix("USDT")
            .ok_or_else(|| FetchError::UnsupportedSymbol(value.symbol.clone()))?;

        let quote = Quote::new(
            format!("{}/USDT", symbol),
            value.last_price.parse()?,              // ParseFloatError → FetchError::Parse
            value.price_change_percent.parse()?,
        );
        Ok(quote)
    }
}
```

- `ok_or_else`: `Option`을 `Result`로 바꾼다. `.context()`는 anyhow 전용이라 대신 쓴다.
- **`ok_or(값)`은 성공할 때도 값을 만든다.** Rust는 함수를 부르기 전에 인자를 먼저 계산하므로, 매번 `clone()`이 돌고 버려진다. `ok_or_else(|| 값)`은 클로저라서 실패할 때만 실행된다.

| 즉시 계산                  | 미뤄서 계산                       |
|----------------------------|-----------------------------------|
| `ok_or(값)`                | `ok_or_else(\|\| 값)`             |
| `unwrap_or(값)`            | `unwrap_or_else(\|\| 값)`         |
| Java `Optional.orElse(x)`  | Java `Optional.orElseGet(() -> x)` |

- 상수처럼 싼 값이면 `ok_or`, 할당이나 함수 호출이 들어가면 `_else`.
- 잃은 것: 예전에는 `.context("가격 파싱 실패")` / `"변화율 파싱 실패"`로 어느 필드가 틀렸는지 알았지만, 지금은 둘 다 `Parse`다. 필요하면 `Parse { field: &'static str, source: ParseFloatError }`처럼 갈래에 정보를 더 담는다.

### 8-6: `fetch_quotes`의 `.context()`를 `?`로

```rust
let response = reqwest::get(url)
    .await?                 // reqwest::Error → FetchError::Http
    .error_for_status()?
    .json::<Vec<TickerResponse>>()
    .await?;
```

```
Caused by:
    0: 거래소 요청 실패
    1: HTTP status client error (404 Not Found) for url (https://api.upbit.com/v1/ticker?markets=KRW-FOO)
```

- `.context("응답 status 오류")`를 지워도 정보는 남는다. `#[from]`이 원인을 `source()`로 연결하고, `reqwest::Error` 자체가 "404, 어느 URL"을 담고 있다. 예전 context는 이미 있는 정보를 한 번 더 적은 것이었다.
- `main`이 `Err`를 반환하면 anyhow가 `Caused by:` 목록으로 사슬을 보여 준다.

### `?`는 갈래를 타입으로 고른다

FOO를 넣으면 왜 `Http`가 되나? 실행 중에 "404니까 Http"라고 판단하는 게 아니다.

```rust
impl From<ParseFloatError> for FetchError { ... Parse(e) }   // 타입이 안 맞음
impl From<reqwest::Error>  for FetchError { ... Http(e) }    // ← error_for_status()의 에러 타입
```

- `?`의 `From::from(e)`은 `e`의 **타입**을 보고 컴파일할 때 구현이 정해진다. `reqwest::Error`라면 연결 실패든, 404든, JSON 실패든 전부 `Http`다. Java의 **오버로딩 선택**과 같다.
- 그래서 같은 원인 타입에 `#[from]`을 두 갈래에 붙일 수 없다 (E0119 conflicting implementations).
- **같은 타입인데 내용으로 나눠야 하면** `?`가 대신 해 줄 수 없다. 직접 값을 확인해서 에러를 만든다.

### 8-7, 8-8: 없는 종목을 `UnknownSymbol`로

```rust
let response = reqwest::get(url).await?;

if response.status() == reqwest::StatusCode::NOT_FOUND {   // 바이낸스는 BAD_REQUEST (400)
    return Err(FetchError::UnknownSymbol(markets));
}

let tickers = response
    .error_for_status()?
    .json::<Vec<TickerResponse>>()
    .await?;
```

```
Caused by:
    없는 종목: KRW-FOO
```

- 이제 사람만이 아니라 **코드도** "없는 종목"이라는 걸 안다.
- `return` 다음에 `markets`를 다시 써도 컴파일된다. move가 일어나는 경로는 함수를 빠져나가기 때문이다 (7-3의 흐름 분석).
- 바이낸스의 400은 원래 "요청이 잘못됐다"는 넓은 뜻이라, 엄밀히는 응답 본문의 에러 코드 (`-1121 Invalid symbol`)까지 봐야 한다. 학습용으로 400이면 없는 종목으로 봤다.
- 바이낸스 메시지는 `normalize_symbols`가 URL용 따옴표를 붙여서 `없는 종목: "FOOUSDT"`로 나온다.

## 8-9: 종류에 따라 다르게 처리하기 (`downcast_ref`)

없는 종목은 3초 뒤에 다시 물어도 없다. 그래서 TUI 조회 작업이 `UnknownSymbol`이면 에러를 보낸 뒤 멈추게 했다.

```rust
match get_quotes(&cli, &search_symbols).await {
    Ok(quotes) => {
        if tx.send(Message::Quotes(quotes)).await.is_err() {
            break;
        }
    }
    Err(e) => {
        let unknown = matches!(
            e.downcast_ref::<FetchError>(),
            Some(FetchError::UnknownSymbol(_))
        );

        // ① 어떤 에러든 일단 화면에 보낸다
        if tx.send(Message::Error(format!("{e:#}"))).await.is_err() {
            break;
        }
        // ② 없는 종목이면 작업 종료
        if unknown {
            break;
        }
    }
}
```

- `get_quotes`는 `anyhow::Result`라 `FetchError`가 anyhow 상자에 담겨 있다. anyhow는 4단계의 `Box<dyn Error>`처럼 **타입을 지운 상자**라 컴파일러는 안에 뭐가 들었는지 모른다.
- **`downcast_ref::<T>()`**: 실행 중에 "안에 든 게 `T`면 참조를 달라"고 묻는다. `Option<&T>`. Java의 `instanceof` + 캐스팅이다. anyhow는 담을 때 원래 타입 정보 (TypeId)를 같이 적어 두고, `.context()`로 감싼 뒤에도 안쪽 타입으로 downcast할 수 있다.
- **`matches!(값, 패턴)`**: 패턴과 맞으면 `true`. `match`를 `bool` 하나로 줄인 것이다. `Option` 안의 enum 갈래까지 한 번에 확인한다.
- 처음에는 `if !unknown { 보내기 }`로 써서, 없는 종목일 때 **아무것도 안 보내고 계속 재시도**하는 반대 동작이 됐다. 에러는 두 경우 모두 보내고, 차이는 보낸 **다음에** 계속하느냐 멈추느냐다.

| | 언제 결정 | 예시 |
|---|---|---|
| `From` + `?` | 컴파일할 때 (타입을 보고) | `reqwest::Error` → `Http` |
| `if response.status()` | 실행 중 (값을 보고) | 404 → `UnknownSymbol` |
| `downcast_ref` | 실행 중 (상자 안을 열어 보고) | `anyhow::Error` 안이 `FetchError`인가? |

### 조회 작업이 끝나도 화면은 남는다

```
조회 작업: Error send → break → 작업 끝 → tx drop
채널:     남은 Error 메시지는 끝까지 배달 → 그 뒤로 Disconnected
화면:     try_recv() → Ok(Error) → 표시
          try_recv() → Err(Disconnected) → while let 종료 → 계속 그리기
```

- 화면의 `while let Ok(...)`는 `Empty`와 `Disconnected`를 똑같이 "받을 게 없다"로 넘긴다. 그래서 `q`를 눌러야 끝난다.
- **보낸 다음에 `break`** 하는 순서가 중요하다. 채널은 닫히기 전에 들어간 메시지를 버리지 않는다.
- 작업이 끝나면 화면도 끄고 싶다면 `Err(TryRecvError::Disconnected)`를 따로 잡아서 `break`한다.

## 정리: Java/Kotlin/TypeScript와 비교

|                      | Java/Kotlin/TS                              | Rust                                           |
|----------------------|---------------------------------------------|------------------------------------------------|
| 에러 종류 정의       | 예외 클래스 상속, sealed class              | 데이터를 담는 enum                             |
| 에러 메시지          | `getMessage()` / `toString()`               | `Display`                                      |
| 원인 연결            | `getCause()`                                | `source()`                                     |
| 에러 변환            | catch해서 감싸 다시 throw                   | `From` 구현 + `?` (타입으로 자동 선택)         |
| 보일러플레이트 줄이기 | Lombok (컴파일 시 생성)                    | `thiserror` derive 매크로 (컴파일 시 생성)     |
| 뭉뚱그린 에러        | `Exception`, `RuntimeException`             | `anyhow::Error`                                |
| 종류 확인            | `catch (UnknownSymbolException e)`, `instanceof` | `match` (enum), `downcast_ref` (anyhow 상자) |
| 지연 기본값          | `orElseGet`                                 | `ok_or_else`, `unwrap_or_else`                 |
