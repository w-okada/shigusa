# Guida utente Shigusa

[English](../../guide.md) · [日本語](../ja/guide.md) · [简体中文](../zh-Hans/guide.md) · [繁體中文](../zh-Hant/guide.md) · [한국어](../ko/guide.md) · [Español](../es/guide.md) · [Português (Brasil)](../pt-BR/guide.md) · [Français](../fr/guide.md) · [Deutsch](../de/guide.md) · Italiano · [Русский](../ru/guide.md) · [العربية](../ar/guide.md) · [हिन्दी](../hi/guide.md) · [Bahasa Indonesia](../id/guide.md) · [Bahasa Melayu](../ms/guide.md) · [বাংলা](../bn/guide.md)

[Scaricare e iniziare](README.md) · [Creare un personaggio](#setup) · [Riparazione](#inspect) · [Risoluzione dei problemi](#troubleshooting)

## Scegli un personaggio

Il visualizzatore inizia con 「いと」 . Scegliere un altro personaggio nel pannello di controllo. Seleziona un nome qui sotto per vedere un'anteprima a corpo intero. Utilizza il menu della lingua in alto per cambiare l'interfaccia senza interrompere lo streaming.

| Massima velocità di svolta | Caratteri |
| --- | --- |
| Massimo di 45° | [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png), [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png), [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png), [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png), [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png), [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png), [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png), [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) |
| Massimo di 21° | [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png), [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png), [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png), [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png), [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) |

## Muovi il viso e il corpo

- **Seguire il puntatore** gira la testa verso il puntatore del mouse.
- **Demo** riproduce le espressioni e i movimenti di una conversazione.
- **Manuale** consente di ruotare il viso e il corpo in modo indipendente. Usa Sinistra, Anteriore o Destra per girare entrambi insieme. Regolando la direzione si passa alla modalità manuale.
- Con 「こと」 e 「ジン」, usare i cursori per spostare ogni orecchio di gatto. Cambiare l'espressione muove anche le orecchie.

I personaggi con le risorse richieste iniziano con i turni 45° abilitati. Disattivare questa opzione per ridurre l'utilizzo di CPU e limitare le rotazioni della testa a 21° su ciascun lato.

### Inquadratura

Scegli Corpo intero, Ritratto o Viso. Il valore predefinito è Ritratto. Utilizzare le regolazioni per modificare lo zoom e la posizione.

### Controlli del mouse

I controlli del mouse influiscono solo sul riquadro sotto il puntatore.

| Input | Azione |
| --- | --- |
| Ruota del mouse | Zoom intorno al puntatore. |
| Trascinare a destra | Spostare l'immagine. |
| Clic sinistro del mouse | Mostra un'espressione casuale per circa tre secondi, quindi ripristina l'espressione selezionata. Il valore predefinito è Neutro. |

Selezionate nuovamente un predefinito di inquadratura per reimpostare lo zoom e la posizione di tutti i caratteri.

### Camminare

Scegli Corpo intero per vedere i piedi.

- **Cammina nel posto** continua fino a quando si preme Stop.
- **Camminare in avanti (6 passi)** sposta il personaggio verso di te. Premere nuovamente per ripetere dall'inizio.
- **Stop** mantiene il carattere in posizione. Scegliere Reimposta posizione per tornare al punto di partenza.

Regolare l'andatura da standard a flessibile e la velocità da 0.5 a 1.8 volte normali. I personaggi della parte superiore del corpo mostrano oscillazioni del braccio e movimento verticale.

### Mostra più caratteri

Scegliere Aggiungi visualizzazione. Il visualizzatore dispone le tessere per adattarsi allo schermo. Scegli un personaggio nella parte superiore di ogni tessera. Il pulsante di chiusura rimuove il riquadro e chiude la connessione. Almeno una tessera rimane aperta.

- Un bordo verde segna la tessera selezionata. La selezione dei personaggi, i download e le statistiche di streaming si applicano a tale riquadro.
- Le impostazioni di inquadratura, espressione, camminata e flusso si applicano a tutte le piastrelle. I controlli di orecchio e gamba influenzano solo i caratteri compatibili.
- Ogni piastrella ha la propria connessione WebSocket. Ridurre la risoluzione o la frequenza dei fotogrammi se le prestazioni diminuiscono.

<a id="transfer"></a>

### Scaricare e caricare personaggi

1. Selezionare un personaggio e scegliere Scarica per salvarlo come file ZIP.
2. Nel server di destinazione, scegliere Carica e selezionare il file ZIP senza estrarlo. I nomi duplicati ricevono un numero.
3. Lo spettatore passa al nuovo personaggio. Chiunque su questo server può selezionarlo.

I transfer sono gratuiti. Il file ZIP esclude l'input originale e la cronologia di generazione. Il limite di dimensione è 64 MiB sia prima che dopo l'estrazione.

<a id="setup"></a>

## Impostare la generazione dei personaggi

Hai bisogno di Python 3.11 o successivo, uv e una chiave Gemini API. Seguire questi passaggi per il server scaricato.

1. Estrarre la [Archivio di sorgente](https://github.com/w-okada/shigusa/archive/refs/heads/master.zip). Copiare la cartella `tools` accanto a `shigusa` o `shigusa.exe` . Verificare che `tools/shigusa-gen/` esista.
2. Crea un file chiamato `.env` accanto all'eseguibile. Aggiungi `GEMINI_API_KEY=YOUR_KEY` con la tua chiave. Saltare questo passaggio se si è già impostata la variabile di ambiente `GEMINI_API_KEY` o `GOOGLE_API_KEY`. Mantieni la chiave privata e non inserirla mai nel visualizzatore.
3. [Riavviare il server](README.md#start) e selezionare Crea.

Se si [Eseguire dal sorgente](development.md#build) , saltare il passaggio di copia. Mettere `.env` alla radice del progetto.

### Creare da un'illustrazione o da un testo

**Google riceve le tue immagini e testo. L'Gemini API viene addebitato per nuove immagini e riprove.** Controllare [Prezzi di Gemini API](https://ai.google.dev/gemini-api/docs/pricing) .

1. Selezionare Crea e immettere un nome e un tipo di personaggio. Per i personaggi umani, puoi anche abilitare i turni 45°.
2. Carica una vista frontale che mostra l'intero personaggio o descrivi l'aspetto e l'abbigliamento in un prompt di testo.
3. Rivedere l'input e il costo, quindi avviare la generazione. L'anteprima mostra parti come capelli e occhi mentre passano l'ispezione.
4. Selezionare Visualizza carattere. Per controllare il movimento, apri Ispeziona e ripara.

Chiamate di generazione di immagini stimate per personaggio umano, esclusi i riprove.

| Input | Solo vista frontale | Inclusi 45° giri |
| --- | --- | --- |
| Illustrazione | 19 | 22 |
| Testo | 20 | 23 |

Il server continua a funzionare anche dopo la chiusura della finestra. Apri lo stesso URL nello stesso browser per controllare l'avanzamento. Se la generazione non riesce, scegliete Riprendi per riutilizzare le risorse salvate. Controllare i candidati salvati è gratuito.

<a id="inspect"></a>

## Ispezionare e riparare il movimento

Aprire Ispeziona e ripara dal pannello Carattere o dopo la generazione. Questa anteprima utilizza una sessione separata per il personaggio selezionato. Spostare l'anteprima lascia invariato il live stream. L'accesso remoto richiede un codice di generazione.

1. Scegli un'espressione, un battito di ciglia, una bocca aperta, una vista a corpo intero o camminare se supportato. Riprodurre l'animazione o mettere in pausa utilizzando il cursore o i pulsanti angolare. I personaggi con giri 45° hanno viste 13 che includono il fronte e sei angoli su ogni lato.
2. Seleziona un avviso per visualizzare il movimento e l'angolazione corrispondenti. Controllare il contorno, collo, sopracciglia, palpebre, bocca, abbigliamento e camminare. Ispezionare anche i capelli e le espressioni ad angoli intermedi.
3. Scegliere un metodo di riparazione e visualizzare in anteprima il risultato. Confrontare entrambe le versioni dalla stessa angolazione. Per tornare più tardi, aprire lo stesso personaggio nello stesso browser alla stessa URL .
4. Salva come nuovo personaggio per mantenere entrambe le versioni senza riavviare il server. Eliminare l'anteprima per riprovare.

| Metodo di riparazione | Effetto |
| --- | --- |
| Regolare la posizione | Spostare il collo, gli occhi chiusi, la bocca aperta o le sopracciglia verticalmente rispetto alla larghezza del viso. |
| Allineare le facce angolate | Regolare separatamente gli offset orizzontali e impostare un'altezza condivisa. |
| Fissare i vestiti sovrapposti | Allineare colletti e bottoni con la vista frontale e mantenere l'ombreggiatura dalla vista angolare. |
| Ricostruzione da risorse salvate | Ricostruire dall'immagine originale e parti. Ricalcola i punti di riferimento per le facce angolate. |
| Rigenerare una parte (a pagamento) | Dopo il consenso, il server invia le immagini di origine e di riferimento a Google per una chiamata Gemini API. Possono essere applicati costi anche se l'ispezione non riesce. Non esiste un riprova automatica. |

L'ispezione automatica e le riparazioni gratuite vengono eseguite localmente. La correzione, la ricostruzione e la rigenerazione dell'abbigliamento richiedono gli strumenti di generazione. La ricostruzione e la rigenerazione richiedono anche le risorse originali e la cronologia di generazione e il ripristino delle regolazioni manuali. Le importazioni ZIP non hanno questa cronologia. Il visualizzatore mostra solo le azioni disponibili. I record di utilizzo per le riparazioni a pagamento scartate rimangono in `work/generation/repair-usage/` .

<a id="troubleshooting"></a>

## Risoluzione dei problemi

Per creare, riparare o trasferire caratteri da un altro dispositivo, utilizzare il codice di generazione in `work/generation/access-code.txt` sul server. Il codice autorizza le operazioni a pagamento. Condividilo solo con persone di fiducia.

| Problema | Cosa controllare |
| --- | --- |
| Impossibile aprire il visualizzatore | Tenere il terminale aperto e controllare la URL visualizzata. Se la porta 8090 è occupata, aggiungere `--port 8091` al comando e aprire [Lo spettatore](http://127.0.0.1:8091/) . |
| Impossibile trovare `assets` | Estrai anche l'archivio interno. Mantenere l'eseguibile accanto a `assets` . |
| Il sito è indisponibile | Controllare [Le istruzioni di installazione](#setup) e riavviare il server. |
| È richiesto un codice di generazione | Apri `http://127.0.0.1:8090/` sul server stesso o chiedi all'amministratore il codice quando ti connetti da remoto. |
| Animazione lenta | Ridurre la risoluzione o il numero di tessere. |

[Connessione da un altro dispositivo](development.md#lan) · [Torna a README](README.md)
