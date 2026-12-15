# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · Français · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

Le kit de développement logiciel TypeScript est commun à la distribution WebSocket et au dessin local par WebAssembly (WASM). Paquet ESM pour les navigateurs compatibles avec Node.js 22 ou supérieur et Module Worker. Inclut la définition de type et WASM, sans dépendances npm supplémentaires au moment de l'exécution.

## Intégrer dans l'application

Lancer [Télécharger la dernière version depuis GitHub Releases](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) et placer `shigusa-client.tgz` au même endroit que `package.json` dans l'application. Aucune extension ou installation Rust n'est nécessaire.

```sh
npm install ./shigusa-client.tgz
```

### Comment faire un paquet à partir du code source

Préparez Rust et Node.js 22 ou plus, et exécutez-les dans le dépôt Shigusa.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Copiez le `shigusa-client-0.3.0.tgz` généré dans le projet de l'application et installez-le côté application. La publication dans le registre npm n'est pas nécessaire.

```sh
npm install ./shigusa-client-0.3.0.tgz
```

Si vous développez sur la même machine, vous pouvez exécuter `npm ci && npm run build` côté SDK et `npm install /path/to/shigusa/sdk/typescript` côté application. Reconstruisez le SDK après avoir modifié la source.

<a id="wasm"></a>

## Tracer localement avec WASM

Copiez le `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` fourni dans le `assets/ito/` de l'application. Les fichiers tgz du SDK ne contiennent pas de ressources de personnage.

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

- Le chemin relatif de Node.js est le répertoire de travail par défaut du processus. Vous pouvez également spécifier une URL `file:` et une URL HTTP(S).
- Le navigateur résout l'URL de la ressource en fonction de la page à distribuer. Pour une distribution statique, placez `dist/` tel quel et importez-le depuis `./dist/index.js`. Veuillez également fournir `worker.js` et `shigusa.wasm`. Vous pouvez spécifier WASM dans un autre emplacement en `wasmUrl`. Veuillez noter que le navigateur doit récupérer le fichier PNG, donc faites attention à la zone publique.
- `assets` spécifie le répertoire dans lequel `avatar.json` doit être placé. Le nom du répertoire à la fin est l'ID. Spécifiez `assets: { ito: "./assets/ito", other: "./assets/other" }` si vous en avez plusieurs et choisissez `character` ou `setCharacter()`. Toutes les ressources sont chargées lors de la connexion, donc ajustez `timeoutMs` si elles sont grandes.
- Omettre `url` de WebSocket. Chaque client démarre un worker dédié et se termine à `close()`. WASM est fixé à `threads: 1` et `simd: false`. `processCpuPercent` est `null`. JPEG utilise l'encodeur jpeg de Rust, tandis que la version native utilise libjpeg-turbo.

## Vidéo et contrôle

Démarrez le serveur si vous utilisez WebSocket. `backend: "websocket"` peut être omis.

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

### Orientation du visage et du haut du corps

En mode manuel, vous pouvez spécifier `headYaw` et `bodyYaw` indépendamment. Les deux sont `-1` sur la gauche de l'écran, `0` sur le devant et `1` sur la droite. Chaque valeur est basée sur le front. Par exemple, pour retourner le corps vers la droite et seulement le visage vers l'avant, appelez `avatar.setParam("headYaw", 0)`. Vous pouvez utiliser les clignotements automatiques, les expressions faciales, les formes de la bouche et le lip sync `mouthOpen` pendant la rotation.

`hello.hasPaintedViews` indique si le matériau est disponible pour 45° à gauche et à droite. Dans le personnage correspondant, `hello.view.painted` est initialement `true` et l'angle maximal est de 45°. En cas de non-réponse, `painted: true` reste `false` et la limite supérieure de la face est de 21°. La limite supérieure du visage peut être modifiée pour chaque personnage. La limite supérieure peut être obtenue en degrés avec `hello.params.find(p => p.id === "headYaw")?.maxDegrees`. Ce champ est omis sur les anciens serveurs. En mode suivi et démonstration, la direction est contrôlée automatiquement.

`avatar.setView({ painted: false })` permet de basculer tous les personnages vers le dessin traditionnel. La limite supérieure du visage est de 21° à gauche et à droite (si le personnage a un paramètre inférieur). Le corps représente l'orientation par la largeur et la position, `maxDegrees` de `bodyYaw` est omis. `onHello` peut recevoir la limite après le changement. Retourne au dessin par défaut sur `painted: true`. `preset` Lorsque vous indiquez `painted` Pour continuer à dessiner comme d'habitude, supprimez les caractères pour revenir aux valeurs initiales de chaque caractère. `avatar.setView({ preset: "face", painted: false })` S'il vous plaît spécifier comme.

