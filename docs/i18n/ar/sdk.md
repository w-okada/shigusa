# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · العربية · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

TypeScript SDK المشتركة بين WebSocket الإرسال و WebAssembly (WASM) الرسم المحلي. حزمة ESM مع متصفح Node.js 22 أو أعلى و Module Worker. يتضمن تعريف النوع و WASM، ولا توجد اعتمادات إضافية على npm عند التنفيذ.

## دمج في التطبيقات

تشغيل [تنزيل أحدث إصدار من GitHub Releases](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) و `shigusa-client.tgz` في نفس المكان مع `package.json` من التطبيق. لا يحتاج إلى توسيع أو تركيب Rust.

```sh
npm install ./shigusa-client.tgz
```

### إذا قمت بتعبئة المصدر .

إحضار Rust و Node.js 22 أو أكثر، وتشغيله في مستودع Shigusa.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

نسخ `shigusa-client-0.3.0.tgz` المولد إلى مشروع التطبيق، وتثبيته على جانب التطبيق. لا يلزم الإعلان في سجل npm.

```sh
npm install ./shigusa-client-0.3.0.tgz
```

إذا كنت تقوم بالتطوير على نفس الجهاز، يمكنك تشغيل `npm ci && npm run build` على جانب SDK و `npm install /path/to/shigusa/sdk/typescript` على جانب التطبيق. إذا قمت بتغيير المصدر ، فتأكد من إعادة بناء SDK.

<a id="wasm"></a>

## رسم محلي WASM

نسخ `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` المرفق إلى `assets/ito/` في التطبيق. لا تحتوي ملفات tgz لـ SDK على مواد الشخصية.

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

- المسار النسبي لـ Node.js هو معيار دليل عمل العملية. يمكنك أيضا تحديد `file:` URL و HTTP (S) URL.
- يقوم المتصفح بحل عناوين URL للمواد على أساس الصفحة التي يتم توزيعها. إذا كنت تريد أن تقوم بتوزيع ثابت، ضع `dist/` كما هو واستورده من `./dist/index.js`. من فضلك أرسل `worker.js` و `shigusa.wasm` أيضاً. يمكن تحديد WASM في مكان آخر في `wasmUrl`. لاحظ النطاق العام لأن المتصفح سيحصل على PNG.
- `assets` يحدد الدليل الذي يحتوي على `avatar.json`. اسم المجلد في النهاية هو هوية. حدد `assets: { ito: "./assets/ito", other: "./assets/other" }` إذا كان هناك أكثر من واحد، واختر `character` أو `setCharacter()`. لقد تم تحميل جميع العناصر عند الاتصال، لذلك إذا كانت كبيرة، قم بتغيير `timeoutMs`.
- لا تذكر `url` من WebSocket. كل عميل يبدأ عامل مخصص واحد، وينتهي في `close()`. WASM هو ثابت `threads: 1` و `simd: false`. `processCpuPercent` هو `null`. JPEG يستخدم jpeg-encoder من Rust، و النسخة الأصلية تستخدم libjpeg-turbo، لذلك تختلف نتائج الضغط.

## الصورة والتشغيل

إذا كنت تستخدم WebSocket ، فتبدأ الخادم. يمكن إغفال `backend: "websocket"`.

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

### الوجه والجسم العلوي .

في الوضع اليدوي، يمكنك تحديد `headYaw` و `bodyYaw` بشكل مستقل. كلاهما `-1` على اليسار ، `0` في الأمام ، و `1` على اليمين. كل قيمة تعتمد على الوجه. على سبيل المثال، لإعادة الجسم إلى اليمين والوجه فقط إلى الأمام، ندعو `avatar.setParam("headYaw", 0)`. أثناء الدوران ، يمكنك استخدام الرموش التلقائية ، ووجهك ، وشكل وجهك ، و Lip Sync بواسطة `mouthOpen`.

