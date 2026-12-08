# 12단계: 빌드와 배포

`cargo run`으로만 돌던 프로그램을 **남이 받아서 바로 쓸 수 있는 프로그램**으로 만들었다. release 빌드 설정을 측정하며 고르고, 메타데이터와 버전을 정리하고, GitHub에 올려 CI와 cargo-dist로 5개 플랫폼 자동 배포까지 했다. 새 문법은 거의 없고 빌드, 설정, 도구가 중심이다.

| 과제 | 파일                                   | 한 것                                                     |
|------|----------------------------------------|-----------------------------------------------------------|
| 12-0 | (질문)                                 | 의존성은 바이너리에 어떻게 들어가나 (정적 링크)           |
| 12-1 | (측정)                                 | debug vs release: 크기, 빌드 시간                         |
| 12-2 | Cargo.toml `[profile.*]`               | strip, lto, codegen-units, opt-level, panic 하나씩 측정   |
| 12-3 | Cargo.toml, cli.rs                     | 메타데이터, `--version`, `env!`, MSRV                     |
| 12-4 | (명령)                                 | `cargo install`, `--locked`, 설치 위치                    |
| 12-5 | Cargo.toml, source.rs                  | SemVer, `#[non_exhaustive]`, git 태그                     |
| 12-6 | Cargo.toml                             | TLS를 rustls 하나로 통일 (Linux에서 OpenSSL 불필요)       |
| 덤   | (git, GitHub)                          | 바이너리 배포 방식, 커밋 작성자 정리, 계정 두 개, 공개 저장소 |
| 12-7 | .github/workflows/ci.yml               | GitHub Actions CI: 3개 OS 테스트, MSRV                    |
| 12-8 | dist-workspace.toml, release.yml       | cargo-dist로 GitHub Release 자동 배포 (v0.2.1)            |

## 12-0: 의존성은 바이너리 안에 들어가나

```bash
otool -L target/debug/ticker-tui    # macOS: 실행할 때 불러오는 동적 라이브러리 목록
```

```
target/debug/ticker-tui (27MB):
    SystemConfiguration.framework
    Security.framework
    CoreFoundation.framework
    /usr/lib/libiconv.2.dylib
    /usr/lib/libSystem.B.dylib
```

- tokio, serde, reqwest, ratatui, clap, `ticker-core`는 목록에 **없다.** 전부 실행 파일 안에 들어 있다.
- Cargo는 의존성을 **소스부터** 컴파일해서(`.rlib`) 링커가 하나로 합친다. 이것을 **정적 링크**라고 한다. 처음 빌드가 오래 걸린 이유다.
- 합칠 때 **실제로 쓰는 코드만** 남긴다.
- 남은 5개는 macOS에 원래 있는 시스템 라이브러리다. `libSystem`(C 표준 라이브러리), `Security`(당시 native-tls의 TLS), `SystemConfiguration`/`CoreFoundation`(네트워크/프록시 설정 조회 등).

|                    | Java (Spring Boot)            | Rust                                  |
|--------------------|-------------------------------|---------------------------------------|
| 의존성 포함        | fat jar 안에 jar를 묶음       | 기계어로 실행 파일 하나에 합침        |
| 실행에 필요한 것   | **JVM**                       | OS만                                  |
| 안 쓰는 코드       | jar 통째로                    | 링크할 때 버림                        |
| 컨테이너           | JRE 이미지 (수백 MB)          | 거의 빈 이미지 + 바이너리             |

## 12-1: debug vs release

```bash
cargo build --release -p ticker-tui
ls -lh target/debug/ticker-tui target/release/ticker-tui
```

|                     | debug | release |
|---------------------|-------|---------|
| 크기                | 27MB  | **7.9MB** |
| 빌드 시간 (처음부터) | 짧음  | **33초** |

| 설정                  | debug        | release     |
|-----------------------|--------------|-------------|
| `opt-level`           | 0            | 3           |
| 디버그 정보           | **전부**     | 없음        |
| 정수 오버플로 검사    | 켜짐 (panic) | 꺼짐 (값이 한 바퀴 돎) |
| `debug_assert!`       | 실행         | 무시        |
| 증분 컴파일           | 켜짐         | 꺼짐        |

- 27MB의 대부분은 **디버그 정보**(기계어 ↔ 소스 줄, 변수 이름). 디버거와 IDE 중단점이 쓴다.
- release가 오래 걸리는 이유: ① 최적화 자체가 비싸다 (inline, 안 쓰는 코드 제거, 미리 계산) ② `target/release/`라는 별도 폴더라 **의존성을 전부 다시** 컴파일한다 ③ 증분 컴파일이 꺼져 있다.
- 같은 명령을 다시 실행하면 바뀐 게 없어서 바로 끝난다.
- 개발은 debug로 빠르게, 배포만 release.

## 12-2: `[profile.release]` 옵션 측정

옵션을 **하나씩만** 켜서 쟀다. profile은 workspace **루트** `Cargo.toml`에만 쓸 수 있다 (멤버에 쓰면 무시되고 경고).

