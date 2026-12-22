# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · Italiano · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**Dai un volto al tuo agente AI.**

Shigusa è un server video leggero che anima un avatar 2D da una singola illustrazione. Il tuo assistente vocale può muovere le labbra mentre parla e cambiare espressione mentre ascolta.

**Un server può trasmettere più sessioni utilizzando solo CPU.** Ogni connessione WebSocket controlla il proprio avatar. Diversi utenti possono parlare con lo stesso personaggio o con personaggi diversi contemporaneamente.

La tua app riceve il video renderizzato su WebSocket . Utilizzare **JPEG** per la visualizzazione del browser o **I420** per l'ingresso video WebRTC.

[Scarica](#download) · [Avviare il server](#start) · [Guida per l'utente](guide.md) · [Creare un personaggio](#create) · [TypeScript SDK](#developers)

![Il visualizzatore Shigusa mostra quattro caratteri e i controlli per le espressioni e i movimenti della testa](../../viewer.png)

## Cosa puoi costruire?

| Caso d'uso | Ecco come funziona |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI receptionist o tutor di lingua | Abbina la bocca dell'avatar al discorso e invia audio e video al chiamante su WebRTC. |
| Guida al sito web | Visualizza i frame JPEG in arrivo nel browser. Shigusa gestisce le risorse e il rendering sul server. |
| Una conversazione tra agenti AI | Aprire un WebSocket per carattere. Animate la bocca dell’oratore e girate l’ascoltatore verso di lui. |

## Come funziona lo streaming

Crea il personaggio una volta da un'illustrazione o da un prompt di testo. Durante lo streaming, il renderer Rust viene eseguito su CPU senza una chiamata generativa GPU o AI.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** comprime i frame per ridurre la larghezza di banda. Questo è il valore predefinito nel visualizzatore del browser.
- **I420** invia video non compresso. Passa i fotogrammi direttamente a una sorgente video WebRTC compatibile senza decodifica JPEG o conversione del colore. Per ottenere i migliori risultati, eseguire il bot e Shigusa sulla stessa macchina per mantenere il traffico ad alta larghezza di banda locale.

Il bot sincronizza il video con l'audio e trasmette entrambi al chiamante attraverso un client WebRTC come LiveKit SDK.

### Utilizzo di CPU con quattro sessioni simultanee

Su un Core i9-14900KF , tutte e quattro le connessioni sostenevano **circa 30 fps a 648 × 864** con la demo per 「いと」 . La tabella mostra l'utilizzo medio del server CPU su tutte e quattro le connessioni.

| Formato | 45° gira abilitato | Disabilitato (limite 21°) | Riduzione di CPU |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | CPU logiche 1.10 | CPU logiche 0.84 | 24% |
| I420 | CPU logiche 1.09 | CPU logiche 0.96 | 12% |

Abilita le curve 45° per movimenti più ampi. Per le conversazioni principalmente frontali, disabilitarle per ridurre l'utilizzo di CPU. [Condizioni di prova e risultati a sessione singola](development.md#benchmarks)

<a id="download"></a>

## Scarica

Inizia con uno qualsiasi dei personaggi inclusi nel pacchetto 13. Non sono richiesti strumenti di sviluppo o chiave API.

Scarica l'ultima build per il tuo computer. Per un repository privato, accedere a un account GitHub con accesso.

| Computer | Scarica |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac (serie M) | [Apple Silicon per Mac][macos-arm64] |
| Mac （ Intel ） | [Versione Intel per Mac][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux (ARM 64 bit) | [Linux ARM64][linux-arm64] |

Puoi controllare il tipo di Mac selezionando "Informazioni su questo Mac" dal menu Apple in alto a sinistra dello schermo.

[Rilasci di GitHub](https://github.com/w-okada/shigusa/releases) fornisce anche le versioni precedenti e il file `SHA256SUMS` per verificare i download.

<a id="start"></a>

## Avviare il server

Per usare [Docker](../../docker.md), esegui `docker compose up --build` nella directory principale del repository e apri l’indirizzo del passaggio 3.

1. Estrarre l'archivio ( `.zip` su Windows , `.tar.gz` su Mac e Linux ). Trova la cartella contenente sia `assets` che `shigusa` (`shigusa.exe` su Windows).
2. Aprire un terminale in tale posizione ed eseguire uno dei seguenti comandi.
3. Tenere il terminale aperto. Visita [http://127.0.0.1:8090/](http://127.0.0.1:8090/) nel tuo browser. Dovreste vedere 「いと」 .

**Windows ( PowerShell )**

Digitare `powershell` nella barra degli indirizzi di Esplora file e premere Invio.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac e Linux**

In Terminale, digita `cd` seguito da uno spazio. Trascinare la cartella estratta nel terminale e premere Invio.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

Per uscire, premere **Ctrl + C** nel terminale. La prossima volta, iniziare con il punto 2.

## Prova i controlli

Scegli **Demo** per vedere il personaggio in conversazione. Selezionare **Seguire il puntatore** per tornare al controllo del mouse. Utilizza il menu della lingua in alto per cambiare l'interfaccia.

| Goal | Azione |
| -------------------------- | --------------------------------------------------------------------------------- |
| Modificare l'espressione | Scegliere un'espressione o fare clic sul carattere per un'espressione casuale della durata di circa tre secondi. |
| Zoom in | Selezionare Face sotto Framing o utilizzare la rotellina del mouse. |
| Spostare l'immagine | Trascinare con il pulsante destro del mouse. Scegliere Ritratto per reimpostare la visualizzazione. |
| Cammina. | Selezionare Corpo intero, quindi Cammina sul posto o Cammina in avanti (6 passi). |
| Mostra più caratteri | Selezionare Aggiungi visualizzazione e scegliere un nome nella parte superiore di ogni riquadro. |

[Anteprime e controlli dei personaggi](guide.md) · [Salvare e caricare caratteri](guide.md#transfer) · [Risoluzione dei problemi](guide.md#troubleshooting)

<a id="create"></a>

## Creare un personaggio

[Impostare gli strumenti di generazione](guide.md#setup) , selezionare Crea e fornire un'immagine o un testo. **Generazione invia immagini e testo a Google e incorre in spese Gemini API.**

Utilizzare [Controllare e riparare](guide.md#inspect) per controllare lampeggi e giri. Salvare una copia riparata mantenendo l'originale.

<a id="developers"></a>

## Per gli sviluppatori

Controllare un avatar da Node.js o il browser utilizzando il TypeScript SDK . Questo esempio si connette a un server Shigusa in esecuzione e riceve frame I420 di un avatar sorridente.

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

È anche possibile eseguire il rendering localmente con WebAssembly ( WASM ) usando lo stesso SDK senza eseguire un server.

- [Build dal sorgente](development.md#build) · [Pacchettare un rilascio](development.md#packaging)
- [Scaricate il software TypeScript SDK][typescript] ( `shigusa-client.tgz` ) · [Guida di SDK](sdk.md)
- [WebSocket e WASM](development.md#typescript) · [Formato del video frame](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
