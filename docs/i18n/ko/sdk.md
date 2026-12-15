# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · 한국어 · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

WebSocket 배포와 WebAssembly (WASM) 로컬 렌더링을 위한 공통 TypeScript SDK입니다. Node.js 22 이상과 모듈 작업자를 지원하는 브라우저에서 사용할 수 있는 ESM 패키지입니다. 타입 정의와 WASM이 포함되어 있으며 실행 시 추가적인 npm 의존성이 없습니다.

## 프로그램에 포함

[GitHub Releases에서 최신 버전을 다운로드하십시오](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz)을 실행하고 `shigusa-client.tgz`를 응용 프로그램의 `package.json`과 같은 위치에 두십시오. Rust을 설치하거나 확장할 필요가 없습니다.

```sh
npm install ./shigusa-client.tgz
```

### 소스로부터 패키지 만들기

Rust과 Node.js 22 이상을 준비하고 Shigusa 저장소에서 실행합니다.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

생성된 `shigusa-client-0.3.0.tgz`을 애플리케이션 프로젝트에 복사하고 애플리케이션 측에서 설치합니다. npm 레지스트리에 공개할 필요가 없습니다.

```sh
npm install ./shigusa-client-0.3.0.tgz
```

같은 컴퓨터에서 개발하는 경우, SDK 측에서 `npm ci && npm run build`을 실행하고 애플리케이션 측에서 `npm install /path/to/shigusa/sdk/typescript`로도 사용할 수 있다. 소스를 변경한 후 SDK를 다시 빌드하십시오.

<a id="wasm"></a>

## WASM 로컬 렌더링

첨부된 `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/`을 프로그램의 `assets/ito/`로 복사합니다. SDK의 tgz는 캐릭터 자료를 포함하지 않습니다.

```ts
import { ShigusaClient } from "@shigusa/client";

const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", fps: 30,
});
avatar.onFrame(frame => console.log(frame.frameId, frame.payload.byteLength));
await avatar.connect();
avatar.setMode("demo");
// Call avatar.close() when done.
```

- Node.js의 상대 경로는 프로세스의 작업 디렉터리 기준입니다. `file:` URL과 HTTP( S) URL도 지정할 수 있습니다.
- 브라우저는 배포할 페이지를 기준으로 자료의 URL을 해결합니다. 정적 배포의 경우 `dist/`을 그대로 배치하고 `./dist/index.js`에서 가져옵니다. `worker.js`과 `shigusa.wasm`도 포함하십시오. 다른 위치의 WASM은 `wasmUrl`로 지정할 수 있습니다. 브라우저가 PNG 파일을 가져오기 때문에 공개 영역에 주의하십시오.
- `assets`은 `avatar.json`가 있는 디렉터리를 지정합니다. 디렉터리 이름 끝에 ID가 있습니다. 여러 개의 경우 `assets: { ito: "./assets/ito", other: "./assets/other" }`을 지정하고 `character` 또는 `setCharacter()`을 선택합니다. 연결할 때 모든 자료를 불러옵니다. 큰 경우 `timeoutMs`을 조정하십시오.
- WebSocket의 `url`는 생략합니다. 각 클라이언트는 하나의 전용 작업자를 시작하고 `close()`에서 종료합니다. WASM은 `threads: 1`, `simd: false`에 고정되어 있습니다. `processCpuPercent`은 `null`입니다. JPEG은 Rust의 jpeg- encoder를 사용하며, 네이티브 버전은 libjpeg- turbo를 사용합니다. 따라서 압축 결과는 다릅니다.

## 비디오 및 조작

WebSocket에서 서버를 시작합니다. `backend: "websocket"`은 생략할 수 있습니다.

```ts
import { ShigusaClient, type VideoFrame } from "@shigusa/client";

const avatar = new ShigusaClient({
  url: "ws://127.0.0.1:8090/ws",
  format: "i420",
  width: 648,
  height: 864,
  fps: 30,
  reconnect: true,
});

avatar.onError(console.error);
avatar.onDisconnect(error => console.warn(error.message));
avatar.onStats(stats => console.log(stats.fps, stats.dropped, avatar.droppedFrames));

const unsubscribe = avatar.onFrame((frame: VideoFrame) => {
  if (frame.format !== "i420") return;
  // Pass the frame to your app. Return the Promise for async work.
  console.log(frame.frameId, frame.timestampUs, frame.width, frame.height, frame.payload.length);
});

const hello = await avatar.connect();
console.log(hello.character, hello.expressions);
avatar.setMode("manual");
avatar.setExpression("smile");
avatar.setParam("headYaw", 1);    // Turn 45° to screen right when supported and enabled.
avatar.setParam("bodyYaw", 0.5);  // Turn the torso 22.5° to screen right.
avatar.setMouthShape("a");

// Call this when leaving the room.
function stop() {
  unsubscribe();
  avatar.close();
}
```

