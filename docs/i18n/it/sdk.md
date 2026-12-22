# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · Italiano · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

TypeScript SDK comune per la distribuzione WebSocket e il rendering locale WebAssembly (WASM). Pacchetto ESM per Node.js 22 e versioni successive e browser compatibili con Module Worker. Include la definizione di tipo e WASM, senza dipendenze aggiuntive da npm durante l'esecuzione.

## Incorpora nell'app

Per eseguire [Scarica l'ultima versione da GitHub Releases](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz), posizionare `shigusa-client.tgz` nella stessa posizione di `package.json` nell'applicazione. Non è richiesta alcuna espansione o installazione di Rust.

```sh
npm install ./shigusa-client.tgz
```

### Creare pacchetti dal codice sorgente

Si prega di preparare Rust e Node.js 22 o superiori ed eseguirli dal repository Shigusa.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Copia l'`shigusa-client-0.3.1.tgz` generato nel progetto dell'applicazione e installalo sul lato dell'applicazione. La pubblicazione nel registro di npm non è necessaria.

```sh
npm install ./shigusa-client-0.3.1.tgz
```

Per sviluppare sullo stesso computer, è possibile eseguire `npm ci && npm run build` sul lato SDK e `npm install /path/to/shigusa/sdk/typescript` sul lato applicazione. Ricompilare l'SDK dopo aver modificato i sorgenti.

<a id="wasm"></a>

## Disegna localmente con WASM

Copia l'`server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` fornito nell'`assets/ito/` dell'applicazione. Il tgz dell'SDK non contiene il materiale dei personaggi.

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

- Il percorso relativo di Node.js è la directory di lavoro standard del processo. Puoi anche specificare un URL `file:` e un URL HTTP(S).
- Il browser risolve l'URL della risorsa in base alla pagina da distribuire. Per una distribuzione statica, posiziona `dist/` come è e importa da `./dist/index.js`. Si prega di fornire anche `worker.js` e `shigusa.wasm`. La WASM in un'altra posizione può essere specificata come `wasmUrl`. Attenzione al campo pubblico, perché il browser riceverà PNG.
- `assets` indica la directory in cui si trova `avatar.json`. Il nome della directory alla fine è l'ID. Se sono più di uno, specifica `assets: { ito: "./assets/ito", other: "./assets/other" }` e scegli `character` o `setCharacter()`. Se il file è molto grande, aggiusta `timeoutMs` perché tutti i materiali vengono caricati al momento della connessione.
- WebSocket e `url` sono ignorati. Ogni client avvia un worker dedicato e termina con `close()`. WASM, `threads: 1` e `simd: false` sono fissi. `processCpuPercent` è `null`. JPEG usa il codificatore jpeg di Rust, mentre la versione nativa usa libjpeg-turbo.

## Video e operazioni

Avviare il server per l'utilizzo con WebSocket. `backend: "websocket"` può essere omesso.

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

### Orientamento del viso e del busto .

In modalità manuale, è possibile specificare separatamente `headYaw` e `bodyYaw`. Il primo è `-1`, il secondo `0` e il terzo `1`. Tutti i valori sono basati sul fronte. Per esempio, per riportare il corpo verso destra e solo la faccia verso l'alto, si chiama `avatar.setParam("headYaw", 0)`. Durante la rotazione, è possibile utilizzare le palpebre automatiche, le espressioni, le labbra e il lip sync con `mouthOpen`.

`hello.hasPaintedViews` indica se sono disponibili materiali per 45° a sinistra e a destra. La posizione iniziale di `hello.view.painted` è `true` e l'angolo massimo è di 45°. In caso di mancata corrispondenza, `painted: true` rimane `false` e il limite superiore della faccia è di 21°. Il colore del viso può essere modificato in base al personaggio. In `hello.params.find(p => p.id === "headYaw")?.maxDegrees`, il limite superiore può essere ottenuto in gradi. Questo campo è omesso nei vecchi server. In caso di emergenza, il sistema di controllo è automatico.

In `avatar.setView({ painted: false })`, tutti i personaggi vengono riportati al loro aspetto originale. Il limite superiore del volto è di 21° (se il personaggio è impostato su un valore inferiore). Il corpo rappresenta l'orientamento con la larghezza e la posizione, `maxDegrees` di `bodyYaw` è omesso. `onHello` riceverà il limite massimo dopo la commutazione. Ritorna al disegno standard in `painted: true`. Se si specifica `preset` e si omette `painted`, si ritorna al valore iniziale per ogni carattere. Per continuare a disegnare come di consueto, specificare `avatar.setView({ preset: "face", painted: false })`.

Quando `painted` è attivato e `hello.hasPaintedViews === true` è attivo, `full`, `portrait` e `face` possono usare il disegno originale frontale e 45° a sinistra e a destra. Nella vecchia forma `layers-v1`, la base e il corpo del volto erano separati. Per WASM, fornisci anche `parts/turn_face_left.png`, `parts/turn_face_right.png`, `parts/turn_torso_left.png` e `parts/turn_torso_right.png`.

Il personaggio `keyed-v1`, che è stato creato selezionando 45° a sinistra e a destra, utilizza `parts/turn_head.png`, `parts/turn_torso_left.png` e `parts/turn_torso_right.png` per catturare i volti inclinati a sinistra e a destra. Il WASM deve distribuire tutti e tre i pacchetti, mentre il `avatar.json` deve mantenere il pacchetto `headTurn`.

「いと」 è fornito con un disegno dedicato. Si usano anche per il camminare e per il camminare in avanti. Quando il corpo è completamente visibile o quando si ingrandisce fino alla vita, si usano disegni a 45° per disegnare tutto il corpo, compresi i fianchi della gonna, le ginocchia e i lati delle scarpe. La direzione di marcia è quella della telecamera. Quando si cambia lo stato di visualizzazione di una parte, la parte frontale viene deformata e disegnata mantenendo il limite superiore dell'angolo. Per WASM, distribuire `preview.png`, `parts/turn_left.png` e `parts/turn_right.png`, mentre per `ito-v2` distribuire `parts/turn_full_left.png` e `parts/turn_full_right.png`.

### Proprietà e tempo del frame

- `frame.payload` è `Uint8Array` esclusa l'intestazione AVF1. Tutti gli ascoltatori hanno accesso agli stessi dati. Trattarlo come di sola lettura. `payload.buffer` contiene anche un'intestazione.
- Usare API per chi ha bisogno di un offset iniziale pari a 0 o `frame.copyPayload()` per chi vuole trasferire la proprietà. In I420, Y, U e V sono allineati senza spazio e la loro lunghezza è `width * height * 3 / 2`. Questa è una singola immagine che può essere decodificata in JPEG.
- `frameId` e `timestampUs` sono entrambi `bigint` . I numeri iniziano con 1 per ogni connessione e possono essere persi a causa di rotture o modifiche alle impostazioni. L'orario è l'orologio incrementale monocromatico (µs) dell'inizio del disegno del server o del worker. Ripristina i criteri di differenza quando ti riconnetterai.
- La conversione di WebRTC in fotogrammi video, la gestione delle tracce, la sincronizzazione con l'audio e l'interpolazione sono implementate dall'applicazione che importa l'SDK. La dimensione dell'immagine viene ottenuta da ogni fotogramma.
- Se hai ricevuto un messaggio con il tuo vecchio WebSocket, puoi importare solo `parseAvf1(packet)`. Gli argomenti sono `ArrayBuffer` o `Uint8Array` (include il buffer di Node.js). Invia eccezioni per intestazioni o dimensioni non valide.

## Connessioni e notifiche

| API | Azione |
| --- | --- |
| `new ShigusaClient(options?)` | Il suo codice ISO è `ws://127.0.0.1:8090/ws`. La priorità del formato è `format`, la richiesta di URL e JPEG predefinito dal server. In `character`, l'ID e l'impostazione dell'immagine sono impostati al livello superiore. |
| `await connect()` | Attende il primo video che corrisponde al formato e alle dimensioni specificate, e restituisce `Hello`. Il videoclip è stato girato prima della pubblicazione del singolo. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | Aggiornamento parziale. La forma e le dimensioni del corpo cambiano con l'età. La qualità e l'efficienza di AVF1 non possono essere garantite, in quanto non è possibile verificare il completamento della procedura. |
| `await setCharacter(id)` | Dopo la selezione, aspetta il hello e l'immagine e restituisce `Hello`. Se l'ID è lo stesso, restituisce l'attuale hello senza selezionarlo nuovamente. |
| `connected` / `hello` | La connessione viene effettuata tramite l'ultimo collegamento ricevuto. Il hello non rappresenta il valore attuale di tutte le operazioni. |
| `onHello` / `onStats` / `onWalk` | Information about the selected character, aggregation every about 1 second, and notification of walking status. La lista dei personaggi è aggiornata. ^ Hello! |
| `onFrame` | Chiamare tutti i personaggi. Il ritorno di Riley al lavoro lo costringe a rinunciare ad un'altra carriera. |
| `droppedFrames` | Il numero di sostituzioni in attesa di trattamento. Tutte le connessioni sono iniziali. Il numero di distruzioni da parte del server o del worker è `stats.dropped`. |
| `onError` / `onDisconnect` | La comunicazione di errori, come l'analisi e l'esecuzione di sottoscrizioni, nonché le interruzioni non intenzionali. Il fallimento di una connessione o di un cambiamento di configurazione comporta il rifiuto della Promise anche da parte del chiamante. |
| `close()` | La ripresa e il recupero sono stati interrotti. La riconnessione manuale può utilizzare la stessa istanza. |

Ogni `on…(listener)` restituisce una funzione di annullamento della sottoscrizione. L'abbonamento continuerà dopo la riconnessione. Non è possibile interrompere l'esecuzione di un'applicazione già in esecuzione.

Wait for connections, configuration changes, and character selections one by one. Il valore predefinito per `timeoutMs` è 5.000 ms. Chiude le connessioni non sicure al timeout. L'intervallo delle impostazioni video è pari a 64-2048, fps da 1 a 120, threads da 1 a 32, maxError da 0 a 4, jpegQuality da 1 a 100 e simd è vero/falso.

`reconnect: true` riprova dopo una connessione iniziale riuscita, con un tempo di attesa raddoppiato da 250 ms a un massimo di 5 secondi in caso di disconnessione imprevista. Per impostazione predefinita è disattivato. Quando la connessione iniziale non riesce, restituisci un errore all'applicazione. Quando si riconnette, il personaggio e le impostazioni video vengono ripristinati e l'ultima azione inviata viene ripristinata. Non è possibile ripristinare il movimento in avanti, la posizione di cammino o l'ora dell'animazione.

## Operazioni

Utilizzare dopo la connessione. Gli ID non validi o i numeri fuori intervallo generano un'eccezione prima dell'invio. Il server non restituisce una risposta per ogni operazione riuscita.

| Metodo | Esempi e usi |
| --- | --- |
| `setMode("manual")` | `pointer` (predefinito), `manual`, `demo`. Quando il bot si sposta verso l'esterno, la manovra viene eseguita manualmente. |
| `setPointer(0.3, -0.2)` | X e Y sono rispettivamente -1 e 1. A destra, la parte superiore. |
| `setView({ preset: "portrait" })` | `full` (tutto il corpo), `portrait` (ritratto), `face` (faccia). Il suo numero di serie è `portrait` e la sua unità di misura è l'ampere. La riselezione resetta la regolazione. |
| `setView({ zoom: 1.2, panY: -0.4 })` | Regola l'angolo dell'immagine selezionata in base al criterio. Lo zoom è compreso tra 0,2 e 4, mentre panX e panY sono compresi tra -2 e 2. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | Aggiornamento parziale del motore. Il manuale funziona. |
| `setExpression("smile")` | `hello.expressions` Scegliere. |
| `setMouthShape("rest")` | `hello.mouthShapes` Scegliere. La forma e la posizione della bocca sono le stesse di prima. |
| `setParam("mouthOpen", 0.5)` | `hello.params` Utilizzare l'ID e il range. Se si vuole cambiare la posizione, basta aprire la porta. |
| `setPart("hair_back", false)` | `hello.parts` Il vero e il falso della verità. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | Se `hello.canWalkInPlace` o `hello.canWalk` è vero, si possono usare walk, stop e reset. Per il funzionamento manuale di forward e foot è necessario `hello.canWalk`. Velocità 0,5-1,8, morbidezza 0-1. |
| `reset()` | Initialization of manual values, preset transition and walking. La visualizzazione, la modalità, le parti e l'impostazione automatica sono mantenute. |

## Sviluppo e test

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

Il test del server reale seleziona i personaggi esistenti all'interno della propria sessione. Non utilizzare la generazione API.

`test:parity` è una dimensione di output diversa con tre angoli di visualizzazione e confronta i byte di I420 con la posa manuale. `bench` misura WASM e `SHIGUSA_URL` misura anche la versione nativa. Il server è dotato di un sistema di controllo . 「いと」 Si prega di registrarsi con l'ID originale. Per verificare il browser, esegui `uv run ../../tools/verification/wasm.py` dopo `uv run --with playwright playwright install chromium`.

<a id="measurements"></a>

### Esempio di misurazione

Linux x64, Core i9-14900KF, Node.js 24.22.1, incluso 「いと」, full body, demo, 648 × 864, 30 fps, disegno 1 thread, JPEG qualità 85. Media di circa 3 secondi, escluso il periodo subito dopo l'avvio. Il tempo di elaborazione è la somma dei tempi di trasformazione, disegno e codifica, senza includere il trasferimento o l'elaborazione da parte dell'applicazione.

| Ambiente di esecuzione | I420 | JPEG |
| --- | ---: | ---: |
| Native (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

Con Chromium 158 sulla stessa macchina, dopo circa un secondo di riscaldamento, I420 di WASM era di 9,14 ms (30,2 fps) e JPEG di 12,55 ms (30,0 fps). I numeri variano a seconda della CPU, del browser, dei materiali e del numero di esecuzioni simultanee.