| 옵션 (따로 켬)        | 크기     | 줄어든 양 | 빌드 시간 | 하는 일 / 대가                                            |
|-----------------------|----------|-----------|-----------|-----------------------------------------------------------|
| 기본                  | 7.9MB    |           | 33초      |                                                           |
| `lto = true`          | **6.1MB**| **-1.8MB**| **61초**  | 링크할 때 크레이트를 넘나들며 다시 최적화 / 링크가 느림   |
| `strip = true`        | 6.3MB    | -1.6MB    | 39초      | 함수 이름 표(심볼) 제거 / panic backtrace에 이름 없음     |
| `panic = "abort"`     | 6.4MB    | -1.5MB    | 20초      | 정리 코드(unwinding) 제거 / 아래 참고                     |
| `codegen-units = 1`   | 6.6MB    | -1.3MB    | 27초      | 쪼개지 않고 통째로 최적화 / 병렬 컴파일 안 됨             |
| `opt-level = "z"`     | 7.86MB   | 거의 없음 | 26초      | 크기 위주 최적화 / 실행이 느려질 수 있음                  |

- **lto**: 크레이트마다 따로 최적화하면 "다른 크레이트가 쓸지 모르니 남겨 두자"가 된다. 전체를 한꺼번에 보면 진짜 안 쓰는 코드를 훨씬 많이 버린다.
- **strip**: 제네릭이 타입마다 복사되면서(9단계 단형화) 함수 이름이 아주 많아 효과가 크다.
- **opt-level "z"**: 크기 대부분이 의존성 코드와 심볼이라 효과가 거의 없었다. 따로 재 보니 `"s"`(7.63MB)가 오히려 더 작았다. `ls -lh`는 7.86을 7.9로 반올림해 보여 줘서 처음엔 "안 줄었다"로 보였다.
- 빌드 시간은 profile을 바꿀 때마다 의존성을 전부 다시 컴파일하고 컴퓨터 상태에 따라 흔들려서 참고만 한다. 확실한 건 "lto가 눈에 띄게 느리다".

### 합치면 더해지지 않는다

| 조합                                    | 크기  | 빌드 시간 |
|-----------------------------------------|-------|-----------|
| strip + lto + codegen-units + abort     | 4.2MB | 58초      |
| strip + lto + codegen-units             | **4.8MB** | 44초  |

- 각각 줄어든 양을 더하면(1.8+1.6+1.5+1.3) 1.7MB가 나와야 하지만 4.2MB였다. 옵션들이 **같은 군살을 겹쳐서** 노린다. lto가 함수를 버리면 그 이름도 사라져 strip 몫이 줄고, lto와 codegen-units는 같은 방향이다.
- abort를 빼니 1.5MB가 아니라 0.6MB만 늘었다. unwinding 코드는 함수마다 붙는데, lto가 함수 수를 줄여 놓았기 때문이다.
- 조합은 **직접 재 봐야** 안다.

### `panic = "abort"`는 쓰지 않았다

- unwind(기본): spawn한 task에서 panic이 나면 그 task만 죽고 `JoinError`로 잡힌다. Drop도 실행된다.
- abort: **프로그램 전체가 즉시 종료**, Drop 없음.
- task를 나눠 둔 구조에서 1.5MB 때문에 포기할 일이 아니다.

### 크기와 속도를 같이

| 옵션                | 크기     | 실행 속도                      | 결론 |
|---------------------|----------|--------------------------------|------|
| `lto = true`        | ↓        | ↑ (크레이트 넘어 inline)       | 켬   |
| `codegen-units = 1` | ↓        | ↑                              | 켬   |
| `strip = true`      | ↓        | 영향 없음                      | 켬   |
| `opt-level`         | s/z가 작음 | **3이 가장 빠름**            | 3 (기본) |
| `panic = "abort"`   | ↓        | 아주 약간 ↑                    | 끔   |

- 더 가는 방법(이 프로젝트엔 안 씀): `-C target-cpu=native`(다른 컴퓨터에서 안 돌 수 있음), PGO(복잡, 네트워크 대기가 대부분이라 효과 없음), UPX 압축(실행 시 풀어서 느림, 백신 오탐).

### 개발용과 배포용 profile 나누기

```toml
[profile.release]      # 평소: 빠르게 빌드
strip = true

[profile.dist]         # 배포할 때만: 오래 걸려도 최대로
inherits = "release"
lto = true
codegen-units = 1
```

```bash
cargo build --profile dist -p ticker-tui    # 결과: target/dist/ticker-tui (4.8MB)
```

- `dist`는 12-8의 cargo-dist가 쓰는 profile 이름이기도 하다.
- profile을 나눈 **뒤에** 빌드하지 않으면 `target/release/`에는 예전 설정의 결과가 남아 있다. 어느 설정으로 만든 파일인지 확인해야 한다.

## 12-3: 메타데이터와 `--version`