### 얼굴과 상체 방향

수동 모드에서는 `headYaw`과 `bodyYaw`를 별도로 지정할 수 있습니다. 왼쪽은 `-1`, 오른쪽은 `0`, 오른쪽은 `1`이다. 각각의 값은 정면을 기준으로 합니다. 예를 들어, 몸을 오른쪽으로 돌리고 얼굴만 앞으로 돌리려면 `avatar.setParam("headYaw", 0)`을 호출한다. 회전 중에도 자동 깜박임, 표정, 입형, `mouthOpen`에 의한 립싱크를 사용할 수 있다.

`hello.hasPaintedViews`은 좌우 45도를 위한 재료가 있는지를 나타냅니다. `hello.view.painted`은 초기 상태에서 `true`로 바뀌며, 최대 각도는 좌우 45°이다. `painted: true`을 보내도 `false`가 남아 있으며, 얼굴의 상한은 최대 21°이다. 각 캐릭터의 얼굴은 변경할 수 있다. `hello.params.find(p => p.id === "headYaw")?.maxDegrees`에서 높은 한계를 도로 얻을 수 있습니다. 이전 서버에서는 이 필드를 생략합니다. 디지털 카메라는 자동으로 촬영하는 방식을 취한다.

`avatar.setView({ painted: false })` 은 모든 캐릭터를 기존 그림으로 전환시킵니다. 얼굴의 상한은 좌우 21°(캐릭터의 설정이 이보다 작으면 그 값)이다. 몸체는 너비와 위치로 방향을 나타내며, `bodyYaw`의 `maxDegrees`는 생략됩니다. `onHello`에서 전환 후의 최대 한도를 받을 수 있습니다. `painted: true`에서 기본 그림으로 돌아갑니다. `preset`을 지정할 때 `painted`를 빼면 각 문자마다 초기값으로 되돌아갑니다. 따라서 기존 그림을 계속 그리려면 `avatar.setView({ preset: "face", painted: false })`처럼 지정하십시오.

`painted`이 켜져 있고 `hello.hasPaintedViews === true`가 켜져 있을 때, `full`, `portrait`, `face`는 정면과 45도 각도의 원본 그림을 사용할 수 있습니다. `layers-v1`은 얼굴의 기초와 몸통을 개별적으로 보완합니다. WASM에서 `parts/turn_face_left.png`, `parts/turn_face_right.png`, `parts/turn_torso_left.png`, `parts/turn_torso_right.png`를 호출하십시오.

왼쪽과 오른쪽의 45도를 선택하여 새로 생성한 인물 `keyed-v1`은 왼쪽과 오른쪽의 비스듬한 얼굴을 포함한 `parts/turn_head.png`와 `parts/turn_torso_left.png`, `parts/turn_torso_right.png`를 사용합니다. WASM에서 이 세 개의 음반을 모두 배포하고 `avatar.json`에서 `headTurn`을 유지하십시오.

「いと」은 특별한 그림을 사용합니다. 앞서 말한 것과 같이, 초기의 초상화에서도 이러한 형태를 사용했다. 전신 표시나 줌아웃으로 허리까지 보여질 때는, 좌우 45°의 전신 원화를 사용해, 몸의 방향에 맞춰 스커트의 허리와 무릎, 신발의 측면까지 그린다. 앞으로 이동하는 방향은 카메라의 방향입니다. 파트의 표시 상태를 변경하면 각도의 상한을 유지하면서 앞쪽 파트를 변형하여 그립니다. WASM에서 사용할 때는 `preview.png`, `parts/turn_left.png`, `parts/turn_right.png` 외에도 `ito-v2`에서는 `parts/turn_full_left.png`, `parts/turn_full_right.png`을 제공하십시오.

### 프레임의 소유자와 시간

