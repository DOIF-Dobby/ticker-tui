# ticker-tui로 배우는 Rust: 학습 정리

ticker-tui (업비트, 바이낸스 시세를 조회하는 CLI)를 만들면서 배운 내용을 단계별로 정리했다. Java/Kotlin/TypeScript와 비교한 내용을 함께 적었다.

| 단계 | 만든 것                                | 핵심 개념                                            |
|------|----------------------------------------|------------------------------------------------------|
| 0    | 프로젝트 생성                          | Cargo, 매크로                                        |
| 1    | 하드코딩된 시세 출력                   | struct, impl, 표현식, **소유권과 빌림**              |
| 2    | CLI 인자로 필터링, 정렬                | 외부 크레이트, Option, match, enum, 클로저, 슬라이스 |
| 3    | 업비트 API 연동                        | Result와 `?`, 트레잇, From, String과 &str            |
| 4    | 바이낸스 추가, 거래소 선택             | 트레잇 설계, TryFrom, 모듈 트리, `Box<dyn Trait>`    |
| 5    | `examples/` 실험 파일                  | move/clone/Copy, 빌림 규칙(NLL), 댕글링, 라이프타임  |
| 6    | 동시 조회(`-e all`), 주기적 갱신(`-w`) | async/await, tokio, `join!`, `spawn`, `Send`, `Arc`  |
| 7    | TUI 화면(`--tui`)                      | 채널, `Display`, turbofish, 모듈 공개 범위, 데이터 담는 enum |
| 8    | 에러 종류 구분(`FetchError`)           | 에러 enum, `From`과 `?`, `source()`, thiserror, `downcast_ref` |
| 9    | 단위 테스트, 가짜 거래소               | `#[test]`, `#[cfg(test)]`, 제네릭과 트레잇 바운드, 단형화 |
| 10   | 라이브러리 분리, workspace             | `lib.rs`, `pub use`, 통합 테스트, doc test, `Send` 약속, Cargo workspace |
| 11   | WebSocket 실시간 시세                  | `Arc`, `Mutex`, `RwLock`, 채널 vs 락, `HashMap`, Stream, serde_json, `Option`의 `?` |
| 12   | 빌드와 배포 (v0.2.1 릴리스)            | release profile, `env!`, SemVer, `#[non_exhaustive]`, rustls, GitHub Actions, cargo-dist |

## 단계별 정리

- [0단계: 프로젝트 시작](00-start.md)
- [1단계: struct로 시세 출력하기](01-struct-ownership.md)
- [2단계: CLI 인자로 필터링과 정렬](02-cli-option-match.md)
- [3단계: 업비트 API 연동](03-api-result-trait.md)
- [4단계: 트레잇으로 거래소 여러 개 지원하기](04-trait-dyn.md)
- [5단계: 소유권과 빌림 깊게 보기](05-ownership-borrowing.md)
- [6단계: 비동기 (async/await, tokio)](06-async-tokio.md)
- [7단계: TUI 화면 (ratatui, 채널)](07-tui.md)
- [8단계: 에러 타입 직접 만들기 (thiserror)](08-error-types.md)
- [9단계: 테스트와 제네릭](09-test-generics.md)
- [10단계: 라이브러리 분리와 workspace](10-lib-workspace.md)
- [11단계: 공유 상태와 WebSocket 실시간 시세](11-websocket-shared-state.md)
- [12단계: 빌드와 배포](12-release.md)
- [부록](99-appendix.md)
