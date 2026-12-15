# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · Deutsch · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

Das TypeScript-SDK ist für WebSocket-Distribution und lokales Zeichnen mit WebAssembly (WASM) gemeinsam. ESM-Paket für Node.js 22 oder höher und Modul Worker-fähige Browser. Die Typdefinition und WASM werden mitgeliefert und es gibt keine zusätzlichen npm-Abhängigkeiten während der Laufzeit.

## In App einbetten

[Die neueste Version von GitHub Releases herunterladen](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) und `shigusa-client.tgz` an der gleichen Stelle wie `package.json` in der Anwendung ausführen. Keine Entpackung oder Rust-Installation erforderlich.

```sh
npm install ./shigusa-client.tgz
```

### Pakete aus dem Quellcode erstellen

Bereiten Sie Rust und Node.js 22 oder höher vor und führen Sie es in einem Shigusa-Repository aus.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Kopieren Sie den erzeugten `shigusa-client-0.3.0.tgz` in das Projekt Ihrer Anwendung und installieren Sie ihn anwendungsseitig. Die Veröffentlichung in der npm-Registrierung ist nicht erforderlich.

```sh
npm install ./shigusa-client-0.3.0.tgz
```

Wenn Sie auf derselben Maschine entwickeln, können Sie `npm ci && npm run build` auf der SDK-Seite ausführen und `npm install /path/to/shigusa/sdk/typescript` auf der App-Seite verwenden. Wenn Sie die Quelle ändern, müssen Sie das SDK neu erstellen.

<a id="wasm"></a>

## Lokales Zeichnen mit WASM

Kopieren Sie den mitgelieferten `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` in den `assets/ito/` der Anwendung. Die tgz-Datei des SDK enthält keine Charaktermaterialien.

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

- Der relative Pfad von Node.js ist das Arbeitsverzeichnis des Prozesses. Sie können auch eine `file:`-URL und eine HTTP(S)-URL angeben.
- Der Browser löst die URL des Materials basierend auf der zu verteilenden Seite auf. Für statische Bereitstellungen platzieren Sie `dist/` wie es ist und importieren es aus `./dist/index.js`. Bitte geben Sie auch `worker.js` und `shigusa.wasm` an. Sie können WASM an einem anderen Ort als `wasmUrl` angeben. Beachten Sie die öffentlichen Bereiche, da der Browser PNG-Dateien abruft.
- `assets` gibt das Verzeichnis an, in dem sich `avatar.json` befindet. Der Verzeichnisname am Ende ist die ID. Wenn mehrere vorhanden sind, geben Sie `assets: { ito: "./assets/ito", other: "./assets/other" }` an und wählen Sie `character` oder `setCharacter()`. Da alle Materialien beim Verbinden geladen werden, ändern Sie `timeoutMs`, wenn es groß ist.
- `url` von WebSocket wird weggelassen. Jeder Client startet einen dedizierten Worker und beendet diesen bei `close()`. WASM ist fixiert für `threads: 1` und `simd: false`. `processCpuPercent` ist `null`. JPEG verwendet den jpeg-encoder von Rust, die native Version verwendet libjpeg-turbo, so dass die Komprimierungsergebnisse unterschiedlich sind.

## Bild und Ton

Starten Sie den Server, wenn Sie WebSocket verwenden. `backend: "websocket"` kann weggelassen werden.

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

### Gesichts- und Oberkörperorientierung

Im manuellen Modus können `headYaw` und `bodyYaw` unabhängig voneinander festgelegt werden. Beide sind `-1` auf der linken Seite des Bildschirms, `0` vorne und `1` rechts. Jeder Wert ist auf die Front bezogen. Um beispielsweise den Körper nach rechts zu drehen und nur das Gesicht nach vorne zu bringen, wird `avatar.setParam("headYaw", 0)` aufgerufen. Automatische Augenzwinkern, Gesichtsausdrücke, Mundbewegungen und `mouthOpen`-Lippensynchronisation sind während der Drehbewegung verfügbar.