- `frame.payload`은 AVF1 헤더를 제외한 `Uint8Array`입니다. 모든 리스너가 동일한 데이터를 참조합니다. 읽기 전용으로 취급하십시오. `payload.buffer`은 헤더를 포함합니다.
- API이나 소유권을 넘겨주는 사람에게 `frame.copyPayload()`를 사용합니다. I420에서는 Y, U, V가 틈없이 줄지어 있고, 길이는 `width * height * 3 / 2`이다. JPEG에서 디코딩할 수 있는 하나의 이미지입니다.
- `frameId`과 `timestampUs`는 모두 `bigint`입니다 . 숫자는 연결마다 1로 시작하며, 폐기나 설정 변경으로 인해 누락될 수 있습니다. 시간은 서버나 워커가 그림을 그리기 시작할 때의 단조로운 증가 시계(µs) 입니다. 다시 연결할 때 차이 기준을 다시 설정하십시오.
- WebRTC의 비디오 프레임으로의 변환, 트랙 관리, 오디오와의 동기화 및 간섭 처리는 SDK를 가져오는 애플리케이션 측에서 구현된다. 비디오 크기는 각 프레임에서 가져옵니다.
- 이전 WebSocket에서 받은 경우 `parseAvf1(packet)`만 가져올 수 있습니다. 인수는 `ArrayBuffer` 또는 `Uint8Array`(Node.js의 버퍼 포함)이다. 잘못된 헤더나 크기에 대해 예외를 보냅니다.

## 연결 및 알림

| API | 동작 |
| --- | --- |
| `new ShigusaClient(options?)` | 기본 URL은 `ws://127.0.0.1:8090/ws`이다. 형식의 우선순위는 `format`, URL 쿼리, 서버 기본 JPEG이다. `character`에 ID, 영상 설정을 최상위 수준으로 지정한다. |
| `await connect()` | 선택한 캐릭터의 hello와 지정한 형식과 크기에 일치하는 첫 번째 영상을 기다리고 `Hello`을 반환한다. 첫 번째 영상도 필요할 경우 연결하기 전에 구독한다. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | 부분 업데이트. 변화의 형태에 따라 변화의 형태를 나타내는 표현이 다르다. fps, 품질 등은 AVF1에서 확인할 수 없기 때문에 적용 완료는 보장되지 않는다. |
| `await setCharacter(id)` | 선택 후 hello와 영상을 기다리며 `Hello`를 반환한다. 이 글을 읽고 난 뒤에도 다시는 이 글을 읽지 않으면 안 된다. |
| `connected` / `hello` | 접속 준비가 되었는지 여부와 마지막으로 받은 대상 캐릭터의 정보. 헬로는 모든 작업의 현재값을 나타내지 않는다. |
| `onHello` / `onStats` / `onWalk` | 선택한 캐릭터의 정보, 약 1초마다의 집계, 걷는 상태를 통보한다. 캐릭터 목록의 업데이트도 hello가 도착한다. |
| `onFrame` | 각 프레임마다 호출한다. 리스너가 반환한 Promise의 처리 중에는 그 리스너용으로 최신의 하나만 대기시킨다. |
| `droppedFrames` | 처리를 기다리는 동안 교체된 숫자. 각각의 초기화는 모든 구독의 합계로 연결마다 초기화된다. 서버 또는 워커 측의 파괴 수는 `stats.dropped`이다. |
| `onError` / `onDisconnect` | 분석 및 구독 처리 등의 오류와 의도하지 않은 절단을 통지한다. 연결 및 설정 변경의 실패는 호출원에서도 Promise의 거부를 처리한다. |
| `close()` | 이에 따라 운행을 중단하고 재시험을 실시했다. 즉, 직접 접근할 수 있으며, 동일한 인터페이스를 사용할 수 있다. |

각 `on…(listener)`은 구독 해제 함수를 반환합니다. 구독은 다시 연결한 후에도 계속됩니다. 이미 실행 중인 응용 프로그램의 처리를 중단하지 않습니다.

연결, 설정 변경, 캐릭터 선택은 각각 하나씩 기다려주세요. `timeoutMs`의 기본값은 각각 5, 000 ms입니다. 시간이 초과되면 확인되지 않은 연결을 닫습니다. 비디오 설정 범위는 너비와 높이가 64에서 2048 사이의 짝수, fps가 1에서 120 사이, 스레드가 1에서 32 사이, maxError가 0에서 4 사이, jpegQuality가 1에서 100 사이, simd가 true- false입니다.

