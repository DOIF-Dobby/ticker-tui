# 0단계: 프로젝트 시작

## Cargo

| Rust                                  | Java/Gradle, Node                                 |
|---------------------------------------|---------------------------------------------------|
| `Cargo.toml`                          | `build.gradle.kts` + `package.json`               |
| `Cargo.lock`                          | `pnpm-lock.yaml` (바이너리 프로젝트면 git에 커밋) |
| `target/`                             | `build/`                                          |
| `cargo run` / `cargo build --release` | 개발용 빌드 실행 / 최적화된 배포용 빌드           |
| `cargo add clap --features derive`    | `pnpm add`, `implementation(...)` 추가            |

## 매크로

- 이름 뒤에 `!`가 붙으면 매크로다 (`println!`, `vec!`, `format!`, `todo!`).
- **컴파일 시점에 코드를 생성**한다. Lombok과 비슷한 느낌이다.
- `println!`이 함수가 아닌 이유: Rust 함수는 가변 인자가 없고, 매크로는 포맷 문자열과 인자 개수를 **컴파일 시점에 검사**할 수 있다.