`hello.hasPaintedViews` zeigt an, ob das Material für 45° links und rechts verfügbar ist. Bei den entsprechenden Charakteren wird `hello.view.painted` zu `true` und der maximale Winkel beträgt 45°. Wenn keine Antwort erfolgt, bleibt `painted: true` `false` und die Obergrenze der Fläche beträgt maximal 21°. Die Obergrenze für Gesichter kann für jeden Charakter geändert werden. `hello.params.find(p => p.id === "headYaw")?.maxDegrees` kann die Obergrenze in Grad erhalten. Auf alten Servern wird dieses Feld weggelassen. Im Demo-Modus wird die Lenkung automatisch gesteuert.

Mit `avatar.setView({ painted: false })` können Sie alle Charaktere auf die herkömmliche Zeichnung umschalten. Die obere Grenze des Gesichts beträgt 21° links und rechts (wenn die Charaktereinstellungen kleiner sind). Der Körper stellt die Ausrichtung durch Breite und Position dar, `maxDegrees` aus `bodyYaw` wird weggelassen. `onHello` erhält die Obergrenze nach dem Wechsel. Kehrt zur Standardzeichnung in `painted: true` zurück. Wenn Sie `preset` angeben und `painted` weglassen, wird der Anfangswert für jedes Zeichen zurückgesetzt. Geben Sie also `avatar.setView({ preset: "face", painted: false })` an, um die Zeichnung wie gewohnt fortzusetzen.

Wenn `painted` eingeschaltet ist und `hello.hasPaintedViews === true` aktiviert ist, können `full`, `portrait` und `face` die Vorderseite und 45° links und rechts verwenden. Das alte `layers-v1`-Format ergänzte die Basis und den Rumpf des Gesichts einzeln. WASM muss auch `parts/turn_face_left.png`, `parts/turn_face_right.png`, `parts/turn_torso_left.png` und `parts/turn_torso_right.png` bereitstellen.

`keyed-v1` der neu erzeugten Figur, die 45° links und rechts gewählt hat, verwendet `parts/turn_head.png`, `parts/turn_torso_left.png` und `parts/turn_torso_right.png`, die links und rechts schräge Gesichter enthalten. Verteilen Sie alle drei in WASM und behalten Sie `headTurn` in `avatar.json`.

Das mitgelieferte 「いと」 verwendet eine eigene Zeichnung. Sie benutzen das Originalbild, wenn sie gehen und sich bewegen. Wenn Sie in der Ganzkörperansicht oder beim Zoomen bis zur Hüfte arbeiten, verwenden Sie eine 45-Grad-Ganzkörperzeichnung, um den Rocksaum, die Knie und die Seiten der Schuhe entsprechend der Körperrichtung zu zeichnen. Beim Vorwärtsbewegen wird die Kamerarichtung berücksichtigt. Wenn Sie den Anzeigemodus eines Teils ändern, wird das vordere Teil verformt und gezeichnet, während die obere Winkelgrenze beibehalten wird. Wenn Sie WASM verwenden, müssen Sie zusätzlich zu `preview.png`, `parts/turn_left.png` und `parts/turn_right.png` auch `parts/turn_full_left.png` und `parts/turn_full_right.png` für `ito-v2` bereitstellen.

### Eigentümer und Zeit des Frames

- `frame.payload` ist `Uint8Array` ohne den AVF1-Header. Alle Listener verweisen auf dieselben Daten. Bitte behandeln Sie es als schreibgeschützt. `payload.buffer` enthält Kopfzeilen.
- Verwenden Sie API, wenn ein Offset von 0 erforderlich ist, und `frame.copyPayload()`, wenn Sie Eigentumsrechte übertragen. In I420 sind Y, U und V ohne Zwischenräume angeordnet und die Länge ist `width * height * 3 / 2`. Ein Bild, das in JPEG einzeln dekodiert werden kann.
- `frameId` und `timestampUs` sind beide `bigint` . Die Nummer beginnt mit 1 für jede Verbindung und fehlt, wenn sie zerstört oder die Einstellungen geändert werden. Die Zeit ist die monotone zunehmende Uhrzeit (µs), wenn der Server oder Worker das Zeichnen beginnt. Stellen Sie die Differenzkriterien bei einer erneuten Verbindung wieder her.
- Die Konvertierung von WebRTC in Videoframes, Track-Management, Synchronisierung mit Audio und Interrupt-Verarbeitung werden auf der App-Seite implementiert, die das SDK importiert. Die Videogröße wird von jedem Frame abgerufen.
- Wenn Sie die Nachricht auf Ihrem alten WebSocket empfangen haben, können Sie nur `parseAvf1(packet)` importieren. Die Argumente sind `ArrayBuffer` oder `Uint8Array` (einschließlich des Puffers von Node.js). Senden Sie Ausnahmen für ungültige Kopfzeilen oder Größen.