```toml
# 루트 Cargo.toml
[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.88"
license = "MIT"

# crates/ticker-tui/Cargo.toml
[package]
name = "ticker-tui"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
description = "업비트, 바이낸스 시세를 보여 주는 터미널 앱"
```

- **`rust-version`** (MSRV): 빌드에 필요한 최소 Rust 버전. 낮은 버전으로 빌드하면 알아보기 힘든 문법 에러 대신 "1.88 이상 필요"라고 알려 준다. 1.88인 이유는 `tui.rs`의 `if .. && let Event::Key(key) = ..` (**let chain**)이 1.88에서 안정화됐기 때문이다.
- **`license`**: Rust 생태계는 `"MIT OR Apache-2.0"`이 가장 흔하다. `"MIT"`로 했다.
- clap의 `#[command(version, about)]`은 이 값을 쓴다. 필드 위 `///` 주석은 `--help`의 설명이 된다.

```
$ ticker-tui --version
ticker-tui 0.1.0

$ ticker-tui --help
업비트, 바이낸스 시세를 보여 주는 터미널 앱

Usage: ticker-tui [OPTIONS] [NAMES]...

Arguments:
  [NAMES]...  조회할 종목 (예: BTC ETH). 생략하면 BTC, ETH, XRP
```

### `0.1.0`은 어디서 오나: `env!`

```rust
println!("{}", env!("CARGO_PKG_VERSION")); // 컴파일 후에는 println!("{}", "0.1.0")과 같다
```

- Cargo는 컴파일할 때 `CARGO_PKG_VERSION`, `CARGO_PKG_DESCRIPTION` 같은 **환경 변수**를 설정한다.
- `env!`는 **컴파일할 때** 그 값을 읽어 문자열 상수로 박아 넣는다. 실행 파일에 `Cargo.toml`이 들어 있는 게 아니다.
- 실행할 때 읽는 `std::env::var`(Java `System.getenv`)와 다르다.

### 함정: description만 바꾸면 다시 빌드되지 않았다

- description을 추가했는데 `--help`에 안 나왔다. `cargo build -v`를 보니 `Fresh ticker-tui`, 즉 바뀐 게 없다고 판단해 예전 바이너리를 썼다.
- `main.rs`를 `touch`(내용 그대로, 수정 시간만 갱신)하니 다시 빌드되고 설명이 나왔다.
- 값이 **빌드할 때** 박히니, 다시 빌드되지 않으면 예전 값이 남는다.

## 12-4: `cargo install`

```bash
cargo install --path crates/ticker-tui --locked
which ticker-tui          # ~/.cargo/bin/ticker-tui
cargo install --list
cargo uninstall ticker-tui
```

- `cargo install` = **release 빌드 + `~/.cargo/bin`에 복사**. 빌드를 포함하므로 방금 고친 `--help`가 들어 있었다.
- 기본 profile은 **release**. 그래서 strip만 켠 6.3MB가 설치됐다. 설치 파일과 `target/release/ticker-tui`를 `cmp`로 비교하니 완전히 같았다.
- `--path`로 로컬 폴더를 설치하면 workspace의 `target/`을 그대로 쓴다.
- `--profile dist`를 붙이면 4.8MB짜리가 설치된다.
- **`--locked`**: `cargo install`은 기본적으로 **`Cargo.lock`을 무시하고** 의존성의 최신 호환 버전을 새로 고른다. `--locked`는 lock 파일 그대로 빌드한다. npm의 `npm install`과 `npm ci`의 차이와 비슷하다.
- `~/.cargo/bin`은 rustup 설치 때 PATH에 추가된다. npm 전역 설치 폴더와 같은 역할.

### 설치가 아주 빨랐던 이유

- Cargo는 **profile 설정마다 빌드 결과를 따로 보관**한다. `target/release/deps`에 tokio의 `.rlib`이 9개 있었다. 12-2에서 옵션을 바꿀 때마다 하나씩 쌓였고, 파일 이름의 해시에 설정이 반영돼 서로 덮어쓰지 않는다.
- "release + strip만" 설정은 12-2 ①번 측정 때 이미 빌드해 둔 의존성이 있어서 재사용했다. 수정한 `ticker-tui` 크레이트만 다시 컴파일했다.
- 그래서 `target/`이 금방 커진다. `cargo clean`으로 지울 수 있다.

## 12-5: 버전 관리 (SemVer)

| 올리는 자리                 | 언제                              | 예                      |
|-----------------------------|-----------------------------------|-------------------------|
| MAJOR `1.0.0 → 2.0.0`       | 기존 사용자 코드가 **깨지는** 변경 | 공개 함수 삭제, 인자 변경 |
| MINOR `1.0.0 → 1.1.0`       | 깨지지 않는 기능 추가             | 공개 함수 추가          |
| PATCH `1.0.0 → 1.0.1`       | 버그 수정                          |                         |

- **`0.x`는 한 자리씩 밀린다.** `0.1 → 0.2`가 깨지는 변경, `0.1.0 → 0.1.1`이 깨지지 않는 변경.