Lorsque `painted` est activé et que `hello.hasPaintedViews === true` est activé, `full`, `portrait` et `face` peuvent utiliser des images originales frontales et à 45° gauche/droite. Dans l'ancien format `layers-v1`, la base du visage et le tronc sont intercalés séparément. Pour WASM, envoyez également `parts/turn_face_left.png`, `parts/turn_face_right.png`, `parts/turn_torso_left.png` et `parts/turn_torso_right.png`.

Le `keyed-v1` du personnage nouvellement créé, sélectionné à 45°, utilise les `parts/turn_head.png`, `parts/turn_torso_left.png` et `parts/turn_torso_right.png` pour capturer les faces inclinées gauche et droite. Pour WASM, distribuez les trois et gardez `headTurn` pour `avatar.json`.

Le 「いと」 fourni utilise un dessin spécifique. Ils utilisent le dessin original pour marcher et avancer. Lorsque l'on utilise la vue intégrale ou le zoom arrière jusqu'à la taille, on utilise un dessin de corps entier à 45° à gauche et à droite, et on dessine jusqu'aux bords des jupes, aux genoux et aux côtés des chaussures en fonction de l'orientation du corps. La direction de déplacement en avance est celle de la caméra. Lorsque vous modifiez l'affichage d'une partie, les parties frontales sont déformées et dessinées en respectant la limite supérieure de l'angle. Si vous utilisez WASM, vous devez fournir `preview.png`, `parts/turn_left.png` et `parts/turn_right.png` en plus de `ito-v2`, `parts/turn_full_left.png` et `parts/turn_full_right.png`.

### Propriété et heure de la trame

- `frame.payload` est `Uint8Array` sans en-tête AVF1. Tous les auditeurs se réfèrent aux mêmes données. Veuillez le traiter comme lecture seule. `payload.buffer` contient également des en-têtes.
- Utilisez API si vous avez besoin d'un décalage initial de 0, ou `frame.copyPayload()` si vous voulez transférer la propriété. Dans I420, Y, U et V sont linéaires et la longueur est `width * height * 3 / 2`. C'est une image unique qui peut être décodé seul dans JPEG.
- `frameId` et `timestampUs` sont tous deux `bigint` . Les numéros commencent par 1 pour chaque connexion et peuvent être manquants en cas de défaillance ou de modification des paramètres. L'heure est l'horloge monotonique croissante (µs) au début du dessin du serveur ou du travailleur. Réinitialiser les critères de différence lors d'une nouvelle connexion.
- La conversion de WebRTC en images vidéo, la gestion des pistes, la synchronisation avec l'audio et le traitement d'interruption sont implémentés par l'application qui importe le SDK. La taille de l'image est obtenue à partir de chaque image.
- Si vous avez reçu des messages sur votre ancien WebSocket, vous ne pouvez importer que `parseAvf1(packet)`. Les arguments sont `ArrayBuffer` ou `Uint8Array` (incluant le tampon de Node.js). Envoyer des exceptions pour les en-têtes ou tailles incorrects.

## Connexion et notification

| API | Action |
| --- | --- |
| `new ShigusaClient(options?)` | L'URL par défaut est `ws://127.0.0.1:8090/ws`. L'ordre de priorité des formats est `format`, requête URL, JPEG par défaut du serveur. Définir arbitrairement l'ID et les paramètres vidéo au niveau supérieur pour `character`. |
| `await connect()` | Attend hello du personnage sélectionné et la première image correspondant au format et à la taille spécifiés, puis retourne `Hello`. Si nécessaire, les vidéos de premier plan peuvent également être abonnés avant la connexion. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | Mise à jour partielle. Attendez que le cadre corresponde à la forme et aux dimensions après le changement. Les images par seconde, la qualité, etc. ne peuvent pas être vérifiées par AVF1, donc l'application n'est pas garantie. |
| `await setCharacter(id)` | Attend le message hello et l'image après la sélection, puis retourne `Hello`. Si l'ID est le même, retourne le hello actuel sans le sélectionner à nouveau. |
| `connected` / `hello` | Si la connexion est prête ou non, les informations sur le dernier personnage cible reçu. hello n'indique pas la valeur actuelle de toutes les opérations. |
| `onHello` / `onStats` / `onWalk` | Informations sur le personnage sélectionné, un compte à rebours toutes les secondes environ, et une notification de l'état de marche. Une mise à jour de la liste des personnages reçoit également un hello. |
| `onFrame` | Appelez-le à chaque image. Lors du traitement d'une Promise renvoyée par un auditeur, seule la dernière Promise est mise en attente pour cet auditeur. |
| `droppedFrames` | Nombre de copies remplacées en attente de traitement. Initialisation par connexion pour tous les abonnements. Le nombre de défauts du côté serveur ou worker est `stats.dropped`. |
| `onError` / `onDisconnect` | It notifies errors such as parsing and subscription processing, and unintended disconnection. L'échec d'une connexion ou d'un changement de configuration entraîne un refus de la promesse, même par l'appelant. |
| `close()` | Interrompre le traitement et les réessais en attente, puis couper. Une reconnexion manuelle peut utiliser la même instance. |