`hello.hasPaintedViews` يظهر ما إذا كانت المواد متاحة ل 45 درجة يمينا أو يساراً. في الشخصيات المقابلة، `hello.view.painted` هو الحالة الأولية و `true` هو الحالة النهائية، والزاوية القصوى هي 45 درجة إلى اليسار أو اليمين. إذا لم يكن هناك استجابة، فإن إرسال `painted: true` سيبقى `false`، والحد الأقصى للوجه هو 21 درجة. الحد الأقصى للوجه يمكن تغييره لكل شخصية. يمكن الحصول على الحد الأقصى بالدرجات في `hello.params.find(p => p.id === "headYaw")?.maxDegrees`. الخادم القديم يتجاهل هذا الحقل. في الوضع المتابعة والتجربة، يتم التحكم في الاتجاه تلقائيا.

`avatar.setView({ painted: false })` يمكن أن يغير جميع الشخصيات إلى الرسم التقليدي. الحد الأعلى للوجه هو 21 درجة (إذا كانت إعدادات الشخصية أقل من هذا). يمثل الجسم الاتجاه من خلال العرض والموقع، `maxDegrees` من `bodyYaw` يتم حذفه. يمكن الحصول على الحد الأقصى بعد التغيير في `onHello`. العودة إلى الرسم الافتراضي في `painted: true`. عندما تحدد `preset` ، يجب أن تحدد `avatar.setView({ preset: "face", painted: false })` كما هو الحال عند الاستمرار في الرسم التقليدي ، لأن إغفال `painted` سيعيد القيمة الأولية لكل شخصية.

عندما يكون `painted` على و `hello.hasPaintedViews === true`، `full`، `portrait`، `face` يمكن استخدام الصورة الأصلية في الأمام و 45 درجة إلى اليسار وإلى اليمين. في الشكل القديم `layers-v1`، يتم تغطية قاعدة الوجه والجسم بشكل منفصل. في WASM، يجب عليك أن تنشر أيضا `parts/turn_face_left.png`، `parts/turn_face_right.png`، `parts/turn_torso_left.png`، `parts/turn_torso_right.png`.

`keyed-v1` للشخصيات الجديدة التي تم إنشاؤها من خلال اختيار 45 درجة إلى اليسار وإلى اليمين، يستخدم `parts/turn_head.png` و `parts/turn_torso_left.png` و `parts/turn_torso_right.png` لالتقاط الوجه المائل إلى اليسار وإلى اليمين. في WASM، قم بتوزيع هذه الثلاثة، واحتفظ بـ `headTurn` في `avatar.json`.

يقوم 「いと」 المصاحب باستخدام رسم خاص. وسوف تستخدم الرسومات الأصلية أثناء المشي والمضي قدما. عندما يظهر الجسم بأكمله أو يتم التقريب إلى الخصر، يستخدم الرسم الأصلي للجسم بأكمله بزاوية 45 درجة على اليسار أو اليمين، ويقوم برسم منحنيات التنورة والركبة وجانبي الأحذية وفقًا لاتجاه الجسم. تحرك إلى الأمام في اتجاه الكاميرا. عندما تقوم بتغيير وضع عرض الأجزاء ، يتم تشوه الأجزاء الأمامية ورسمها مع الحفاظ على الحد الأقصى للزاوية. إذا كنت تستخدم WASM، يجب عليك توفير `preview.png` و `parts/turn_left.png` و `parts/turn_right.png` بالإضافة إلى `ito-v2`، `parts/turn_full_left.png` و `parts/turn_full_right.png`.

### ملكية الإطار والوقت

- `frame.payload` هو `Uint8Array` باستثناء رأس AVF1. جميع المستمعين يرجعون إلى نفس البيانات. تعامل معه على أنه قراءة فقط. `payload.buffer` يحتوي على عناوين.
- استخدم API إذا كنت تحتاج إلى تحويل 0 أو `frame.copyPayload()` إذا كنت تريد نقل الملكية. في I420، Y و U و V متتالية دون فجوة، والطول هو `width * height * 3 / 2`. هذه صورة واحدة يمكن فك تشفيرها بمفردها في JPEG.
- `frameId` و `timestampUs` هما كلاهما `bigint` . يبدأ الرقم بـ 1 لكل اتصال، و قد يحدث نقص في الأرقام بسبب الإهمال أو تغيير الإعدادات. التوقيت هو الساعة المتزايدة الموحدة (µs) عند بدء الخادم أو العامل الرسم. إعادة معايير الفرق عند إعادة الاتصال.
- تحويل WebRTC إلى إطار فيديو، إدارة المسارات، التزامن مع الصوت، ومعالجة التداخل يتم تنفيذها من قبل التطبيق الذي يستورد SDK. حجم الفيديو يستخرج من كل إطار.
- إذا كنت قد استلمت في WebSocket الخاص بك، يمكنك استيراد `parseAvf1(packet)` فقط. الحجج هي `ArrayBuffer` أو `Uint8Array` (بما في ذلك Buffer من Node.js). إرسال استثناءات لرؤوس غير صحيحة أو الحجم.

