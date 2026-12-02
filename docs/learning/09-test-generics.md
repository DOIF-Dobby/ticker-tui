# 9단계: 테스트와 제네릭

Spring의 JUnit에 해당하는 단위 테스트를 붙였다. 순수 함수부터 테스트하고, 마지막에는 실제 API를 부르지 않도록 **가짜 거래소**를 넣을 수 있게 함수를 **제네릭**으로 바꿨다.

| 과제 | 파일                       | 한 것                                                      |
|------|----------------------------|------------------------------------------------------------|
| 9-1  | src/source/upbit.rs, quote.rs | `#[cfg(test)]`, `#[test]`, `assert_eq!`, private 함수 테스트 |
| 9-2  | src/cli.rs                 | 테스트 도우미 함수, 정렬 테스트                            |
| 9-3  | src/main.rs                | `-e all` 로직을 제네릭 함수 `fetch_both`로 분리            |
| 9-4  | src/main.rs                | 가짜 거래소, `#[tokio::test]`                              |

```bash
cargo test
cargo clippy --all-targets
```

## 9-1: 첫 테스트

```rust
// src/source/upbit.rs 맨 아래
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_symbols_adds_krw_prefix_and_uppercase() {
        let result = normalize_symbols(&["btc", "Eth"]);
        assert_eq!(result, vec!["KRW-BTC", "KRW-ETH"]);
    }
}
```

- 테스트는 **같은 파일 맨 아래**에 둔다. JUnit처럼 `src/test/`를 따로 두지 않는다.
- **`#[cfg(test)]`**: `cargo test`로 빌드할 때만 컴파일한다. 실행 파일에는 들어가지 않는다.
- **`use super::*`**: 부모 모듈의 이름을 전부 가져온다.
- **`#[test]`**: JUnit의 `@Test`.
- **`assert_eq!(실제, 기대)`**: 다르면 두 값을 `Debug` 형식으로 보여 주며 실패한다. `Vec<String>`과 `Vec<&str>`도 비교할 수 있다 (`String: PartialEq<&str>`).
- 테스트 이름에 `test_`를 붙일 필요는 없다. `#[test]`와 출력 경로 (`quote::tests::...`)가 이미 알려 준다. **무엇을 확인하는지**를 이름에 담는다.

```
test quote::tests::display ... ok
test source::upbit::tests::normalize_symbols_adds_krw_prefix_and_uppercase ... ok
test result: ok. 2 passed
```

### `cargo clippy`는 테스트를 보지 않는다

테스트의 `assert_eq!(...)` 끝에 `;`를 빠뜨렸는데 `semicolon_if_nothing_returned` 경고가 나오지 않았다.

- `cargo clippy`와 `cargo build`는 기본적으로 **lib과 bin만** 검사한다. `#[cfg(test)]` 코드는 컴파일 대상에서 빠지니 clippy 눈에는 없는 코드다.
- **`cargo clippy --all-targets`**: 테스트와 `examples/`까지 검사한다. 이걸로 돌리자 테스트의 `;` 누락과 예제 파일의 경고 (`channel.rs`의 `;`, `borrowing.rs`의 `single_char_add_str`)가 함께 나왔다.
- `note: requested on the command line with -W clippy::...`: `Cargo.toml`의 `[lints.clippy]` 설정을 cargo가 명령행 옵션으로 넘겨서 켰다는 뜻이다.
- `;`가 없어도 컴파일은 된다. `assert_eq!`는 `()`를 돌려주고 테스트 함수도 `()`를 반환하니 결과가 같다. 일관성을 위한 clippy 규칙이다.

### private 함수를 테스트할 수 있는 이유

`normalize_symbols`는 `pub`이 없는데 `tests`에서 호출된다.

- 규칙: private 항목은 **정의된 모듈과 그 모든 자식 모듈**에서 보인다. "같은 파일"이라서가 아니다.

```rust
// 같은 파일이어도 형제 모듈이면 안 보인다
mod a { fn secret() {} }
mod b { fn call() { super::a::secret(); } }   // ❌ E0603

// 파일이 달라도 자식이면 보인다
// src/source/upbit.rs
#[cfg(test)]
mod tests;                    // 내용은 src/source/upbit/tests.rs
```