### `Cargo.toml`의 버전은 "범위"다

| 적은 것                         | 허용 범위                         |
|---------------------------------|-----------------------------------|
| `anyhow = "1.0.104"`            | `1.0.104` 이상, `2.0.0` 미만      |
| `tokio-tungstenite = "0.30.0"`  | `0.30.0` 이상, **`0.31.0` 미만**  |

- 그래서 `cargo update`를 해도 0.31로 저절로 올라가지 않는다. 그 범위에서 실제로 고른 버전은 `Cargo.lock`에 적힌다.

### 라이브러리와 앱의 기준

|                         | 버전이 약속하는 것  | "깨진다"                      |
|-------------------------|---------------------|-------------------------------|
| `ticker-core` (라이브러리) | 공개 API (`pub`)  | 사용자 코드가 컴파일 안 됨     |
| `ticker-tui` (앱)       | 사용자가 겪는 동작  | 쓰던 명령/옵션이 안 됨         |

### enum에 갈래를 추가하는 것도 깨지는 변경이다

```rust
// 사용자 코드: FetchError를 match로 전부 처리
match e {
    FetchError::Parse(_) => ..,
    FetchError::UnsupportedSymbol(_) => ..,
    FetchError::Http(_) => ..,
    FetchError::UnknownSymbol(_) => ..,
}
```

- 11단계에서 `WebSocket`, `Invalid` 갈래를 **추가만** 했는데 이 코드는 E0004로 깨진다 (7단계: match는 모든 경우를 다뤄야 함). Java는 enum 값을 추가해도 `switch`가 안 깨져서 감각이 다르다.

```rust
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum FetchError { .. }
```

- "나중에 갈래가 더 생길 수 있다"는 선언. **다른 크레이트**의 match는 `_` 갈래가 필수가 되고, 그 대가로 갈래를 추가해도 안 깨진다.
- `#[non_exhaustive]`를 붙이는 것 **자체**도 깨지는 변경이다.
- 그래서 11단계 변경(갈래 추가, `non_exhaustive`)은 → **`0.2.0`**. `1.0.0`은 "API가 안정됐다"는 선언이라 아직 이르다.
- 우리 `main.rs`는 안 깨졌다. `matches!(x, 패턴)`은 `match x { 패턴 => true, _ => false }`라서 `_`가 이미 있다.

### 순서: 버전 수정 → 커밋 → 태그

처음에는 `#[non_exhaustive]`만 커밋하고 태그 `v0.2.0`을 붙여서, 태그 시점의 `Cargo.toml`이 `0.1.0`이었다. 그 태그로 빌드하면 `--version`이 0.1.0이 나온다.

```bash
# Cargo.toml version = "0.2.0" 수정
cargo build                         # Cargo.lock의 우리 패키지 버전도 갱신
git commit ..                       # Cargo.toml, Cargo.lock
git tag -f v0.2.0                   # 아직 push 전이라 태그를 옮길 수 있음
git show v0.2.0:Cargo.toml | grep "^version"
```

- **push한 태그는 옮기지 않는다.** 남이 이미 받아 갔을 수 있다.
- 반복 작업을 줄이는 도구: `cargo-release`(`cargo release patch --execute`로 버전, 커밋, 태그, push), `release-plz`(버전 올리는 PR 자동 생성), `cargo set-version --bump patch`.

## 12-6: TLS를 rustls 하나로

의존성 트리를 보니 TLS 라이브러리가 **두 벌**이었다.

```
reqwest (REST)                → rustls + aws-lc-rs   (0.13부터 기본값이 rustls)
tokio-tungstenite (WebSocket) → native-tls           (macOS: Security.framework, Linux: OpenSSL)
```

```toml
tokio-tungstenite = { version = "0.30.0", features = ["rustls-tls-native-roots"] }
```

- `native-roots`: 신뢰할 인증 기관 목록을 OS에서 읽는다. reqwest도 OS 목록을 쓰니 같은 기준이 된다.
- 11-11에서 rustls 기능이 panic했던 건 tokio-tungstenite만 있는 임시 프로젝트였기 때문이다. rustls는 암호화 엔진(`aws-lc-rs`나 `ring`)이 **정확히 하나** 켜져 있어야 자동으로 고른다. workspace에서는 reqwest가 `aws-lc-rs`를 이미 켜 두었고, 같은 크레이트의 기능은 합쳐지므로 그대로 쓴다.
- 이 설정은 "reqwest가 aws-lc-rs를 켜 준다"는 사실에 **기대고** 있다. reqwest를 빼면 panic이 다시 날 수 있다.

### 결과: 크기는 조금 늘었다

```
이전 (native-tls): 5,032,688 bytes
지금 (rustls):     5,081,552 bytes   (+48KB, ls -lh로는 둘 다 4.8MB)
```

