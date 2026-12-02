# 10단계: 라이브러리 분리와 workspace

실행 파일 크레이트 하나였던 ticker-tui를 **시세 라이브러리**와 **CLI/TUI 앱**으로 나눴다. 처음에는 한 패키지 안에서 `lib.rs`로 나누고, 공개 API를 다듬은 뒤, 마지막에 workspace로 패키지까지 둘로 나눴다.

| 과제 | 파일                           | 한 것                                                     |
|------|--------------------------------|-----------------------------------------------------------|
| 10-1 | src/lib.rs                     | 라이브러리 크레이트 만들기, `crate::`와 `ticker_tui::`    |
| 10-2 | src/source.rs                  | 공개 트레잇의 `async fn` 경고, `impl Future + Send`       |
| 10-3 | src/lib.rs                     | private `mod` + `pub use` 재수출                          |
| 10-4 | tests/public_api.rs            | 통합 테스트: 외부 사용자 입장에서 spawn                   |
| 10-5 | src/lib.rs, quote.rs           | 문서 주석 `///`, `//!`, doc test                          |
| 10-6 | Cargo.toml, crates/            | workspace: `ticker-core` + `ticker-tui`                   |

| 성격                   | 모듈                                     | 재사용                                  |
|------------------------|------------------------------------------|-----------------------------------------|
| 시세를 가져오는 기능   | `quote`, `source` (업비트, 바이낸스, FetchError) | 웹 서버, 봇 등에서도 쓸 수 있음  |
| 이 CLI 앱만의 것       | `cli` (clap), `tui` (ratatui), `main`    | 앱 전용                                 |

## 10-1: `lib.rs`로 라이브러리 크레이트 만들기

- Cargo 규칙: `src/lib.rs`가 있으면 **라이브러리 크레이트**, `src/main.rs`가 있으면 **실행 파일 크레이트**. 둘 다 있으면 **한 패키지에 크레이트가 두 개**다.
- 라이브러리 이름은 패키지 이름에서 `-`를 `_`로 바꾼 것이다 (`ticker-tui` → `ticker_tui`). 식별자에 `-`를 쓸 수 없어서다.
- 실행 파일 입장에서 라이브러리는 **외부 크레이트**다. `clap`, `tokio`처럼 `use ticker_tui::...`로 쓴다.

```rust
// src/lib.rs
pub mod quote;
pub mod source;

// src/main.rs: mod quote; mod source; 는 지우고 mod cli; mod tui; 만 남긴다
use ticker_tui::quote::Quote;
```

```
패키지 ticker-tui
├── 라이브러리 크레이트   뿌리: src/lib.rs   (Cargo가 따로 컴파일)
│   ├── quote
│   └── source
└── 실행 파일 크레이트    뿌리: src/main.rs  (ticker_tui를 외부 크레이트처럼 사용)
    ├── cli
    └── tui
```

### `crate::`는 "이 파일이 속한 크레이트의 뿌리"

- `src/source/upbit.rs`의 `use crate::quote::Quote;`는 **바꾸지 않는다.** `upbit.rs`는 라이브러리 크레이트에 속하고, `quote`도 같은 크레이트에 있다.
- `main.rs`, `cli.rs`, `tui.rs`는 실행 파일 크레이트에 속하므로 `crate::quote`가 아니라 `ticker_tui::quote`로 바꿔야 한다.
- `crate::`는 뿌리부터의 **절대 경로**, `super::`는 한 칸 위 (부모)다.

### `mod lib;`를 쓰면 안 된다

`main.rs`에 `mod lib;`를 넣었더니 이상한 에러가 났다.

```
error[E0583]: file not found for module `quote`
 --> src/lib.rs:1:1
  = help: to create the module `quote`, create file "src/lib/quote.rs"
warning: found module declaration for lib.rs
  = note: lib.rs is the root of this crate's library target
  = help: to refer to it from other targets, use the library's name as the path
```

- `mod lib;`은 `lib.rs`를 실행 파일 크레이트의 **자식 모듈** `crate::lib`로 가져온다. 자식 모듈 안의 `pub mod quote;`는 `src/lib/quote.rs`를 찾으니 실패한다.
- `lib.rs`는 Cargo가 뿌리로 따로 컴파일한다. `mod clap;`을 안 쓰는 것처럼 `mod lib;`도 쓰지 않는다.
- 같은 파일을 두 크레이트에 `mod`로 넣으면 이름만 같은 **서로 다른 타입**이 두 개 생겨 `expected Quote, found Quote` 같은 에러가 난다.

