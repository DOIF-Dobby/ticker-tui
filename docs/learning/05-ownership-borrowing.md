# 5단계: 소유권과 빌림 깊게 보기

ticker-tui 기능은 건드리지 않고, `examples/`에 작은 실험 파일을 만들어 일부러 에러를 내 보면서 소유권 규칙을 확인했다.

```bash
cargo run --example ownership      # examples/ownership.rs 실행
```

- `examples/` 폴더의 파일은 각각 `main`을 가진 별도 실행 파일이 된다. 본 프로그램 (`src/main.rs`)과 따로 빌드된다.

| 과제 | 파일         | 확인한 것                                         |
|------|--------------|---------------------------------------------------|
| 5-1  | ownership.rs | move, clone, Copy                                 |
| 5-2  | functions.rs | 함수에 넘기기: 소유권 넘김, `&`, `&mut`, 돌려받기 |
| 5-3  | borrowing.rs | 빌림 규칙, 빌림이 살아 있는 구간 (NLL)            |
| 5-4  | dangling.rs  | 댕글링 참조                                       |
| 5-5  | dangling.rs  | 입력에서 빌린 참조 돌려주기, 라이프타임 생략      |
| 5-6  | dangling.rs  | 입력 참조가 둘일 때 `'a`, `'static`               |

## String은 스택과 힙에 나뉘어 있다

```rust
let a = String::from("Hello, world!");
```

```
스택: a = { ptr, len: 13, cap: 13 }   (24바이트)
            │
            ▼
힙:   [H][e][l][l][o][,][ ][w][o][r][l][d][!]
```

- `ptr`: 힙 바이트의 시작 주소, `len`: 지금 쓰는 길이, `cap`: 확보해 둔 공간.
- 소유자 변수가 스코프의 `}`를 벗어나면 **힙 바이트를 해제**한다. Rust에는 GC가 없고, 이 규칙으로 메모리를 정리한다.

## 5-1: move, clone, Copy

| 코드                 | 스택                     | 힙                | 이후 `a`를 쓸 수 있나 |
|----------------------|--------------------------|-------------------|-----------------------|
| `let b = a;`         | ptr, len, cap을 b로 복사 | 그대로 (공유)     | **못 씀 (move)**      |
| `let b = &a;`        | `a`를 가리키는 주소      | 그대로            | 씀 (빌림)             |
| `let b = a.clone();` | 새 ptr, len, cap         | **한 벌 더 생성** | 씀                    |

- move가 왜 필요한가: `a`와 `b`가 같은 힙을 가리키는데 둘 다 `}`에서 해제하면 **이중 해제 (double free)**가 된다. 그래서 컴파일러가 `a`를 더 이상 못 쓰게 막는다.
- `i32` 같은 값은 스택에만 있다. 복사해도 해제할 힙이 없으니 원본을 계속 써도 된다. 이런 타입은 `Copy` 트레잇을 구현한다.
- **스택에 있는 정보가 복사되는 건 String이든 i32든 똑같다.** 차이는 "원본을 계속 써도 안전한가"뿐이다.

| 타입                               | `let b = a;` 후 `a` |
|------------------------------------|---------------------|
| `i32`, `f64`, `bool`, `char`, `&T` | 씀 (Copy)           |
| `String`, `Vec<T>`, `Box<T>`       | 못 씀 (move)        |

- `String::from("...")`를 변수에 담지 않고 문장으로만 쓰면 만들자마자 `;`에서 바로 해제된다.

## 5-2: 함수에 넘기기

```rust
fn take(s: String) { ... }   // ① 소유권을 넘김. 함수의 }에서 힙 해제
fn take_borrow(s: &str) { ... }   // ② 읽기만 빌림
fn shout(mut s: String) -> String {
    s.push_str("!!!");
    s
}   // ③ 넘겼다가 돌려받음
fn shout_in_place(s: &mut String) { s.push_str("!!!"); }     // ④ 고치도록 빌림
```

```rust
take(a);               // 이후 a를 쓰면 에러: 이미 해제된 메모리일 수 있음
take_borrow( & a);       // 이후에도 a를 씀
let a = shout(a);      // 소유권이 갔다가 돌아옴
let mut b = String::from("B");
shout_in_place( & mut b);    // 소유자 b를 분명히 두고 &mut로 빌려줌
```

- ①과 ③에서 힙 바이트는 **복사되지 않는다.** 스택의 세 칸만 오가고, **해제 책임자만** 바뀐다.
- ③ vs ④: 호출한 쪽이 값을 계속 쓴다면 ④가 자연스럽다. ③은 값을 가공해서 새 값으로 돌려받는 경우 (체인 호출 등)에 쓴다.
- 읽기만 하는 매개변수는 `&String`보다 `&str`로 받는 게 관례다. `&String`, `&'static str` 모두 받을 수 있다.
- `&mut`로 빌리려면 소유자 변수가 `let mut`이어야 한다.

