# Shigusa 개발 가이드

[English](../../development.md) · [日本語](../ja/development.md) · [简体中文](../zh-Hans/development.md) · [繁體中文](../zh-Hant/development.md) · 한국어 · [Español](../es/development.md) · [Português (Brasil)](../pt-BR/development.md) · [Français](../fr/development.md) · [Deutsch](../de/development.md) · [Italiano](../it/development.md) · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · [Bahasa Indonesia](../id/development.md) · [Bahasa Melayu](../ms/development.md) · [বাংলা](../bn/development.md)

[시작 및 다운로드](README.md) · [사용자 가이드](guide.md) · [SDK](#typescript) · [생성](#create) · [배포](#packaging) · [검증](#tests)

<a id="build"></a>

## 소스에서 시작하기

프로젝트의 루트에서 실행합니다.

Rust 1. 96에서 확인되었습니다. libjpeg- turbo를 빌드하려면 CMake와 C 컴파일러가 필요합니다. × 86/ × 86- 64에서는 빌드하기 전에 NASM을 설치하면 JPEG SIMD 최적화가 활성화됩니다. Python과 API 키는 동일한 문자를 이동시키기 위해서만 필요합니다.

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

[http://localhost:8090/](http://localhost:8090/) 열기 처음에는 포인터를 따라갑니다. '데모'로 대화의 움직임을, '수동'으로 파라미터에 의한 조작을 시도할 수 있다. 호흡을 수동으로 변경하려면 호흡을 끄십시오.

## 프로젝트 구성

Shigusa은 그림이나 텍스트로부터 2D 아바타를 만들어 브라우저에서 실행할 수 있는 배포 시스템입니다. Rust의 렌더링 엔진을 서버에서 실행하여 WebSocket에 배포하는 방법과, 브라우저나 Node.js의 Worker 내에서 WebAssembly(WASM)로 실행하는 방법이 있다. 브라우저의 기본 설정은 JPEG (품질 85) 입니다. 비디오 처리를 위해 압축되지 않은 I420 RAW를 선택할 수도 있습니다.

| 디렉터리 | 내용 |
| --- | --- |
| [core/](../../../core/) | `shigusa-core` 라이브러리 공유. 재료, 애니메이션, 그림, 조작, I420과 AVF1 |
| [wasm/](../../../wasm/) | `shigusa-wasm`은 SDK의 워커를 사용하여 실행된다. JPEG은 Rust로 압축됨 |
| [server/](../../../server/) | Rust 실행 파일 `shigusa`, 뷰어, 캐릭터 자료, 그림 테스트 |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 앱에서 영상을 받고 아바타를 조작할 수 있습니다 . |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | Python 패키지 `shigusa_gen`. 재료 생성, 검사, 변환 |
| [tools/verification/](../../../tools/verification/) | 브라우저와 스트리밍을 확인합니다. |
| [docs/sdk.html](../../sdk.html?lang=ko) | TypeScript SDK 가이드. 가져오기, 실행 샘플, API 참조 |
| `work/` | 데이터와 로그를 생성하는 중입니다. 런타임 생성, Git 관리에서 제외 |

## 디스플레이 및 소재

얼굴과 몸의 방향을 조작하면 수동 모드로 전환됩니다. The face and upper body can be rotated together by 'left', 'front', or 'right', and the angle of each can be adjusted by two sliders. 좌우의 소재가 있는 인물은 최대 45°, 정면 소재만 있는 경우는 얼굴을 최대 21°까지 움직일 수 있다. 표정, 얼굴, 입술 등을 움직이는 것도 가능하다. 여러 사람이 얼굴의 최대 각도가 다르다면, 각자의 상한에 대한 비율을 표시합니다.

처음 연결할 때와 캐릭터를 변경할 때의 각도는 **인물 사진**이다. **전체, 인물, 얼굴**을 변경할 수 있습니다. 변수의 값은 변하지 않는다. 각도와 매개변수의 미세 조정을 통해 확대 및 위치를 조정할 수 있으며, 같은 각도를 다시 선택하면 조정을 재설정할 수 있습니다.

**왼쪽과 오른쪽으로 45도 움직이는 그림 사용**은 처음에 해당 캐릭터만 켜져 있습니다. 재료가 없으면 꺼져서 회색으로 표시됩니다. 다수의 캐릭터를 선택할 수 있으며, 각 캐릭터의 행동은 모두에게 반영된다. 이 옵션을 끄면 모든 캐릭터가 정면 소재를 사용하는 기존 그림으로 전환됩니다. 얼굴은 수동으로 좌우 최대 21°, 포인터 추종에서는 최대 약 17.9°이다. 몸체는 너비와 위치를 바꾸어 방향을 나타내며, 슬라이더는 변형의 강도를 -100%에서 100%로 표시합니다. 각도를 바꾸더라도 체크 상태를 유지합니다.

머리카락이 길어지면 머리카락의 길이가 줄어들고, 머리카락이 짧아지면 머리카락의 길이가 늘어나며, 머리카락이 길어지면 머리카락의 길이가 줄어든다. 짧은 머리카락과 고양이 귀는 제외된다. 얼굴의 깊이 계수는 보정 대상으로 표준 0.45, 「いと」에서 0.43입니다. `avatar.json`의 `tuning.classicYawHeight` (0 ~ 1)는 꺼질 때만 조정할 수 있습니다. 이 값을 낮추면 얼굴을 흔들 때 눈이나 코가 옆으로 움직이는 정도를 줄입니다. `tuning.yawHeight`은 기본값보다 우선된다.

「いと」은 켜져 있을 때 전체, 인물, 얼굴의 모든 각도에서 앞면과 왼쪽과 오른쪽의 원본 사진을 보충합니다. 앞서 말한 것과 같이, 초기의 초상화에서도 이러한 형태를 사용했다. 전신 표시나 줌아웃으로 허리까지 보여질 때는, 좌우 45°의 전신 원화를 사용해, 몸의 방향에 맞춰 스커트의 허리와 무릎, 신발의 측면까지 그린다. 앞으로 이동하는 방향은 카메라의 방향입니다. 파트의 표시 상태를 변경하면 각도의 상한을 유지하면서 앞쪽 파트를 변형하여 그립니다.

「いと」의 그림은 `avatar.json`의 `"portraitRig": "ito-v2"`과 전용 대응점을 사용합니다. `preview.png`과 `parts/turn_left.png`, `parts/turn_right.png`, `parts/turn_full_left.png`, `parts/turn_full_right.png`를 함께 배포하십시오. 이전 형식의 `ito-v1`도 기존 그림으로 읽을 수 있습니다. 캐릭터의 ZIP 파일에 포함되어 있습니다. 호환되는 캐릭터로 뷰어를 시작할 때, 서버의 논리 코어 수에 따라 스레드 수가 최대 4개로 설정됩니다.

머리 위에 왼쪽과 오른쪽의 귀가 독립된 부분으로 있는 인물은 읽을 때 귀의 위치와 크기로부터 자동으로 판단한다. 대응하는 캐릭터에서는 '고양이 귀'의 좌우의 슬라이더로 귀를 숙이거나 세울 수 있다. 웃음이나 놀라움으로 귀가 들리고, 슬픔이나 분노로 엎드려, 윙크에서는 한쪽 귀만 내려간다. 머리를 움직이면 귀가 흔들리는 현상이 일어나고, 때로는 귀가 삐걱거리는 현상이 일어난다. 머리카락을 길게 깎아서 귀를 움직이지 않는다.

### 걷기와 위치 조절

- 전신의 걷기에는 좌우의 다리 파트, 또는 몸체의 이미지에 좌우의 다리가 분리되어 그려진 전신 소재를 사용한다. 후자는 `fixedFromY`이 있는 재료로 발 아래의 투명한 틈으로부터 발의 위치를 추정합니다. 긴 드레스 등으로 판별할 수 없는 경우에는 다리의 조작을 보여주지 않습니다.
- 전신의 걷기를 지원하는 경우, 정지 중에는 화면 왼쪽과 화면 오른쪽의 다리를 별도로 조정할 수 있다. '앞뒤'는 오른쪽으로 움직이면 다리를 앞으로 내놓고, '무릎'은 오른쪽으로 움직이면 무릎을 구부려 다리를 올린다.
- 이 행렬은 정지할 때까지 계속된다. 앞으로(6단계)를 누르면, 조금 끌어낸 화면 모서리에서 앞으로 걸어가 자동으로 멈춘다. 다시 누르면 처음부터 재생합니다. 속도는 0.5 ~ 1.8배입니다.
- 걷는 방식은 '표준'과 '부드럽다' 사이를 슬라이더로 조절할 수 있다. 양쪽 끝에 있는 버튼으로 전환할 수도 있습니다. 화면의 초기값은 "부드럽다"입니다. 다리를 중앙으로 향하게 하고, 팔을 흔들고 상체의 흔들림을 억제한다. 앞뒤의 보폭은 다음 '전진'에서 바뀌며, 그 이외는 보행 중에도 조절할 수 있다.
- 정지는 현재 깊이에서 걷기를 중단하고 수동으로 설정한 다리 자세로 되돌아갑니다. 다리를 앞으로 뻗으면 다리가 앞으로 튀어나오고, 다리를 뒤로 뻗으면 다리가 뒤로 튀어나온다.

각도 조절은 `keyed-v1`에서 사용할 수 있습니다. 이 값은 768 X920 픽셀의 기본 이미지에서 픽셀 단위로 표시됩니다.

### 동일한 문자 ID

13개 지방 자치체를 관할한다. 초기 디스플레이는 「いと」입니다. '캐릭터'로 변경할 수 있다.

| 캐릭터 (미리 보기) | 디렉터리 이름과 문자 ID |
| --- | --- |
| [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png) | `generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5` |
| [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png) | `generated-6d36be2adea96a535540fdea0addd696` |
| [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png) | `generated-8c655b4b616ca31983bf7d0c5443fa26` |
| [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png) | `generated-44d7429358c55794764c442b7c56cd37` |
| [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png) | `generated-17be3b954b50f36ad1a198a20680e7a1` |
| [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png) | `generated-97671de03e9408916c41be3103369c9a` |
| [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png) | `generated-ca37b73be730e5b8a231a684c68e6013` |
| [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) | `generated-f6209d46bce6a9ab8260322de4aaaf9c` |
| [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png) | `generated-7c8503dc9f0c833af4ead0ddbd481cfe` |
| [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png) | `generated-6025b19ec0ea79089234d1925f9d366f` |
| [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png) | `generated-dece78369b246b11fad03a511aab6443` |
| [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png) | `generated-462cbe1076b70d96e3c6abeb35ce5645` |
| [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) | `generated-792e629f2e67dd18f5c0cab674e661b2` |

### 문자 ZIP 보내기/ 받기

ZIP에는 `avatar.json` , 참조 파트 이미지, 미리보기가 포함되어 있습니다. 로드된 캐릭터는 재료 디렉토리의 `imported-…/`에 저장되며, 재시작 후에도 사용할 수 있다.

 `GET /api/characters/<id>`에서 ZIP 파일을 가져오고 `POST /api/characters`에서 ZIP 파일을 보낼 수 있습니다. `Content-Type`은 `application/zip`로 전송됩니다. 성공하면 HTTP 201과 새로운 `id`, `name`를 포함한 JSON이 반환됩니다. LAN을 통해서 둘 다 `X-Avatar-Code` 헤더에 생성 코드를 지정합니다.

<a id="typescript"></a>

### TypeScript 프로그램에서 사용

Node.js 22 이상 또는 브라우저 응용 프로그램에서 [TypeScript SDK](sdk.md)를 가져올 수 있습니다. 표본과 각 메서드의 사용법은 [TypeScript SDK 가이드](../../sdk.html?lang=ko)을 브라우저에서 열어보십시오. [배포된 SDK](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz)을 사용하려면 프로그램 디렉터리에서 `npm install ./shigusa-client.tgz`를 실행합니다. 소스에서 SDK를 만드는 경우 Rust과 Node.js 22 이상이 있어야 하며 저장소의 루트에서 다음을 실행합니다.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

생성된 `shigusa-client-<version>.tgz`을 응용 프로그램에 복사하고 응용 프로그램에서 `npm install ./shigusa-client-*.tgz`를 실행합니다. 서버가 시작되면 ESM에서 다음과 같이 사용합니다.

```ts
import { ShigusaClient } from "@shigusa/client";

const avatar = new ShigusaClient({ format: "i420", width: 648, height: 864, fps: 30 });
avatar.onFrame(frame => {
  console.log(frame.frameId, frame.timestampUs, frame.payload.byteLength);
});
await avatar.connect();
avatar.setView({ preset: "portrait" });
avatar.setMode("manual");
avatar.setExpression("smile");
// Call avatar.close() when the app exits.
```

`backend`의 기본값은 `"websocket"`입니다. 손으로 그리려면 위의 구성자를 다음과 같이 바꿉니다. 재료 디렉터리( `avatar.json`, `parts/`) 를 프로그램에 복사하십시오.

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM은 Shigusa 서버를 시작하지 않고 동일한 비디오 및 조작 API을 사용할 수 있다. [재료의 지정 및 측정 절차](sdk.md#wasm)도 참조하십시오. LiveKit으로의 변환, 배포 및 오디오 동기화는 애플리케이션 측에서 구현한다. 비디오만을 0의 오프셋으로 전달하려면 `frame.copyPayload()`을 사용합니다. [AVF1 프레임 구조](#avf1)도 참조하십시오.

### 형식과 JPEG 품질

각 연결마다 JPEG과 I420 RAW를 전환할 수 있습니다. JPEG은 품질을 1에서 100까지 조정할 수 있습니다. 값을 낮추면 전송량이 줄어듭니다. 영상 아래의 '프레임 용량'과 '수신 대역폭'에서 효과를 확인할 수 있다. JPEG은 캔버스 2D, I420는 RAW를 WebGL에서 표시합니다.

외부 클라이언트가 `ws://localhost:8090/ws`에 연결합니다. 첫 번째 바이너리 메시지에서 I420 RAW를 받으려면, 봇 측에서 `ws://localhost:8090/ws?format=i420`를 지정합니다. 연결할 때 `hello.config`은 `format`와 `jpegQuality`을 포함합니다. 연결된 후에도 다음 중 하나를 텍스트 메시지로 보낼 수 있습니다.

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

WebSocket과 WASM의 초기 화각은 `portrait`입니다. `snapshot` 명령에서도 `--preset`를 생략하면 세로로 표시됩니다. WebSocket에서의 각도는 `{"type":"view","preset":"face"}`에서 지정합니다. `full` (전신), `portrait` (인물), `face` (얼굴)을 지원합니다. [SDK에서 각도 설정 및 미세 조정](../../sdk.html?lang=ko#framing)도 참조하십시오.

<a id="avf1"></a>

#### AVF1 프레임 구조

각 WebSocket 바이너리 메시지는 [Shigusa 전용 AVF1 헤더](../../../core/src/frame.rs)와 영상 한 프레임으로 구성됩니다. 모든 정수는 부호가 없으며 여러 바이트 값은 리틀 엔디언 형식입니다. **기존 16바이트 헤더와 호환되지 않습니다.** 서버 업데이트 후 뷰어를 새로 고치세요. 외부 클라이언트는 기존 `compression` 대신 `format`을 사용하세요.

| 바이트 위치 | 필드 | 내용 |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0`은 I420 RAW, `1`은 JPEG |
| 5 | HeaderSize | 헤더의 바이트 수. 지금은 `32`입니다 . |
| 6〜7 | Flags | 지역 표기. 지금은 `0`입니다 . |
| 8〜9 | Width | 픽셀 단위의 너비 |
| 10〜11 | Height | 높이( 픽셀) |
| 12〜15 | DataSize | 헤더를 제외한 비디오 데이터 바이트 |
| 16〜23 | FrameId | 연결마다 1부터 시작하는 프레임 번호 |
| 24〜31 | TimestampUs | 그림을 그리기 시작할 때 증가하는 시계의 값 (마이크로초) |

수신자는 `HeaderSize >= 32`과 `HeaderSize + DataSize == messageLength`를 확인하고 `HeaderSize`의 위치에서 영상을 읽는다. 형식이나 해상도를 변경한 직후에 이미 전송 중인 프레임을 받을 수 있습니다. 매번 헤더를 확인하십시오. I420은 Y, U, V 평면의 간격 없이 배열되어 있으며, 너비 × 높이 × 3/2 바이트입니다. JPEG은 단독으로 디코딩할 수 있는 이미지입니다.

- `FrameId`은 전송 대기 상태에 들어가기 전에 번호를 지정합니다. 형식, 해상도, 문자를 변경할 때 연속성이 유지됩니다. 폐기된 프레임은 부족한 번호가 되며, 다시 연결하면 1으로 돌아갑니다.
- `TimestampUs`은 유닉스 시스템에서 `CLOCK_MONOTONIC`, 그 외의 경우에는 프로세스 내의 공통된 출발점에서 측정한다. 날짜와 시간을 나타내는 유닉스 시간과는 다릅니다. 다른 시계를 사용하는 디바이스와 시간을 비교하려면 기준이 필요합니다. 자바스크립트는 `DataView.getBigUint64(offset, true)`에서 두 개의 64비트 값을 모두 읽을 수 있습니다.
- 서버는 최대 2개의 대기 중인 비디오를 보유하고 있으며, 만약 꽉 차면 가장 오래된 비디오를 버립니다. 캐릭터 정보 (`hello`) 를 업데이트할 때 오래된 대기 영상을 삭제합니다. 통계와 통제 알림은 비디오와 별도로 보관합니다. 브라우저는 최근에 그린 사진을 남깁니다.
- 통계의 `dropped`은 서버가 계산 기간 동안 파기한 프레임 수이고, `encodeMs`는 헤더를 포함한 프레임 생성에 걸린 평균 시간입니다. 뷰어의 그림 간격은 최근 두 개의 수신된 프레임의 시간 차이를 숫자 차이로 나눈 것입니다.

<a id="benchmarks"></a>

### 다중 세션 배포 부하

Shigusa은 WebSocket 연결마다 아바타 움직임과 그림 설정을 관리합니다. 같은 캐릭터를 선택한 경우에도, 연결마다 독립적으로 영상을 그립니다.

Linux x64, Intel Core i9-14900KF, Shigusa v0.3.0의 릴리스 빌드에서 측정되었습니다. CPU 사용량 표는 모든 세션에서 서버 프로세스의 CPU 시간을 지나간 시간으로 나눈 것입니다. 1.0은 논리 CPU 1개를 계속 사용하는 것과 같습니다.

| 출력 형식 | 동시 연결 수 | 왼쪽과 오른쪽으로 45도 그림 켜짐 | 꺼짐 (최대 21도) | 끄기 부하 감소율 |
| --- | ---: | ---: | ---: | ---: |
| JPEG (품질 85) | 1 | 0. 39초 | 0. 28초 | 약 29퍼센트 |
| JPEG (품질 85) | 4 | 1.10 포인트 | 0. 84 포인트 | 약 24퍼센트 |
| I420 | 1 | 0. 37초 | 0. 26초 | 30% 정도요 |
| I420 | 4 | 1.09 포인트 | 0. 96 포인트 | 약 12퍼센트 |

각 연결에서 「いと」 데모를 초상화, 648 × 864, 30fps, 드로잉 1 스레드로 재생했습니다. 각도는 얼굴 방향의 상한입니다. 얼굴의 형태가 변화하는 것도 특징이다. TypeScript SDK에서는 `avatar.setView({ painted: false })`에서 꺼짐으로 전환할 수 있습니다.

같은 컴퓨터의 Node.js에서 WebSocket로 연결하고 모든 연결이 완료된 후 3초 동안 기다렸습니다. 각 조건에 대해 15초 동안 측정했습니다. 모든 조건에서 각 연결의 수신 속도는 약 30fps이며, 프레임 번호가 없습니다. CPU 사용량을 반올림하기 전에 줄이는 속도입니다.

수신자 처리, 오디오 생성, WebRTC 배포 부하는 포함되지 않습니다. 실제 부하는 CPU, 캐릭터, 움직임, 해상도, 그림 스레드 수 등에 따라 달라집니다.

## 서버 설정

<a id="lan"></a>

### 다른 장치에서 열기

기본적으로 모든 IPv4 인터페이스에서 응답을 기다립니다. 다른 서비스가 8090을 사용하고 있다면, `server/`에서 다음과 같이 시작합니다.

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

동일한 LAN에 있는 터미널에서 부팅 로그에 나타난 LAN URL( 예를 들어 `http://192.168.0.3:8091/`) 을 엽니다. IP 주소가 여러 개인 경우 기본 경로 주소를 로그에 표시합니다. WebSocket은 같은 호스트와 포트를 사용합니다. 각 연결은 독립적인 영상과 설정을 가지고 있다.

대기 시간을 제한하려면 `--host`에 LAN IP 주소 또는 로컬 `127.0.0.1`를 지정하십시오. 컴퓨터 네트워크에 연결되어 있지 않은 경우에는 네트워크 접속을 통해서만 사용할 수 있다. LAN 외부에서 기존 VPN 또는 SSH 연결을 사용할 수 있습니다. SSH를 통해 서버에 연결할 수 있다면, 터미널에서 `ssh -N -L 18091:127.0.0.1:8091 user@host`을 실행하고 연결 중에 `http://127.0.0.1:18091/`를 엽니다.

### Linux 사용자 서비스로 시작하기

`server/`에서 다음을 실행하면 systemd의 임시 서비스 `shigusa.service`로 시작됩니다. 포트 8091이 비어 있도록 하십시오.

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

종료는 `systemctl --user stop shigusa.service`입니다. 임시 서비스를 자동으로 시작하도록 설정하지 않았습니다. 프로젝트를 이동하려면 이동하기 전에 중단하고 위의 단계를 다시 실행합니다.

### 정지 이미지와 측정

`server/`에서 실행합니다. `--character`을 생략하면 목록의 맨 처음을 사용합니다. 다른 문자를 사용하려면 `--character`에 `assets/` 바로 아래의 디렉터리 이름을 지정할 수 있습니다.

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw`(얼굴)과 `bodyYaw`(상체)는 화면 왼쪽이 `-1`, 정면이 `0`, 화면 오른쪽이 `1`이다. 왼쪽과 오른쪽 45도의 그림이 활성화되면, 위의 예에서 얼굴은 오른쪽으로 45도, 몸은 오른쪽으로 22.5도 돌아간다. `avatar.json`의 `tuning.yawDegrees`는 얼굴의 최대 각도를 0에서 45도까지 설정합니다. 전면 재료만 사용할 경우, 얼굴 상한선은 이 설정과 21° 중에서 작습니다.

마지막 명령어는 `assets/test/`에서 테스트 캐릭터를 생성합니다. 추가한 후 서버를 다시 시작합니다. 각 하위 명령어의 옵션은 `--help`에서 확인할 수 있습니다.

<a id="create"></a>

## 캐릭터 만들기

프로젝트의 루트에서 실행합니다. Python 3. 11 이상과 uv가 필요합니다.

### 뷰어에서 만들기 (유료)

서버를 시작할 때 프로젝트의 `tools/shigusa-gen`을 검색합니다. 일반적인 시작 명령을 사용할 수 있습니다. 작업 디렉터리에서 부팅할 때 `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets`을 지정합니다. 생성하려면 Python 3. 11 이상, uv, 서버 `GEMINI_API_KEY` 또는 `GOOGLE_API_KEY`이 필요합니다. 프로젝트 바로 아래에 있는 `.env`은 생성할 때마다 읽어들입니다.

1. "캐릭터" 옆의 "+ 만들기"를 열고, 캐릭터 이름과 종류를 지정합니다. 새로운 인물은 2K·9:16, 생물은 2K·3:4의 전신 구조로 생성된다. 캐릭터가 왼쪽과 오른쪽 45도의 그림을 사용하려면 "왼쪽과 오른쪽 45도의 그림 소재도 생성"을 선택하십시오. 초기 상태는 꺼짐입니다.
2. 이미지를 선택하거나 드래그하여 그림을 만들거나, 프롬프트에서 그림의 형태나 모습을 입력합니다. 정지 이미지는 PNG, JPEG, WebP (최대 10 MiB, 8192 px, 24 메가픽셀) 형식이며, 텍스트는 최대 2000 문자입니다. 이미지를 변경하고 메타데이터를 제거하여 2048 픽셀 이하의 PNG로 변환합니다.
3. 서버에서 `http://127.0.0.1:8091/`과 같은 루프백 URL을 열면 코드가 필요하지 않습니다. LAN 주소에서 만들거나 다시 시작하려면 서버에서 자동으로 생성되는 `work/generation/access-code.txt` 생성 코드를 입력합니다. API 키는 브라우저에 입력되지 않습니다. HTTP는 통신 내용을 암호화하지 않으므로 신뢰할 수 있는 LAN이나 SSH 전송에서 사용하십시오.
4. 외부 전송 및 요금을 확인하고 "생성을 시작"을 누릅니다. Gemini API을 이용하여 하나의 그림에서도 마스터를 생성하고 파트를 추출합니다. 입력과 자료는 Google 으로 전송되며, 재시도도 요금이 부과된다. 캐릭터 이미지 생성은 다시 시도하지 않고 그림에서 19번, 프롬프트에서 20번입니다. 왼쪽과 오른쪽의 45도를 선택하면 각각 3회씩 증가하여 22회와 23회가 됩니다. 사용량은 작업 디렉터리의 `usage.json`에 기록됩니다.
5. 생산 중에도 배포는 계속된다. '추출된 파트'에는 검사를 통과한 머리카락이나 눈 등의 축소 이미지와 이름이 새로운 순서로 나열됩니다. 추출 후에 좌우를 나누는 파트도 있기 때문에, 이미지의 포인트 수와 완성시의 그림용 파트 수는 다를 수 있다. 대화상자를 닫아도 처리가 중단되지 않습니다. 동일한 브라우저와 URL을 사용하면, 다시 로드한 후에도 완료된 프로세스 수, 처리 중인 파트 이름, 시도 횟수를 확인할 수 있습니다. 완성된 후에는 '캐릭터 보기'를 눌러 전환한다. 다른 연결은 표시되지 않습니다.
6. 이를 막기 위해서, "다시 시작하기" 버튼을 누르면, 저장된 자료를 다시 가져온다. 부족한 부분은 과거 후보를 로컬에서 다시 검사하고 합격한 이미지를 재사용한다. 재검사는 무료입니다. 사용 가능한 후보자가 없으므로 새 이미지를 생성할 때 API 요금이 청구됩니다.

왼쪽과 오른쪽 45°를 선택하면, 앞면의 필수 재료가 완성된 후에, 머리카락, 눈, 입까지 포함한 왼쪽과 오른쪽의 기울어진 얼굴을 하나의 이미지로 묶어 생성하고, 몸통을 왼쪽과 오른쪽 각각 하나씩 생성합니다. 생성 API에서는 시작할 때 쿼리에 `painted=true`를 추가합니다(`preset=human`만, 기본값은 `false`).

좌우 45°를 선택하여 새로 생성한 인물에는 「てん」 「ろく」 「こと」 「ジン」와 같은 `"portraitRig": "keyed-v1"`를 사용한다. 앞면과 비스듬한 얼굴에서 눈, 코, 입, 턱, 머리카락 등의 대응점을 자동으로 추출하여 `avatar.json`의 `headTurn`에 저장합니다. 계산과 변형 검사는 서버 내에서 이루어지며 추가적인 API 호출이 없습니다. 얼굴의 방향이나 대응점 검사에 실패한 경우, 몸체 생성을 시작하기 전에 기울어진 얼굴을 다시 시도합니다. 이후에도 계속 활동하면서 음반과 라이브 공연을 계속해 나가고 있다.

마이그레이션을 위해서는 `parts/turn_head.png`과 왼쪽과 오른쪽의 `parts/turn_torso_left.png`, `parts/turn_torso_right.png`을 포함하는 ZIP 파일을 사용하십시오. 기존의 `layers-v1`을 읽어들일 수 있습니다. 「こと」 「ジン」의 고양이 귀는 기울어진 상태에서도 `earL`과 `earR`에서 개별적으로 이동할 수 있다.

서버 프로세스 당 한 번만 생성됩니다. 재료, 입력, 로그, 검사 결과는 `work/generation/generated-…/`에 남아 있습니다. 완성된 캐릭터는 기본적으로 `server/assets/generated-…/`에 등록되며, 같은 서버의 모든 사용자가 선택할 수 있다. 생성 코드, 원본 이미지, 입력 텍스트는 공개하지 마십시오.

[움직임을 확인하고 고치겠습니다](guide.md#inspect)

### 저장된 레이어 사용하기 (무료)

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar`은 '아카리'의 칼라 형태에 맞게 목과 옷을 겹치는 설정이다. `--sleeve-seams 308 652`은 몸에 그려진 왼쪽과 오른쪽 소매를 분리하여 팔의 레이어와 이중으로 보이지 않도록 합니다. 이 값은 다른 재료에 적용되지 않으며, 필요한 경우에만 지정됩니다.

이 예제는 `work/akari/`이 있을 때 사용할 수 있습니다. 변환 결과를 `work/akari-preview/`에 출력하여 조정된 리소스를 보호합니다. `work/akari/`은 로컬 작업 데이터입니다. 각각의 종류에 따라서, 각각의 종류에 대한 표준화된 표현과 표준화되지 않은 표현을 포함한다. 이러한 변환은 변환된 자료만을 사용할 수 있다. 검사 결과는 `report.json` , 재검사와 차이는 `preview/` 에 나온다. 변환은 출력의 동일한 이름의 파일을 업데이트합니다.

### 새로 만들기 (유료)

캐릭터의 기본값은 `--preset human --image-size 2K --aspect-ratio 9:16`입니다. 전체적인 형태를 보여주는 그림을 그린다. 옷과 신발이 없는 상태에서 몸을 움직이는 것도 볼 수 있다. 9:16 인물은 생성된 레이어의 픽셀 크기를 유지하면서 변환되며, 초기 표시는 초상입니다. 전체 몸을 보려면 뷰어의 '전체 몸' 또는 SDK의 `setView({ preset: "full" })`을 사용합니다. 별도의 디스플레이를 설치할 수 있다.

기존 캐릭터의 상체를 생성하려면 `--aspect-ratio 1:1`을 지정합니다. 저장된 정사각형 마스터를 다시 사용할 때, 기존 비율을 자동으로 선택하고 960 × 1280으로 변환합니다. 구성을 변경할 때는 기존 파트를 혼합하지 않도록 새로운 작업 디렉터리를 사용합니다.

Gemini API 키를 환경 변수 `GEMINI_API_KEY` 또는 `GOOGLE_API_KEY`으로 설정합니다. 루트의 `.env`로 설정하면 다음과 같이 불러옵니다. 환경 변수에 직접 설정한 경우 `--env-file .env`을 제거하십시오. 이미지와 텍스트는 Google API로 전송됩니다. [요금 표](https://ai.google.dev/gemini-api/docs/pricing)과 [이미지 생성 API](https://ai.google.dev/gemini-api/docs/image-generation)를 미리 확인하십시오. 또한 복수의 값을 가질 수도 있다.

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

만약 9:16 캐릭터의 앞면에 생성 작업 디렉토리가 남아있다면, 다음 명령으로 왼쪽과 오른쪽 45도의 재료만 추가로 생성할 수 있습니다. 새로 만들기와 함께 사용하려면 `generate`에 `--steps master,parts,variants,turns,check`를 지정합니다. 변환할 때 `--painted`이 필요합니다.

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

중단되면 동일한 명령을 다시 실행합니다. 기존의 이미지를 삭제하고, 부족한 부분은 추출 원본보다 오래된 이미지를 제외하고 `attempts/` 후보자를 다시 검사합니다. 다른 그림을 만들 때는 다른 작업 디렉터리를 지정하십시오. `--force`은 후보자의 재검사를 생략하고 선택한 프로세스의 기존 출력도 다시 만든다. `--only`은 추출된 레이어를 축소시키기 때문에, `--steps`는 모체 레이어를 유지하기 위해 사용됩니다.

<a id="packaging"></a>

## 배포판 만들기

저장소 바로 아래의 [release.json](../../../release.json) 에서 제품 버전과 서버에 포함된 캐릭터를 관리합니다.

- `version`을 업데이트한 후, Rust, TypeScript SDK, Python 생성 도구의 버전, 잠금 파일, 설치 예제를 아래의 `--sync`와 동기화합니다. AVF1 버전과 자료 형식은 별도로 관리됩니다.
- `characters`은 `server/assets/`의 바로 아래에 있는 디렉터리 이름을 표시 순서대로 지정합니다. 배포할 `avatar.json`, `preview.png`, 참조 파트 PNG를 Git에 추가합니다. 설정에 포함되지 않은 로컬 자료는 목록의 끝에 나타나며 배포판에 포함되지 않습니다.
- 서버를 다시 빌드하면 새 순서가 적용됩니다. TypeScript SDK의 tgz 파일은 WASM를 포함하며, 재료는 별도로 지정해야 합니다.

이것은 Linux x64에서 만들어진 예입니다.

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

압축 파일의 이름은 `shigusa-v<version>-<platform>.tar.gz` (Windows는 `.zip`) 입니다. 버전은 `shigusa --version`, 뷰어 헤더, SDK의 `hello.version`에서 확인할 수 있습니다.

### GitHub 릴리스에 배포

[GitHub Actions](../../../.github/workflows/build.yml)은 브랜치에 푸시, 플러그인 요청, 수동 실행을 통해 빌드와 테스트를 수행한다. `release.json`의 버전과 일치하는 `vX.Y.Z` 태그를 푸시할 때만 릴리스가 생성됩니다.

1. `release.json` 버전을 업데이트하고 `python3 tools/release.py --sync`를 실행합니다. 차이점을 확인하고 변경사항을 커밋하여 `master`에 푸시합니다.
2. 다음 명령을 실행하여 커밋을 배포합니다. 태그의 메시지는 릴리스에 대한 설명이므로, 변경 사항을 입력하십시오.

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. [빌드 목록](https://github.com/w-okada/shigusa/actions/workflows/build.yml)에서 `release` 작업이 성공했는지 확인하고 [최신 버전](https://github.com/w-okada/shigusa/releases/latest)을 엽니다.

서버 5개와 SDK가 모두 테스트를 통과하면 동일한 빌드의 결과물을 고정 파일 이름으로 등록합니다. README의 `releases/latest/download/…`은 최신 버전을 나타내기 때문에, 릴리스마다 다시 작성할 필요가 없습니다. 각 릴리스에는 6개의 SHA-256 파일을 기록한 `SHA256SUMS`이 포함되어 있습니다.

<a id="tests"></a>

## 확인해 볼게

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

다음으로 로컬 서버를 시작합니다. 모든 자동 테스트는 생성 API를 호출하지 않습니다.

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

기존 크로미엄을 사용하는 경우 실행 파일 경로를 `CHROMIUM`으로 설정할 수 있습니다. 작업 이미지는 `work/browser/`에 출력됩니다. 기본 이미지의 업데이트는 의도된 변경 사항을 시각적으로 확인한 후 `server/`에서 `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden`를 실행합니다.
