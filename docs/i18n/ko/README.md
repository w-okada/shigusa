# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · 한국어 · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**AI 요원에게 얼굴을 주세요.**

Shigusa은 단일 일러스트에서 2D 아바타를 애니메이션하는 경량 비디오 서버입니다. 음성 조수는 말하는 동안 입술을 움직이고 듣는 동안 표정을 바꿀 수 있습니다.

**하나의 서버는 CPU만 사용하여 여러 세션을 스트리밍할 수 있습니다.** 각 WebSocket 연결은 자신의 아바타를 제어합니다. 다른 사용자는 동일한 캐릭터 또는 다른 캐릭터와 동시에 이야기 할 수 있습니다.

앱은 WebSocket 을 통해 렌더링된 비디오를 수신합니다. 브라우저 디스플레이를 위해 **JPEG**을 사용하거나 WebRTC 비디오 입력을 위해 **I420**를 사용합니다.

[다운로드](#download) · [서버 시작](#start) · [사용자 가이드 보기](guide.md) · [캐릭터 만들기](#create) · [TypeScript SDK](#developers)

![4개의 문자와 표현과 머리 움직임을 위한 컨트롤을 보여주는 Shigusa 뷰어](../../viewer.png)

## 무엇을 만들 수 있습니까?

| 사용 사례 | 작동 방법 |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI 리셉션 스태프 또는 언어 튜터 | 아바타의 입을 음성과 일치시키고 WebRTC 를 통해 발신자에게 오디오 및 비디오를 보냅니다. |
| 웹 사이트 가이드 | 브라우저에서 들어오는 JPEG 프레임을 표시합니다. Shigusa은 서버에서 자산과 렌더링을 처리합니다. |
| AI 요원들의 대화 | 캐릭터당 하나의 WebSocket을 엽니다. 스피커의 입을 애니메이션하고 청취자를 스피커로 돌립니다. |

## 스트리밍 작동 방식

일러스트 또는 텍스트 프롬프트에서 한 번만 캐릭터를 생성합니다. 스트리밍 중에 Rust 렌더러는 GPU 또는 생성적 AI 호출 없이 CPU에서 실행됩니다.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG**은 대역폭을 줄이기 위해 프레임을 압축한다. 이것은 브라우저 뷰어의 기본값입니다.
- **I420**은 압축되지 않은 비디오를 보냅니다. JPEG 디코딩 또는 색상 변환 없이 프레임을 호환 가능한 WebRTC 비디오 소스로 직접 전송합니다. 최상의 결과를 얻으려면 봇과 Shigusa을 동일한 시스템에서 실행하여 높은 대역폭 트래픽을 로컬로 유지하십시오.

봇은 비디오와 오디오를 동기화하고 LiveKit SDK 와 같은 WebRTC 클라이언트를 통해 발신자에게 스트림을 보냅니다.

### 4개의 동시 세션으로 CPU 사용

Core i9-14900KF에서, 모든 네 개의 연결은 「いと」에 대한 데모와 함께 **30에 대해 fps에서 648 × 864**를 유지. 표는 4개의 연결에서 평균 서버 CPU 사용량을 보여줍니다.

| 형식 | 45° 활성화됨 | 사용하지 않음 (21° 제한) | CPU 감소 |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | 1.10 논리 CPU | 0.84 논리 CPU | 24% |
| I420 | 1.09 논리 CPU | 0.96 논리 CPU | 12% |

더 넓은 움직임을 위해 45° 회전을 활성화합니다. 대부분 전면을 향한 대화의 경우 CPU 사용량을 줄이기 위해 비활성화하십시오. [테스트 조건 및 단일 세션 결과](development.md#benchmarks)

<a id="download"></a>

## 다운로드

13 번들 문자 중 하나로 시작합니다. 개발 도구 또는 API 키가 필요하지 않습니다.

컴퓨터의 최신 빌드를 다운로드합니다. 개인 저장소의 경우 액세스 권한이 있는 GitHub 계정에 로그인합니다.

| 컴퓨터 | 다운로드 |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac (M 시리즈) | [Mac용 애플 실리콘][macos-arm64] |
| Mac （ Intel ） | [Mac를 위한 Intel 버전][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux (ARM 64 비트) | [Linux ARM64][linux-arm64] |

화면의 왼쪽 상단에 있는 Apple 메뉴에서 "이 Mac 정보 "를 선택하여 Mac 유형을 확인할 수 있습니다.

[GitHub 릴리스](https://github.com/w-okada/shigusa/releases)은 또한 이전 버전과 다운로드 확인을 위한 `SHA256SUMS` 파일을 제공합니다.

<a id="start"></a>

## 서버 시작

[Docker](../../docker.md)를 사용하려면 저장소 루트에서 `docker compose up --build`를 실행하고 3단계의 주소를 여세요.

1. 아카이브를 추출 ( Windows에 `.zip`, Mac와 Linux에 `.tar.gz`). `assets`과 `shigusa`(Windows의 `shigusa.exe`)를 모두 포함하는 폴더를 찾습니다.
2. 해당 위치에서 터미널을 열고 다음 명령 중 하나를 실행합니다.
3. 터미널을 열어 두세요. 브라우저에서 [http://127.0.0.1:8090/](http://127.0.0.1:8090/)을 방문합니다. 「いと」이 보이시죠 .

**Windows ( PowerShell )**

파일 탐색기 주소 표시줄에 `powershell`을 입력하고 Enter를 누릅니다.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac 및 Linux**

터미널에서 `cd`을 입력한 다음 공백을 입력합니다. 추출 된 폴더를 터미널로 드래그하고 Enter를 누릅니다.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

종료하려면 터미널에서 **Ctrl+C 편집**을 누릅니다. 다음 번에는 2 단계 로 시작합니다.

## 컨트롤을 시도해 보세요

대화 중에 캐릭터를 보려면 **데모**을 선택합니다. 마우스 제어로 돌아가려면 **포인터 따르기**을 선택합니다. 상단의 언어 메뉴를 사용하여 인터페이스를 변경하십시오.

| 목표 | 동작 |
| -------------------------- | --------------------------------------------------------------------------------- |
| 표현식 변경 | 표현식을 선택하거나 문자를 클릭하여 약 3초 동안 무작위 표현식을 생성합니다. |
| 확대 | 프레이밍 아래에서 얼굴을 선택하거나 마우스 휠을 사용합니다. |
| 이미지 이동 | 마우스 오른쪽 단추로 드래그합니다. 세로를 선택하여 보기를 재설정하십시오. |
| 걷기 | 전체 몸을 선택한 다음 장소에서 걷기 또는 앞으로 걷기(6 단계)를 선택합니다. |
| 여러 문자 보이기 | 보기 추가 를 선택하고 각 타일 상단에서 이름을 선택합니다. |

[캐릭터 미리보기 및 제어](guide.md) · [문자 저장 및 로드](guide.md#transfer) · [문제 해결](guide.md#troubleshooting)

<a id="create"></a>

## 캐릭터 만들기

[생성 도구 설정](guide.md#setup) , 생성을 선택하고 이미지 또는 텍스트를 제공합니다. **생성은 이미지와 텍스트를 Google로 보내고 Gemini API 요금을 부과합니다.**

[검사 및 수리](guide.md#inspect)을 사용하여 깜박임과 회전을 확인합니다. 원본을 유지하면서 복구 된 복사본을 저장합니다.

<a id="developers"></a>

## 개발자를 위한

Node.js 또는 TypeScript SDK 를 사용하여 브라우저에서 아바타를 제어합니다. 이 예제는 실행 중인 Shigusa 서버에 연결하고 미소짓는 아바타의 I420 프레임을 받습니다.

```ts
import { ShigusaClient } from "@shigusa/client";

const avatar = new ShigusaClient({
  url: "ws://127.0.0.1:8090/ws",
  format: "i420",
  width: 648, height: 864, fps: 30,
});

avatar.onFrame(frame => {
  // frame.payload contains one I420 frame.
  console.log(frame.width, frame.height, frame.payload.byteLength);
});

await avatar.connect();
avatar.setMode("manual");
avatar.setExpression("smile");
// Call avatar.close() when the call ends.
```

서버를 실행하지 않고 동일한 SDK을 사용하여 WebAssembly ( WASM ) 로 로컬 렌더링할 수도 있습니다.

- [소스에서 빌드하기](development.md#build) · [릴리스를 패키징](development.md#packaging)
- [TypeScript SDK 프로그램 다운로드][typescript] ( `shigusa-client.tgz` ) · [SDK 가이드](sdk.md)
- [WebSocket 및 WASM](development.md#typescript) · [비디오 프레임 포맷](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
