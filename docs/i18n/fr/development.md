# Guide de développement Shigusa

[English](../../development.md) · [日本語](../ja/development.md) · [简体中文](../zh-Hans/development.md) · [繁體中文](../zh-Hant/development.md) · [한국어](../ko/development.md) · [Español](../es/development.md) · [Português (Brasil)](../pt-BR/development.md) · Français · [Deutsch](../de/development.md) · [Italiano](../it/development.md) · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · [Bahasa Indonesia](../id/development.md) · [Bahasa Melayu](../ms/development.md) · [বাংলা](../bn/development.md)

[Démarrer et télécharger](README.md) · [Guide de l'utilisateur](guide.md) · [SDK](#typescript) · [Génération](#create) · [Distribution](#packaging) · [Vérification](#tests)

<a id="build"></a>

## Démarrer depuis la source

Exécutez à partir de la racine du projet.

Vérifié avec Rust 1.96. La compilation nécessite CMake et le compilateur C pour compiler libjpeg-turbo. Sur × 86 / × 86-64, l'installation de NASM avant la compilation active l'optimisation SIMD pour JPEG. Les touches Python et API ne sont pas nécessaires si vous souhaitez simplement déplacer le personnage associé.

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

Ouvrez [http://localhost:8090/](http://localhost:8090/). D'abord, suivez le pointeur. La démo vous permet d'essayer le mouvement de la conversation, et la manuel vous permet d'essayer les paramètres. Pour modifier manuellement la respiration, désactivez Respiration.

## Structure du projet

Shigusa est un système de diffusion qui crée des avatars en 2D à partir d'une image ou d'un texte, et qui peut être exécuté dans un navigateur. Vous pouvez exécuter le moteur de rendu Rust sur un serveur et le diffuser sur WebSocket, ou l'exécuter comme WebAssembly (WASM) dans un navigateur ou un worker Node.js. La configuration par défaut du navigateur est JPEG (qualité 85). Vous pouvez également choisir le format I420 RAW non compressé pour le traitement vidéo.

| Répertoire | Contenu |
| --- | --- |
| [core/](../../../core/) | Bibliothèque commune `shigusa-core`. Matériaux, animation, dessin, manipulation, I420 et AVF1 |
| [wasm/](../../../wasm/) | `shigusa-wasm` est exécuté par le worker du SDK. JPEG est compressé par Rust . |
| [server/](../../../server/) | Exécutable Rust `shigusa`, visualiseur, matériaux de personnage, test de dessin |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 Vous pouvez recevoir des vidéos et contrôler vos avatars depuis l'application . |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | Python , `shigusa_gen` . Générer, vérifier et transformer des matériaux |
| [tools/verification/](../../../tools/verification/) | Vérifier la diffusion et le navigateur |
| [docs/sdk.html](../../sdk.html?lang=fr) | TypeScript SDK Guide. Procédures d'importation, exemples d'exécution, référence API |
| `work/` | Données et journaux en cours de génération. Créer à l'exécution et exclure de la gestion Git |

## Affichage et matériaux

La commande « Orientation du visage et du corps » bascule en mode manuel. Les options « à gauche », « avant » et « à droite » permettent de faire tourner le visage et le haut du corps ensemble, et deux curseurs permettent d'ajuster l'angle de chacun. Les personnages avec des matériaux à gauche et à droite peuvent être déplacés jusqu'à 45°, tandis que les visages avec uniquement des matériaux frontaux peuvent être déplacés jusqu'à 21°. You can also use the blink, expression, and mouth shape while rotating. Si plusieurs personnes ont des angles de visage différents, affiche la proportion par rapport à leur limite supérieure.

L'angle d'affichage lors de la connexion initiale et lorsque vous changez de personnage en mode unique est **Portrait**. Vous pouvez changer **Corps entier, portrait et visage** avec « Angle de l'image ». La résolution de diffusion reste inchangée. Vous pouvez ajuster le grossissement et la position avec les paramètres de réglages et paramètres d'angle, et réinitialiser les réglages si vous sélectionnez à nouveau le même angle.

**Il utilise un dessin à 45 degrés .** est initialement activé uniquement pour les caractères correspondants. Si aucun matériau n'est disponible, l'option est désactivée et grisée. Dans l'affichage multijoueur, les actions du personnage sélectionné sont affichées et les actions sont répercutées sur tous les joueurs. Si vous désactivez cette option, tous les personnages seront dessinés de manière classique avec des matériaux de face. Le visage peut être incliné jusqu'à 21° en mode manuel et jusqu'à environ 17,9° en mode suivi du pointeur. Le corps change de largeur et de position pour représenter la direction, et le curseur affiche l'intensité de la déformation entre -100 et 100%. La case à cocher reste cochée même si vous changez d'angle.

Lorsque le masque est désactivé, les cheveux du front se chevauchent et, dans le cas des personnages dont les cheveux latéraux gauche et droit s'étendent jusqu'à la mâchoire, la profondeur des cheveux et des oreilles compensent l'écart entre les yeux. Les cheveux courts et les oreilles de chat sont exclus. Le coefficient de profondeur du visage est corrigé par défaut à 0,45 et à 0,43 pour 「いと」. `tuning.classicYawHeight` (0 à 1) de `avatar.json` peut être ajusté uniquement lorsque désactivé. Si vous réduisez cette valeur, les yeux et le nez se déplaceront moins lorsque vous secouerez votre visage. Si elle est omise, le `tuning.yawHeight` spécifié aura la priorité sur la valeur par défaut.

Lorsque 「いと」 est activé, les images originales de face et de gauche et de droite sont intercalées dans tous les angles de l'image pour le corps entier, le portrait et le visage. Ils utilisent le dessin original pour marcher et avancer. Lorsque l'on utilise la vue intégrale ou le zoom arrière jusqu'à la taille, on utilise un dessin de corps entier à 45° à gauche et à droite, et on dessine jusqu'aux bords des jupes, aux genoux et aux côtés des chaussures en fonction de l'orientation du corps. La direction de déplacement en avance est celle de la caméra. Lorsque vous modifiez l'affichage d'une partie, les parties frontales sont déformées et dessinées en respectant la limite supérieure de l'angle.

Le dessin de 「いと」 utilise un point de correspondance dédié et celui de `avatar.json` utilise `"portraitRig": "ito-v2"`. Distribuez les `preview.png` d'origine avec les `parts/turn_left.png`, `parts/turn_right.png`, `parts/turn_full_left.png` et `parts/turn_full_right.png`. L'ancien format `ito-v1` peut également être chargé avec un dessin traditionnel. Il est également inclus dans le ZIP du personnage. Lorsque vous lancez le visualiseur avec le caractère correspondant, le nombre de threads est fixé à 4 maximum, en fonction du nombre de cœurs logiques du serveur.

Un personnage dont les oreilles gauche et droite sont indépendantes au-dessus de la tête est automatiquement déterminé par la position et la taille des oreilles lors de la lecture. Le personnage correspondant peut abaisser ou relever ses oreilles avec les curseurs à gauche et à droite des « oreilles de chat ». Les oreilles s'élèvent pour le sourire ou la surprise, s'abaissent pour la tristesse et la colère, et baissent d'une seule oreille pour le clin d'œil. Si vous désactivez « Secouer », les oreilles ne secoueront pas et les picotements occasionnels d'oreille qui accompagnent les mouvements de la tête cesseront. Les oreilles dessinées dans les cheveux ne peuvent pas bouger.

### Marche et positionnement

- Pour la marche en corps entier, on utilise les parties des jambes gauche et droite, ou un matériau de corps entier avec les jambes gauche et droite séparées dans une image du torse. Ce dernier déduit la position du pied à partir de l'espace transparent sous le pied, un matériau contenant `fixedFromY`. Ne pas afficher les commandes des jambes si vous ne pouvez pas les distinguer par une robe longue.
- Lorsque vous utilisez une marche de tout le corps, vous pouvez ajuster séparément les jambes gauche et droite de l'écran pendant l'arrêt. Le mouvement « avant-arrière » se fait vers la droite, les pieds devant, et le mouvement « genou » vers la droite, les genoux pliés et les pieds surélevés.
- La marche sur place continue jusqu'à ce qu'elle s'arrête. Si vous appuyez sur « Avancer (6 pas) », il marchera du coin de l'écran légèrement tiré vers l'avant et s'arrêtera automatiquement. Appuyez de nouveau pour reprendre la lecture depuis le début. La vitesse est de 0,5 à 1,8 fois.
- La marche peut être ajustée avec un curseur entre « standard » et « douce ». Vous pouvez également utiliser les boutons situés aux deux extrémités pour basculer. La valeur initiale de l'écran est "Lisse". Les pieds sont centrés et les bras et le haut du corps sont contrôlés. La largeur de la marche avant et arrière varie à partir du prochain « avancement » et peut également être ajustée pendant la marche.
- Arrêter arrête la marche à la profondeur actuelle et revient à la position de jambe définie manuellement. La commande « Retourner en position debout » réinitialisera également les réglages de la jambe et la ramènera à la position où elle se trouvait auparavant.

Le positionnement des faces inclinées peut être utilisé avec `keyed-v1`. La valeur est exprimée en pixels sur une image de référence de 768 X920.

### ID du personnage associé

Le serveur contient les 13 éléments suivants. L'affichage initial est 「いと」. Vous pouvez changer de personnage.

| Personnage (aperçu) | Nom du répertoire et ID du personnage |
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

### Envoyer et recevoir des fichiers ZIP

Le ZIP contient `avatar.json`, les images des pièces de référence et un aperçu. Les personnages chargés sont sauvegardés dans le répertoire `imported-…/` du répertoire des matériaux et sont disponibles après le redémarrage.

 Vous pouvez récupérer un ZIP avec `GET /api/characters/<id>` et envoyer le ZIP avec `POST /api/characters`. `Content-Type` est `application/zip` lors de l'envoi. En cas de succès, un JSON est renvoyé contenant HTTP 201 et les nouveaux `id` et `name`. Sur le réseau local, les deux spécifient le code à générer dans l'en-tête `X-Avatar-Code`.

<a id="typescript"></a>

### Utiliser l'application TypeScript

Vous pouvez importer [TypeScript SDK](sdk.md) à partir de Node.js 22 ou supérieur ou d'une application de navigateur. Ouvrez [Guide du SDK TypeScript](../../sdk.html?lang=fr) dans un navigateur pour obtenir des exemples et savoir comment utiliser chaque méthode. Si vous utilisez [Kit de développement logiciel](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz), lancez `npm install ./shigusa-client.tgz` dans le répertoire de l'application. Lorsque vous créez un SDK à partir des sources, préparez Rust et Node.js 22 ou supérieur et exécutez ce qui suit sous la racine du dépôt.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Copiez le `shigusa-client-<version>.tgz` généré dans l'application et exécutez `npm install ./shigusa-client-*.tgz` côté application. Une fois le serveur démarré, utilisez ESM comme suit.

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

La valeur par défaut pour `backend` est `"websocket"`. Pour dessiner à la main, modifiez le constructeur ci-dessus comme suit. Copiez les répertoires des matériaux (`avatar.json` et `parts/`) dans l'application.

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM permet d'utiliser API pour la même image et les mêmes opérations sans démarrer le serveur Shigusa. Voir aussi [Spécification des matériaux et procédures de mesure](sdk.md#wasm). La conversion vers LiveKit, la diffusion et la synchronisation de la voix sont implémentées côté application. Utilisez `frame.copyPayload()` si vous voulez passer uniquement l'image avec un décalage initial de 0. Voir aussi [Structure du cadre AVF1](#avf1).

### Format de diffusion et qualité JPEG

Dans les paramètres de diffusion, vous pouvez changer le format de transfert entre JPEG et I420 RAW pour chaque connexion. JPEG permet d'ajuster la qualité de 1 à 100. La diminution de cette valeur réduit généralement le volume de transfert. Vous pouvez vérifier l'effet en regardant les valeurs « Frame Rate » et « Receiving Bandwidth » sous l'image. JPEG affiche Canvas 2D et I420 RAW dans WebGL.

Le client externe se connecte à `ws://localhost:8090/ws`. Pour recevoir I420 RAW du premier message binaire, spécifiez `ws://localhost:8090/ws?format=i420` côté bot. Le `hello.config` de la connexion contient `format` et `jpegQuality`. Après la connexion, vous pouvez envoyer l'un des messages texte suivants pour basculer entre les deux.

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

L'angle de vue initial pour WebSocket et WASM est `portrait`. La commande `snapshot` permet également d'obtenir un portrait en omettant `--preset`. L'angle de vue dans WebSocket est spécifié dans `{"type":"view","preset":"face"}`. Prise en charge de `full` (corps entier), `portrait` (portrait) et `face` (visage). Voir aussi [Spécification et réglage des angles dans le SDK](../../sdk.html?lang=fr#framing).

<a id="avf1"></a>

#### Structure du cadre AVF1

Chaque message binaire WebSocket contient un [Shigusa En-tête AVF1 spécifique](../../../core/src/frame.rs) et une image. Les valeurs numériques sont toutes sans signe, et les valeurs multioctets sont en little endian. **Pas de compatibilité avec les anciennes versions 16 bits.** Veuillez recharger la visionneuse après une mise à jour du serveur. Les clients externes doivent passer de l'ancienne configuration `compression` à `format`.

| Emplacement de l'octet | Field | Contenu |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0` est I420 RAW, `1` est JPEG |
| 5 | HeaderSize | Le nombre d'octets de l'en-tête. C'est maintenant `32` . |
| 6〜7 | Flags | Zone de réservation. C'est maintenant `0` . |
| 8〜9 | Width | Largeur (pixels) |
| 10〜11 | Height | Hauteur en pixels |
| 12〜15 | DataSize | Nombre d'octets de données vidéo sans en-tête |
| 16〜23 | FrameId | Numéro de trame commençant par 1 pour chaque connexion |
| 24〜31 | TimestampUs | Valeur en microsecondes de l'horloge progressive monophonique au début du dessin |

Le récepteur vérifie `HeaderSize >= 32` et `HeaderSize + DataSize == messageLength` et lit l'image à partir de la position de `HeaderSize`. Si vous changez de format ou de résolution, vous pouvez recevoir des trames déjà envoyées. Vérifiez l'en-tête à chaque fois. I420 est aligné sans espace sur les plans Y, U et V, et mesure 3/2 octets de largeur x hauteur. JPEG est une image qui peut être décodé seul.

- `FrameId` est numéroté avant d'être mis en attente. Si vous changez le format, la résolution ou les caractères, la séquence continue. La trame interrompue est numérotée comme manquante et revient à 1 lors de la reconnexion.
- `TimestampUs` est mesuré à partir d'un point de départ commun dans le processus, `CLOCK_MONOTONIC` sous Unix et ailleurs. Cette valeur est différente de l'heure UNIX utilisée pour la date et l'heure. La comparaison de l'heure avec un terminal utilisant une horloge différente nécessite une correspondance. JavaScript peut lire les deux valeurs 64 bits avec `DataView.getBigUint64(offset, true)`.
- Le serveur conserve jusqu'à deux images en attente d'envoi et, s'il est plein, il supprime la plus ancienne. Supprime les anciennes images en attente de transmission lors de la mise à jour des informations du personnage (`hello`). Les notifications de contrôle et les statistiques sont conservées séparément de l'image. Le navigateur laisse la dernière image en attente de dessin.
- Dans les statistiques, `dropped` est le nombre d'images détruites par le serveur pendant la période de collecte, et `encodeMs` est le temps moyen de création des trames, y compris les en-têtes. L'intervalle de traçage du visualiseur est le décalage horaire entre les deux dernières images reçues divisé par la différence numérique.

<a id="benchmarks"></a>

### Charge de distribution multi-session

Shigusa gère le mouvement et les paramètres de dessin des avatars pour chaque connexion WebSocket. Même si vous choisissez le même personnage, l'image sera dessinée séparément pour chaque connexion.

Mesurées avec les versions de Linux x64, Intel Core i9-14900KF et Shigusa v0.3.0. L'utilisation de CPU dans le tableau est le temps de CPU des processus du serveur divisé par le temps écoulé. 1.0 correspond à un CPU logique continu.

| Format de sortie | Nombre de connexions simultanées | 45 degrés à gauche et à droite , dessin activé | Désactivé (21° max.) | Taux de réduction de charge |
| --- | ---: | ---: | ---: | ---: |
| JPEG (qualité 85) | 1 | 0,39 points | 0,28 points | Environ 29 % |
| JPEG (qualité 85) | 4 | 1,10 points | 0,84 points | Environ 24 % |
| I420 | 1 | 0,37 points | 0,26 points | Environ 30 % |
| I420 | 4 | 1,09 points | 0,96 points | Environ 12 % |

Chaque connexion a joué une démo de 「いと」 en mode portrait, 648 × 864, 30 images/s, dessin 1 thread. L'angle est la limite supérieure de l'orientation du visage. Pendant la manifestation, les visages changent d'orientation. Dans le SDK TypeScript, vous pouvez désactiver cette option dans `avatar.setView({ painted: false })`.

Nous avons connecté Node.js à WebSocket sur la même machine, attendu 3 secondes après que toutes les connexions aient été établies et mesuré pendant 15 secondes pour chaque condition. Dans toutes les conditions, la vitesse de réception de chaque connexion était d'environ 30 images par seconde et aucun numéro de trame n'était manquant. Le taux de réduction est calculé à partir de l'utilisation du processeur avant arrondissement.

Il n'inclut pas les charges de traitement du côté récepteur, de génération audio et de diffusion WebRTC. La charge réelle varie en fonction du CPU, des personnages, des mouvements, de la résolution et du nombre de threads de dessin.

## Configuration du serveur

<a id="lan"></a>

### Ouvrir sur un autre terminal

Par défaut, toutes les interfaces IPv4 écoutent. Si le numéro 8090 est utilisé par un autre service, démarrez `server/` comme suit.

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

Depuis un terminal sur le même réseau local, ouvrez l'URL côté réseau local (par exemple `http://192.168.0.3:8091/`) affichée dans le journal de démarrage. Si vous avez plusieurs adresses IP, le journal affiche l'adresse de la route par défaut. WebSocket utilise également le même hôte et port. Chaque connexion a une image et des paramètres indépendants.

Pour limiter l'attente, spécifiez une adresse IP côté réseau local pour `--host` ou une adresse IP locale pour `127.0.0.1`. Il n'y a pas d'authentification ni de chiffrement pour les flux vidéo, utilisez-le donc sur un réseau de confiance. En dehors du réseau local, vous pouvez utiliser une connexion VPN ou SSH existante. Si vous pouvez vous connecter au serveur via SSH, lancez `ssh -N -L 18091:127.0.0.1:8091 user@host` sur votre terminal et ouvrez `http://127.0.0.1:18091/` pendant la connexion.

### Démarrer comme service utilisateur Linux

Si vous exécutez la commande suivante sur `server/`, systemd démarrera en tant que service temporaire `shigusa.service`. Veuillez exécuter cette commande avec le port 8091 vide.

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

L'arrêt est `systemctl --user stop shigusa.service`. Aucun service temporaire n'est configuré pour démarrer automatiquement. Si vous déplacez un projet, arrêtez-le avant de le déplacer et répétez la procédure ci-dessus à l'endroit où vous le déplacez.

### Images fixes et mesures

Exécuter sous `server/`. Si `--character` est omis, le début de la liste sera utilisé. Si vous utilisez un autre caractère, vous pouvez spécifier le nom du répertoire juste en dessous de `assets/` dans `--character`.

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw` (visage) et `bodyYaw` (corps supérieur) sont `-1` sur la gauche de l'écran, `0` sur le devant et `1` sur la droite. Si le dessin à 45° gauche/droite est valide, dans l'exemple ci-dessus, le visage est tourné vers la droite à 45° et le corps vers la droite à 22,5°. `tuning.yawDegrees` dans `avatar.json` permet de définir l'angle maximal du visage entre 0 et 45°. Pour les matériaux frontaux uniquement, la limite supérieure du visage est la plus petite de ce paramètre et de 21°.

La dernière commande génère un personnage de test `assets/test/` représenté graphiquement et remplissant tous les rôles. Redémarrez le serveur après l'ajout. Les options de chaque sous-commande sont disponibles dans `--help`.

<a id="create"></a>

## Créer un personnage

À partir de là, vous pouvez exécuter le programme dans le répertoire de votre projet. Python 3.11 ou supérieur et uv requis.

### Créer à partir d'un visualiseur (payant)

Détecte le `tools/shigusa-gen` du projet au démarrage du serveur. Vous pouvez utiliser les commandes de démarrage habituelles. Spécifiez `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets` pour démarrer depuis votre propre répertoire de travail. La génération nécessite Python 3.11 ou supérieur, uv et `GEMINI_API_KEY` ou `GOOGLE_API_KEY` côté serveur. Le `.env` juste en dessous du projet est chargé à chaque création.

1. Pour créer un personnage, cliquez sur + Créer à côté de Personnage et spécifiez le nom et le type du personnage. Les nouveaux personnages sont créés avec une configuration 2K 9:16 et les créatures avec une configuration 2K 3:4. Pour utiliser des dessins à 45 degrés pour les personnages, cochez la case « Générer également des matériaux de dessin à 45 degrés ». L'état initial est désactivé.
2. Sélectionnez ou déposez une image dans « À partir d'une image », ou saisissez un style, une apparence, etc. dans « À l'invite ». Les images fixes sont au format PNG, JPEG ou WebP (10 Mo, 8192 pixels sur le côté long, jusqu'à 24 millions de pixels) et le texte est limité à 2000 caractères. L'image est convertie en un fichier PNG de moins de 2048 pixels sur le côté long, avec correction d'orientation et suppression des métadonnées.
3. Si vous ouvrez une URL en boucle, comme `http://127.0.0.1:8091/`, sur le serveur, aucun code n'est nécessaire. Pour créer et redémarrer à partir d'une adresse LAN, entrez le code de génération `work/generation/access-code.txt` qui sera automatiquement généré par le serveur. La clé API n'est pas saisie dans le navigateur. HTTP ne crypte pas le contenu des communications, donc utilisez-le pour les transferts LAN ou SSH fiables.
4. Confirmez l'envoi externe et les frais, puis cliquez sur « Démarrer la génération ». Utilisez Gemini API pour créer un master et extraire des parties d'une seule image. Les entrées et les matériaux sont envoyés à Google, et les réessais sont facturés. La génération d'images de personnages est effectuée 19 fois à partir d'un dessin et 20 fois à partir d'une invite, sans réessayer. Choisir 45° à gauche et à droite augmente chacune de trois fois, soit 22 et 23 fois respectivement. L'utilisation est enregistrée dans `usage.json` du répertoire de travail.
5. La diffusion continue pendant la génération. Les « pièces extraites » comprennent des miniatures de cheveux et d'yeux qui ont été examinés, ainsi que des noms dans un nouvel ordre. Comme certaines parties sont séparées après l'extraction, le nombre de points dans l'image et le nombre de pièces à dessiner à la fin peuvent différer. La fermeture de la boîte de dialogue n'arrête pas le traitement. Si vous utilisez le même navigateur et la même URL, vous pouvez voir le nombre de tâches terminées, les noms des parties en cours de traitement et le nombre d'essais après le rechargement. Cliquez sur "Montrer les personnages" une fois que vous avez terminé. Les autres connexions restent affichées.
6. En cas d'échec, cliquez sur "Reprendre à partir de la suite" pour reprendre les éléments enregistrés. Les pièces manquantes sont réexaminées localement avec les candidats précédents et les images réussies sont réutilisées. Le réexamen est gratuit. Il n'y a pas de candidat disponible et si vous créez une nouvelle image, les frais API seront appliqués.

Si vous choisissez 45° gauche/droite, une fois que les éléments nécessaires pour le visage sont réunis, les faces gauche et droite incluant les cheveux, les yeux et la bouche seront combinées en une seule image, et un corps sera généré à chaque côté. La génération API ajoute `painted=true` à la requête au démarrage (`preset=human` seulement, `false` par défaut).

Choisissez 45° à gauche et à droite et utilisez 「てん」 「ろく」 「こと」 「ジン」 `"portraitRig": "keyed-v1"` pour les personnages nouvellement créés. Les points correspondants aux yeux, nez, bouche, mâchoire et cheveux sont automatiquement déterminés à partir de la partie frontale et du visage incliné et sauvegardés dans `headTurn` de `avatar.json`. Les calculs et les vérifications de déformation sont effectués sur le serveur, sans appel API supplémentaire. Si l'orientation de la face et les points de correspondance ne sont pas vérifiés, une nouvelle tentative d'inclinaison de la face est effectuée avant de procéder à la création du corps. Après la génération, vérifiez les contours et les flèches sur le chemin.

Pour la migration, utilisez un ZIP contenant `parts/turn_head.png` et les `parts/turn_torso_left.png` et `parts/turn_torso_right.png` à gauche et à droite. Les `layers-v1` existants peuvent également être chargés. Les oreilles de chat de 「こと」 「ジン」 peuvent être déplacées individuellement dans `earL` et `earR`, même si elles sont inclinées.

La génération est limitée à un par processus serveur à la fois. Les matériaux, les entrées, les journaux et les résultats d'inspection restent dans `work/generation/generated-…/`. Les personnages terminés sont par défaut enregistrés sur `server/assets/generated-…/` et peuvent être choisis par tous les utilisateurs du même serveur. Veuillez ne pas publier le code générateur, l'image source ou le texte d'entrée.

[Je vais vérifier et réparer.](guide.md#inspect)

### Utiliser les calques enregistrés (sans frais)

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar` est un réglage pour superposer le cou et les vêtements en fonction de la forme du col d'un « akari ». `--sleeve-seams 308 652` sépare les manches gauche et droite dessinées sur le torse pour éviter qu'elles ne soient affichées en double avec les couches des bras. Ces valeurs ne sont pas transférées à d'autres matériaux et ne sont spécifiées que si elles sont nécessaires pour le matériau.

Cet exemple peut être utilisé si vous avez `work/akari/`. Pour protéger le matériel de diffusion ajusté, les résultats de la conversion sont envoyés à `work/akari-preview/`. `work/akari/` est une donnée de travail locale. Veuillez conserver ce fichier pour inclure la version mère, tous les essais, les couches et l'utilisation. Lors de la distribution, seul le matériel converti est utilisé. Les résultats des tests sont affichés dans `report.json`, et les réévaluations et les différences dans `preview/`. La conversion met à jour le fichier de sortie du même nom.

### Nouveautés (payantes)

Le personnage par défaut est `--preset human --image-size 2K --aspect-ratio 9:16`. Je recommande une peinture de tout le corps, de face. Le modèle complète les vêtements et chaussures invisibles dans l'entrée du haut du corps. Les personnages 9:16 sont convertis en conservant les dimensions des pixels du calque généré, et l'affichage initial est portrait. Pour afficher le corps entier, utilisez le corps entier dans le visualiseur ou `setView({ preset: "full" })` dans le SDK. La résolution de diffusion peut être définie séparément.

Pour générer le haut du corps d'un personnage classique, spécifiez `--aspect-ratio 1:1`. Lorsque vous réutilisez un modèle carré enregistré, le rapport d'aspect traditionnel est automatiquement sélectionné et converti en 960 × 1280 comme d'habitude. Utilisez un nouveau répertoire de travail lorsque vous modifiez une configuration afin d'éviter de mélanger les composants existants.

Définissez la clé Gemini API sur la variable d'environnement `GEMINI_API_KEY` ou `GOOGLE_API_KEY`. Si vous définissez `.env` sur la racine, le chargement se fait comme suit. Désactivez `--env-file .env` si elle est définie directement dans la variable d'environnement. Les images et les instructions sont envoyées à l'API Google. Vérifiez [Barème des prix](https://ai.google.dev/gemini-api/docs/pricing) et [API de génération d'images](https://ai.google.dev/gemini-api/docs/image-generation) à l'avance. Les réessais sont facturés.

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

Si le personnage 9:16 a encore un répertoire de travail de génération en face, vous pouvez ajouter uniquement des matériaux à 45° à gauche et à droite avec la commande suivante. Si vous souhaitez combiner une nouvelle génération et une création, spécifiez `--steps master,parts,variants,turns,check` pour `generate`. `--painted` est également nécessaire pour la conversion.

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

Réexécute la même commande si vous vous arrêtez en cours de route. Les images existantes sont ignorées, les parties manquantes sont supprimées et les candidats à `attempts/` sont réexaminés à l'exception des images plus anciennes que la source d'extraction. Si vous créez une autre image, spécifiez un répertoire de travail différent. `--force` recrée également la sortie existante du processus sélectionné sans vérifier les candidats. `--only` réduit le calque d'extraction, donc vous utilisez `--steps` pour conserver la matrice.

<a id="packaging"></a>

## Créer une distribution

[release.json](../../../release.json), juste en dessous du dépôt, permet de gérer la version du produit et les personnages inclus dans le serveur.

- Après la mise à jour de `version`, `--sync` synchronise les versions, les fichiers de verrouillage et les exemples d'installation des outils de génération Rust, TypeScript SDK et Python. Les versions AVF1 et les formats de matériaux sont gérées séparément.
- Pour `characters`, spécifiez les noms de répertoire immédiatement en dessous de `server/assets/` dans l'ordre d'affichage. Ajoutez les parties PNG `avatar.json`, `preview.png` et de référence de votre distribution à Git. Les éléments locaux qui ne sont pas inclus dans la configuration sont affichés à la fin de la liste et ne sont pas inclus dans la distribution.
- La reconstruction du serveur reflétera le nouvel ordre. Le fichier tgz du SDK TypeScript contient WASM et les matériaux sont spécifiés séparément.

Exemple de création sous Linux x64.

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

Le nom de l'archive est `shigusa-v<version>-<platform>.tar.gz` (Windows est `.zip`). La version est indiquée dans `shigusa --version`, dans l'en-tête du visualiseur et dans `hello.version` du SDK.

### Distribuer sur GitHub Releases

[GitHub Actions](../../../.github/workflows/build.yml) compile et teste en poussant des branches, en faisant des requêtes et en exécutant manuellement. Une version n'est créée que lorsque vous poussez une balise `vX.Y.Z` correspondant à la version de `release.json`.

1. Mettre à jour `release.json` et exécuter `python3 tools/release.py --sync`. Vérifier les différences, valider les changements et les pousser vers `master`.
2. Exécutez la commande suivante sur le commit que vous souhaitez distribuer. Saisissez le point de changement, car le message de l'étiquette décrit la version.

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. [Liste des compilations](https://github.com/w-okada/shigusa/actions/workflows/build.yml) vérifie la réussite de la tâche `release` et ouvre [Dernière version](https://github.com/w-okada/shigusa/releases/latest).

Lorsque les cinq types de serveur et le SDK ont tous été testés avec succès, le résultat de la même construction est enregistré sous un nom de fichier fixe. `releases/latest/download/…` dans README indique la dernière version, donc vous n'avez pas besoin de réécrire chaque version. Chaque version inclut également un `SHA256SUMS` qui enregistre six fichiers SHA-256.

<a id="tests"></a>

## Je vais vérifier.

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

Ensuite, exécutez-le avec le serveur local démarré. Tous les tests automatiques n'appellent pas l'API de génération.

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

Si vous utilisez un Chromium existant, vous pouvez définir le chemin de l'exécutable sur `CHROMIUM`. L'image de l'opération est affichée sur `work/browser/`. La mise à jour de l'image de référence est effectuée après vérification visuelle des modifications souhaitées et exécution de `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden` sur `server/`.