### 에디터에서 `ticker_tui`가 빨갛게 보일 때

- 빌드는 성공하는데 에디터만 빨간 건 **rust-analyzer**가 프로젝트를 열 때 읽은 크레이트 목록 (lib이 없던 때)을 기억하고 있어서다.
- rust-analyzer를 재시작하면 된다 (VS Code: `rust-analyzer: Restart server`, RustRover: Refresh Cargo Project).

## 10-2: 공개 트레잇의 `async fn`과 `Send`

라이브러리가 되자 코드를 바꾸지 않았는데 경고가 생겼다.

```
warning: use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified
 --> src/source.rs:7:5
help: ... desugar to a normal `fn` that returns `impl Future` and add any desired bounds such as `Send`,
      but these cannot be relaxed without a breaking API change
```

### `Send` 다시 보기

- **`Send`**: 다른 스레드로 넘겨도 안전한 타입이라는 표시. 직접 구현하지 않고 컴파일러가 자동으로 판정한다. `String`, `Vec`, `Quote`, `Arc`는 `Send`, `Rc`는 아니다 (6-5).
- **`tokio::spawn`은 `Send`를 요구한다.** tokio는 작업을 여러 스레드에서 돌리고, 작업이 `.await`에서 멈췄다가 **다른 스레드에서** 이어질 수 있다.
- Future는 `.await` 너머까지 들고 있는 값을 안에 저장한다 (6단계 상태 enum). 그 안에 `Rc`가 있으면 Future 전체가 `Send`가 아니다.

### 무엇이 문제인가

`source.fetch_quotes(...).await`를 spawn 안에서 부를 때, 컴파일러는 "이 Future가 `Send`인가"를 확인해야 한다.

| `source`의 타입             | 컴파일러의 판단                                                       |
|-----------------------------|-----------------------------------------------------------------------|
| `Upbit` 같은 구체 타입      | 코드를 직접 들여다보고 `Send`인지 판단한다. `main.rs`는 그래서 괜찮았다 |
| 제네릭 `S: QuoteSource`     | 어떤 구현일지 모르니 **트레잇의 약속**에만 의존한다. 약속이 없으면 거절 |

- 트레잇에 그냥 `async fn`이라고 쓰면 반환 Future가 `Send`라는 **약속이 없다**. 라이브러리 사용자가 제네릭으로 spawn하려 하면 막힌다.
- 나중에 `Send`를 추가하거나 빼면 구현한 사람들의 코드가 깨질 수 있다. 공개 API는 처음에 정해야 하므로 **라이브러리일 때만** 경고한다.

### 해결: 풀어 쓰고 `+ Send`

```rust
pub trait QuoteSource {
    fn fetch_quotes(
        &self,
        symbols: &[&str],
    ) -> impl Future<Output = Result<Vec<Quote>, FetchError>> + Send;
}
```

- `async fn f() -> T`는 `fn f() -> impl Future<Output = T>`의 줄임말이다. 풀어 써야 `+ Send`를 붙일 수 있다.
- `Future`는 edition 2024 prelude에 있어서 `use` 없이 쓴다.
- **트레잇은 긴 형태로 약속**하고, **구현은 `async fn`으로 편하게** 쓴다. 컴파일러가 구현마다 약속을 지켰는지 검사한다. 구현 안에서 `Rc`를 `.await` 너머까지 들고 있으면 그 구현에서 `future cannot be sent between threads safely` 에러가 난다. 문제가 사용자가 아니라 **라이브러리 쪽에서, 구현하는 순간** 잡힌다.
- Java로 치면 인터페이스에 `throws IOException`을 적어 두면 쓰는 쪽이 구현을 몰라도 믿을 수 있는 것과 비슷하다. Rust는 문서가 아니라 컴파일러가 강제한다.

### `async`와 `impl Future`를 섞으면