### push_str과 재할당

```rust
println!("ptr={:p} len={} cap={}", s.as_ptr(), s.len(), s.capacity());
```

- `String::from("A")`는 힙에 딱 1바이트 (cap 1)만 확보한다.
- `push_str("!!!")`로 공간이 모자라면 **더 큰 공간을 새로 빌려 바이트를 옮기고, 원래 공간은 해제**한다. 그래서 `ptr`과 `cap`이 바뀐다.
- Java의 `ArrayList`가 꽉 차면 더 큰 배열로 옮기는 것과 같다. 크기를 미리 알면 `String::with_capacity(n)`을 쓴다.
- 이 "이사" 때문에 다음의 빌림 규칙이 필요하다.

## 5-3: 빌림 규칙

| 조합            | 동시에 여러 개 |
|-----------------|----------------|
| `&` + `&`       | 됨             |
| `&mut` + `&mut` | 안 됨          |
| `&` + `&mut`    | 안 됨          |

### 빌림은 마지막으로 쓰는 줄까지 산다 (NLL)

빌림이 살아 있는 구간은 **만든 줄부터 마지막으로 쓰는 줄까지**다. 선언한 줄이나 `}`가 기준이 아니다. 이를 NLL (Non-Lexical Lifetimes)이라 한다.

```rust
// 에러: m1이 m2 뒤에서 또 쓰임 → 구간이 겹침
let m1 = & mut m;
let m2 = & mut m;
println!("{}", m1);

// 통과: m1을 다 쓴 뒤에 m2를 만듦 → 구간이 안 겹침
let m1 = & mut m;
println!("{}", m1);
let m2 = & mut m;
```

판단 기준은 하나다.

> **두 빌림의 살아 있는 구간이 겹치는가?** 겹치지 않으면 종류와 상관없이 통과. 겹치면 둘 다 `&`일 때만 통과.

### 왜 막는가

`r1 = &s`로 힙 바이트를 보는 중에 `&mut`로 `push_str`을 해서 바이트가 이사하면, `r1`은 **해제된 메모리**를 읽게 된다 (use-after-free). C/C++에서는 그대로 실행되어 이상한 값이 나오거나 프로그램이 죽는다. Rust는 컴파일할 때 막는다.

## 에러 메시지의 세 줄 구조

5단계의 빌림 에러는 거의 다 같은 모양이다.

```
5 |     let word = first_word(&sentence);
  |                           --------- borrow of `sentence` occurs here     ← ① 빌림
7 |     drop(sentence);
  |          ^^^^^^^^ move out of `sentence` occurs here                     ← ② 원본을 없앰/바꿈
9 |     println!("{}", word);
  |                    ---- borrow later used here                           ← ③ 빌린 걸 또 씀
```

빨간 줄 (`^^^`)은 ②에 생기지만, 원인은 **①과 ③ 사이에 ②가 끼어든 것**이다. 고치는 방법은 대개 ③을 ② 앞으로 옮기는 것이다.

## 5-4: 댕글링 참조

```rust
fn make() -> &String {        // error[E0106]: missing lifetime specifier
    let s = String::from("hello");
    &s                         // s는 make의 }에서 해제된다
}
```

```
help: this function's return type contains a borrowed value,
      but there is no value for it to be borrowed from
```

- 이미 해제된 메모리를 가리키는 참조를 **댕글링 참조 (dangling reference)**라고 한다.
- 컴파일러는 **시그니처만 보고** 안다. 입력 참조가 없으니 빌려올 곳은 함수 안의 값뿐이고, 그 값은 함수가 끝나면 사라진다.
- 해결: 소유권을 통째로 넘긴다. 힙은 그대로 있고 해제 책임자만 `main`으로 바뀐다.

```rust
fn make() -> String {
    String::from("hello")
}
```

## 5-5: 입력에서 빌린 참조는 돌려줄 수 있다

```rust
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

let sentence = String::from("hello rust world");
let word = first_word( & sentence);   // word는 sentence의 힙 바이트 중 앞 5바이트를 가리킴
```

- 원본 `sentence`는 `main`에 살아 있으니 안전하다.
- `&str`은 **원본의 일부를 들여다보는 창**이다. Java의 `substring`처럼 새 문자열을 만들지 않는다. 그래서 원본보다 오래 살 수 없다.

### 라이프타임 생략 (lifetime elision)

입력 참조가 하나뿐이면 컴파일러가 "반환값도 거기서 빌렸다"고 판단한다. 속으로는 이렇게 읽는다.

```rust
fn first_word<'a>(s: &'a str) -> &'a str
```