Chaque `on…(listener)` renvoie une fonction de désabonnement. L'abonnement se poursuivra après une nouvelle connexion. Ne pas interrompre le traitement des applications déjà en cours d'exécution.

La connexion, les changements de paramètres et la sélection de caractères sont en attente. La valeur par défaut pour `timeoutMs` est de 5000 ms. Fermer les connexions non confirmées lorsque le délai expire. La plage de paramètres vidéo est de 64 à 2048 pixels, le nombre d'images par seconde est de 1 à 120, les threads sont de 1 à 32, maxError est de 0 à 4, jpegQuality est de 1 à 100 et simd est vrai ou faux.

Si `reconnect: true` est activé, après une connexion initiale réussie, une déconnexion inattendue provoque un nouvel essai avec un temps d'attente double de 250 ms à 5 secondes maximum. Par défaut, il est désactivé. Renvoyer une erreur à l'application lorsque la connexion échoue pour la première fois. Lorsque vous vous reconnectez, le personnage et les paramètres vidéo sont réinitialisés et la dernière action envoyée est rétablie. Aucune répétition de l'avancement, aucune restauration de l'emplacement de la marche, aucune restauration de l'heure de l'animation.

## Opérations

Utiliser après la connexion. Les ID non valides ou les valeurs numériques hors de portée génèrent une exception avant l'envoi. Le serveur ne renvoie pas de réponse pour chaque opération réussie.

| Méthode | Exemples de spécification et d'utilisation |
| --- | --- |
| `setMode("manual")` | `pointer` (par défaut), `manual`, `demo`. Lorsque le bot spécifie l'orientation de son visage, c'est un manuel. |
| `setPointer(0.3, -0.2)` | x et y sont respectivement −1 et 1. Droite et haut. |
| `setView({ preset: "portrait" })` | `full` (corps entier), `portrait` (portrait), `face` (visage). `portrait` lors de la connexion et du changement de personnage. Rétablir la sélection réinitialisera les réglages. |
| `setView({ zoom: 1.2, panY: -0.4 })` | Ajuste l'angle de l'image sélectionnée à la norme. Le zoom est de 0,2 à 4 et les panX et panY sont de -2 à 2. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | Mise à jour partielle de l'automatique. Le manuel fonctionne. |
| `setExpression("smile")` | Sélectionnez `hello.expressions`. |
| `setMouthShape("rest")` | Sélectionnez `hello.mouthShapes`. Dans la forme et l'expression de la bouche, la configuration de la bouche désignée plus tard a la priorité. |
| `setParam("mouthOpen", 0.5)` | Utiliser l'ID et la plage de `hello.params`. Si l'on veut conserver la bouche, il suffit de changer l'ouverture. |
| `setPart("hair_back", false)` | L'ID et la valeur affichée de `hello.parts`. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | Si `hello.canWalkInPlace` ou `hello.canWalk` est vrai, les commandes walk, stop et reset peuvent être utilisées. Les commandes manuelles forward et foot nécessitent `hello.canWalk`. Vitesse 0,5 à 1,8, douceur 0 à 1. |
| `reset()` | Initialisation des transitions manuelles, prédéfinies et de marche. Les vues, les modes, l'affichage des parties et les paramètres d'action automatique sont conservés. |

## Développement et essais

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

Le test du serveur réel sélectionne les personnages existants sur la connexion dans sa session. Ne pas utiliser la génération API.

`test:parity` est une taille de sortie différente avec trois angles d'image, comparant I420 avec pose manuelle par octets. `bench` mesure WASM et `SHIGUSA_URL` mesure la version native. Enregistrez le 「いと」 fourni avec l'ID d'origine sur le serveur. Pour vérifier le navigateur, exécutez `uv run ../../tools/verification/wasm.py` après `uv run --with playwright playwright install chromium`.

<a id="measurements"></a>

### Exemple de mesure

Linux x64, Core i9-14900KF, Node.js 24.22.1, 「いと」 inclus, corps entier, démo, 648 × 864, 30 images par seconde, dessin 1 thread, JPEG qualité 85. Moyenne d'environ 3 secondes, sauf la période immédiatement après le démarrage. Le temps de traitement est la somme des temps de transformation, de rendu et d'encodage, sans inclure le transfert ou le traitement côté application.

| Environnement d'exécution | I420 | JPEG |
| --- | ---: | ---: |
| Native (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

Avec Chromium 158 sur la même machine, environ une seconde après l'échauffement, I420 de WASM était de 9,14 ms (30,2 fps) et JPEG de 12,55 ms (30,0 fps). Les valeurs varient en fonction du processeur, du navigateur, des matériaux et du nombre d'exécutions simultanées.
