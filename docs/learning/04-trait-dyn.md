# 4단계: 트레잇으로 거래소 여러 개 지원하기

## 트레잇 설계와 구현

```rust
// source.rs
pub mod upbit;
pub mod binance;

pub trait QuoteSource {
    fn fetch_quotes(&self, symbols: &[&str]) -> anyhow::Result<Vec<Quote>>;
}

// source/upbit.rs
pub struct Upbit;                         // 유닛 struct (필드 없음)
impl QuoteSource for Upbit { ... }
```

- `Upbit`, `Binance`는 `QuoteSource`의 **구현체 (implementor)**다. Rust에는 **클래스 상속이 없다.**
- 패턴으로 보면 전략 (Strategy) 패턴이자 어댑터 (Adapter)다.
- `todo!()`: 아직 구현하지 않았음을 표시. Kotlin의 `TODO()`와 같다.
- 쓰지 않는 매개변수는 `_symbols`처럼 앞에 `_`를 붙인다.

## 모듈 트리

- `mod source;` → `src/source.rs`를 찾는다. 그 안의 `mod upbit;` → `src/source/upbit.rs`를 찾는다.
- 파일 이름, 폴더 이름은 **모듈 이름과 같아야** 한다.
- **`mod`로 선언하지 않은 파일은 컴파일되지 않는다.** 에러도 나지 않는다.
- 요즘은 `source/mod.rs`보다 `source.rs` + `source/` 폴더 방식을 많이 쓴다.
- `mod`(포함)와 `use`(사용)는 다르다. 크레이트 안에서는 모듈끼리 서로 참조해도 되지만, **크레이트끼리는 순환 참조가 금지**된다.

## 공개 범위와 이름 관례

- DTO (`TickerResponse`)는 `pub`을 빼서 각 거래소 모듈 안에 감췄다. 외부 API 형식은 그 모듈의 내부 사정이다.
- struct, enum, 트레잇은 항목 자체를 `use`해서 쓰고, 함수는 부모 모듈까지만 `use`해서 `모듈::함수`로 쓴다.
- 모듈 경로가 문맥을 알려 주니까 이름 반복을 줄인다: `source::upbit::UpbitQuoteSource` → `source::upbit::Upbit`.

## 이름 관례 전체

| 대상                          | 관례                                                         |
|-------------------------------|--------------------------------------------------------------|
| 파일, 모듈, 함수, 변수, 필드  | `snake_case`                                                 |
| struct, enum, enum 값, 트레잇 | `PascalCase` (enum 값도 `Name`, 약어도 `Uuid`, `HttpClient`) |
| 상수                          | `SCREAMING_SNAKE_CASE`                                       |

## serde 이름 변환

```rust
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]     // JSON의 lastPrice ↔ Rust의 last_price
struct TickerResponse {
    last_price: String,
    ...
}
```

## TryFrom: 실패할 수 있는 변환

```rust
impl TryFrom<TickerResponse> for Quote {
    type Error = anyhow::Error;                    // 연관 타입: 실패했을 때의 에러 타입

    fn try_from(value: TickerResponse) -> Result<Self, Self::Error> {
        let symbol = value.symbol
            .strip_suffix("USDT")                  // Option
            .context("USDT로 끝나야 함")?;          // anyhow는 Option에도 context를 붙일 수 있음
        let price = value.last_price.parse::<f64>().context("가격 파싱 실패")?;
        Ok(Quote::new(...))
    }
}
```

- 외부 데이터를 다루는 변환에 `expect`를 쓰면 응답 형식이 바뀌었을 때 패닉이 난다. 그럴 때 `TryFrom`을 쓴다.
- `parse()`는 Java의 `Double.parseDouble`과 달리 예외 대신 `Result`를 돌려준다.

## Result들을 한 번에 모으기

```rust
let quotes = response.into_iter()
.map(Quote::try_from)                          // Result<Quote, _>들의 이터레이터
.collect::<Result<Vec<Quote>, _ > > () ?;          // 하나라도 실패하면 Err, 모두 성공하면 Ok(Vec)
```

## 트레잇 객체 `Box<dyn Trait>`

```rust
let exchange: Box<dyn QuoteSource> = match cli.exchange {
Exchange::Upbit => Box::new(Upbit),
Exchange::Binance => Box::new(Binance),
};
```

- `Upbit`과 `Binance`는 **다른 타입**이라 `match` 갈래의 타입이 맞지 않는다. 그래서 공통 타입 `Box<dyn QuoteSource>`로 감싼다.
- `dyn`: 실제 타입은 실행 중에 정해진다 (동적 디스패치). Java의 인터페이스 타입 변수와 같다.
- `Box`: 값을 힙에 담고 포인터를 든다. 구현체마다 크기가 다를 수 있어서 필요하다.

|                      | `Box<dyn Trait>`                   | 제네릭 `<S: Trait>`         |
|----------------------|------------------------------------|-----------------------------|
| 구현체가 정해지는 때 | 실행 중 (동적 디스패치)            | 컴파일할 때 (정적 디스패치) |
| 언제 쓰나            | 사용자 입력 등 실행 중에 결정될 때 | 컴파일할 때 타입을 알 때    |

## 사용하지 않는 코드 경고

- 컴파일러는 `main`에서 도달할 수 있는 코드를 따라가서 판단한다. 그래서 하나가 안 쓰이면 그것만 쓰던 것들도 줄줄이 경고가 난다.
- 트레잇 구현 블록 자체에는 경고를 띄우지 않는다.
