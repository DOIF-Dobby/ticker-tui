# 2단계: CLI 인자로 필터링과 정렬

## 외부 크레이트와 derive

```rust
#[derive(Parser)]                 // clap이 이 struct를 보고 CLI 파서를 생성
struct Cli {
    names: Vec<String>,           // 위치 인자 여러 개
    #[arg(short, long)]
    sort: Option<SortType>,       // -s, --sort (선택)
    /// 역순으로 정렬합니다       // ← /// 문서 주석이 --help 설명이 됨
    #[arg(short, long, requires = "sort")]
    reverse: bool,                // bool은 값 없는 플래그
}
```

- `#[...]`는 **속성 (attribute)**으로, Java의 어노테이션에 해당한다.
- `#[derive(X)]`는 **X 트레잇의 구현 코드를 자동 생성**해 달라는 뜻이다 (3단계에서 트레잇을 배우고 나서 알게 됨).
- `cargo run -- BTC --sort change`: `--` 뒤부터 내 프로그램의 인자다.

## Option: Rust에는 null이 없다

| Kotlin    | Rust             |
|-----------|------------------|
| `String?` | `Option<String>` |
| `null`    | `None`           |
| 값 있음   | `Some(value)`    |

## match: 빠짐없이 처리해야 컴파일된다

```rust
match cli.sort {
Some(SortType::Name) =>...,      // Some 안의 값까지 한 번에 패턴으로 꺼냄
Some(SortType::Change) =>...,
None => {}
}
```

- **완전성 검사 (exhaustiveness)**: 모든 경우를 처리하지 않으면 컴파일 에러가 난다.
- `if let ... else`나 `_ =>`로 "나머지 전부"를 처리하면, 나중에 enum 값을 추가해도 컴파일러가 잡아 주지 못한다. **enum은 경우를 하나씩 나열**하는 게 좋다.
- 갈래가 하나뿐이면 `if let Some(x) = opt { ... }`이 간결하다.

## enum에 메서드 두기

Rust는 Java처럼 상수마다 메서드를 따로 구현하는 문법이 없다. 대신 `impl` 안에 메서드를 하나 만들고 그 안에서 `match self`로 분기한다. enum 값을 추가하면 이 `match`에서만 컴파일 에러가 나므로, 호출하는 쪽은 고칠 필요가 없다.

## 클로저와 이터레이터

| Kotlin          | Java Stream            | Rust                     |
|-----------------|------------------------|--------------------------|
| `{ x -> ... }`  | `x -> ...`             | `\|x\| ...`              |
| `map`, `filter` | `map`, `filter`        | `map`, `filter`          |
| `mapNotNull`    |                        | `filter_map`             |
| `find`          | `filter().findFirst()` | `find` (결과는 `Option`) |
| `toList()`      | `collect(toList())`    | `collect()`              |

- `.iter()`는 빌려서 순회 (`&T`), `.into_iter()`는 소유권을 가져가며 순회 (`T`).
- `.map(|x| Quote::from(x))`는 `.map(Quote::from)`처럼 **함수 이름을 값으로** 넘길 수 있다 (메서드 참조).
- Rust 이터레이터는 **제로 비용 추상화**라 `for`문과 성능 차이가 거의 없다.

## Option의 메서드

| 메서드                     | `None`일 때              | 결과        |
|----------------------------|--------------------------|-------------|
| `or_else(\|\| ...)`        | 클로저가 돌려준 `Option` | `Option<T>` |
| `unwrap_or_else(\|\| ...)` | 클로저가 돌려준 값       | `T`         |
| `unwrap_or(기본값)`        | 기본값                   | `T`         |

## 정렬

- `list.sort_by(|a, b| a.name.cmp(&b.name))`: Java의 `Comparator`와 같다. 결과는 `Ordering`(`Less`, `Equal`, `Greater`).
- 내림차순은 `a`, `b`의 자리를 바꾸거나 `.reverse()`를 붙인다.
- **`f64`는 `.cmp()`가 안 된다.** `NaN` 때문에 순서를 항상 정할 수 없어서다. `total_cmp`를 쓴다.
- `partial_cmp(...).unwrap()`은 `NaN`이면 패닉이 난다. `unwrap()`은 Kotlin의 `!!`와 같다.

## 타입 추론

- `collect()`는 **결과가 쓰이는 곳**(반환 타입, 변수 타입)을 보고 무엇으로 모을지 정한다.
- 단서가 없으면 `let v: Vec<_> = ...` 또는 터보피시 `collect::<Vec<_>>()`로 지정한다.

## 슬라이스

- 매개변수는 `&Vec<T>` 대신 **`&[T]`**를 쓴다. `Vec`뿐 아니라 배열 등도 받을 수 있다 (Java에서 `ArrayList` 대신 `List`로 받는 것과 같은 이유).

## 모듈과 공개 범위

- `mod cli;`로 선언해야 `cli.rs`가 컴파일에 포함된다.
- **기본값이 private**이다. 모듈 밖에서 쓰려면 `pub`을 붙인다.

## 라이프타임 첫 만남

```rust
fn find_quote<'a>(quotes: &'a [Quote], names: &[String]) -> Vec<&'a Quote>
```

- 반환하는 참조가 **어느 매개변수에서 빌려 온 것인지** 컴파일러에게 알려 주는 표시다.
- 빌린 매개변수가 하나뿐이면 컴파일러가 알아서 추론하고, 두 개 이상이면 직접 적어야 한다.

## 그 밖에

- `eprintln!`은 stderr로 출력한다. 안내 메시지는 stderr로 보내야 결과를 파일로 저장할 때 섞이지 않는다.
- 섀도잉 (`let x = ...; let x = ...;`)은 Rust에서 자연스러운 패턴이다.
- 튜플 구조 분해: `let (sign, rate) = if ... { ("+", x) } else { ... };`
