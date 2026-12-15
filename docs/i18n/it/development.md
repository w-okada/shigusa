# Guida allo sviluppo Shigusa

[English](../../development.md) · [日本語](../ja/development.md) · [简体中文](../zh-Hans/development.md) · [繁體中文](../zh-Hant/development.md) · [한국어](../ko/development.md) · [Español](../es/development.md) · [Português (Brasil)](../pt-BR/development.md) · [Français](../fr/development.md) · [Deutsch](../de/development.md) · Italiano · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · [Bahasa Indonesia](../id/development.md) · [Bahasa Melayu](../ms/development.md) · [বাংলা](../bn/development.md)

[Avviare e scaricare](README.md) · [Guida all'uso](guide.md) · [SDK](#typescript) · [Generazione](#create) · [Distribuzione](#packaging) · [Verifica](#tests)

<a id="build"></a>

## Avvia dal sorgente

Eseguire dalla root del progetto.

Verificato con Rust 1.96 La compilazione richiede CMake e il compilatore C per la compilazione di libjpeg-turbo. Per × 86 / × 86-64, l'installazione di NASM prima della compilazione abilita l'ottimizzazione SIMD per JPEG. Non sono necessari i tasti Python e API se si vuole solo spostare il personaggio associato.

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

Apri [http://localhost:8090/](http://localhost:8090/). Inizialmente segue il puntatore. La "demo" consente di provare le conversazioni, mentre la "manuale" permette di provare i parametri. Per cambiare manualmente il respiro, disattivare "respirare".

## Composizione del progetto

Shigusa è un sistema di distribuzione che crea avatar 2D da un'immagine o da un testo, e li esegue in un browser. È possibile eseguire il motore di rendering Rust su un server e distribuirlo su WebSocket, oppure eseguirlo come WebAssembly (WASM) all'interno di un browser o di un worker Node.js. La configurazione predefinita del browser è JPEG (qualità 85). Per l'elaborazione video è possibile scegliere anche I420 RAW non compresso.

| Directory | Contenuto |
| --- | --- |
| [core/](../../../core/) | 1980: `shigusa-core`. Materiali, animazioni, disegni, operazioni, I420 e AVF1 |
| [wasm/](../../../wasm/) | Esegui con il worker dell'SDK `shigusa-wasm` 。 JPEG è compresso in Rust . |
| [server/](../../../server/) | Eseguibile per Rust `shigusa`, visualizzatore, materiale per personaggi, test di disegno |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 Possono ricevere video e controllare gli avatar . |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | Python Pacchetto `shigusa_gen` 。 Generazione, ispezione e trasformazione dei materiali |
| [tools/verification/](../../../tools/verification/) | Controlla la trasmissione e il browser |
| [docs/sdk.html](../../sdk.html?lang=it) | TypeScript SDK Guida. Procedura di installazione, esempi di esecuzione, riferimenti API |
| `work/` | I dati e i log generati. Crea durante l'esecuzione ed escludi dalla gestione di Git |

## Visualizzazione e materiali

La funzione Orientamento viso e corpo passa alla modalità manuale. La mano destra è rivolta verso l'alto, la mano sinistra verso il basso e la mano destra verso il basso, mentre le altre due mani sono rivolte verso il basso. Il personaggio può muoversi fino a 45°, mentre il volto può essere spostato fino a 21°. Può essere usato anche per le espressioni facciali, come battito cardiaco e respiro. Se più persone hanno un angolo massimo del viso diverso, mostra la percentuale rispetto al loro limite massimo.

La prima volta che si vede un personaggio in una scena di gioco è con **Ritratto**. **Tutto il corpo, ritratto, viso** può essere attivato o disattivato con l'opzione "Angolo". La risoluzione della trasmissione non è cambiata. La "Regolazione dell'angolo e dei parametri" consente di regolare l'ingrandimento e la posizione, e può essere ripristinata se si sceglie lo stesso angolo.

**Usa un disegno a 45 gradi .** è attivo solo per i caratteri corrispondenti. Se non è presente materiale, la funzione è disattivata e in grigio. In questo modo, il giocatore può scegliere tra diversi personaggi, ognuno dei quali ha un ruolo specifico da svolgere. Se disattivata, tutti i personaggi passano al disegno tradizionale con materiale frontale. Il volto è inclinato fino a 21° in modalità manuale e fino a 17,9° in modalità puntatore. Il corpo cambia la sua larghezza e posizione per rappresentare la direzione, e il cursore mostra l'intensità della deformazione dal -100 al 100%. Il segno di spunta rimane attivo anche quando si cambiano gli angoli.

Quando si è in piedi, la testa è rivolta verso il basso e i capelli sono disposti a formare un cerchio attorno alle orecchie e al collo. Le orecchie e le orecchie del gatto sono molto piccole. Il coefficiente di profondità del volto è corretto per impostazione predefinita a 0,45 e per 「いと」 a 0,43. `tuning.classicYawHeight` (0-1) di `avatar.json` può essere regolato solo quando è spento. Se il valore è più basso, gli occhi e il naso si muovono di meno quando si agita la faccia. Se omesso, la `tuning.yawHeight` specificata avrà la precedenza sul valore predefinito.

In 「いと」, quando è attivato, l'immagine originale viene sostituita con quella frontale e laterale in ogni angolo dell'immagine in Full Body, Ritratto e Viso. Si usano anche per il camminare e per il camminare in avanti. Quando il corpo è completamente visibile o quando si ingrandisce fino alla vita, si usano disegni a 45° per disegnare tutto il corpo, compresi i fianchi della gonna, le ginocchia e i lati delle scarpe. La direzione di marcia è quella della telecamera. Quando si cambia lo stato di visualizzazione di una parte, la parte frontale viene deformata e disegnata mantenendo il limite superiore dell'angolo.

Il disegno di 「いと」 utilizza un punto di corrispondenza dedicato e quello di `avatar.json` utilizza `"portraitRig": "ito-v2"`. Distribuire insieme `preview.png` originale e `parts/turn_left.png`, `parts/turn_right.png`, `parts/turn_full_left.png` e `parts/turn_full_right.png`. Anche il vecchio formato `ito-v1` può essere caricato con un disegno tradizionale. È presente anche nella versione ZIP. Quando si avvia il visualizzatore con il carattere corrispondente, il numero di thread è impostato su un massimo di 4, in base al numero di core logici del server.

I personaggi con le orecchie separate sopra la testa vengono automaticamente identificati dalla posizione e dalle dimensioni delle orecchie durante la lettura. Il gatto può essere visto con le orecchie aperte o chiuse. Il sorriso, la rabbia e la tristezza si mescolano in un'unica espressione. Quando la testa si muove, le orecchie oscillano e talvolta si sentono dei rumori. Le orecchie, invece, non si muovono.

### Camminare e posizionarsi .

- Il cammino completo è rappresentato da una serie di immagini che ritraggono le gambe o i piedi separati in un'immagine del corpo. Quest'ultimo calcola la posizione del piede da uno spazio trasparente sotto il piede, usando un materiale con `fixedFromY`. Se non si indossano abiti lunghi, non è possibile visualizzare le operazioni sulle gambe.
- Quando si cammina con il corpo intero, è possibile regolare separatamente le gambe destra e sinistra dello schermo durante la sosta. Il piede destro si muove verso l'alto, il piede sinistro verso il basso e il ginocchio verso il basso.
- La "caccia" continua finché non si ferma. Se si preme il pulsante "Avanti" (6 passi), si cammina in avanti dall'angolo di schermo che si è tirato un po' e si ferma automaticamente. Premere di nuovo per ricominciare dall'inizio. La velocità è compresa tra 0,5 e 1,8.
- Il cammino può essere regolato con un cursore tra "standard" e "liscio". Si può anche cambiare la posizione dei pulsanti con un semplice tocco. Il primo episodio della serie è intitolato "Scary". Il piede deve rimanere in posizione centrale, con le braccia e i piedi rivolti verso il basso. Il movimento di "andare avanti" può essere modificato in qualsiasi momento, anche durante la corsa.
- Il "stop" interrompe la camminata alla profondità corrente e riporta il piede nella posizione impostata manualmente. Il "ritorno in piedi" inizializza anche le impostazioni delle gambe, riportandole alla posizione precedente.

La regolazione della posizione delle facce inclinate è disponibile in `keyed-v1`. I valori sono espressi in pixel su un'immagine standard di 768 X920.

### ID del carattere associato

Il server è composto da 13 server. Il suo numero iniziale è 「いと」. È possibile cambiare il "carattere".

| Personaggio (anteprima) | Nome della directory e ID del personaggio |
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

### Invio e ricezione di ZIP con caratteri

Il file ZIP contiene `avatar.json`, le immagini delle parti di riferimento e l'anteprima. I personaggi caricati vengono salvati in `imported-…/` nella directory dei materiali e possono essere riutilizzati dopo il riavvio.

 È possibile ottenere un file ZIP con `GET /api/characters/<id>` e inviare un file ZIP con `POST /api/characters`. La `Content-Type` è la `application/zip` quando viene inviata. In caso di successo, viene restituito un JSON contenente HTTP 201 e le nuove `id` e `name`. Per la LAN, entrambi specificano il codice da generare nell'intestazione `X-Avatar-Code`.

<a id="typescript"></a>

### Utilizzare l'applicazione TypeScript

È possibile importare Node.js 22 o versioni successive o [TypeScript SDK](sdk.md) da un'applicazione del browser. Per esempio, se si vuole usare il metodo [Guida di TypeScript SDK](../../sdk.html?lang=it) in un browser, aprirlo. Se si utilizza [SDK distribuito](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz), eseguire `npm install ./shigusa-client.tgz` nella directory dell'applicazione. Quando si crea un SDK dal sorgente, è necessario disporre di Rust e Node.js 22 o superiori ed eseguire il comando seguente nella directory principale del repository.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Copia l'`shigusa-client-<version>.tgz` generato nell'applicazione ed esegui `npm install ./shigusa-client-*.tgz` sul lato dell'applicazione. Quando il server è in esecuzione, ESM lo utilizza come segue.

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

Il valore predefinito per `backend` è `"websocket"`. Per disegnare a mano libera, modificare il costruttore sopra come segue. Copia le cartelle dei materiali (`avatar.json` e `parts/`) nell' applicazione.

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM può utilizzare lo stesso API per visualizzare e gestire i file senza avviare il server Shigusa. Vedi anche [Specifiche dei materiali e procedure di misurazione](sdk.md#wasm). La conversione, la distribuzione e la sincronizzazione audio verso LiveKit sono implementate dall'applicazione. Per passare solo l'immagine con offset iniziale 0, usa `frame.copyPayload()`. Vedi anche [Struttura del frame di AVF1](#avf1).

### Formato e qualità JPEG

La modalità di trasmissione nelle impostazioni di trasmissione consente di passare da JPEG a I420 RAW per ogni connessione. JPEG permette di regolare la qualità da 1 a 100. Di solito, quando si abbassa il valore, la quantità di trasferimento diminuisce. È possibile visualizzare i risultati della ricerca nella sezione "Risultati" e nella sezione "Risultati". JPEG mostra Canvas 2D, I420 RAW mostra WebGL.

Il client esterno si connette a `ws://localhost:8090/ws`. Per ricevere I420 RAW dal primo messaggio binario, specificare `ws://localhost:8090/ws?format=i420` sul lato bot. `hello.config` al momento della connessione include `format` e `jpegQuality`. Dopo la connessione, puoi inviare uno dei seguenti messaggi di testo.

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

L'angolo iniziale di WebSocket e WASM è `portrait`. Anche il comando `snapshot`, se si omette `--preset`, è verticale. L'angolo di visualizzazione in WebSocket è specificato in `{"type":"view","preset":"face"}`. È disponibile in tre versioni: `full` (tutto il corpo), `portrait` (ritratto) e `face` (faccia). Vedi anche [Specifica e regolazione dell'angolo di visualizzazione nell'SDK](../../sdk.html?lang=it#framing).

<a id="avf1"></a>

#### Struttura del frame di AVF1

Ogni messaggio binario WebSocket contiene un [Intestazione Shigusa specifica per AVF1](../../../core/src/frame.rs) e un'immagine. Tutti i valori numerici sono senza segno, e i valori multi-byte sono in little endian. Non è compatibile con le vecchie versioni a 16 bit. Il server deve essere ricaricato dopo l'aggiornamento. I client esterni devono passare dalla vecchia configurazione `compression` a `format`.

| Posizione del byte | Campo | Contenuto |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0` è I420 RAW, `1` è JPEG. |
| 5 | HeaderSize | Il numero di bit dell'header. Ora è `32` . |
| 6〜7 | Flags | Area riservata. Ora è `0` . |
| 8〜9 | Width | Larghezza in pixel |
| 10〜11 | Height | Altezza in pixel |
| 12〜15 | DataSize | Numero di byte dei dati video, esclusa l'intestazione |
| 16〜23 | FrameId | Numero di frame per connessione, iniziando da 1 |
| 24〜31 | TimestampUs | Valore in microsecondi dell'orologio incrementale monocromatico all'inizio del disegno |

Il ricevitore controlla `HeaderSize >= 32` e `HeaderSize + DataSize == messageLength` e legge l'immagine dalla posizione di `HeaderSize`. Dopo aver modificato il formato o la risoluzione, potresti ricevere un frame già in trasmissione. Controlla l'intestazione ogni volta. I420 è il piano Y-U-V senza spazio tra le linee, con larghezza × altezza × 3/2 byte. JPEG è un'immagine che può essere decodificata da sola.

- `FrameId` viene codificato prima di entrare in attesa di trasmissione. Il formato, la risoluzione e i caratteri possono essere modificati, ma la sequenza continua. Il frame interrotto è un numero mancante e torna a 1 quando viene ricollegato.
- `TimestampUs` è misurato da un punto di partenza comune all'interno del processo, `CLOCK_MONOTONIC` nei sistemi Unix e altrove. È diverso dall'ora UNIX che rappresenta la data e l'ora. Il confronto con un altro dispositivo che utilizza un orologio diverso richiede un riferimento. JavaScript può leggere entrambi i valori a 64 bit in `DataView.getBigUint64(offset, true)`.
- Il server mantiene fino a due immagini in attesa di essere inviate e, se è pieno, elimina la più vecchia. Quando si aggiornano le informazioni sul personaggio (`hello`), i vecchi video in attesa di trasmissione vengono rimossi. Le notifiche di controllo e le statistiche vengono mantenute separate dalla video. Il browser lascia in attesa l'ultima immagine da disegnare.
- Nella statistica `dropped` è il numero di frames distrutti dal server durante il periodo di raccolta e `encodeMs` è il tempo medio di creazione dei frame, comprese le intestazioni. L'intervallo di disegno del visualizzatore è la differenza di tempo tra i due fotogrammi ricevuti più recenti, divisa per la differenza numerica.

<a id="benchmarks"></a>

### Carico di distribuzione multi-sessione

Shigusa gestisce il movimento e le impostazioni di disegno degli avatar per ogni connessione WebSocket. Se si sceglie lo stesso personaggio, il video viene disegnato separatamente per ogni connessione.

Misurato con Linux x64, Intel Core i9-14900KF e Shigusa v0.3.0. L'utilizzo della CPU nella tabella è il tempo di utilizzo della CPU dei processi server per tutte le sessioni diviso per il tempo trascorso. 1.0 corrisponde a continuare ad usare una CPU logica.

| Formato di uscita | Numero di connessioni simultanee | 45 gradi a sinistra e a destra , disegno attivo . | Spento (massimo 21°) | Tasso di riduzione del carico di spegnimento |
| --- | ---: | ---: | ---: | ---: |
| JPEG (qualità 85) | 1 | 0,39 punti | 0,28 punti | Circa il 29%. |
| JPEG (qualità 85) | 4 | 1,10 punti | 0,84 punti | Circa il 24%. |
| I420 | 1 | 0,37 punti | 0,26 punti | Circa il 30%. |
| I420 | 4 | 1,09 punti | 0,96 punti | Circa il 12%. |

Per ogni connessione è stata riprodotta una demo di 「いと」 in ritratto, 648 × 864, 30 fps, disegno 1 thread. La parte superiore è allungata verso l'alto. Durante la manifestazione, il volto cambia direzione. Nell'SDK TypeScript è possibile disattivare questa funzione in `avatar.setView({ painted: false })`.

Connessione da Node.js a WebSocket sullo stesso computer, tre secondi di attesa dopo che tutte le connessioni sono state completate e misurazione per 15 secondi in ogni condizione. In tutte le condizioni, la velocità di ricezione per ogni connessione era di circa 30 fps e non mancava alcun numero di frame. La riduzione è calcolata dall' utilizzo della CPU prima dell' arrotondamento.

Non include l'elaborazione del ricevitore, la generazione di audio e il carico di trasmissione WebRTC. Il carico effettivo varia in base alla CPU, al personaggio, al movimento, alla risoluzione e al numero di thread di rendering.

## Configurazione del server

<a id="lan"></a>

### Apri da un altro dispositivo

Per impostazione predefinita, tutte le interfacce IPv4 sono in attesa. Se l'8090 è in uso da un altro servizio, avviare `server/` come segue.

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

Da un terminale sulla stessa LAN, aprire l'URL della LAN (ad esempio `http://192.168.0.3:8091/`) mostrato nel log di avvio. Se ci sono più indirizzi IP, il log mostra l'indirizzo del percorso predefinito. WebSocket usa lo stesso host e la stessa porta. Ogni connessione ha un'immagine e impostazioni indipendenti.

Per limitare l'attesa, specificare un indirizzo IP LAN per `--host` o un indirizzo IP locale per `127.0.0.1`. Non è necessario utilizzare la crittografia o l'autenticazione per il trasferimento video, quindi utilizzare una rete affidabile. Al di fuori della LAN, è possibile utilizzare le connessioni VPN o SSH esistenti. Se è possibile connettersi al server tramite SSH, avviare `ssh -N -L 18091:127.0.0.1:8091 user@host` sul terminale e aprire `http://127.0.0.1:18091/` durante la connessione.

### Avvia come servizio utente Linux

Se si esegue il comando seguente su `server/`, systemd verrà avviato come servizio temporaneo `shigusa.service`. Eseguire con la porta 8091 vuota.

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

La chiusura è `systemctl --user stop shigusa.service`. Nessun servizio temporaneo è configurato per l'avvio automatico. Se si sposta un progetto, interromperlo prima di spostarlo e ripetere i passaggi precedenti nella destinazione.

### Immagini fisse e misurazioni

Eseguire in `server/`. Se `--character` è omesso, verrà usata la prima voce dell'elenco. Se si utilizza un carattere diverso, è possibile specificare in `--character` il nome di una directory immediatamente sotto `assets/`.

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw` (faccia) e `bodyYaw` (parte superiore del corpo) sono `-1` a sinistra, `0` davanti e `1` a destra. Se il disegno a 45° è valido, l'esempio precedente mostra il volto rivolto a destra a 45° e il corpo rivolto a destra a 22,5°. Con `tuning.yawDegrees` di `avatar.json` puoi impostare l'angolo massimo del viso da 0 a 45°. Per il solo materiale frontale, il limite superiore della faccia è il valore più basso tra questa impostazione e 21°.

L'ultimo comando genera in `assets/test/` un personaggio di prova graficamente rappresentato con tutti i ruoli. Riavvia il server dopo l'aggiunta. Le opzioni per ogni sottocomando possono essere controllate in `--help`.

<a id="create"></a>

## Creare un personaggio

Da qui, eseguire nella directory del progetto. Richiede Python 3.11 o superiore e uv.

### Crea dal visualizzatore (a pagamento)

Rileva il progetto `tools/shigusa-gen` all'avvio del server. È possibile utilizzare i normali comandi di avvio. Per avviare da una propria directory di lavoro, specificare `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets`. La generazione richiede Python 3.11 o superiore, uv, `GEMINI_API_KEY` o `GOOGLE_API_KEY` sul lato server. L' `.env` appena sotto il progetto viene caricato ogni volta che viene creato.

1. Il personaggio è stato creato dallo stesso autore, che ha scelto il nome e il tipo di personaggio. I nuovi personaggi vengono creati in formato 2K 9:16, mentre le creature vengono create in formato 2K 3:4. Per utilizzare un disegno a 45° per i personaggi, selezionare "Genera anche materiali per disegni a 45°". La prima fase è la decomposizione.
2. Per esempio, si può scegliere di selezionare o rilasciare un'immagine in "Da un'immagine" oppure inserire uno stile o un aspetto in "Dal prompt". Le immagini fisse possono essere in formato PNG, JPEG o WebP (10 MiB, lato lungo 8192 px, fino a 24 megapixel) e il testo può contenere fino a 2000 caratteri. Le immagini vengono corrette per l'orientamento, eliminati i metadati e convertite in PNG con lato lungo inferiore a 2048 px.
3. Se si apre un URL loopback come `http://127.0.0.1:8091/` sul server, non è necessario alcun codice. Per creare e ripristinare da un indirizzo LAN, inserisci il codice per generare `work/generation/access-code.txt`, che verrà generato automaticamente dal server. Il tasto API non viene inserito nel browser. L'HTTP non crittografa il contenuto della comunicazione, quindi è consigliabile utilizzarlo per trasferimenti LAN o SSH affidabili.
4. Per iniziare a giocare, è necessario registrarsi e premere il pulsante "Inizio". Utilizza Gemini API per creare un master e estrarre parti da un'immagine. I dati e i materiali vengono inviati a Google, e i tentativi successivi vengono addebitati. Il personaggio viene generato 19 volte da un'immagine e 20 volte da un prompt, senza riprova. Il 45° a sinistra e il 45° a destra aumentano di tre volte ciascuno, per un totale di 22 e 23. L'utilizzo viene registrato nella directory `usage.json` della cartella di lavoro.
5. La produzione continua anche dopo la produzione. Le "parti estratte" sono immagini in miniatura dei capelli e degli occhi che hanno superato l'esame, insieme ai nomi, in un nuovo ordine. In alcuni casi, il numero di immagini che si possono visualizzare in un'immagine può variare a seconda del tipo di immagine e della dimensione dell'immagine. La chiusura della finestra di dialogo non interrompe l'elaborazione. Con lo stesso browser e URL, è possibile visualizzare il numero di processi completati, i nomi dei componenti in esecuzione e il numero di tentativi anche dopo il ricaricamento. Dopo aver completato il gioco, premere il pulsante "Mostra personaggi" per cambiare. La visualizzazione delle altre connessioni verrà mantenuta.
6. Se si riesce a salvare il file, si può continuare con l'operazione di salvataggio. Le parti mancanti vengono riesaminate localmente dai candidati precedenti e le immagini approvate vengono riutilizzate. La riabilitazione è gratuita. Se non ci sono candidati disponibili e si crea una nuova immagine, verrà applicata la tariffa API.

Se si seleziona 45° a sinistra e 45° a destra, dopo che i materiali necessari per la faccia anteriore saranno stati raccolti, verrà generata una singola immagine con i volti obliqui a sinistra e a destra, inclusi capelli, occhi e bocca, e una immagine del corpo a sinistra e a destra. La generazione API aggiunge `painted=true` alla query all'avvio (solo `preset=human`, `false` di default).

Per i nuovi personaggi creati, si usa `"portraitRig": "keyed-v1"` come 「てん」 「ろく」 「こと」 「ジン」. La corrispondenza tra occhi, naso, bocca, mascella e capelli viene calcolata automaticamente dalla parte frontale e dalla faccia obliqua e salvata in `headTurn` di `avatar.json`. Il calcolo e il controllo della deformazione vengono eseguiti all'interno del server, senza chiamate API aggiuntive. Se non si riesce a controllare l'orientamento della faccia o i punti di corrispondenza, la faccia inclinata viene riprovata prima di procedere con la generazione del corpo. Dopo la costruzione, controllare i contorni e le palpebre lungo il percorso.

Per la migrazione, utilizzare un ZIP contenente `parts/turn_head.png` e `parts/turn_torso_left.png` e `parts/turn_torso_right.png` a sinistra e a destra. È possibile caricare anche un `layers-v1` esistente. Le orecchie del gatto di 「こと」 「ジン」 possono essere spostate individualmente in `earL` e `earR` anche quando sono inclinate.

La generazione è una per processo server alla volta. Materiale, input, log e risultati dei test rimangono in `work/generation/generated-…/`. I personaggi finiti vengono registrati su `server/assets/generated-…/` e possono essere scelti da tutti gli utenti dello stesso server. Non è possibile visualizzare il codice sorgente, le immagini originali o il testo di input.

[Controlliamo il movimento e ripariamo.](guide.md#inspect)

### Usa i livelli salvati (senza costi)

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar` è un'impostazione per sovrapporre il collo e l'abito in base alla forma del colletto di "Akari". `--sleeve-seams 308 652` separa le maniche destre e sinistre disegnate sul corpo, evitando che vengano visualizzate doppiamente con gli strati delle braccia. Questi valori non vengono trasmessi ad altri materiali e vengono specificati solo se necessario per il materiale.

Questo esempio può essere usato se si ha `work/akari/`. Per proteggere il materiale di distribuzione modificato, i risultati della conversione vengono inviati a `work/akari-preview/`. `work/akari/` è un dato di lavoro locale. Per l'utilizzo di tutte le versioni, consultare il manuale di istruzioni. Per la trasmissione si utilizzano solo materiali convertiti. Il risultato del test è `report.json`, mentre la ripetizione e la differenza sono `preview/`. La conversione aggiorna il file di output con lo stesso nome.

### Nuova generazione (a pagamento)

Il personaggio predefinito è `--preset human --image-size 2K --aspect-ratio 9:16`. Si tratta di un dipinto a olio su tela raffigurante un'intera scena. La parte superiore del corpo è priva di vestiti e scarpe. 9:16 Il personaggio 9:16 viene convertito mantenendo le dimensioni del pixel del livello generato, e la visualizzazione iniziale è ritratto. Per visualizzare l'intero corpo, usare "tutto il corpo" nel visualizzatore o `setView({ preset: "full" })` nell'SDK. La risoluzione di trasmissione può essere impostata separatamente.

Per generare la parte superiore di un personaggio tradizionale, specificare `--aspect-ratio 1:1`. Quando si riutilizza una matrice quadrata salvata, viene selezionato automaticamente il rapporto di aspetto predefinito e convertito in 960 × 1280 come al solito. Quando si cambia il layout, usare una nuova directory di lavoro per evitare di mescolare parti esistenti.

Imposta la chiave Gemini API sulla variabile d'ambiente `GEMINI_API_KEY` o `GOOGLE_API_KEY`. Se impostato su `.env` della radice, verrà caricato come segue. Deseleziona `--env-file .env` se impostato direttamente in una variabile d'ambiente. Le immagini e le istruzioni vengono inviate all'API Google. Controllare [Tabella dei prezzi](https://ai.google.dev/gemini-api/docs/pricing) e [API per la generazione di immagini](https://ai.google.dev/gemini-api/docs/image-generation) in anticipo. Anche la ripetizione è soggetta a pagamento.

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

Se il personaggio 9:16 ha ancora una directory di lavoro di generazione frontale, il comando seguente può generare solo materiali aggiuntivi a 45° a sinistra e a destra. Se si vuole combinare la creazione con la nuova generazione, specificare `--steps master,parts,variants,turns,check` per `generate`. `--painted` è necessario anche per la conversione.

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

Se si interrompe, eseguire nuovamente lo stesso comando. Le immagini esistenti vengono ignorate e i candidati `attempts/` vengono ricontrollati per le parti mancanti, ad eccezione delle immagini più vecchie rispetto alla fonte estratta. Quando si crea un'altra immagine, specificare una cartella di lavoro diversa. `--force` ricrea anche l'output esistente del processo selezionato, saltando il ricontrollo dei candidati. `--only` comprime il livello estratto, quindi per mantenere la grafica originale si usa anche `--steps`.

<a id="packaging"></a>

## Creare una distribuzione

[release.json](../../../release.json), sotto il repository, gestisce la versione del prodotto e i personaggi inclusi nel server.

- Dopo l'aggiornamento di `version`, `--sync` sincronizza le versioni, i file di blocco e gli esempi di installazione di Rust, TypeScript SDK, Python Generator Tool. AVF1 e le versioni dei formati dei materiali sono gestite separatamente.
- Per `characters`, specifica il nome della directory immediatamente sotto `server/assets/` in ordine di visualizzazione. Aggiungi a Git le parti PNG `avatar.json`, `preview.png` e di riferimento della distribuzione. I materiali locali non inclusi nelle impostazioni vengono mostrati alla fine della lista e non sono inclusi nella distribuzione.
- Se si ricompila il server, il nuovo ordine verrà riflesso. Il tgz dell'SDK TypeScript include WASM, e i materiali sono specificati separatamente.

Esempio di creazione in Linux x64.

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

Il nome dell'archivio è `shigusa-v<version>-<platform>.tar.gz` (Windows è `.zip`). La versione può essere controllata in `shigusa --version`, nell'intestazione del visualizzatore e in `hello.version` dell'SDK.

### Distribuzione su GitHub Releases

[GitHub Actions](../../../.github/workflows/build.yml) esegue compilazioni e test tramite push, pull request e esecuzione manuale. Una release viene creata solo quando viene inviato un tag `vX.Y.Z` che corrisponde alla versione di `release.json`.

1. Aggiornare la versione di `release.json` ed eseguire `python3 tools/release.py --sync`. Controlla le differenze, committa i cambiamenti e inviali a `master`.
2. Eseguire il seguente comando per il commit che si vuole distribuire. Inserisci il punto di cambiamento, poiché il messaggio del tag descrive la versione.

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. [Elenco di build](https://github.com/w-okada/shigusa/actions/workflows/build.yml) verifica il successo del lavoro `release` e apre [Versione più recente](https://github.com/w-okada/shigusa/releases/latest).

Dopo aver superato tutti i cinque tipi di server e i test SDK, il risultato della stessa build viene registrato con un nome di file fisso. La `releases/latest/download/…` del README indica la versione più recente, quindi non c'è bisogno di riscriverla per ogni release. Ogni rilascio include anche `SHA256SUMS`, che registra 6 file SHA-256.

<a id="tests"></a>

## Lo verificheremo.

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

Ora eseguilo con il server locale avviato. Tutti i test automatici non chiamano l'API di generazione.

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

Se si utilizza un Chromium esistente, è possibile impostare il percorso del file eseguibile su `CHROMIUM`. Il video è stato girato in `work/browser/`. L'aggiornamento dell'immagine di base viene eseguito da `server/` su `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden` dopo aver verificato visibilmente i cambiamenti desiderati.