그래서 `word`라는 이름만 쓰는 줄에서도 `word`가 `sentence`에 묶여 있다는 걸 추적한다.

```rust
let word = first_word( & sentence);
drop(sentence);          // error[E0505]: cannot move out of `sentence` because it is borrowed
println!("{}", word);
```

- `drop(x)`: 지금 바로 소유권을 버리고 해제한다.
- 컴파일러가 제안한 `first_word(&sentence.clone())`은 **다른 에러**를 낸다. clone으로 만든 임시 값은 그 문장의 `;`에서 바로 사라지기 때문이다. 컴파일러 제안도 틀릴 때가 있다.

## 5-6: 입력 참조가 둘이면 `'a`를 직접 적는다

```rust
fn longer(a: &str, b: &str) -> &str { ... }   // error[E0106]
```

```
help: this function's return type contains a borrowed value, but the signature
      does not say whether it is borrowed from `a` or `b`
```

반환값이 `a`일지 `b`일지는 실행해 봐야 안다. 그러니 어느 원본에 묶을지 사람이 적어야 한다.

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}
```

- `<'a>`: 수명 이름 선언. 제네릭 `<T>`와 같은 자리에 쓴다. `<T>`가 타입 사이의 관계를 적는다면 `<'a>`는 **수명 사이의 관계**를 적는다.
- 뜻: "반환값은 `a`와 `b`가 **둘 다** 살아 있는 동안만 쓸 수 있다." 즉 `'a`는 **더 짧게 사는 쪽**에 맞춰진다.
- `'a`는 수명을 바꾸지 않는다. 컴파일러에게 관계를 알려 주는 설명서일 뿐이다.

### 짧은 쪽이 문제다

```rust
let x = String::from("apple");
let result;
{
let y = String::from("banana");
result = longer( & x, & y);      // error[E0597]: `y` does not live long enough
}                                  // y가 여기서 해제됨
println!("{}", result);
```

- `x`를 `"pineapple"`로 바꿔서 실제로는 `x`가 반환되더라도 **에러는 그대로**다. 컴파일러는 실행해 보지 않고 시그니처만 본다. `b`가 나오는 경우까지 안전해야 통과시킨다.
- `x`를 `'static` 상수 (`const X: &str = "pineapple";`)로 바꿔도 에러는 그대로다. 긴 쪽을 늘려도 `'a`는 짧은 `y`에 맞춰진다.
- 오래 사는 참조를 짧게 사는 참조로 취급하는 건 안전해서 된다. 반대는 안 된다.

> Rust 컴파일러는 "아마 괜찮을 것"으로 통과시키지 않는다. **모든 경우에 안전하다고 증명돼야** 통과시킨다. 그래서 가끔 실제로는 문제없는 코드도 거절하지만, 통과한 코드에는 이런 메모리 버그가 없다.

### 리터럴은 해제되지 않는다

```rust
let x = "apple";
let result;
{
let y = "banana";            // &'static str
result = longer(x, y);
}
println!("{}", result);          // 통과: banana
```

|                   | 어디에 있나                  | 언제 사라지나                    |
|-------------------|------------------------------|----------------------------------|
| `"banana"` 바이트 | 실행 파일의 데이터 영역      | 프로그램이 끝날 때까지 안 사라짐 |
| 변수 `y`          | 스택 (주소와 길이, 16바이트) | 블록의 `}`                       |

- `String`인 `y`는 힙 바이트의 **주인**이라 `}`에서 바이트를 해제한다. 리터럴인 `y`는 **가리키기만** 해서 해제할 게 없다.
- **변수의 수명과 가리키는 바이트의 수명은 다르다.** 라이프타임이 따지는 건 바이트 (원본)가 언제 해제되는가다.
- `x`, `y`가 이미 `&str`이면 `longer(&x, &y)`가 아니라 `longer(x, y)`로 넘긴다. `&y`는 "변수 `y`를 가리키는 참조" (`&&str`)가 된다.

## 정리: Java와 비교

| Java/Kotlin                                       | Rust                                               |
|---------------------------------------------------|----------------------------------------------------|
| 객체는 GC가 알아서 해제                           | 소유자가 `}`를 벗어날 때 해제                      |
| 변수끼리 같은 객체를 자유롭게 공유                | 주인은 하나. 나머지는 빌림                         |
| `substring`은 새 문자열                           | `&str`은 원본을 들여다보는 창. 원본보다 오래 못 삶 |
| 여러 곳에서 동시에 수정 가능 (동기화는 개발자 몫) | `&mut`는 한 번에 하나. 컴파일러가 강제             |
| 메서드가 객체를 반환하면 그냥 공유됨              | 반환하면 해제 책임까지 넘어감                      |