## الاتصال والإخطار

| API | الحركة |
| --- | --- |
| `new ShigusaClient(options?)` | العنوان الافتراضي هو `ws://127.0.0.1:8090/ws`. الأولوية في الشكل هي `format`، استفسار URL، JPEG الخادم الافتراضي. تعيين `character` بشكل تعسفي لتحديد الهوية وتعيين الصورة على المستوى الأعلى. |
| `await connect()` | ينتظر hello من الشخصية المختارة وأول صورة تتطابق مع الشكل والأبعاد المحددة، ويعيد `Hello`. وإذا لزم الأمر، يمكنك الاشتراك في الفيديوهات الرئيسية قبل الاتصال. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | استكمال جزئي. انتظر الإطار الذي يتطابق مع الشكل والحجم بعد التغيير. لا يمكن التحقق من fps أو الجودة في AVF1، لذلك لا يمكن ضمان التطبيق الكامل. |
| `await setCharacter(id)` | ينتظر hello وصورة بعد الاختيار، ويرجع `Hello`. إذا كان نفس الهوية، لا تختار مرة أخرى، أرجع hello الحالي. |
| `connected` / `hello` | معلومات عن آخر شخصية تم استلامها، سواء كانت جاهزة للاتصال أم لا. hello لا تمثل القيمة الحالية لجميع العمليات. |
| `onHello` / `onStats` / `onWalk` | معلومات عن الشخصية المختارة، وحساب كل ثانية تقريبا، وإخطار حالة المشي. حتى عند تحديث قائمة الشخصيات، سوف ترد عبارة مرحبا. |
| `onFrame` | أنا أدعو كل إطار. أثناء معالجة Promise الذي يرسله المستمع، يتم إبقاء أحدث واحد فقط في انتظار ذلك المستمع. |
| `droppedFrames` | عدد النسخ المستبدلة أثناء الانتظار للمعالجة. يتم بدء جميع الاشتراكات في كل اتصال. عدد القطع على جانب الخادم أو العامل هو `stats.dropped`. |
| `onError` / `onDisconnect` | يبلغ عن الأخطاء مثل تحليل ومعالجة الاشتراكات، والانقطاعات غير المقصودة. فشل الاتصال وتغييرات الإعدادات سوف يتعامل مع رفض الوعد حتى من المدعو. |
| `close()` | توقف المعالجة وإعادة محاولة الاحتفاظ وقطع. يمكن استخدام نفس الحالة لإعادة الاتصال يدويا. |

كل `on…(listener)` يعيد دالة إلغاء الاشتراك. سوف تستمر الاشتراكات بعد إعادة الاتصال. لا توقف معالجة الجانب التطبيقي الذي يعمل بالفعل.

انتظر اتصالاً واحداً وتغييراً في الإعدادات واختيار شخصية. القيمة الافتراضية لـ `timeoutMs` هي 5000 مللي ثانية لكل منها. أغلق الاتصالات غير المؤكدة عند انتهاء الوقت المحدد. نطاق إعدادات الفيديو هو عدد زوجي من العرض والارتفاع 64- 2048 ، 1- 120 إطار في الثانية ، 1- 32 خيط ، maxError هو 0- 4 ، jpegQuality هو 1- 100 ، simd هو true false.

إذا كان `reconnect: true`، بعد الاتصال الأولي الناجح، يحاول الانقطاع غير المتوقع مع مضاعفة وقت الانتظار من 250 مللي ثانية إلى 5 ثوان كحد أقصى. الافتراضي هو معطل. أرجع خطأ إلى التطبيق عند فشل الاتصال الأولي. عند إعادة الاتصال، يتم إعادة تعيين الشخصيات وإعدادات الصورة، وإعادة العمليات التي تم إرسالها مؤخرًا. لا يقوم بإعادة تشغيل الحركة إلى الأمام أو استعادة موقع المشي أو وقت الحركة.