- native-tls는 macOS에서 **얇은 껍데기**였다. 실제 암호화는 OS(Security.framework) 안에 있다. 빼도 줄어드는 게 적다.
- rustls 쪽은 WebSocket 연결 부분(tokio-rustls)과 OS 인증서를 읽는 부분이 새로 붙었다.
- `otool -L`에 Security.framework가 남은 건 이번엔 **인증서 목록을 읽기 위해서**다.

### 진짜 목적: Linux

```bash
cargo tree -p ticker-tui --target x86_64-unknown-linux-gnu -i openssl-sys
```

```
[이전] openssl-sys ← native-tls ← tokio-native-tls ← tokio-tungstenite ← ticker-core ← ticker-tui
[지금] openssl-sys 없음
```

|                | 이전                                   | 지금             |
|----------------|----------------------------------------|------------------|
| Linux 빌드     | OpenSSL 개발 헤더 필요                 | 필요 없음        |
| Linux 실행     | 서버에 `libssl.so`가 있어야 함         | 필요 없음        |
| TLS 라이브러리 | 두 벌                                  | rustls 하나      |

- 동작이 바뀌지 않는 내부 변경이라 PATCH → **`0.2.1`**.
- 12-2의 `opt-level = "z"`처럼 짐작("줄어들겠지")보다 측정이 정확했다.

## 덤: 바이너리는 어떻게 배포하나

### `cargo install`은 Rust 개발자용

- crates.io에 올리는 건 **기계어가 아니라 소스**다. `cargo install`은 받는 사람 컴퓨터에서 의존성까지 컴파일하므로 Rust가 있어야 한다.
- crates.io에 한 번 올리면 **삭제할 수 없다** (yank만 가능). 이번엔 올리지 않았다.

### 기계어는 OS와 CPU마다 따로

```
host: aarch64-apple-darwin
target/dist/ticker-tui: Mach-O 64-bit executable arm64
```

| target triple                  | 대상                         |
|--------------------------------|------------------------------|
| `aarch64-apple-darwin`         | Apple Silicon Mac            |
| `x86_64-apple-darwin`          | Intel Mac                    |
| `x86_64-unknown-linux-gnu`     | 일반 Linux (glibc)           |
| `x86_64-unknown-linux-musl`    | Linux, 완전 정적             |
| `aarch64-unknown-linux-gnu`    | ARM Linux (Graviton 등)      |
| `x86_64-pc-windows-msvc`       | Windows                      |

- Java는 바이트코드 하나를 각 OS의 JVM이 실행한다. Rust는 조합마다 빌드해야 한다.
- 크로스 컴파일: Mac에서 Intel Mac용은 쉽다, Linux용은 링커가 필요하다(`cargo zigbuild`, `cross`), Windows용은 어렵다. 그래서 CI에서 **OS별 서버로 각자 빌드**하는 방식을 많이 쓴다.
- OS별 주의: macOS는 브라우저로 받은 서명 없는 파일을 Gatekeeper가 막는다(서명 + 공증 필요, `curl | sh`나 Homebrew로 받으면 해당 없음). Linux `-gnu`는 더 오래된 glibc에서 안 돌 수 있다(그래서 musl). Windows는 SmartScreen 경고.

### 배포 채널과 업데이트

| 받는 방법                 | Rust 필요 | 버전 기록      | 업데이트                         |
|---------------------------|-----------|----------------|----------------------------------|
| GitHub Release 파일 직접  | X         | 없음           | 수동, 또는 앱의 자체 업데이트 기능 |
| 설치 스크립트 (`curl \| sh`) | X      | receipt 파일   | 함께 설치한 updater              |
| Homebrew, apt, Scoop      | X         | 매니저가 기록  | `brew upgrade` 등                |
| `cargo install`           | O         | `.crates.toml` | 다시 `cargo install`             |
| `cargo binstall`          | cargo만   |                | Release의 바이너리를 받아 설치   |

- 패키지 매니저의 업데이트는 **만든 사람이 그 채널에 새 버전을 올려야** 동작한다. Homebrew는 formula(version, url, sha256)를 고쳐야 하고, 개인 프로젝트는 tap 저장소를 쓴다.
- 자체 업데이트의 원리: 내 버전(`env!("CARGO_PKG_VERSION")`)과 GitHub API의 최신 태그를 SemVer로 비교 → 내 target triple에 맞는 파일로 교체. `self_update`, `axoupdater` 크레이트.

### GitHub Release

- **git 태그**는 git 기능(커밋에 붙인 이름표), **Release**는 GitHub 기능(태그 위의 배포 페이지: 제목, 설명, **첨부 파일**).
- 다운로드 주소가 일정하다: `.../releases/download/v0.2.1/파일`, `.../releases/latest/download/파일`. 설치 스크립트, Homebrew, updater가 이 규칙을 쓴다.
- 비용 (2026-12 확인, 바뀔 수 있음):