## Verbindungen und Benachrichtigungen

| API | Bewegung |
| --- | --- |
| `new ShigusaClient(options?)` | Die Standard-URL ist `ws://127.0.0.1:8090/ws`. Die Priorität der Formate ist `format`, URL-Abfragen und JPEG, die vom Server vorgegeben werden. Gibt `character` eine beliebige ID und Bildeinstellungen auf der obersten Ebene. |
| `await connect()` | Wartet auf hello des ausgewählten Zeichens und das erste Bild, das dem angegebenen Format und den angegebenen Maßen entspricht, und gibt `Hello` zurück. Die ersten Bilder werden bei Bedarf vor der Verbindung abonniert. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | Teilweise aktualisiert. Warten Sie auf einen Frame, der mit der geänderten Form und Größe übereinstimmt. Die Anwendung ist nicht garantiert, da fps, Qualität usw. in AVF1 nicht überprüft werden können. |
| `await setCharacter(id)` | Wartet auf hello und Video nach der Auswahl und gibt `Hello` zurück. Gibt den aktuellen hello zurück, wenn dieselbe ID vorhanden ist. |
| `connected` / `hello` | Ob die Verbindung bereit ist, hängt davon ab, welche Information der letzte Zielcharakter erhalten hat. hello gibt nicht den aktuellen Wert aller Operationen an. |
| `onHello` / `onStats` / `onWalk` | Informationen über den ausgewählten Charakter, Zählung etwa jede Sekunde und Benachrichtigung über den Gehstatus. Auch bei der Aktualisierung der Charakterliste erhält man Hello. |
| `onFrame` | Aufruf pro Frame. Während der Verarbeitung eines Promise, das von einem Listener zurückgegeben wurde, wird nur die neueste Promise für diesen Listener gewartet. |
| `droppedFrames` | Die Anzahl der ersetzten Dateien während der Verarbeitung. Initialisiert für jede Verbindung in der Summe aller Abonnements. Die Server- oder Worker-seitige Zerstörungszahl ist `stats.dropped`. |
| `onError` / `onDisconnect` | Benachrichtigt Sie über Fehler bei der Analyse und Abonnementverarbeitung sowie über unbeabsichtigte Unterbrechungen. Fehlgeschlagene Verbindungs- und Konfigurationsänderungen werden auch vom Aufrufer als Promise-Verweigerung behandelt. |
| `close()` | Abgebrochene Verarbeitung und Wiederholung abgebrochen. Für eine manuelle Wiederverbindung kann die gleiche Instanz verwendet werden. |

Jeder `on…(listener)` gibt eine Abmeldefunktion zurück. Das Abonnement wird auch nach einer erneuten Verbindung fortgesetzt. Die Verarbeitung von bereits laufenden Anwendungen wird nicht unterbrochen.

Bitte warten Sie auf Verbindungen, Konfigurationsänderungen und Zeichenauswahl. Der Standardwert für `timeoutMs` ist jeweils 5.000 ms. Schließt unbekannte Verbindungen, wenn die Zeit abgelaufen ist. Der Bereich der Videoeinstellungen ist eine gerade Zahl von Breite und Höhe 64 bis 2048, fps 1 bis 120, Threads 1 bis 32, maxError 0 bis 4, jpegQuality 1 bis 100 und simd ist ein True-False-Wert.

`reconnect: true` versucht es nach einer erfolgreichen ersten Verbindung erneut, wobei die Wartezeit bei unerwarteter Trennung von 250 ms auf maximal 5 Sekunden verdoppelt wird. Standardmäßig ist es ausgeschaltet. Gibt der Anwendung einen Fehler zurück, wenn die erste Verbindung fehlschlägt. Bei einer erneuten Verbindung werden die Charakter- und Bildeinstellungen neu festgelegt und die zuletzt übermittelten Aktionen wiederhergestellt. Es werden keine Vorwärtsbewegungen, Gehpositionen oder Animationszeiten wiederhergestellt.