| | Java | Rust |
|---|---|---|
| private 범위 | 클래스 | 모듈 + 자식 모듈 |
| private 메서드 테스트 | 리플렉션, 또는 package-private으로 풀기 | 자식 `mod tests`에서 그냥 호출 |
| 테스트 위치 | `src/test/java/` | 같은 파일의 `#[cfg(test)] mod tests` |

- 관례: **단위 테스트**는 private까지 포함해 같은 파일에서, **통합 테스트**는 `tests/` 폴더에서 공개 API만으로 (10단계).

### `mod`와 파일

- `mod`는 **이름 공간 블록**이다. private의 경계이기도 하다.
- 두 가지로 만든다: `mod tests { ... }` (블록에 바로 작성), `mod quote;` (내용을 `quote.rs`에서 가져오라는 선언).
- **파일이 저절로 모듈이 되지 않는다.** 크레이트 루트 (`main.rs`)에서 시작해 `mod` 선언을 따라 트리가 만들어진다. 어디서도 `mod hello;`를 쓰지 않은 `hello.rs`는 컴파일조차 안 된다 (문법 에러가 있어도 빌드 성공).

```
main.rs (크레이트 루트)
├── mod cli;      → src/cli.rs
├── mod quote;    → src/quote.rs
├── mod tui;      → src/tui.rs
└── mod source;   → src/source.rs
    ├── pub mod binance;  → src/source/binance.rs
    └── pub mod upbit;    → src/source/upbit.rs
        └── mod tests { ... }   ← 파일 없이 블록으로 만든 모듈
```

| | 모듈 단위 | 연결 방식 |
|---|---|---|
| Java | 패키지 = 폴더 | 폴더 구조가 곧 패키지, 파일은 자동 포함 |
| TypeScript | 파일 = 모듈 | `import`하는 쪽이 파일을 찾아감 |
| Rust | `mod` 블록 | 부모가 `mod 이름;`으로 선언해야 트리에 들어감 |

## 9-2: 정렬 테스트와 도우미 함수

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn quote(name: &str, rate: f64) -> Quote {
        Quote::new(name.to_string(), 0.0, rate)
    }

    fn names(quotes: &[Quote]) -> Vec<&str> {
        quotes.iter().map(|q| q.name.as_str()).collect()
    }

    #[test]
    fn sort_change() {
        let mut quotes = vec![
            quote("XRP/KRW", 0.01),
            quote("BTC/KRW", 1.23),
            quote("ETH/KRW", 0.5),
        ];
        SortType::Change.sort(&mut quotes);
        assert_eq!(names(&quotes), vec!["BTC/KRW", "ETH/KRW", "XRP/KRW"]);
    }
}
```

- `Quote`에는 `PartialEq`가 없어서 `Vec<Quote>`끼리 `assert_eq!`할 수 없다. 그래서 이름만 뽑아 비교한다.
- `names`의 `&str`은 슬라이스 안 각 `Quote`의 `name`이 가리키는 힙 문자열을 빌린다. 입력 참조가 하나라서 lifetime을 생략할 수 있다 (elision).

```rust
fn names<'a>(quotes: &'a [Quote]) -> Vec<&'a str>   // 생략하지 않으면

let n = names(&quotes);
SortType::Name.sort(&mut quotes);   // ❌ E0502: n이 아직 quotes를 빌리는 중
println!("{n:?}");
```

## 9-3: 제네릭으로 바꾸기

`Exchange::All` 갈래의 "두 거래소를 동시에 조회해서 합치기"를 테스트하고 싶은데, `Upbit`과 `Binance`가 코드에 박혀 있어서 실제 API를 부를 수밖에 없었다. **"`QuoteSource`를 구현한 아무 타입"**을 받게 바꿨다.

```rust
async fn fetch_both<A: QuoteSource, B: QuoteSource>(
    a: &A,
    b: &B,
    symbols: &[&str],
) -> Result<Vec<Quote>, FetchError> {
    let (a_result, b_result) = tokio::join!(a.fetch_quotes(symbols), b.fetch_quotes(symbols));

    let mut a_quotes = a_result?;
    let b_quotes = b_result?;
    a_quotes.extend(b_quotes);

    Ok(a_quotes)
}