| 선언                              | 본문이 돌려주는 것 | 결과                                      |
|-----------------------------------|--------------------|-------------------------------------------|
| `async fn ... -> impl Future<..>` |                    | Future가 두 겹: `Result ... is not a future` |
| `fn ... -> impl Future<..>`       | `Ok(...)`          | Future가 0겹: `Result<_, _> is not a future` |
| `async fn ... -> Result<..>`      | `Ok(...)`          | ✅ `async`가 Future로 감싸 준다           |
| `fn ... -> impl Future<..>`       | `async { Ok(...) }` | ✅ 블록이 곧 Future                      |

- 트레잇에 `async`를 남긴 실수와, 구현을 트레잇 모양 그대로 `fn -> impl Future`로 쓰고 본문은 `Result`를 돌려준 실수를 둘 다 했다. 둘은 같은 에러 메시지의 반대 방향이다.

## 10-3: 공개 API 다듬기 (`pub use`)

```rust
// src/lib.rs
mod quote;      // 모듈은 숨기고
mod source;

pub use quote::Quote;                       // 필요한 것만 뿌리로 끌어올려 공개
pub use source::binance::Binance;
pub use source::upbit::Upbit;
pub use source::{FetchError, QuoteSource};

// 실행 파일 쪽
use ticker_tui::{Binance, FetchError, Quote, QuoteSource, Upbit};
```

- **재수출 (re-export)**: 사용자는 내부 폴더 구조를 몰라도 되고, 라이브러리는 내부 구조를 바꿔도 사용자 코드가 깨지지 않는다. 구현 패키지를 숨기고 파사드만 공개하는 것과 비슷하다.
- 처음에는 `pub mod`를 남긴 채 `pub use`만 추가했다. 그러면 `ticker_tui::Quote`와 `ticker_tui::quote::Quote` **두 길이 다 열려** 있어서 숨기는 효과가 없다.
- `mod`로 바꾸면 실행 파일 쪽의 긴 경로가 `E0603 module quote is private`로 막힌다. 라이브러리 **안**의 `crate::quote::Quote`는 그대로 된다. private이 막는 건 크레이트 바깥뿐이다.
- `upbit.rs`의 `pub struct Upbit`는 여전히 `pub`이지만, 감싼 `source`가 private이라 그 길로는 못 간다. Rust의 `pub`은 "공개할 **수 있다**"이고, 실제로 보이는지는 **경로 전체가 열려 있는지**로 정해진다. 크레이트 안에서만 쓰라고 표시하려면 `pub(crate)`.

### `cargo doc`으로 공개 API 보기

```bash
cargo doc --no-deps --open
```

- `pub`이고 바깥에서 닿을 수 있는 것만 문서에 나온다. 공개 API를 점검하기 좋다.
- macOS에서 `file://`로 열 때 `ERR_ACCESS_DENIED`가 나면 로컬 서버로 연다.

```bash
python3 -m http.server 8000 -d target/doc
# http://localhost:8000/ticker_tui/
```

## 10-4: 통합 테스트 (`tests/`)

- **단위 테스트**: 같은 파일의 `mod tests`. private까지 접근.
- **통합 테스트**: `tests/` 폴더의 각 파일이 **별도 크레이트**로 컴파일된다. 외부 사용자처럼 공개 API만 쓴다. `#[cfg(test)]`나 `mod tests`가 필요 없다.

```rust
// tests/public_api.rs
use std::sync::Arc;
use ticker_core::{FetchError, Quote, QuoteSource};

struct FakeSource;

impl QuoteSource for FakeSource {
    async fn fetch_quotes(&self, symbols: &[&str]) -> Result<Vec<Quote>, FetchError> {
        let result = symbols
            .iter()
            .map(|symbol| Quote::new(symbol.to_string(), 0.0, 0.0))
            .collect();
        Ok(result)
    }
}

// 라이브러리 사용자가 짤 법한 코드: 아무 거래소나 받아서 백그라운드로 조회
async fn fetch_in_background<S>(source: Arc<S>) -> Result<Vec<Quote>, FetchError>
where
    S: QuoteSource + Send + Sync + 'static,
{
    tokio::spawn(async move { source.fetch_quotes(&["BTC", "ETH"]).await })
        .await
        .unwrap()
}

#[tokio::test]
async fn external_source_can_be_spawned() {
    let quotes = fetch_in_background(Arc::new(FakeSource)).await.unwrap();
    let names: Vec<&str> = quotes.iter().map(|q| q.name.as_str()).collect();
    assert_eq!(names, vec!["BTC", "ETH"]);
}
```