`reconnect: true`은 처음 연결이 성공한 후 예기치 않은 연결 끊김으로 인해 대기 시간이 250 ms에서 최대 5 초까지 두 배로 증가하면서 다시 시도합니다. 기본값은 꺼짐입니다. 처음 연결이 실패할 때 프로그램에 오류를 반환합니다. 다시 연결할 때는 캐릭터와 영상 설정을 다시 지정하고 마지막으로 보낸 작업을 복원합니다. 앞으로 움직이거나 걷는 중간 위치, 애니메이션 시간을 복원하지 않습니다.

## 작업

연결이 완료되면 사용합니다. 잘못된 ID나 범위 밖의 숫자는 보내기 전에 예외가 발생합니다. 서버는 작업마다 성공 응답을 반환하지 않습니다.

| 메서드 | 지정 및 사용 |
| --- | --- |
| `setMode("manual")` | `pointer`(기본값), `manual`, `demo`. 봇이 얼굴의 방향 등을 지정할 때는 manual이다. |
| `setPointer(0.3, -0.2)` | x, y는 각각 −1과 1이다. 오른쪽 위에 있다. |
| `setView({ preset: "portrait" })` | `full` (전체 몸), `portrait` (포토라이트), `face` (얼굴). 연결 및 캐릭터 전환 시 `portrait`입니다. 다시 선택하면 미세 조정이 초기화됩니다. |
| `setView({ zoom: 1.2, panY: -0.4 })` | 선택한 영역의 각도를 기본값으로 조정합니다. 줌은 0.2 ~ 4, panX, panY는 -2 ~ 2이다. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | 자동 변속기를 장착했다. 매뉴얼도 효과적이다. |
| `setExpression("smile")` | `hello.expressions`에서 선택하세요. |
| `setMouthShape("rest")` | `hello.mouthShapes`에서 선택하세요. 입형과 표정에서는 나중에 지정한 입의 설정이 우선된다. |
| `setParam("mouthOpen", 0.5)` | `hello.params`의 ID와 범위를 사용한다. 변수를 변경할 때는 변수의 값만 바꿀 수 있다. |
| `setPart("hair_back", false)` | `hello.parts`의 ID와 표시되는 참/거짓 값. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | `hello.canWalkInPlace` 또는 `hello.canWalk`가 참일 경우 walk, stop, reset을 사용할 수 있다. 전진과 발의 수동 조작에는 `hello.canWalk`이 필요하다. 속도 0.5~1.8, 부드러움 0~1. |
| `reset()` | 수동값, 프리셋 전이 및 걷기를 초기화. 비디오, 음성, 디지털, 자동차 등의 각종 디바이스를 지원한다. |

## 개발 및 테스트

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

실제 서버 테스트는 자신의 세션 내에서 연결된 현재 캐릭터를 선택한다. 생성 API을 사용하지 않습니다.

`test:parity`은 수동 포즈의 I420와 바이트를 비교하여 3개의 각도로 다른 출력 크기를 제공합니다. `bench`은 WASM를 측정하며, `SHIGUSA_URL`은 네이티브 버전을 측정합니다. 서버에 첨부된 「いと」을 원본 ID로 등록하십시오. 브라우저를 확인하려면 `uv run --with playwright playwright install chromium` 다음에 `uv run ../../tools/verification/wasm.py`를 실행하십시오.

<a id="measurements"></a>

### 측정 예제

Linux x64, 코어 i9-14900KF, Node.js 24.22.1, 동봉된 「いと」, 전체, 데모, 648 × 864, 30 fps, 그림 1 스레드, JPEG 품질 85. 약 3초의 평균이며, 시작 직후의 시간을 제외합니다. 처리 시간은 변형, 그림, 인코딩의 합계로, 전송이나 응용 프로그램 측의 처리는 포함되지 않는다.

| 런타임 | I420 | JPEG |
| --- | ---: | ---: |
| 네이티브 (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

같은 컴퓨터의 Chromium 158에서, 워밍업 후 약 1초 동안 WASM의 I420는 9.14 ms (30.2 fps), JPEG은 12.55 ms (30.0 fps)였다. 숫자는 CPU, 브라우저, 재료, 동시 실행 수에 따라 달라집니다.