// get_quotes
let mut quotes = match cli.exchange {
    Exchange::Upbit => Upbit.fetch_quotes(search_symbols).await,
    Exchange::Binance => Binance.fetch_quotes(search_symbols).await,
    Exchange::All => fetch_both(&Upbit, &Binance, search_symbols).await,
}
.context("Failed to fetch quotes")?;
```

- **`<A: QuoteSource>`**: `A`는 어떤 타입이든 되지만 `QuoteSource`를 구현해야 한다. Java의 `<A extends QuoteSource>`. `: QuoteSource` 부분을 **트레잇 바운드**라고 한다.
- `A`, `B` 두 개를 둔 이유: `a`와 `b`가 서로 다른 타입 (업비트, 바이낸스)일 수 있어서.
- 세 갈래가 모두 `Result<Vec<Quote>, FetchError>`로 맞춰져서 `.context()` 한 번으로 정리됐다.

### `dyn`은 안 되는데 제네릭은 되는 이유: 단형화

6단계에서 트레잇에 `async fn`을 넣자 `dyn`을 못 쓰게 됐다 (E0038). 그런데 제네릭은 잘 컴파일된다.

- **`dyn`**: 실행 중에 vtable (함수 주소 표)을 보고 함수를 찾는다. 표에 넣으려면 구현마다 함수 모양이 같아야 하는데, `async fn`은 구현마다 **반환 Future 타입이 다르다** (크기도 내용도 다른 상태 enum).
- **제네릭**: 컴파일러가 호출하는 곳의 타입마다 **함수를 복사해서** 만든다. 이걸 **단형화 (monomorphization)**라고 한다. 타입이 컴파일할 때 정해지니 vtable이 필요 없다.

```rust
fetch_both(&Upbit, &Binance, ...)
// 컴파일러가 만드는 것 (개념)
async fn fetch_both__Upbit_Binance(a: &Upbit, b: &Binance, ...) { ... }   // 직접 호출
```

|                         | `dyn Trait`              | 제네릭 `<T: Trait>`           |
|-------------------------|--------------------------|-------------------------------|
| 함수 찾는 시점          | 실행 중 (vtable)         | 컴파일할 때                   |
| 코드                    | 하나                     | 타입 조합마다 복사본          |
| 속도                    | 간접 호출                | 직접 호출, 인라인 가능        |
| 실행 파일 크기          | 작음                     | 커질 수 있음                  |
| 한 `Vec`에 여러 타입    | 가능 (`Vec<Box<dyn T>>`) | 불가 (`Vec<T>`는 한 타입)     |

- Java 제네릭은 반대다. 타입 소거로 코드는 하나이고 호출은 항상 가상 호출이다. Rust 제네릭은 C++ 템플릿에 가깝다.

### 같은 뜻, 다른 표기

```rust
async fn fetch_both<A: QuoteSource, B: QuoteSource>(a: &A, b: &B, ...)   // ① 바운드를 꺾쇠 안에

async fn fetch_both<A, B>(a: &A, b: &B, ...)                            // ② where 절: 바운드가 길 때
where
    A: QuoteSource,
    B: QuoteSource,