| 항목                                   | 공개 저장소 | 비공개 저장소                          |
|----------------------------------------|-------------|----------------------------------------|
| Release 파일 저장, 다운로드            | 무료 (파일당 크기 제한만) | 동일                     |
| Actions 실행 시간 (기본 서버)          | 무료        | Free 2,000분, Team 3,000분/월 (조직 합산) |
| artifact + Packages 저장 공간          | 무료        | Team 2GB (조직 합산), 기본 90일 보관   |
| Actions cache                          | 저장소당 10GB, 7일 미사용 시 삭제 | 동일             |

- 바이너리는 저장소에 커밋하지 말고 Release에 올린다.

## 덤: 공개 저장소에 올리기 전에

### 커밋 작성자 정리

- 모든 커밋에 회사 이메일이 작성자로 기록돼 있었다. 공개 저장소에 올리면 누구나 `git log`로 본다.

```bash
git config user.name "새 이름"            # --global 없이: 이 저장소만
git config user.email "새 이메일"

git filter-branch -f --env-filter '
  export GIT_AUTHOR_NAME="새 이름";  export GIT_AUTHOR_EMAIL="새 이메일";
  export GIT_COMMITTER_NAME="$GIT_AUTHOR_NAME"; export GIT_COMMITTER_EMAIL="$GIT_AUTHOR_EMAIL"' \
  --tag-name-filter cat -- --all

git log --all --format='%an <%ae> | %cn <%ce>' | sort | uniq -c   # 확인
git update-ref -d refs/original/refs/heads/master                 # 백업 삭제
git for-each-ref refs/original                                     # 비었는지 확인
```

- 커밋에는 **author**(작성자)와 **committer**(커밋 만든 사람) 둘이 기록된다. 둘 다 바꾼다.
- 해시가 전부 바뀐다. **push 전**이라 가능했다.
- filter-branch는 원본을 `refs/original/`에 백업한다. 다시 실행하려면 `-f`. 백업(태그 백업 포함)에 옛 정보가 남아 있으니 확인 후 지운다.
- 실수: 이메일 끝 `.com`을 빠뜨려서 한 번 더 실행했다. GitHub이 커밋을 계정과 연결하지 못한다.
- 실제 이메일 대신 GitHub의 noreply 주소를 쓸 수도 있다.

### 그 밖에

- 브랜치 이름 변경: `git branch -m master main`. 앞으로는 `git config --global init.defaultBranch main`.
- 새 저장소 화면에서 README, .gitignore, license를 체크하면 GitHub에 첫 커밋이 생겨 로컬과 충돌한다. 모두 끄고 만든 뒤 push했다. LICENSE는 나중에 GitHub 화면의 템플릿으로 추가하고 `git pull`.
- **hash algorithm**: git은 모든 객체를 해시로 구분한다. SHA-1(기본, 충돌 감지 강화판)과 SHA-256(Preview). 둘은 **호환되지 않고** 로컬 저장소가 `sha1`(`git rev-parse --show-object-format`)이라 SHA-1을 골랐다. 만든 뒤 못 바꾼다.

### 계정 두 개 (회사, 개인)

```
remote: Permission to DOIF-Dobby/ticker-tui.git denied to (회사 계정).
fatal: ... error: 403
```

- `https://` push는 **macOS 키체인에 저장된 계정**(`credential.helper osxkeychain`)을 쓴다. 거기에 회사 계정이 있었다.
- `user.name`/`user.email`은 커밋의 **이름표**일 뿐 로그인과 무관하다.
- `~/.ssh/config`에 개인 계정용 별명이 이미 있었다.

```
Host github.com-dobby
    HostName github.com
    User git
    IdentityFile ~/.ssh/id_rsa_dobby
```

```bash
ssh -T git@github.com-dobby     # Hi DOIF-Dobby! ...
git remote set-url origin git@github.com-dobby:DOIF-Dobby/ticker-tui.git
git push -u origin main
git push origin v0.2.0          # 태그는 따로 push해야 올라간다
```

| 주소                          | 쓰는 계정                       |
|-------------------------------|---------------------------------|
| `https://github.com/..`       | 키체인 계정                     |
| `git@github.com:..`           | 기본 SSH 키                     |
| `git@github.com-dobby:..`     | `id_rsa_dobby` → 개인 계정      |

- `gh auth login`은 **SSH**를 골랐다. HTTPS를 고르고 "Authenticate Git with your GitHub credentials"를 수락하면 git의 HTTPS 인증이 gh 계정으로 바뀌어, 회사 저장소에서 반대로 403이 날 수 있다.
- gh는 원격 주소의 SSH 별명을 못 알아볼 수 있어서 `-R DOIF-Dobby/ticker-tui`로 저장소를 지정했다.

## 12-7: GitHub Actions CI

`.github/workflows/ci.yml`:

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:

env:
  CARGO_TERM_COLOR: always

jobs:
  lint:
    name: fmt + clippy
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v5
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --all-targets -- -D warnings

  test:
    name: test (${{ matrix.os }})
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v5
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - run: cargo test --workspace --locked

  msrv:
    name: MSRV (1.88)
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v5
      - uses: dtolnay/rust-toolchain@1.88
      - uses: Swatinem/rust-cache@v2
      - run: cargo check --workspace --all-targets --locked
