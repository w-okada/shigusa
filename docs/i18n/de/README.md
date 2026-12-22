# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · Deutsch · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**Geben Sie Ihrem AI Agent ein Gesicht.**

Shigusa ist ein leichtgewichtiger Videoserver, der einen 2D Avatar aus einer einzigen Illustration animiert. Ihr Sprachassistent kann seine Lippen bewegen, während er spricht, und den Ausdruck ändern, während er zuhört.

**Ein Server kann mehrere Sitzungen streamen, indem er nur den CPU verwendet.** Jede WebSocket-Verbindung steuert ihren eigenen Avatar. Verschiedene Benutzer können mit demselben Charakter oder mit verschiedenen Charakteren gleichzeitig sprechen.

Ihre App empfängt gerendertes Video über WebSocket . Verwenden Sie **JPEG** für Browser-Anzeige oder **I420** für WebRTC Videoeingang.

[Download](#download) · [Starten Sie den Server](#start) · [Benutzerhandbuch](guide.md) · [Einen Charakter erstellen](#create) · [TypeScript SDK](#developers)

![Der Shigusa-Viewer zeigt vier Zeichen und die Steuerelemente für Ausdrücke und Kopfbewegungen](../../viewer.png)

## Was kannst du bauen?

| Use Case | Wie es funktioniert |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI Empfangsdame oder Sprachlehrer | Passen Sie den Mund des Avatars der Sprache an und senden Sie Audio und Video über WebRTC an den Anrufer. |
| Webseiten-Leitfaden | Zeigt eingehende JPEG Frames im Browser an. Shigusa verwaltet die Assets und das Rendering auf dem Server. |
| Ein Gespräch zwischen AI Agenten | Öffnen Sie einen WebSocket pro Zeichen. Animieren Sie den Mund des Sprechers und drehen Sie den Zuhörer zum Sprecher. |

## So funktioniert Streaming

Erstellen Sie den Charakter einmal aus einer Illustration oder einer Textaufforderung. Während des Streamings läuft der Rust-Renderer auf dem CPU ohne einen GPU- oder generativen AI-Aufruf.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** komprimiert Frames, um die Bandbreite zu reduzieren. Dies ist die Standardeinstellung im Browser-Viewer.
- **I420** sendet unkomprimiertes Video. Übergeben Sie die Frames direkt an eine kompatible WebRTC-Videoquelle ohne JPEG-Decodierung oder Farbkonvertierung. Führen Sie den Bot und Shigusa auf derselben Maschine aus, um den hohen Bandbreitenverkehr lokal zu halten.

Der Bot synchronisiert das Video mit Audio und streamt beides an den Anrufer über einen WebRTC-Client wie den LiveKit SDK.

### CPU-Nutzung mit vier gleichzeitigen Sitzungen

Auf einem Core i9-14900KF unterstützten alle vier Verbindungen **über 30 fps bei 648 × 864** mit dem Demo für 「いと」. Die Tabelle zeigt die durchschnittliche Server-CPU-Nutzung über alle vier Verbindungen.

| Format | 45° dreht aktiviert | Deaktiviert (21°-Limit) | CPU-Reduktion |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | 1.10 logische CPUs | 0.84 logische CPUs | 24% |
| I420 | 1.09 logische CPUs | 0.96 logische CPUs | 12% |

Aktivieren Sie 45°-Drehungen für breitere Bewegungen. Bei hauptsächlich frontseitigen Gesprächen deaktivieren Sie diese, um die CPU-Nutzung zu reduzieren. [Testbedingungen und Einzelsitzungsergebnisse](development.md#benchmarks)

<a id="download"></a>

## Download

Beginnen Sie mit einem der 13-Charaktere. Es werden keine Entwicklungstools oder API-Schlüssel benötigt.

Laden Sie den neuesten Build für Ihren Computer herunter. Melden Sie sich für ein privates Repository bei einem GitHub-Konto mit Zugriff an.

| Computer | Download |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac (M-Serie) | [Apple Silicon für Mac][macos-arm64] |
| Mac （ Intel ） | [Intel-Version für Mac][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux (ARM 64 Bit) | [Linux ARM64][linux-arm64] |

Du kannst deinen Mac-Typ überprüfen, indem du im Apple-Menü oben links auf dem Bildschirm "Über diesen Mac" auswählst.

[GitHub Releases](https://github.com/w-okada/shigusa/releases) bietet auch frühere Versionen und die `SHA256SUMS`-Datei, um Downloads zu überprüfen.

<a id="start"></a>

## Starten Sie den Server

Für [Docker](../../docker.md) führen Sie `docker compose up --build` im Stammverzeichnis des Repositorys aus und öffnen die Adresse aus Schritt 3.

1. Entpacken Sie das Archiv ( `.zip` auf Windows , `.tar.gz` auf Mac und Linux ). Finden Sie den Ordner, der sowohl `assets` als auch `shigusa` enthält (`shigusa.exe` auf Windows).
2. Öffnen Sie an diesem Speicherort ein Terminal und führen Sie einen der folgenden Befehle aus.
3. Lassen Sie das Terminal offen. Besuchen Sie [http://127.0.0.1:8090/](http://127.0.0.1:8090/) in Ihrem Browser. Sie sollten 「いと」 sehen.

**Windows ( PowerShell )**

Geben Sie `powershell` in die Adressleiste des Datei-Explorers ein und drücken Sie die Eingabetaste.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac und Linux**

Geben Sie im Terminal `cd` gefolgt von einem Leerzeichen ein. Ziehen Sie den extrahierten Ordner in das Terminal und drücken Sie Enter.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

Zum Beenden drücken Sie **Strg + C** im Terminal. Beim nächsten Mal beginnen Sie mit Schritt 2 .

## Probieren Sie die Bedienelemente aus

Wählen Sie **Demo**, um den Charakter in einer Unterhaltung zu sehen. Wählen Sie **Folgen Sie dem Zeiger**, um wieder zur Maussteuerung zurückzukehren. Verwenden Sie das Sprachenmenü oben, um die Oberfläche zu ändern.

| Goal | Action |
| -------------------------- | --------------------------------------------------------------------------------- |
| Ausdruck ändern | Wählen Sie einen Ausdruck oder klicken Sie auf das Zeichen für einen zufälligen Ausdruck, der etwa drei Sekunden dauert. |
| Zoomen Sie ein | Wählen Sie Gesicht unter Framing oder verwenden Sie das Mausrad. |
| Das Bild verschieben | Ziehen Sie mit der rechten Maustaste. Wählen Sie Hochformat, um die Ansicht zurückzusetzen. |
| Walk | Wählen Sie Ganzkörper, dann Gehe an Ort und Stelle oder Gehe vorwärts (6 Schritte). |
| Mehrere Zeichen anzeigen | Wählen Sie Ansicht hinzufügen aus, und wählen Sie oben auf jeder Kachel einen Namen aus. |

[Charaktervorschauen und -steuerelemente](guide.md) · [Zeichen speichern und laden](guide.md#transfer) · [Fehlerbehebung](guide.md#troubleshooting)

<a id="create"></a>

## Einen Charakter erstellen

[Einrichten der Generierungstools](guide.md#setup) , wählen Sie Erstellen und geben Sie ein Bild oder Text an. **Generation sendet Bilder und Text an Google und entsteht Gemini API Gebühren.**

Verwenden Sie [Inspektion und Reparatur](guide.md#inspect), um Blinken und Wenden zu überprüfen. Speichern Sie eine reparierte Kopie, während Sie das Original behalten.

<a id="developers"></a>

## Für Entwickler

Steuern Sie einen Avatar von Node.js oder den Browser mit dem TypeScript SDK . Dieses Beispiel verbindet sich mit einem laufenden Shigusa-Server und empfängt I420-Frames eines lächelnden Avatars.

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

Sie können auch lokal mit WebAssembly ( WASM ) rendern, indem Sie dasselbe SDK verwenden, ohne einen Server auszuführen.

- [Aus dem Quellcode erstellen](development.md#build) · [Paketieren einer Veröffentlichung](development.md#packaging)
- [Laden Sie das Programm herunter TypeScript SDK][typescript] ( `shigusa-client.tgz` ) · [SDK Guide](sdk.md)
- [WebSocket und WASM](development.md#typescript) · [Videoframe-Format](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