- 이 테스트가 확인하는 건 **"외부 사용자가 아무 거래소 `S`를 받아 spawn할 수 있는가"**다. `assert_eq!`보다 **컴파일이 된다는 사실**이 핵심이다.
- 트레잇을 `async fn`으로 되돌리면 **사용자 코드 (`tests/public_api.rs`)에서** 에러가 난다.

```
error: future cannot be sent between threads safely
  --> tests/public_api.rs:21:5
note: `<S as QuoteSource>::fetch_quotes` is an `async fn` in trait, which does not
      automatically imply that its future is `Send`
```

- `.collect()`에 turbofish가 없어도 된다. `Ok(result)`가 반환 타입과 맞아야 하니 거꾸로 추론된다.

## 10-5: 문서 주석과 doc test

```rust
//! 업비트, 바이낸스 시세를 조회하는 라이브러리.     ← lib.rs 맨 위: 감싸는 것 (크레이트) 전체의 설명

/// 시세 하나를 만듭니다.                            ← 바로 아래 항목의 설명 (Javadoc의 /** */)
///
/// # Examples
///
/// ```
/// use ticker_core::Quote;
///
/// let quote = Quote::new("BTC/KRW".to_string(), 81000000.0, 1.234);
/// assert_eq!(quote.to_string(), "BTC/KRW   81000000 (+1.23%)");
/// ```
pub fn new(name: String, price: f64, fluctuation_rate: f64) -> Self { ... }
```

### 주석 속 코드가 테스트로 돈다

1. `cargo test`가 문서 주석의 ```` ``` ```` 블록을 전부 뽑는다.
2. 각 블록을 `fn main() { ... }`으로 감싸 **별도의 작은 프로그램**으로 만든다.
3. 라이브러리를 **외부 크레이트로** 연결해 컴파일하고 실행한다. 그래서 공개 경로 (`ticker_core::Quote`)를 써야 한다.
4. 컴파일이 안 되거나 panic이 나면 실패.

```
Doc-tests ticker_core
test crates/ticker-core/src/quote.rs - quote::Quote::new (line 15) ... ok
```

- doc test는 **라이브러리 크레이트에만** 있다. `lib.rs`가 생긴 뒤에야 `Doc-tests` 줄이 나타났다.
- 10-6에서 크레이트 이름을 바꿨을 때 주석 속 `use ticker_tui::Quote;`를 놓쳤다. `cargo build`, `cargo clippy`, `cargo run`은 못 잡고 **`cargo test`만** 잡았다. 문서가 코드와 어긋나면 테스트가 실패한다. 표준 라이브러리 문서의 예제도 이렇게 검증된다.

| 표시                    | 동작                       | 쓰는 경우                              |
|-------------------------|----------------------------|----------------------------------------|
| ```` ``` ````           | 컴파일 + 실행              | 대부분                                 |
| ```` ```no_run ````     | 컴파일만                   | 네트워크 호출처럼 실제로 돌리면 안 될 때 |
| ```` ```compile_fail ```` | 컴파일이 실패해야 통과   | "이렇게 쓰면 안 된다"를 보여 줄 때     |
| ```` ```should_panic ```` | panic이 나야 통과        |                                        |
| ```` ```ignore ````     | 건너뜀                     |                                        |
| ```` ```text ````       | Rust 코드가 아님           | 출력 예시                              |

- 줄 앞에 `# `를 붙이면 테스트에는 포함되고 문서 화면에서는 숨겨진다. async `main` 껍데기 같은 것에 쓴다.

```rust
/// ```no_run
/// # #[tokio::main]
/// # async fn main() {
/// use ticker_core::{QuoteSource, Upbit};
///
/// let quotes = Upbit.fetch_quotes(&["BTC"]).await.unwrap();
/// # }
/// ```
```

## 10-6: workspace

한 패키지에 lib과 bin을 두면 **의존성을 같이 쓴다.** 시세 라이브러리만 쓰려는 사람도 `clap`, `ratatui`, `anyhow`를 받아야 한다. 패키지 자체를 둘로 나눴다.

```
ticker-tui/                    ← workspace 뿌리 (패키지가 아님)
├── Cargo.toml                 ← [workspace]
├── Cargo.lock, target/        ← 멤버들이 같이 씀
├── docs/
└── crates/
    ├── ticker-core/           ← 라이브러리: reqwest, serde, thiserror
    │   ├── Cargo.toml
    │   ├── src/ (lib.rs, quote.rs, source.rs, source/)
    │   └── tests/
    └── ticker-tui/            ← 실행 파일: ticker-core + clap, ratatui, tokio, anyhow
        ├── Cargo.toml
        ├── src/ (main.rs, cli.rs, tui.rs)
        └── examples/
