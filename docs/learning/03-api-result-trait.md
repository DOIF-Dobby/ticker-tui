# 3단계: 업비트 API 연동

## 크레이트

| 역할          | 크레이트                           | Java/Spring 대응                      |
|---------------|------------------------------------|---------------------------------------|
| HTTP 요청     | reqwest (`blocking`, `json` 기능)  | RestTemplate / WebClient              |
| JSON ↔ struct | serde + serde_json (`derive` 기능) | Jackson                               |
| 에러 묶기     | anyhow                             | `throws Exception` + 원인 예외 감싸기 |

- 크레이트는 기본으로 필요한 기능만 켜 두고, 나머지는 **feature**로 선택한다.
- crates.io 다운로드 수에는 다른 크레이트에 딸려 오는 다운로드도 포함된다. `http` 크레이트가 1위인 것은 HTTP 공통 타입만 담고 있어서 여러 크레이트에 함께 받아지기 때문이다.

## Result와 `?`

```rust
enum Result<T, E> { Ok(T), Err(E) }
```

| Java                 | Rust                                           |
|----------------------|------------------------------------------------|
| `throws IOException` | 반환 타입 `Result<T, E>`                       |
| `try { } catch { }`  | `match result { Ok(v) => ..., Err(e) => ... }` |
| 위로 던지기          | **`?`**                                        |

```rust
fn fetch() -> anyhow::Result<Vec<Quote>> {
    let response = reqwest::blocking::get(url)
        .context("요청 실패")?               // 실패하면 여기서 바로 Err 반환
        .error_for_status()                  // 4xx, 5xx를 Err로 바꿈
        .context("응답 status 오류")?
        .json::<Vec<TickerResponse>>()
        .context("Json 파싱 실패")?;
    ...
        Ok(quotes)                               // 성공 값은 Ok로 감싸서 반환
}
```

- **첫 번째로 실패한 `?`에서 함수가 끝난다.**
- `main`도 `anyhow::Result<()>`를 반환할 수 있다. 에러가 나면 `Caused by:` 체인을 출력하고 종료 코드 1로 끝난다.
- `?`는 에러를 반환하기 전에 **`From::from()`으로 에러 타입을 자동 변환**한다. 그래서 `reqwest::Error`를 `anyhow::Error`로 넘길 수 있다.

## `?`와 `.context()`의 순서 (자주 헷갈림)

```rust
fetch_quotes()                  // 📦 Result
.context("설명")            // 📦 여전히 Result
?                           // 🎁 꺼냄 → Vec<Quote>
```

- `?`를 지나면 `Result`가 벗겨져서 `.context()`를 쓸 수 없다 (`no method named 'context' found for struct 'Vec<Quote>'`).
- Java의 `Optional`에서 `orElseThrow()` 후에는 `map`을 쓸 수 없는 것과 같다.
- **`?`는 항상 맨 끝**, `?` 앞에는 `Result`를 다듬는 메서드, `?` 뒤에는 꺼낸 값의 메서드.

## 에러 처리 관례

| 상황                        | 권장                                  |
|-----------------------------|---------------------------------------|
| 테스트, 예제                | `unwrap()` 괜찮음                     |
| 절대 실패하지 않는다고 확신 | `expect("왜 실패하지 않는지")`        |
| 실패할 수 있음              | `?`, `match`, `unwrap_or` 등으로 처리 |

- `unwrap_or_else(|_| Vec::new())`처럼 에러를 버리면 Java의 빈 `catch` 블록과 같다. 의미 있는 대안이 있을 때만 쓴다.
- 애플리케이션은 anyhow, 라이브러리는 직접 정의한 에러 타입 (thiserror)이 관례다.
- `anyhow::Result<T>`는 `Result<T, anyhow::Error>`의 **타입 별칭**이다. Result 자체는 표준 그대로다.

## 트레잇 = 인터페이스

```rust
trait Printable { fn print(&self); }
impl Printable for Quote { fn print(&self) { ... } }
```

- **남이 만든 타입에도 구현할 수 있다.** 그래서 Kotlin의 확장 함수 같은 효과가 난다 (anyhow가 표준 `Result`에 `.context()`를 붙인 방식).
- **트레잇 메서드는 그 트레잇을 `use`해야 보인다.** `use clap::Parser;`가 없으면 `Cli::parse()`를 쓸 수 없다.
- 이미 쓰고 있던 것들도 트레잇이었다: `Debug`, `Deserialize`, `Parser`, `Iterator`, `Ord` 등.

## From과 into

```rust
impl From<TickerResponse> for Quote {
    fn from(value: TickerResponse) -> Self { ... }
}

let quote = Quote::from(response);
let quote: Quote = response.into();     // From을 구현하면 into()는 자동으로 생김
```

- DTO → 도메인 변환에 쓴다. 변환 코드는 **어댑터 쪽**(`upbit.rs`)에 두어서, 도메인 (`quote.rs`)이 외부 API를 모르게 했다.

## String과 &str

|               | `String`                 | `&str`                                  |
|---------------|--------------------------|-----------------------------------------|
| 의미          | 소유한 문자열            | 빌려서 보는 문자열                      |
| 만들어지는 곳 | `to_string()`, `format!` | 리터럴 `"BTC"`, `&s`, `split_once` 결과 |
| 관계          | `Vec<T>`와 같음          | `&[T]`와 같음                           |

```rust
let s: & str = & my_string;                                  // 자동 변환
let refs: Vec< & str> = names.iter().map( | s| s.as_str()).collect();  // 목록은 직접 변환
```

- 매개변수는 `&String` 대신 `&str`을 쓴다.
- 배열 `[T; N]`은 **크기가 타입에 포함**된다. 그래서 이터레이터로 배열을 `collect()`할 수 없다.
- `if`/`match`의 **모든 갈래는 타입이 같아야** 한다. 첫 갈래가 `Vec<&str>`이면 `else`의 `collect()`도 `Vec<&str>`로 추론된다.

## 상수

```rust
const DEFAULT_SYMBOLS: [&str; 3] = ["BTC", "ETH", "XRP"];   // 이름은 SCREAMING_SNAKE_CASE, 타입 필수
```