async fn fetch_both(a: &impl QuoteSource, b: &impl QuoteSource, ...)     // ③ impl Trait: 이름이 필요 없을 때
```

- 셋 다 같은 단형화 코드를 만든다. ③의 `impl QuoteSource`는 `dyn`이 아니라 이름 없는 제네릭 매개변수다.

## 9-4: 가짜 거래소로 테스트

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct FakeSource(&'static str);        // 항상 이름 하나짜리 시세

    impl QuoteSource for FakeSource {
        async fn fetch_quotes(&self, _symbols: &[&str]) -> Result<Vec<Quote>, FetchError> {
            Ok(vec![Quote::new(self.0.to_string(), 1.0, 0.0)])
        }
    }

    struct FailingSource;                   // 항상 실패

    impl QuoteSource for FailingSource {
        async fn fetch_quotes(&self, _symbols: &[&str]) -> Result<Vec<Quote>, FetchError> {
            Err(FetchError::UnknownSymbol("FOO".to_string()))
        }
    }

    #[tokio::test]
    async fn fetch_both_combines_a_then_b() {
        let quotes = fetch_both(&FakeSource("A"), &FakeSource("B"), &["X"])
            .await
            .unwrap();
        let names: Vec<&str> = quotes.iter().map(|q| q.name.as_str()).collect();
        assert_eq!(names, vec!["A", "B"]);
    }

    #[tokio::test]
    async fn fetch_fails_contains_failing_source() {
        let result = fetch_both(&FailingSource, &FakeSource("B"), &["X"]).await;
        assert!(matches!(result, Err(FetchError::UnknownSymbol(_))));
    }
}
```

- **튜플 struct** `struct FakeSource(&'static str)`: 이름 없는 필드. `self.0`으로 꺼낸다.
- **`#[tokio::test]`**: 테스트용 `#[tokio::main]`. 테스트 안에서 `.await`를 쓸 수 있게 런타임을 켠다.
- **`_symbols`**: `_`로 시작하면 "일부러 안 쓴다"는 표시라 unused 경고가 없다.
- 테스트 안의 `unwrap()`은 괜찮다. panic이 곧 테스트 실패다.
- **`assert!(matches!(...))`**: `Quote`처럼 `PartialEq`가 없거나, 갈래만 확인하고 싶을 때 쓴다.
- Spring에서 Mockito로 목 객체를 만들던 것을, Rust는 **트레잇을 직접 구현한 작은 struct**로 한다. 제네릭 덕분에 진짜와 가짜를 같은 함수에 넣을 수 있다.

### 복사본은 몇 개?

`cargo test` 빌드에서 `fetch_both`는 3개가 만들어진다.

```
fetch_both::<Upbit, Binance>             ← get_quotes
fetch_both::<FakeSource, FakeSource>     ← 첫 번째 테스트
fetch_both::<FailingSource, FakeSource>  ← 두 번째 테스트
```

- `FakeSource("A")`와 `FakeSource("B")`는 값만 다르고 타입이 같으니 복사본은 하나다. 복사본은 **타입 조합**마다 생긴다.
- `cargo build` 실행 파일에는 첫 번째만 들어간다.

### 테스트를 보며 알게 된 것

- **출력 순서가 매번 다르다.** 테스트는 기본적으로 여러 스레드에서 동시에 돈다. 테스트끼리 전역 상태 (파일, 환경 변수)를 공유하면 안 된다. 순서대로 돌리려면 `cargo test -- --test-threads=1`.
- **실패 테스트에서도 `FakeSource("B")`는 끝까지 실행된다.** `join!`은 둘 다 끝날 때까지 기다린다. **`tokio::try_join!`**은 하나가 `Err`를 내면 바로 반환하고 나머지 Future를 drop한다 (6단계: Future는 drop하면 멈춘다).

## 정리: Java/Kotlin/TypeScript와 비교

|                     | Java/Kotlin/TS                         | Rust                                          |
|---------------------|----------------------------------------|-----------------------------------------------|
| 테스트 표시         | `@Test`                                | `#[test]`, async는 `#[tokio::test]`           |
| 테스트 위치         | `src/test/` 별도 폴더                  | 같은 파일의 `#[cfg(test)] mod tests`          |
| 값 비교             | `assertEquals(expected, actual)`       | `assert_eq!(actual, expected)`                |
| private 테스트      | 리플렉션, 접근 제한 완화               | 자식 모듈이라 그냥 호출                       |
| 목 객체             | Mockito                                | 트레잇을 구현한 가짜 struct                   |
| 제네릭 제약         | `<T extends X>`                        | `<T: X>`, `where`, `impl X`                   |
| 제네릭 구현 방식    | 타입 소거 (코드 하나, 가상 호출)       | 단형화 (타입마다 복사본, 직접 호출)           |
| 테스트 실행         | 기본 순차 (설정 따라 병렬)             | 기본 병렬                                     |