```

- `uses:` 남이 만든 Action을 가져다 쓴다(의존성과 같은 개념). `run:` 셸 명령.
- `rust-cache`: `target/`과 받은 크레이트를 캐시. 12-4의 "빌드 결과 재사용"을 CI에서.
- `-- -D warnings`: clippy 경고를 에러로. 경고가 쌓이지 않게.
- `fail-fast: false`: 한 OS가 실패해도 나머지를 끝까지 돌려 어디서 깨지는지 다 본다.

```
✓ fmt + clippy          57s
✓ test (ubuntu-latest)  59s
✓ test (macos-latest)   1m54s
✓ test (windows-latest) 2m56s
✓ MSRV (1.88)           1m15s
```

- 예상대로 Windows, MSRV 모두 통과. Windows가 바로 된 건 OpenSSL이 필요 없고(12-6) crossterm이 Windows를 지원하기 때문이다.
- MSRV 통과 = `rust-version = "1.88"`이 **사실로 확인**됐다. 의존성이 더 최신 Rust를 요구하게 되면 이 job이 알려 준다.
- 테스트는 네트워크를 쓰지 않는다. Windows에서 컴파일과 로직은 확인했지만 실제 WebSocket 연결까지 확인한 건 아니다.
- 캐시 효과: 전체 실행 **3분 0초 → 1분 14초** (두 번째 push).

```bash
gh run list -R DOIF-Dobby/ticker-tui
gh run watch -R DOIF-Dobby/ticker-tui
gh run view --log-failed -R DOIF-Dobby/ticker-tui
```

## 12-8: cargo-dist로 자동 배포

cargo-dist는 "태그 하나 push하면 배포가 끝나도록" 배포 과정을 자동화한다. Go의 GoReleaser, Java의 JReleaser와 같은 역할이다.

```bash
cargo install cargo-dist --locked    # 실행 파일 이름은 dist (0.34.0)
dist init
```

| 질문                          | 선택                                               |
|-------------------------------|----------------------------------------------------|
| platforms                     | 기본 5개 (Apple Silicon/Intel Mac, x64/ARM64 Linux, x64 Windows) |
| GitHub CI and Releases        | yes                                                |
| installers                    | shell, powershell                                  |
| updater program               | no (첫 배포는 단순하게)                            |

- musl은 aws-lc-rs(C 코드) 때문에 설정이 더 필요할 수 있어 뺐다.

### 생성된 파일

```toml
# dist-workspace.toml
[workspace]
members = ["cargo:."]

[dist]
cargo-dist-version = "0.34.0"
ci = "github"
installers = ["shell", "powershell"]
targets = ["aarch64-apple-darwin", "aarch64-unknown-linux-gnu", "x86_64-apple-darwin", "x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"]
install-path = "CARGO_HOME"
install-updater = false
```

- `.github/workflows/release.yml` (자동 생성, 직접 고치지 않음): `1.2.3` 형태가 들어간 **태그 push**에서만 실행. `permissions: contents: write`. plan → build → 설치 스크립트 → `gh release create`.
- **`Cargo.toml`은 건드리지 않았다.** cargo-dist는 `cargo build --profile dist`로 빌드하는데, 12-2에서 같은 이름의 profile을 만들어 둬서 그대로 썼다 (없으면 `dist init`이 추가한다).

```bash
dist plan
```

```
announcing v0.2.1
  ticker-tui 0.2.1
    ticker-tui-installer.sh / .ps1
    sha256.sum, source.tar.gz
    ticker-tui-aarch64-apple-darwin.tar.xz     [bin] ticker-tui  [misc] LICENSE, README.md
    ... (5개 target)
    ticker-tui-x86_64-pc-windows-msvc.zip      [bin] ticker-tui.exe