```

- Gradle 멀티 모듈 (`settings.gradle`의 `include 'core', 'app'`)과 같은 구조다.
- 파일은 먼저 커밋한 뒤 `git mv`로 옮겼다. 추적되지 않는 파일은 `git mv`로 옮길 수 없고, `git mv`로 옮기면 이력이 이어진다 (`R` rename).
- `examples/`는 `tokio`, `ratatui`, `anyhow`를 쓰므로 앱 쪽에 뒀다. core를 가볍게 유지하려는 것이다.

```toml
# Cargo.toml (루트)
[workspace]
resolver = "3"
members = ["crates/ticker-core", "crates/ticker-tui"]

[workspace.package]
version = "0.1.0"
edition = "2024"

[workspace.dependencies]          # 버전을 한 곳에서 (Gradle version catalog)
anyhow = "1.0.104"
clap = { version = "4.6.8", features = ["derive"] }
ratatui = "0.30.2"
reqwest = { version = "0.13.5", features = ["json"] }
serde = { version = "1.0.229", features = ["derive"] }
thiserror = "2.0.21"
tokio = { version = "1.54.1", features = ["full"] }

[workspace.lints.clippy]
semicolon_if_nothing_returned = "warn"
```

```toml
# crates/ticker-core/Cargo.toml
[package]
name = "ticker-core"
version.workspace = true
edition.workspace = true

[lints]
workspace = true

[dependencies]
reqwest.workspace = true
serde.workspace = true
thiserror.workspace = true

[dev-dependencies]                # 테스트와 예제에서만. 라이브러리 사용자에게 전달되지 않음
tokio.workspace = true
```

```toml
# crates/ticker-tui/Cargo.toml
[package]
name = "ticker-tui"
version.workspace = true
edition.workspace = true

[lints]
workspace = true

[dependencies]
ticker-core = { path = "../ticker-core" }   # 로컬 폴더의 패키지
anyhow.workspace = true
clap.workspace = true
ratatui.workspace = true
tokio.workspace = true

[dev-dependencies]
thiserror.workspace = true                  # examples/thiserror_error.rs 전용
```

- 라이브러리 이름이 `ticker_core`로 바뀌어 실행 파일, 통합 테스트, **문서 주석 속 예제**의 `ticker_tui::`를 모두 `ticker_core::`로 바꿨다.

```bash
cargo test --workspace                     # 모든 멤버
cargo clippy --workspace --all-targets
cargo run -p ticker-tui -- --tui           # -p: 특정 패키지만
```

```
ticker-core 단위 테스트   2 passed
ticker-core 통합 테스트   1 passed
ticker-tui 단위 테스트    4 passed
Doc-tests ticker_core    1 passed
```

## 정리: Java/Kotlin/TypeScript와 비교

|                      | Java/Kotlin/TS                          | Rust                                               |
|----------------------|-----------------------------------------|----------------------------------------------------|
| 라이브러리/앱 분리   | Gradle 멀티 모듈, npm workspace         | `lib.rs` + `main.rs`, Cargo workspace              |
| 버전 한 곳에서 관리  | version catalog, BOM                    | `[workspace.dependencies]`                         |
| 테스트 전용 의존성   | `testImplementation`, `devDependencies` | `[dev-dependencies]`                               |
| 공개 범위            | `public` + 패키지 구조                  | private `mod` + `pub use` 재수출, `pub(crate)`     |
| 스레드 안전 약속     | 문서, `@ThreadSafe` (검사 안 함)        | `Send` (컴파일러가 판정, 트레잇에 `+ Send`로 약속) |
| 통합 테스트          | 별도 모듈/소스셋                        | `tests/` (파일마다 별도 크레이트)                  |
| API 문서             | Javadoc `/** */`, TSDoc                 | `///`, `//!` (마크다운)                            |
| 문서 예제 검증       | 없음                                    | doc test (`cargo test`가 컴파일, 실행)             |
