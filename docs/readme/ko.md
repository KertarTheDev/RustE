# RustE

[English](../../README.md) · [다른 언어](../../README.md#languages)

RustE는 도구를 사용하는 AI 에이전트를 만들고 실행할 수 있는 Rust 런타임입니다. 로컬 환경에서 쓰기 쉽게 설계했습니다. CLI로 에이전트를 실행하거나, SDK를 통해 Rust 애플리케이션에 런타임을 넣고 필요한 도구와 저장 방식을 직접 정할 수 있습니다.

## 무엇을 할 수 있나요?

- 작업 디렉터리, 시스템 프롬프트, 모델 엔드포인트, 사용할 도구를 하나의 프로필에 지정합니다. 터미널에서 적용될 권한을 확인하고 승인하면 같은 프로필을 대화형으로도, 터미널 없이도 실행할 수 있습니다.
- 에이전트가 프로젝트 파일의 목록을 보고, 내용을 읽고, 검색할 수 있습니다. 쓰기를 허용한 뒤에는 작업 공간 저널로 지원되는 변경을 되돌릴 수 있습니다.
- 로컬 MCP 도구를 파일 시스템 접근이 격리된 환경에서 실행할 수 있습니다. 네트워크에 직접 연결하려면 명시적으로 허용해야 하며, 연결 메타데이터는 비공개 보고서에 남습니다. 시작, 프로필 확인, 승인은 오프라인에서 할 수 있습니다.

## Linux에서 시작하기

[GitHub 릴리스](https://github.com/KertarTheDev/RustE/releases)에서 Linux x86-64 아카이브와 `SHA256SUMS`를 내려받으세요. v0.1.0 실행 파일에는 glibc 2.39 이상과 `openat2` 및 procfs를 지원하는 커널이 필요합니다. 내장 도구는 Bubblewrap이나 slirp4netns 없이 동작합니다.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

`ruste.toml`에서 `model.base_url`에는 OpenAI 호환 추론 서버의 주소를, `model.model`에는 모델 이름을 지정하세요. 같은 컴퓨터에서 서버를 실행한다면 `http://127.0.0.1:8080/v1`과 같은 주소를 쓸 수 있습니다. 서버에서 API 키를 요구하면 `RUSTE_API_KEY` 환경 변수를 설정하세요. 에이전트 지시 사항은 `SYSTEM.md`에 적습니다.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

승인 요청이 나오면 프로필을 확인하고 권한을 승인한 뒤 에이전트에게 작업을 요청하세요. 터미널 없이 실행하는 방법, 변경 취소, MCP 확장 요구 사항은 [영문 사용자 가이드](../user.md)에 나와 있습니다.

## Rust 애플리케이션에 통합하기

오프라인 SDK에는 라이브러리, 버전을 고정한 의존성, 독립적인 예제 애플리케이션이 들어 있습니다. SDK를 풀고 Rust 1.89 이상으로 다음 에코 예제를 실행해 보세요. 모델 서버 없이 살펴볼 수 있습니다.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[통합 가이드](../embedding.md) · [설정](../configuration.md) · [릴리스 절차](../release.md)

## 프로젝트와 지원

RustE는 MIT 라이선스로 배포합니다. Pi에서 가져온 구성 요소는 원래 저작권 표시와 출처를 유지합니다. 서드파티 의존성에는 각자의 라이선스가 적용됩니다.

[변경 내역](../../CHANGELOG.md) · [기여 방법](../../CONTRIBUTING.md) · [행동 강령](../../CODE_OF_CONDUCT.md) · [보안 취약점 신고](../../SECURITY.md) · [라이선스](../../LICENSE) · [출처와 저작권](../attribution.md)
