# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · العربية · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**أعطي عميلك AI وجهاً**

Shigusa هو خادم فيديو خفيف الوزن يقوم بتحريك صورة 2D من رسم بياني واحد. يمكن لمساعدك الصوتي أن يحرك شفتيه عندما يتكلم ويغير التعبير عندما يستمع.

**يمكن لخادوم واحد أن يبث جلسات متعددة باستخدام CPU فقط .** كل اتصال WebSocket يتحكم في avatar الخاص به. يمكن لمستخدمين مختلفين التحدث إلى نفس الشخصية أو إلى شخصيات مختلفة في نفس الوقت.

تطبيقك يتلقى الفيديو المصور عبر WebSocket . استخدم **JPEG** لعرض المتصفح أو **I420** لمدخلات الفيديو WebRTC.

[تنزيل](#download) · [إبدأ الخادم](#start) · [دليل المستعمل](guide.md) · [إنشاء شخصية](#create) · [TypeScript SDK](#developers)

![جهاز العرض Shigusa الذي يظهر أربعة حروف وضوابط للتعابير وحركة الرأس](../../viewer.png)

## ماذا تستطيع أن تبني؟

| حالة الاستخدام | كيف يعمل |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI موظف استقبال أو مدرس لغات | تطابق فم الصورة مع الكلام وإرسال الصوت والفيديو إلى المتصل عبر WebRTC. |
| دليل الموقع الشبكي | عرض إطارات JPEG الواردة في المتصفح. Shigusa يتعامل مع الأصول والتمثيل على الخادم. |
| محادثة بين عملاء AI | فتح WebSocket واحد لكل حرف. حرك فم المتكلم ووجه المستمع نحو المتكلم. |

## كيف يعمل البث

أنشئ الشخصية مرة واحدة من رسم توضيحي أو نص. أثناء التدفق، يجري Rust renderer على CPU بدون GPU أو AI النداءات التوليدية.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** تضغط الإطارات لتقليل عرض النطاق الترددي. هذا هو الوضع الافتراضي في متصفح العرض.
- **I420** يرسل فيديو غير مضغوط. تسليم الإطارات مباشرة إلى مصدر فيديو WebRTC متوافق بدون JPEG فك التشفير أو تحويل اللون. لتحقيق أفضل النتائج، تشغيل الروبوت و Shigusa على نفس الجهاز لإبقاء حركة المرور عالية عرض النطاق الترددي محليا.

يقوم الروبوت بمزامنة الفيديو مع الصوت ويرسل كلاهما إلى المتصل من خلال عميل WebRTC مثل LiveKit SDK .

### استخدام CPU مع أربع جلسات متزامنة

في Core i9-14900KF ، كل الروابط الأربعة تدعم **في حدود 30 fps عند 648 × 864** مع عرض 「いと」 . ويبين الجدول متوسط استخدام حاسوب خدمة الشبكة CPU عبر جميع الوصلات الأربعة.

| الشكل | 45° تحولات متاحة | المعوقون (حد 21°) | خفض CPU |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | وحدات معالجة مركزية منطقية 1.10 | وحدات معالجة مركزية منطقية 0.84 | 24% |
| I420 | وحدات معالجة مركزية منطقية 1.09 | وحدات معالجة مركزية منطقية 0.96 | 12% |

تمكين 45° التحول لحركة أوسع. بالنسبة للمحادثات التي تتجه نحو الأمام في الغالب، قم بتعطيلها لتقليل CPU الاستخدام. [ظروف الاختبار ونتائج دورة واحدة](development.md#benchmarks)

<a id="download"></a>

## تنزيل

ابدأ بأي من حروف 13 المجمعة. ولا تلزم أدوات تطوير أو مفتاح API.

تحميل أحدث النسخة لجهازك. بالنسبة للمستودع الخاص، تسجيل الدخول إلى حساب GitHub مع الوصول.

| الحاسوب | تنزيل |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac (السلسلة M) | [Apple Silicon لـ Mac][macos-arm64] |
| Mac （ Intel ） | [النسخة Intel من أجل Mac][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux (ARM 64 بت) | [Linux ARM64][linux-arm64] |

يمكنك التحقق من نوع Mac الخاص بك عن طريق اختيار "About This Mac" من قائمة Apple في أعلى اليسار من الشاشة.

كما يوفر [الإطلاقات GitHub](https://github.com/w-okada/shigusa/releases) نسخا سابقة وملف `SHA256SUMS` للتحقق من عمليات التنزيل.

<a id="start"></a>

## إبدأ الخادم

للتشغيل باستخدام [Docker](../../docker.md)، نفّذ `docker compose up --build` في المجلد الجذر للمستودع، ثم افتح العنوان الوارد في الخطوة 3.

1. استخراج الأرشيف (`.zip` على Windows، `.tar.gz` على Mac و Linux). ابحث عن المجلد الذي يحتوي على كل من `assets` و `shigusa` (`shigusa.exe` على Windows).
2. افتح محطة طرفية في ذلك المكان وتشغيل أحد الأوامر التالية.
3. إبقي المحطة مفتوحة اذهب إلى [http://127.0.0.1:8090/](http://127.0.0.1:8090/) في متصفحك. يجب أن تروا 「いと」 .

**Windows ( PowerShell )**

أدخل `powershell` في شريط عنوان مستكشف الملفات واضغط على Enter.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac وLinux**

في المحطة الطرفية، اكتب `cd` يليه مساحة. اسحب المجلد المستخرج إلى الطرفية واضغط على Enter.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

للخروج، اضغط على **CTRL+C إعادة توجيه** في المحطة الطرفية. في المرة القادمة، تبدأ بالخطوة 2.

## حاول التحكم

اختار **عرض إيضاحي** لرؤية الشخصية في المحادثة. اختر **مؤشر متابعة** للعودة إلى التحكم بالفأرة. استخدم قائمة اللغات في الأعلى لتغيير الواجهة.

| الهدف | الإجراء المتخذ |
| -------------------------- | --------------------------------------------------------------------------------- |
| تغيير التعبير | اختار تعبيرا أو انقر على الرمز للحصول على تعبير عشوائي يستغرق حوالي ثلاث ثوان. |
| التقريب | اختر وجه تحت الإطار أو استخدم عجلة الفأرة. |
| تحريك الصورة | اسحب بالزر الأيمن. اختار الرأسي لإعادة العرض. |
| المشي | حدد الجسم بأكمله، ثم المشي في مكانه أو المشي إلى الأمام (خطوات 6). |
| أظهر عدة حروف | انقر على إضافة عرض واختار اسماً في أعلى كل بلاط. |

[استعراضات الشخصية والتحكمات](guide.md) · [حفظ وتحميل الحروف](guide.md#transfer) · [حل المشاكل](guide.md#troubleshooting)

<a id="create"></a>

## إنشاء شخصية

[إنشاء أدوات توليد البيانات](guide.md#setup)، انقر على إنشاء وتقديم صورة أو نص. **يرسل المولد الصور والنصوص إلى Google ويتكبد رسوم Gemini API.**

إستخدم [التفتيش والإصلاح](guide.md#inspect) للتحقق من الاهتزازات والتحولات. حفظ نسخة معدلة مع الاحتفاظ بالأصلي.

<a id="developers"></a>

## للمطورين

التحكم في صورة من Node.js أو المتصفح باستخدام TypeScript SDK . هذا المثال يتصل بخادم Shigusa قيد التشغيل ويتلقى إطارات I420 من صورة ابتسامة.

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

يمكنك أيضاً عرض محلياً مع WebAssembly (WASM ) باستخدام نفس SDK دون تشغيل خادم.

- [بناء من المصدر](development.md#build) · [تجميع إصدار](development.md#packaging)
- [تنزيل الوثيقة TypeScript SDK][typescript] ( `shigusa-client.tgz` ) · [دليل SDK](sdk.md)
- [WebSocket وWASM](development.md#typescript) · [شكل إطار الفيديو](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