```

- `ticker-core`는 실행 파일이 없어 자동으로 빠졌다.
- target마다 **해당 OS/CPU의 진짜 서버**에서 빌드한다(macos-15, macos-15-intel, ubuntu-22.04, ubuntu-22.04-arm, windows-2022). 크로스 컴파일이 없다.

### 배포 절차

| 순서 | 할 일                         | 이유                                            |
|------|-------------------------------|-------------------------------------------------|
| 1    | `Cargo.toml` 버전 올리기      | dist는 태그와 `Cargo.toml` 버전이 같아야 배포한다 |
| 2    | `cargo build`                 | `Cargo.lock` 버전 맞추기 (CI가 `--locked`)      |
| 3    | `dist plan`                   | 새 버전으로 나오는지                            |
| 4    | 커밋, `main` push             |                                                 |
| 5    | CI 통과 확인                  | 깨진 코드를 배포하지 않기                       |
| 6    | 태그 push                     | **실제 배포.** 되돌리기 어려우니 마지막에       |

- `v0.2.0`은 이미 push해서 옮길 수 없어 `v0.2.1`로 배포했다.
- README에는 **버전을 적지 않기로** 했다. 설치 스크립트는 `releases/latest`를 쓰고, `cargo install --git`은 `main`에서 설치한다. 그러면 배포 때 고칠 곳은 `Cargo.toml` 버전 하나다.

### 결과

```
✓ plan                                    16s
✓ build (aarch64-unknown-linux-gnu)       1m43s
✓ build (x86_64-unknown-linux-gnu)        2m5s
✓ build (aarch64-apple-darwin)            3m28s
✓ build (x86_64-pc-windows-msvc)          3m57s
✓ build (x86_64-apple-darwin)             5m52s   ← Intel Mac 서버가 가장 느림
✓ build-global-artifacts                  10s
✓ host                                    21s
✓ announce                                4s
```

```
building aarch64-apple-darwin target, using cargo profile dist --workspace
Finished `dist` profile [optimized] target(s) in 2m 59s
```

| 파일                                          | 크기   |
|-----------------------------------------------|--------|
| `ticker-tui-aarch64-apple-darwin.tar.xz`      | 1.76MB |
| `ticker-tui-aarch64-unknown-linux-gnu.tar.xz` | 1.79MB |
| `ticker-tui-x86_64-apple-darwin.tar.xz`       | 1.98MB |
| `ticker-tui-x86_64-unknown-linux-gnu.tar.xz`  | 2.01MB |
| `ticker-tui-x86_64-pc-windows-msvc.zip`       | 2.67MB |
| `ticker-tui-installer.sh` / `.ps1`            | 60KB / 22KB |

- 4.8MB 바이너리가 xz로 약 1.76MB. Windows는 xz를 풀 기본 도구가 없어서 압축률이 낮은 zip을 쓴다.

### 설치 스크립트가 하는 일

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/DOIF-Dobby/ticker-tui/releases/latest/download/ticker-tui-installer.sh | sh
```

1. OS와 CPU를 판단해 맞는 파일을 Release에서 받는다.
2. `$CARGO_HOME/bin` (없으면 `~/.cargo/bin`)에 설치한다. `cargo install`과 같은 위치다.
3. 설치 기록(receipt)을 `~/.config/ticker-tui/ticker-tui-receipt.json`에 남긴다.
4. 설치 폴더가 이미 PATH에 있으면 **아무것도 안 건드린다.** 없을 때만 `~/.cargo/env`를 만들고 `.profile`, `.zshrc` 등에 불러오는 줄을 추가한다. `INSTALLER_NO_MODIFY_PATH=1`로 막을 수 있다.

- `cargo install`로 깔린 게 있으면 먼저 `cargo uninstall`한다. 파일은 덮어써지지만 cargo의 설치 목록(`~/.cargo/.crates.toml`)에 기록이 남는다.
- 스크립트로 설치한 건 `cargo uninstall`이 모른다. `rm ~/.cargo/bin/ticker-tui`, `rm -r ~/.config/ticker-tui`로 지운다.

### `install-updater = true`면

- 설치 스크립트가 `ticker-tui-update`(axoupdater)를 함께 설치한다. 실행하면 receipt를 읽고, GitHub의 최신 Release와 비교해서 새 버전이면 교체한다.
- 설치 스크립트로 설치한 경우에만 동작하고, 사용자가 직접 실행해야 한다.
- 켠 뒤 `dist init --yes`로 워크플로를 다시 맞춘다 (어긋나면 plan이 "out of date"로 실패).
- 시험하려면 Release가 두 번 필요하다: updater를 켠 v0.2.2를 설치 → v0.2.3 배포 → `ticker-tui-update`.

## 정리: Java/Kotlin/TypeScript와 비교

|                         | Java/Kotlin/TS                          | Rust                                              |
|-------------------------|-----------------------------------------|---------------------------------------------------|
| 배포 산출물             | jar (JVM 필요), Node 스크립트 (Node 필요) | 플랫폼별 실행 파일 (OS만 필요)                  |
| 의존성 포함             | fat jar, node_modules                   | 정적 링크                                         |
| 빌드 모드               | (JIT가 실행 중 최적화)                  | debug / release / 사용자 정의 profile             |
| 버전 정보를 코드에서    | `MANIFEST.MF`, `package.json` 읽기      | `env!("CARGO_PKG_VERSION")` (컴파일 때 박힘)      |
| 의존성 버전 범위        | Gradle 동적 버전, npm `^`               | `"1.0.104"` = `^1.0.104` (0.x는 한 자리 밀림)     |
| lock 그대로 설치        | `npm ci`                                | `--locked`                                        |
| 전역 설치               | `npm i -g`                              | `cargo install` → `~/.cargo/bin`                  |
| enum 값 추가            | 기존 `switch` 안 깨짐                   | match가 깨짐 → `#[non_exhaustive]`                |
| 배포 자동화             | JReleaser, GoReleaser(Go)               | cargo-dist                                        |
| 중앙 저장소             | Maven Central, npm registry             | crates.io (소스), 바이너리는 GitHub Release       |