## العمليات

استخدم بعد الانتهاء من الاتصال. تسبب الهوية غير الصحيحة أو القيم خارج النطاق استثناء قبل الإرسال. الخادم لا يعيد استجابة ناجحة لكل عملية.

| الطريقة | أمثلة واستخدام |
| --- | --- |
| `setMode("manual")` | `pointer` (محدد)، `manual`، `demo`. عندما يقوم الروبوت بتحديد وجهه مثلا، فإنه يقوم بذلك يدويا. |
| `setPointer(0.3, -0.2)` | x و y هما -1 و 1 على التوالي. اليمين العلوي. |
| `setView({ preset: "portrait" })` | `full` (الجسم بأكمله)، `portrait` (الصورة)، `face` (الوجه). `portrait` عند الاتصال وتغيير الشخصيات. إعادة الاختيار سوف يعيد ضبط التعديلات. |
| `setView({ zoom: 1.2, panY: -0.4 })` | يقوم بتعديل زاوية الصورة المختارة إلى المعيار. التقريب هو 0.2 إلى 4، panX و panY هي -2 إلى 2. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | تحديث جزئي للعمليات التلقائية. انه يعمل |
| `setExpression("smile")` | اختار من `hello.expressions`. |
| `setMouthShape("rest")` | اختار من `hello.mouthShapes`. في شكل الفم والتعابير، يتم إعطاء الأولوية لتحديد الفم الذي تم تحديده لاحقًا. |
| `setParam("mouthOpen", 0.5)` | يستخدم هوية ونطاق `hello.params`. إذا كان هناك تغيير في الزاوية، فسوف يفتح فقط. |
| `setPart("hair_back", false)` | هوية `hello.parts` وقيمة العرض الصحيحة أو الخاطئة. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | إذا كان `hello.canWalkInPlace` أو `hello.canWalk` صحيحا، يمكن استخدام walk أو stop أو reset. تحتاج العمليات اليدوية ل forward و foot إلى `hello.canWalk`. السرعة 0.5-1.8، الليونة 0-1. |
| `reset()` | تم البدء في القيم اليدوية والانتقالات المسبقة والمشي. الرؤية، والطريقة، وعرض الأجزاء، والتعديلات التلقائية تظل كما هي. |

## التطوير والاختبار

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

اختبار الخادم الفعلي يختار الشخصيات الموجودة على الوصلة في جلسته الخاصة. لا تستخدم إنشاء API.

`test:parity` هو حجم مخرج مختلف مع ثلاثة زوايا، ومقارنة بايت I420 في الوضع اليدوي. `bench` يقيس WASM، وإذا حدد `SHIGUSA_URL`، فإن النسخة الأصلية تقيس أيضاً. يرجى تسجيل 「いと」 المرفقة مع الهوية الأصلية على الخادم. تشغيل `uv run ../../tools/verification/wasm.py` بعد `uv run --with playwright playwright install chromium` للتحقق من المتصفح.

<a id="measurements"></a>

### حالات القياس

Linux x64، Core i9-14900KF، Node.js 24.22.1، مع 「いと」، كامل الجسم، عرض، 648 × 864، 30 fps، رسم 1 thread، JPEG جودة 85. متوسط حوالي 3 ثوان باستثناء فترة ما بعد البدء. زمن المعالجة هو مجموع التحويل والرسم والتشفير، ولا يشمل النقل أو المعالجة على جانب التطبيق.

| بيئة التنفيذ | I420 | JPEG |
| --- | ---: | ---: |
| أصلي (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

على نفس الجهاز كروميوم 158، بعد حوالي ثانية واحدة من التسخين، WASM I420 كان 9.14 مللي ثانية (30.2 إطار في الثانية) و JPEG 12.55 مللي ثانية (30.0 إطار في الثانية). تختلف الأرقام حسب وحدة المعالجة المركزية، المتصفح، المواد، وعدد العمليات المتزامنة.
