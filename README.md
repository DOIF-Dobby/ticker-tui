# ticker-tui

업비트, 바이낸스 시세를 보여 주는 터미널 앱입니다. 한 번 조회하거나, 몇 초마다 갱신하거나, TUI 화면에서 실시간으로 볼 수 있습니다.

Rust를 처음 배우면서 만든 프로젝트이고, 단계별 학습 기록을 [docs/learning](docs/learning/README.md)에 정리해 두었습니다.

```
$ ticker-tui -e all -s change BTC ETH
ETH/KRW    1955000 (-0.05%)
BTC/KRW   63934000 (-0.43%)
BTC/USDT   47303.35 (-0.49%)
ETH/USDT    1445.91 (-2.35%)
```

## 기능

- 업비트(KRW 마켓), 바이낸스(USDT 마켓) 시세 조회
- 두 거래소 동시 조회 (`-e all`)
- 변동률순, 이름순 정렬과 역순 정렬
- 일정 간격으로 다시 조회 (`-w N`)
- TUI 화면 (`-t`)
  - 업비트: WebSocket으로 **실시간** 갱신
  - 바이낸스, 전체: REST로 주기적 갱신 (기본 3초)
  - 상승은 빨간색, 하락은 파란색

## 설치

### 설치 스크립트 (Rust 필요 없음)

macOS, Linux:

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/DOIF-Dobby/ticker-tui/releases/latest/download/ticker-tui-installer.sh | sh
```

Windows (PowerShell):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/DOIF-Dobby/ticker-tui/releases/latest/download/ticker-tui-installer.ps1 | iex"
```

미리 빌드된 바이너리를 받아 `~/.cargo/bin`에 설치합니다. 지원 플랫폼: macOS (Apple Silicon, Intel), Linux (x64, ARM64), Windows (x64). 파일을 직접 받으려면 [Releases](https://github.com/DOIF-Dobby/ticker-tui/releases) 페이지를 보세요.

### cargo로 설치

[Rust](https://rustup.rs) 1.88 이상이 필요합니다.

```bash
cargo install --git https://github.com/DOIF-Dobby/ticker-tui --locked ticker-tui
```

`main` 브랜치의 최신 코드로 설치됩니다. 특정 버전은 `--tag v<버전>`을 붙이세요. `~/.cargo/bin/ticker-tui`에 설치되고, 지우려면 `cargo uninstall ticker-tui`.

소스에서 직접 빌드하려면:

```bash
git clone https://github.com/DOIF-Dobby/ticker-tui.git
cd ticker-tui
cargo install --path crates/ticker-tui --locked
```

## 사용법

```
ticker-tui [OPTIONS] [NAMES]...
```

| 옵션 | 설명 |
|---|---|
| `[NAMES]...` | 조회할 종목 (예: `BTC ETH`). 생략하면 BTC, ETH, XRP |
| `-e, --exchange <upbit\|binance\|all>` | 거래소 (기본값: `upbit`) |
| `-s, --sort <change\|name>` | 정렬 순서 |
| `-r, --reverse` | 역순으로 정렬 (`--sort`와 함께 사용) |
| `-w, --watch <N>` | N초마다 다시 조회 |
| `-t, --tui` | TUI 화면으로 보기 |
| `-V, --version` | 버전 |
| `-h, --help` | 도움말 |

### 예

```bash
ticker-tui                       # 업비트 BTC, ETH, XRP
ticker-tui SOL DOGE              # 원하는 종목
ticker-tui -e binance BTC        # 바이낸스
ticker-tui -e all -s change      # 두 거래소, 변동률순
ticker-tui -w 5                  # 5초마다 갱신
ticker-tui -t                    # TUI, 업비트 실시간
ticker-tui -t -e binance -w 2    # TUI, 바이낸스 2초마다
```

### TUI 단축키

| 키 | 동작 |
|---|---|
| `c` | 변동률순 정렬 |
| `n` | 이름순 정렬 |
| `q` | 종료 |

## 구조

Cargo workspace에 패키지 두 개가 있습니다.

```
crates/
├── ticker-core/   시세를 가져오는 라이브러리 (업비트, 바이낸스, WebSocket)
└── ticker-tui/    CLI와 TUI 앱
```

| 패키지 | 주요 의존성 |
|---|---|
| `ticker-core` | reqwest, tokio-tungstenite (rustls), serde, thiserror |
| `ticker-tui` | clap, ratatui, tokio, anyhow |

## 개발

```bash
cargo tui                               # = cargo run -p ticker-tui -- --tui
cargo lint                              # = cargo clippy --workspace --all-targets
cargo test --workspace
cargo fmt --check
cargo build --profile dist -p ticker-tui   # 배포용 빌드 (lto, codegen-units = 1)
dist plan                                  # 릴리스 때 만들어질 파일 미리 보기 (cargo-dist)
```

### 릴리스

`Cargo.toml`의 버전을 올리고 커밋한 뒤 같은 버전의 태그를 push하면, [cargo-dist](https://github.com/axodotdev/cargo-dist)가 만든 [release 워크플로](.github/workflows/release.yml)가 플랫폼별로 빌드해서 GitHub Release에 올립니다.

```bash
git tag v<버전>
git push origin v<버전>
```

`cargo tui`, `cargo lint`는 [.cargo/config.toml](.cargo/config.toml)에 정의한 alias입니다.

예제는 `examples/` 폴더에 있습니다.

```bash
cargo run -p ticker-core --example upbit_ticker   # 업비트 WebSocket 시세를 계속 출력
```

## 알려진 한계

- 업비트 WebSocket은 없는 종목을 조용히 무시합니다. 없는 종목만 넣으면 TUI가 빈 화면으로 남습니다.
- WebSocket 연결이 끊기면 다시 연결하지 않습니다.

## 라이선스

[MIT](LICENSE)