## Operation

Verwenden, nachdem die Verbindung hergestellt wurde. Ungültige IDs oder Werte außerhalb des Bereichs werden vor dem Senden ausgeschlossen. Der Server gibt keine erfolgreichen Antworten für jeden Vorgang zurück.

| Methode | Beispiele und Anwendungen |
| --- | --- |
| `setMode("manual")` | In: `pointer`, `manual`, `demo`. Wenn der Bot die Ausrichtung des Gesichts oder andere Dinge angibt, wird manual verwendet. |
| `setPointer(0.3, -0.2)` | x und y sind jeweils −1 und 1. Rechts oben. |
| `setView({ preset: "portrait" })` | `full` (Ganzkörper), `portrait` (Porträt), `face` (Gesicht). Beim Verbinden und beim Zeichenwechsel ist `portrait`. Die erneute Auswahl setzt die Feineinstellungen zurück. |
| `setView({ zoom: 1.2, panY: -0.4 })` | Passt den ausgewählten Bildwinkel an den Standard an. Zoom ist 0,2 bis 4, panX und panY sind −2 bis 2. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | Teilweise automatische Aktualisierung. Das funktioniert auch. |
| `setExpression("smile")` | Auswahl aus `hello.expressions`. |
| `setMouthShape("rest")` | Auswahl aus `hello.mouthShapes`. Bei der Mundform und dem Gesichtsausdruck wird die später festgelegte Mundstellung bevorzugt. |
| `setParam("mouthOpen", 0.5)` | Verwenden Sie die ID und den Bereich von `hello.params`. Wenn der Mundwinkel beibehalten wird, ändert sich nur die Öffnung. |
| `setPart("hair_back", false)` | Die ID von `hello.parts` und der angezeigte True/False-Wert. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | Wenn `hello.canWalkInPlace` oder `hello.canWalk` wahr ist, können walk, stop und reset verwendet werden. Für die manuelle Bedienung von forward und foot wird `hello.canWalk` benötigt. Geschwindigkeit 0,5-1,8, Weichheit 0-1. |
| `reset()` | Initialisierung manueller und voreingestellter Übergänge und Walks. Ansichten, Modi, Teile und automatische Einstellungen bleiben erhalten. |

## Entwicklung und Test

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

Der Servertest wählt die vorhandenen Charaktere auf dem Zielserver in der Reihenfolge aus, in der sie in der Sitzung ausgewählt werden. Keine API-Generierung verwenden.

`test:parity` hat drei unterschiedliche Ausgabegrößen mit unterschiedlichen Bildwinkeln und vergleicht I420 mit einer manuellen Pose. `bench` misst WASM, und wenn `SHIGUSA_URL` angegeben wird, wird auch die native Version gemessen. Registrieren Sie den mitgelieferten 「いと」 mit der ursprünglichen ID auf dem Server. Führen Sie `uv run ../../tools/verification/wasm.py` nach `uv run --with playwright playwright install chromium` aus, um den Browser zu überprüfen.

<a id="measurements"></a>

### Messfall

Linux x64, Core i9-14900KF, Node.js 24.22.1, mitgeliefertes 「いと」, Full Body, Demo, 648 × 864, 30 fps, Drawing 1 Thread, JPEG Qualität 85. Dies ist der Durchschnitt von etwa 3 Sekunden, mit Ausnahme des Zeitraums unmittelbar nach dem Start. Die Verarbeitungszeit ist die Summe der Transformations-, Render- und Codierungszeit, ohne Übertragung oder anwendungsseitige Verarbeitung.

| Runtime | I420 | JPEG |
| --- | ---: | ---: |
| Native (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

Bei Chromium 158 auf derselben Maschine war I420 von WASM 9,14 ms (30,2 fps) und JPEG 12,55 ms (30,0 fps) in etwa einer Sekunde nach dem Aufwärmen. Die Zahlen variieren je nach CPU, Browser, Material und Anzahl der gleichzeitigen Ausführungen.
