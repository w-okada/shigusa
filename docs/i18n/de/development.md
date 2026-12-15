# Shigusa-Entwicklungsleitfaden

[English](../../development.md) · [日本語](../ja/development.md) · [简体中文](../zh-Hans/development.md) · [繁體中文](../zh-Hant/development.md) · [한국어](../ko/development.md) · [Español](../es/development.md) · [Português (Brasil)](../pt-BR/development.md) · [Français](../fr/development.md) · Deutsch · [Italiano](../it/development.md) · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · [Bahasa Indonesia](../id/development.md) · [Bahasa Melayu](../ms/development.md) · [বাংলা](../bn/development.md)

[Start und Download](README.md) · [Bedienungsanleitung](guide.md) · [SDK](#typescript) · [Generierung](#create) · [Distribution](#packaging) · [Verifikation](#tests)

<a id="build"></a>

## Aus dem Quellcode starten

Führen Sie es aus dem Projektstamm aus.

Rust 1.96 bestätigt. Der Build benötigt CMake und den C-Compiler, um libjpeg-turbo zu kompilieren. Auf × 86/× 86-64 wird die SIMD-Optimierung für JPEG aktiviert, wenn Sie NASM vor dem Build installieren. Die Tasten Python und API werden nicht benötigt, wenn Sie nur die entsprechenden Zeichen bewegen möchten.

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

Öffnen Sie [http://localhost:8090/](http://localhost:8090/). Zuerst folgt es dem Zeiger. Mit dem Demo-Modus können Sie die Bewegung der Konversation ausprobieren, mit dem manuellen Modus können Sie Parameter ausprobieren. Um die Atmung manuell zu ändern, schalten Sie "Atmen" aus.

## Aufbau des Projekts

Shigusa ist ein Distributionssystem, das aus einem Bild oder Text einen 2D-Avatar erstellt und in einem Browser ausführt. Es gibt zwei Möglichkeiten, die Rust-Render-Engine auf einem Server auszuführen und in WebSocket zu verteilen, oder sie als WebAssembly (WASM) in einem Browser oder Node.js-Worker auszuführen. Der Browser ist standardmäßig auf JPEG (Qualität 85) eingestellt. Sie können auch unkomprimierte I420 RAW für die Bildverarbeitung wählen.

| Verzeichnis | Inhalt |
| --- | --- |
| [core/](../../../core/) | In: `shigusa-core`. Materialien, Animationen, Zeichnungen, Handlungen, I420 und AVF1 |
| [wasm/](../../../wasm/) | `shigusa-wasm` wird mit dem Worker des SDK ausgeführt. JPEG wird mit Rust komprimiert . |
| [server/](../../../server/) | Ausführbare Dateien für Rust `shigusa`, Viewer, Charaktermaterial, Zeichnungstest |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 Sie können Videos empfangen und Avatare steuern . |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | Python Paket `shigusa_gen`. Materialgenerierung, -prüfung und -transformation |
| [tools/verification/](../../../tools/verification/) | Überprüfen Sie die Bereitstellung und den Browser |
| [docs/sdk.html](../../sdk.html?lang=de) | TypeScript SDK Guide. Installationsanweisungen, Ausführungsbeispiele, API-Referenzen |
| `work/` | Daten und Protokolle werden erzeugt. Laufzeit-Erzeugung und Ausnahme von Git-Verwaltung |

## Anzeige und Material

Wenn Sie Gesichts- und Körperausrichtung verwenden, wird der manuelle Modus aktiviert. Links, Vorne oder Rechts dreht das Gesicht und den Oberkörper zusammen. Der Winkel kann mit zwei Schiebereglern angepasst werden. Personen mit links- und rechtsseitigen Materialien können ihr Gesicht um bis zu 45° bewegen, bei nur vorderen Materialien um bis zu 21°. Blinzeln, Gesichtsausdrücke und Mundbewegungen sind während der Drehung möglich. Wenn mehrere Personen unterschiedliche maximale Gesichtswinkel haben, wird der Anteil an der jeweiligen Obergrenze angezeigt.

Der Bildschirmwinkel bei der ersten Verbindung und beim Charakterwechsel in der Einzelspieleransicht ist **Porträt**. **Ganzkörper-, Porträt- und Gesichtsfotografie** kann mit dem Bildwinkel umgeschaltet werden. Die Auflösung des Streams bleibt unverändert. Mit der Funktion „Winkel und Parameter feinjustieren“ können Sie die Vergrößerung und Position anpassen. Wenn Sie denselben Winkel erneut auswählen, werden die Anpassungen zurückgesetzt.

**Wir zeichnen 45 Grad links und rechts .** ist anfänglich nur für die entsprechenden Zeichen aktiviert. Wenn kein Material vorhanden ist, wird es ausgegraut. In der Mehrspieler-Ansicht werden die Aktionen der ausgewählten Charaktere angezeigt, und die Aktionen werden auf alle beteiligten Charaktere übertragen. Wenn Sie diese Option ausschalten, werden alle Charaktere mit dem Vordergrundmaterial gezeichnet. Das Gesicht ist manuell bis zu 21° nach links und rechts, bei Zeigerverfolgung bis zu 17,9°. Der Körper verändert seine Breite und Position, um die Richtung anzuzeigen, und der Schieberegler zeigt den Grad der Verformung zwischen -100 und 100%. Wenn Sie die Bildschirmwinkel wechseln, bleibt das Häkchen aktiviert.

Wenn das Haar ausgeschaltet ist, überlappen sich die Vorderhaare und bei Charakteren, deren linke und rechte Seitenhaare bis zum Kinn reichen, werden die Haare und die Tiefe der Ohren kombiniert, um den Abstand zwischen den Augen zu verringern. Kurze Haare und Katzenohren sind ausgeschlossen. Der Gesichtstiefe-Faktor ist standardmäßig 0,45 und bei 「いと」 0,43. `tuning.classicYawHeight` (0 bis 1) von `avatar.json` kann nur ausgeschaltet eingestellt werden. Wenn Sie den Wert verringern, wird die Bewegung der Augen und Nasen beim Gesichtsschütteln verringert. Wird es weggelassen, wird das angegebene `tuning.yawHeight` über den Standardwert erhöht.

Wenn 「いと」 aktiviert ist, werden die Vorder- und Rückseite des Originals in jeder Bildecke des Ganzkörpers, Porträts oder Gesichts ergänzt. Sie benutzen das Originalbild, wenn sie gehen und sich bewegen. Wenn Sie in der Ganzkörperansicht oder beim Zoomen bis zur Hüfte arbeiten, verwenden Sie eine 45-Grad-Ganzkörperzeichnung, um den Rocksaum, die Knie und die Seiten der Schuhe entsprechend der Körperrichtung zu zeichnen. Beim Vorwärtsbewegen wird die Kamerarichtung berücksichtigt. Wenn Sie den Anzeigemodus eines Teils ändern, wird das vordere Teil verformt und gezeichnet, während die obere Winkelgrenze beibehalten wird.

Das Zeichnen von 「いと」 verwendet einen dedizierten Matching-Punkt und das Zeichnen von `avatar.json` verwendet `"portraitRig": "ito-v2"`. Verteilen Sie die ursprünglichen `preview.png` und `parts/turn_left.png`, `parts/turn_right.png`, `parts/turn_full_left.png` und `parts/turn_full_right.png` zusammen. Das alte `ito-v1`-Format kann auch mit der üblichen Zeichnung geladen werden. Sie sind auch in der ZIP-Datei des Charakters enthalten. Wenn Sie den Viewer mit dem entsprechenden Zeichen starten, wird die Anzahl der Threads auf maximal 4 gesetzt, abhängig von der Anzahl der logischen Kerne des Servers.

Bei Personen, deren linkes und rechtes Ohr als unabhängige Teile über dem Kopf liegen, wird die Position und Größe der Ohren beim Lesen automatisch ermittelt. Die entsprechenden Charaktere können ihre Ohren mit den Schiebereglern links und rechts von "Katzenohren" senken oder erhöhen. Die Ohren steigen vor Lächeln und Überraschung, fallen vor Trauer und Wut und bei einem Augenzwinkern sinkt nur ein Ohr. Wenn Sie „Wackeln“ ausschalten, werden die Ohren nicht mehr wackeln und manchmal auch nicht mehr knistern, wenn Sie den Kopf bewegen. Die Ohren, die in den Haaren gezeichnet sind, können nicht bewegt werden.

### Geh- und Positionsfähigkeit

- Für Ganzkörpergänge verwenden Sie entweder Beinteile oder ein Ganzkörpermaterial, das die Beine in zwei Teile aufteilt, um ein Bild des Rumpfes zu erhalten. Letzteres ist ein Material mit `fixedFromY`, das die Position des Fußes aus dem transparenten Spalt unter dem Fuß abschätzt. Die Beinbewegungen werden nicht angezeigt, wenn sie nicht erkennbar sind, z. B. durch ein langes Kleid.
- Wenn Sie das Gehen mit dem ganzen Körper unterstützen, können Sie die Beine auf der linken und rechten Seite des Bildschirms separat während des Stillstands anpassen. Vorwärts und rückwärts bedeutet, dass man den Fuß nach vorne bewegt, wenn man ihn nach rechts bewegt, und Knie bedeutet, dass man das Knie beugt und den Fuß anhebt, wenn man ihn nach rechts bewegt.
- Das Gehen auf der Stelle dauert so lange an, bis es aufhört. Drückt man die Vorwärts-Taste (6 Schritte), geht es von der leicht gezogenen Ecke des Bildschirms nach vorne und hält automatisch an. Drücken Sie erneut, um von vorne zu beginnen. Die Geschwindigkeit liegt zwischen 0,5 und 1,8 mal.
- Sie können Ihren Gang mit dem Schieberegler zwischen „normal“ und „weich“ einstellen. Sie können auch mit den Schaltflächen an beiden Enden umschalten. Der Bildschirm ist standardmäßig auf "Glätte" eingestellt. Die Füße in der Mitte halten, Armschwingen und Schwankungen des Oberkörpers unterdrücken. Die Schrittbreite vor und zurück ändert sich von der nächsten „Vorwärtsbewegung“ an, kann aber auch während des Gehens angepasst werden.
- Stopp stoppt das Gehen in der aktuellen Tiefe und kehrt in die manuell eingestellte Beinstellung zurück. "Zurück zum Standpunkt" setzt auch die Beinstellungen zurück und bringt sie in die vorherige Position zurück.

Die Anpassung der Schrägstellung ist in `keyed-v1` möglich. Der Wert wird in Pixeln eines Standardbildes von 768 X920 angegeben.

### Begleitcharakter-ID

Der Server enthält die folgenden 13 Objekte. Die ursprüngliche Anzeige ist 「いと」. Sie können zwischen den Charakteren wechseln.

| Charakter (Vorschau) | Verzeichnisname und Zeichen-ID |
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

### Senden und Empfangen von ZIP-Dateien

Die ZIP-Datei enthält `avatar.json`, das Bild des zu verweisenden Teils und eine Vorschau. Die geladenen Charaktere werden in `imported-…/` im Materialverzeichnis gespeichert und sind nach dem Neustart verfügbar.

 Sie können ZIP-Dateien mit `GET /api/characters/<id>` abrufen und ZIP-Dateien mit `POST /api/characters` senden. `Content-Type` beim Senden ist `application/zip`. Bei Erfolg wird HTTP 201 und ein JSON mit den neuen `id` und `name` zurückgegeben. Bei LAN-Verbindungen geben beide den Code für die Generierung im `X-Avatar-Code`-Header an.

<a id="typescript"></a>

### TypeScript-App verwenden

Sie können Node.js 22 oder höher oder [TypeScript SDK](sdk.md) aus einer Browser-App importieren. Öffnen Sie [TypeScript-SDK-Leitfaden](../../sdk.html?lang=de) in Ihrem Browser, um Beispiele und Anleitungen für die einzelnen Methoden zu erhalten. Wenn Sie [Distributed SDK](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) verwenden, führen Sie `npm install ./shigusa-client.tgz` im Anwendungsverzeichnis aus. Wenn Sie ein SDK aus dem Quellcode erstellen, stellen Sie sicher, dass Rust und Node.js 22 oder höher installiert sind, und führen Sie im Repository-Verzeichnis Folgendes aus.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Kopieren Sie den erzeugten `shigusa-client-<version>.tgz` in die Anwendung und führen Sie `npm install ./shigusa-client-*.tgz` auf der Anwendungsseite aus. Wenn der Server gestartet ist, können Sie ESM wie folgt verwenden:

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

Der Standardwert für `backend` ist `"websocket"`. Ändern Sie den obigen Konstruktor wie folgt, um das Zeichnen mit der Hand zu ermöglichen: Kopieren Sie die Materialverzeichnisse (`avatar.json` und `parts/`) in die Anwendung.

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM ermöglicht die Verwendung von API für die gleichen Video- und Bedienfunktionen, ohne den Shigusa-Server zu starten. Siehe auch [Materialspezifikation und Messverfahren](sdk.md#wasm). Die Konvertierung, Übertragung und Synchronisierung von Audiodateien in LiveKit wird auf der App-Seite implementiert. Verwenden Sie `frame.copyPayload()`, um nur das Bild mit einem Offset von 0 zu übergeben. Siehe auch [AVF1 Framework](#avf1).

### Format und JPEG-Qualität

Sie können zwischen JPEG und I420 RAW für jede Verbindung wechseln, indem Sie die Übertragungsformate in den Streaming-Einstellungen wählen. JPEG kann die Qualität zwischen 1 und 100 anpassen. Ein niedrigerer Wert verringert normalerweise die Übertragungsrate. Sie können die Effekte in den Felder "Framerate" und "Empfangsbandbreite" unterhalb des Bildes sehen. JPEG zeigt Canvas 2D an, I420 RAW wird in WebGL angezeigt.

Der externe Client verbindet sich mit `ws://localhost:8090/ws`. Um I420 RAW aus der ersten Binärnachricht zu erhalten, geben Sie auf Botseite `ws://localhost:8090/ws?format=i420` an. `hello.config` wird bei der Verbindung mit `format` und `jpegQuality` kombiniert. Nach der Verbindung können Sie zwischen den folgenden Optionen wechseln, indem Sie eine Textnachricht senden:

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

Der ursprüngliche Bildwinkel von WebSocket und WASM ist `portrait`. Der `snapshot`-Befehl erzeugt ein Porträt, wenn `--preset` ausgelassen wird. Der Bildwinkel in WebSocket wird in `{"type":"view","preset":"face"}` angegeben. `full` (Ganzkörper), `portrait` (Porträt) und `face` (Gesicht) unterstützt. Siehe auch [Bildwinkel im SDK festlegen und feinjustieren](../../sdk.html?lang=de#framing).

<a id="avf1"></a>

#### AVF1 Framework

Jede binäre WebSocket-Nachricht enthält einen [Shigusa-spezifischen AVF1-Header](../../../core/src/frame.rs) und ein Videobild. Alle Zahlen sind vorzeichenlos. Mehrbytewerte verwenden Little Endian. **Das Format ist mit dem alten 16-Byte-Header inkompatibel.** Laden Sie den Viewer nach dem Serverupdate neu. Externe Clients müssen von `compression` auf `format` umstellen.

| Byte-Position | Field | Inhalt |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0` ist I420 RAW, `1` ist JPEG |
| 5 | HeaderSize | Die Anzahl der Bytes im Header. Heute heißt es `32`. |
| 6〜7 | Flags | Reservierungsgebiete. Heute heißt es `0`. |
| 8〜9 | Width | Breite in Pixeln |
| 10〜11 | Height | Höhe in Pixeln |
| 12〜15 | DataSize | Anzahl der Bytes der Videodaten ohne Header |
| 16〜23 | FrameId | Frame-Nummer, beginnend mit 1 pro Verbindung |
| 24〜31 | TimestampUs | Monotone Taktsteigerung bei Zeichnungsbeginn (in Mikrosekunden) |

Der Empfänger überprüft `HeaderSize >= 32` und `HeaderSize + DataSize == messageLength` und liest das Video von der Position `HeaderSize`. Kurz nach einer Format- oder Auflösungsänderung kann es sein, dass Sie bereits gesendet wordenen Frames erhalten. Überprüfen Sie die Kopfzeile jedes Mal. I420 ist in der Y-U-V-Ebene ohne Abstand angeordnet und misst Breite x Höhe x 3/2 Byte. JPEG ist ein Bild, das alleine dekodiert werden kann.

- `FrameId` wird vor dem Senden in die Warteschlange gesetzt. Wenn Sie das Format, die Auflösung oder die Zeichen ändern, bleibt die Sequenz erhalten. Ein Frame, der unterbrochen wird, hat eine fehlende Nummer und kehrt bei einer erneuten Verbindung auf 1 zurück.
- `TimestampUs` wird von einem gemeinsamen Ausgangspunkt innerhalb des Prozesses gemessen, der `CLOCK_MONOTONIC` in Unix-Systemen und anderswo ist. Diese Zeit ist nicht identisch mit der Unix-Zeit, die für das Datum verwendet wird. Der Zeitvergleich mit einem Gerät, das eine andere Uhr verwendet, erfordert eine Anpassung. JavaScript kann beide 64-Bit-Werte mit `DataView.getBigUint64(offset, true)` lesen.
- Der Server behält bis zu zwei Videodateien, die noch übertragen werden müssen. Wenn der Server voll ist, wird das älteste Video gelöscht. Beim Aktualisieren der Charakterinformationen (`hello`) werden alte Warteschlangen entfernt. Steuerbenachrichtigungen und Statistiken werden getrennt vom Video aufbewahrt. Der Browser lässt die letzte Bilddatei warten, bis sie gezeichnet wird.
- `dropped` ist die Anzahl der Frames, die der Server während des Zählzeitraums zerstört hat, und `encodeMs` ist die durchschnittliche Zeit für die Erstellung von Frames einschließlich Header. Das Zeichenintervall des Betrachters ist der Zeitunterschied zwischen den beiden letzten empfangenen Frames geteilt durch die Differenzzahl.

<a id="benchmarks"></a>

### Multi-Session Distribution Load

Shigusa verwaltet die Bewegung und Zeichnungseinstellungen des Avatars für jede WebSocket-Verbindung. Auch wenn Sie die gleiche Figur auswählen, wird das Video für jede Verbindung separat gezeichnet.

Gemessen mit Linux x64, Intel Core i9-14900KF und Shigusa v0.3.0 Release Builds. Die CPU-Auslastung in der Tabelle ist die CPU-Zeit aller Serverprozesse in allen Sitzungen geteilt durch die vergangene Zeit. 1.0 entspricht der Verwendung einer logischen CPU.

| Ausgabeformat | Anzahl der gleichzeitigen Verbindungen | 45 Grad links und rechts | Aus | Off-Load-Rate |
| --- | ---: | ---: | ---: | ---: |
| JPEG (Qualität 85) | 1 | 0,39 Punkte | 0,28 Punkte | Etwa 29 %. |
| JPEG (Qualität 85) | 4 | 1,10 Punkte | 0,84 Punkte | Etwa 24 %. |
| I420 | 1 | 0,37 Punkte | 0,26 Punkte | Etwa 30 %. |
| I420 | 4 | 1,09 Punkte | 0,96 Punkte | Etwa 12 %. |

Jede Verbindung spielte eine 「いと」-Demo im Porträtmodus, 648 × 864, 30 fps, Draw 1 Thread ab. Der Winkel ist die Obergrenze der Gesichtsrichtung. Während der Demonstration ändert sich die Ausrichtung des Gesichts. Im TypeScript-SDK kann diese Funktion in `avatar.setView({ painted: false })` ausgeschaltet werden.

Wir haben Node.js mit WebSocket auf derselben Maschine verbunden, drei Sekunden gewartet, bis alle Verbindungen hergestellt waren, und dann 15 Sekunden lang unter allen Bedingungen gemessen. Unter allen Bedingungen erreichte jede Verbindung eine Empfangsgeschwindigkeit von etwa 30 fps und es fehlten keine Framenummern. Die Reduzierung wird auf der Basis der CPU-Auslastung berechnet, bevor sie gerundet wird.

Die Verarbeitung auf der Empfängerseite, die Audiogenerierung und die WebRTC-Verteilung sind nicht enthalten. Die tatsächliche Auslastung variiert je nach CPU, Charakter, Bewegung, Auflösung und Anzahl der Render-Threads.

## Server-Einstellungen

<a id="lan"></a>

### Auf einem anderen Gerät öffnen

Standardmäßig wird auf allen IPv4-Schnittstellen gewartet. Wenn 8090 von einem anderen Dienst verwendet wird, starten Sie `server/` wie folgt:

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

Öffnen Sie von einem Terminal im selben LAN aus eine URL auf der LAN-Seite (z. B. `http://192.168.0.3:8091/`), die im Startprotokoll angezeigt wird. Wenn mehrere IP-Adressen vorhanden sind, zeigt das Protokoll die Adresse des Standardpfads an. WebSocket verwendet denselben Host und Port. Jede Verbindung hat ein eigenes Bild und eigene Einstellungen.

Um die Wartezeit zu begrenzen, geben Sie für `--host` eine LAN-seitige IP-Adresse oder für `127.0.0.1` eine lokale IP-Adresse an. Verwenden Sie es in einem vertrauenswürdigen Netzwerk, da es keine Authentifizierung oder Verschlüsselung für Videostreams bietet. Von außerhalb des LAN können Sie bestehende VPN- oder SSH-Verbindungen verwenden. Wenn Sie eine SSH-Verbindung zum Server herstellen können, führen Sie `ssh -N -L 18091:127.0.0.1:8091 user@host` auf Ihrem Terminal aus und öffnen Sie `http://127.0.0.1:18091/` während der Verbindung.

### Als Linux-Benutzerdienst starten

Wenn Sie auf `server/` Folgendes ausführen, wird systemd als temporärer Dienst `shigusa.service` gestartet. Bitte führen Sie die Anweisung mit freiem Port 8091 aus.

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

Das Ende ist `systemctl --user stop shigusa.service`. Der temporäre Dienst ist nicht für den automatischen Start konfiguriert. Wenn Sie ein Projekt verschieben, stoppen Sie es vor dem Verschieben und wiederholen Sie die obigen Schritte für das Ziel.

### Standbild und Messung

Führen Sie es unter `server/` aus. Wenn `--character` weggelassen wird, wird der Anfang der Liste verwendet. Wenn Sie ein anderes Zeichen verwenden, können Sie `--character` einen Verzeichnisnamen direkt unter `assets/` geben.

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw` (Gesicht) und `bodyYaw` (Oberkörper) sind links auf dem Bildschirm `-1`, vorne `0` und rechts auf dem Bildschirm `1`. Wenn die 45°-Zeichnung aktiviert ist, wird das Gesicht im obigen Beispiel um 45° nach rechts und der Körper um 22,5° nach rechts gedreht. `tuning.yawDegrees` in `avatar.json` stellt den maximalen Winkel des Gesichts zwischen 0 und 45° ein. Bei nur vorderen Materialien ist die Obergrenze der Fläche zwischen dieser Einstellung und 21°, je nachdem, was kleiner ist.

Der letzte Befehl erzeugt einen grafisch gezeichneten Testcharakter für alle Rollen in `assets/test/`. Nach dem Hinzufügen wird der Server neu gestartet. Die Optionen für jeden Unterbefehl können in `--help` überprüft werden.

<a id="create"></a>

## Erstelle einen Charakter

Von hier aus wird es im Projektpfad ausgeführt. Benötigt Python 3.11 oder höher und uv.

### Erstellen aus Viewer (kostenpflichtig)

Erkennen Sie die `tools/shigusa-gen` des Projekts beim Serverstart. Sie können den normalen Startbefehl verwenden. Wenn Sie aus einem eigenen Arbeitsverzeichnis booten möchten, geben Sie `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets` an. Für die Generierung werden Python 3.11 oder höher, uv und serverseitige `GEMINI_API_KEY` oder `GOOGLE_API_KEY` benötigt. `.env` direkt unter dem Projekt wird bei jeder Erstellung geladen.

1. Öffnen Sie neben "Charakter" die Schaltfläche "+ Erstellen" und geben Sie den Namen und die Art des Charakters an. Neue Charaktere werden mit 2K 9:16 und Kreaturen mit 2K 3:4 Ganzkörperstrukturen erzeugt. Aktivieren Sie die Option „Auch Material für 45°-Zeichnungen erzeugen“, wenn Sie eine Figur mit 45°-Zeichnung verwenden möchten. Der ursprüngliche Zustand ist ausgeschaltet.
2. Wählen Sie ein Bild aus oder ziehen Sie es mit "Aus einem Bild" ab, oder geben Sie mit "Von der Eingabeaufforderung" einen Stil, ein Aussehen usw. ein. Standbilder können in PNG, JPEG oder WebP (10 MiB, 8192 px, bis zu 24 Megapixel) und Texte bis zu 2000 Zeichen sein. Das Bild wird in ein PNG-Format mit einer Länge von 2048 Pixeln konvertiert, wobei die Ausrichtung korrigiert und Metadaten entfernt werden.
3. Wenn Sie eine Loopback-URL wie `http://127.0.0.1:8091/` auf dem Server öffnen, ist kein Code erforderlich. Für die Erstellung und Wiederaufnahme von einer LAN-Adresse aus geben Sie den Code ein, um eine `work/generation/access-code.txt` zu generieren, die automatisch vom Server erzeugt wird. Die API-Taste wird nicht in den Browser eingegeben. HTTP verschlüsselt die Kommunikation nicht, daher sollten Sie es für vertrauenswürdige LAN- oder SSH-Übertragungen verwenden.
4. Bestätigen Sie den externen Versand und die Gebühren und klicken Sie auf "Generierung starten". Verwenden Sie Gemini API, um ein Master-Modell zu erstellen und Teile aus einem Bild zu extrahieren. Eingaben und Materialien werden an Google gesendet, und Wiederholungen sind kostenpflichtig. Die Figurenbilder werden 19-mal aus einem Bild und 20-mal aus einer Eingabeaufforderung ohne Wiederholung erzeugt. Wählen Sie 45° links und rechts, erhöhen Sie die Winkel jeweils um drei, sodass es 22 bzw. 23 werden. Die Nutzung wird in `usage.json` im Arbeitsverzeichnis protokolliert.
5. Die Übertragung wird während der Erstellung fortgesetzt. Die "extrahierten Teile" enthalten Miniaturansichten von Haar und Augen, die die Prüfung bestanden haben, sowie Namen, die in einer neuen Reihenfolge angezeigt werden. Da einige Teile nach der Extraktion links und rechts getrennt werden, kann die Anzahl der Punkte im Bild von der Anzahl der Teile abweichen, die beim Zeichnen verwendet werden. Das Schließen des Dialogs stoppt die Verarbeitung nicht. Wenn Sie denselben Browser und die gleiche URL verwenden, können Sie auch nach dem erneuten Laden die Anzahl der abgeschlossenen Prozesse, die Namen der laufenden Teile und die Anzahl der Versuche sehen. Wenn Sie fertig sind, klicken Sie auf „Zeichen anzeigen“, um die Zeichen zu wechseln. Andere Verbindungen werden weiterhin angezeigt.
6. Wenn Sie bei einem Fehler auf „Fortfahren“ klicken, werden die gespeicherten Materialien übernommen. Die fehlenden Teile werden lokal erneut überprüft und die erfolgreichen Bilder wiederverwendet. Die erneute Untersuchung ist kostenlos. Es gibt keine verfügbaren Kandidaten und wenn Sie ein neues Bild erstellen, wird eine API-Gebühr erhoben.

Wenn Sie 45° links und rechts auswählen, werden nachdem die erforderlichen Materialien für die Vorderseite vorhanden sind, die linke und rechte Seite des Gesichts mit Haaren, Augen und Mund in einem Bild zusammengefasst und der Körper wird jeweils links und rechts erzeugt. API-Generierung fügt `painted=true` der Abfrage beim Start hinzu (nur `preset=human`, Standard ist `false`).

Wählen Sie 45° links und rechts und verwenden Sie für die neu erzeugten Figuren 「てん」, 「ろく」, 「こと」, 「ジン」 und `"portraitRig": "keyed-v1"`. Ermittelt automatisch die Korrespondenzen von Augen, Nase, Mund, Kinn und Haaren aus den Frontteilen und dem schrägen Gesicht und speichert sie in `headTurn` von `avatar.json`. Die Berechnung und Überprüfung der Verformung erfolgt auf dem Server, ohne zusätzliche API-Aufrufe. Wenn die Prüfung der Gesichtsausrichtung oder der Übereinstimmungspunkte fehlschlägt, versucht das Programm erneut, das Gesicht zu neigen, bevor es mit der Erzeugung des Körpers fortfährt. Überprüfen Sie nach der Erzeugung die Konturen und Blickwinkel auf dem Weg von links nach rechts.

Verwenden Sie für die Migration ein ZIP-Archiv, das `parts/turn_head.png` und die beiden `parts/turn_torso_left.png`- und `parts/turn_torso_right.png`-Dateien enthält. Sie können auch vorhandene `layers-v1`s laden. Die Katzenohren von 「こと」 und 「ジン」 können in `earL` und `earR` einzeln bewegt werden, auch wenn sie schräg stehen.

Die Generierung erfolgt jeweils einmal pro Serverprozess. Materialien, Eingaben, Protokolle und Prüfergebnisse bleiben in `work/generation/generated-…/` erhalten. Der fertige Charakter wird standardmäßig in `server/assets/generated-…/` registriert und kann von allen Benutzern auf demselben Server ausgewählt werden. Bitte veröffentlichen Sie nicht den Code, das Bild oder die Eingabe.

[Wir werden die Bewegung überprüfen und sie reparieren.](guide.md#inspect)

### Gespeicherte Ebenen verwenden (kostenlos)

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar` ist eine Einstellung, um den Hals und die Kleidung an die Form des Kragens von "Akari" anzupassen. `--sleeve-seams 308 652` trennt die auf dem Rumpf gezeichneten linken und rechten Ärmel, um zu verhindern, dass sie doppelt mit der Armschicht angezeigt werden. Diese Werte werden nicht auf andere Materialien übertragen, sondern nur angegeben, wenn sie für das Material erforderlich sind.

Dieses Beispiel kann verwendet werden, wenn `work/akari/` vorhanden ist. Um das angepasste Streamingmaterial zu schützen, geben Sie die Konvertierungsergebnisse an `work/akari-preview/` aus. `work/akari/` ist die lokale Arbeitsdaten. Bewahren Sie es auf, um die Mutterversion, alle Tests, Ebenen und Verwendungen zu enthalten. Verwenden Sie nur konvertiertes Material für die Bereitstellung. Das Testergebnis wird in `report.json` angezeigt, die Wiederholung und Differenz in `preview/`. Die Konvertierung aktualisiert die Ausgabedatei mit demselben Namen.

### Neu generieren (kostenpflichtig)

Die Standardfigur ist `--preset human --image-size 2K --aspect-ratio 9:16`. Ich empfehle ein Gemälde, das den ganzen Körper von vorne zeigt. Das Modell ergänzt die Kleidung und Schuhe, die bei der Eingabe nur des Oberkörpers unsichtbar sind. Die 9:16-Figuren werden unter Beibehaltung der Pixelgröße der erzeugten Ebene umgewandelt, und die erste Darstellung ist ein Porträt. Wenn Sie den gesamten Körper anzeigen möchten, verwenden Sie entweder den Viewer "All Body" oder `setView({ preset: "full" })` aus dem SDK. Sie können die Auflösung des Streams separat festlegen.

Geben Sie `--aspect-ratio 1:1` an, um den Oberkörper einer herkömmlichen Figur zu erzeugen. Wenn Sie eine gespeicherte quadratische Musterdatei wiederverwenden, wird automatisch das herkömmliche Seitenverhältnis ausgewählt und wie üblich in 960 × 1280 konvertiert. Verwenden Sie beim Ändern der Konfiguration ein neues Arbeitsverzeichnis, damit die vorhandenen Teile nicht vermischt werden.

Setzen Sie den Schlüssel für Gemini API auf die Umgebungsvariable `GEMINI_API_KEY` oder `GOOGLE_API_KEY`. Wenn Sie `.env` auf Root setzen, wird es wie folgt geladen: Entfernen Sie `--env-file .env`, wenn es direkt in der Umgebungsvariablen festgelegt ist. Bilder und Anweisungen werden an die Google-API gesendet. Überprüfen Sie [Preisliste](https://ai.google.dev/gemini-api/docs/pricing) und [Bildgenerierung API](https://ai.google.dev/gemini-api/docs/image-generation) im Voraus. Es wird eine Gebühr erhoben, wenn Sie es wiederholen.

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

Wenn die 9:16-Figur noch ein vorderes Erzeugungsverzeichnis hat, können Sie mit dem folgenden Befehl nur 45° Material links und rechts hinzufügen. Wenn Sie die Erstellung mit der Neuerstellung kombinieren möchten, geben Sie `--steps master,parts,variants,turns,check` für `generate` an. `--painted` wird auch für die Konvertierung benötigt.

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

Führen Sie denselben Befehl erneut aus, wenn Sie unterwegs angehalten werden. Vorhandene Bilder werden ignoriert, fehlende Teile werden entfernt und `attempts/`-Kandidaten werden erneut geprüft, mit Ausnahme von Bildern, die älter als die Extraktionsquelle sind. Wenn Sie ein anderes Bild erstellen, geben Sie ein anderes Arbeitsverzeichnis an. `--force` überspringt die erneute Überprüfung der Kandidaten und erstellt auch die bestehende Ausgabe des ausgewählten Prozesses neu. Da `--only` die extrahierten Ebenen zusammenzieht, verwenden Sie auch `--steps`, um das Muster zu erhalten.

<a id="packaging"></a>

## Eine Distribution erstellen

[release.json](../../../release.json) direkt unter dem Repository verwaltet die Produktversion und die Charaktere, die mit dem Server geliefert werden.

- Nach der Aktualisierung von `version` synchronisiert `--sync` die Versionen, Sperrdateien und Installationsbeispiele der Rust-, TypeScript-SDKs und Python-Generatortools. AVF1- und Materialformatversionen werden separat verwaltet.
- Für `characters` wird der Verzeichnisname direkt unter `server/assets/` in der angezeigten Reihenfolge angegeben. Fügen Sie die `avatar.json`-, `preview.png`- und PNG-Teile der Verteilung zu Git hinzu. Lokale Materialien, die nicht in der Konfiguration enthalten sind, werden am Ende der Liste angezeigt und nicht in der Distribution enthalten.
- Wenn Sie den Server neu erstellen, spiegelt sich die neue Reihenfolge wider. Das tgz-Archiv für das TypeScript-SDK enthält WASM, die Materialien werden separat angegeben.

Das Beispiel zeigt die Erstellung unter Linux x64.

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

Der Name des Archivs ist `shigusa-v<version>-<platform>.tar.gz` (Windows ist `.zip`). Die Version kann in `shigusa --version`, dem Header des Viewers und `hello.version` im SDK ermittelt werden.

### GitHub Releases veröffentlichen

[GitHub Actions](../../../.github/workflows/build.yml) erstellt und testet durch Push, Pull Request und manuelle Ausführung. Eine Veröffentlichung wird nur erstellt, wenn ein `vX.Y.Z`-Tag verschoben wird, der mit der Version von `release.json` übereinstimmt.

1. Aktualisieren Sie `release.json` und starten Sie `python3 tools/release.py --sync`. Überprüfen Sie die Unterschiede, übertragen Sie die Änderungen und pushen Sie sie an `master`.
2. Führen Sie den folgenden Befehl für die zu verteilenden Commits aus: Geben Sie die Änderung ein, da die Meldung im Tag die Beschreibung der Veröffentlichung ist.

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. [Liste der Builds](https://github.com/w-okada/shigusa/actions/workflows/build.yml) bestätigt den Erfolg des `release`-Jobs und öffnet [Die neueste Version](https://github.com/w-okada/shigusa/releases/latest).

Wenn alle fünf Servertypen und das SDK die Tests bestanden haben, werden die Ergebnisse des gleichen Builds mit einem festen Dateinamen registriert. `releases/latest/download/…` in der README bezieht sich auf die neueste Version, so dass es nicht notwendig ist, jede Version neu zu schreiben. Jedes Release enthält auch `SHA256SUMS`, das sechs SHA-256-Dateien aufzeichnet.

<a id="tests"></a>

## Ich werde es überprüfen.

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

Als nächstes führen Sie es mit dem lokalen Server aus. Alle automatischen Tests rufen nicht die Generierungs-API auf.

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

Wenn Sie ein vorhandenes Chromium verwenden, können Sie den Pfad der ausführbaren Datei auf `CHROMIUM` setzen. Das Bild wird an `work/browser/` ausgegeben. Die Aktualisierung des Basisabbilds erfolgt nach der visuellen Überprüfung der beabsichtigten Änderung durch `server/` auf `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden`.
