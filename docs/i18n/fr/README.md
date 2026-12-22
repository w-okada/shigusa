# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · Français · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**Donnez un visage à votre agent AI.**

Shigusa est un serveur vidéo léger qui anime un avatar 2D à partir d'une seule illustration. Votre assistant vocal peut bouger ses lèvres lorsqu'il parle et changer d'expression lorsqu'il écoute.

**Un serveur peut diffuser plusieurs sessions en utilisant uniquement le CPU.** Chaque connexion WebSocket contrôle son propre avatar. Différents utilisateurs peuvent parler au même personnage ou à différents personnages en même temps.

Votre application reçoit la vidéo rendue sur WebSocket . Utilisez **JPEG** pour l'affichage du navigateur ou **I420** pour l'entrée vidéo WebRTC.

[Télécharger](#download) · [Démarrer le serveur](#start) · [Guide de l'utilisateur](guide.md) · [Créer un personnage](#create) · [TypeScript SDK](#developers)

![La visionneuse Shigusa montrant quatre caractères et les commandes pour les expressions et les mouvements de tête](../../viewer.png)

## Que pouvez-vous construire?

| Cas d'utilisation | Comment ça marche |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI réceptionniste ou professeur de langue | Faites correspondre la bouche de l'avatar à la parole et envoyez de l'audio et de la vidéo à l'appelant via WebRTC. |
| Guide du site web | Afficher les trames JPEG entrantes dans le navigateur. Shigusa gère les ressources et le rendu sur le serveur. |
| Une conversation entre agents AI | Ouvrez un WebSocket par caractère. Animez la bouche de l’orateur et tournez l’auditeur vers l’orateur. |

## Comment fonctionne le streaming

Créez le personnage une fois à partir d'une illustration ou d'une invite de texte. Pendant le streaming, le rendeur Rust s'exécute sur le CPU sans appel GPU ou génératif AI.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** compresse les images pour réduire la bande passante. C'est la valeur par défaut dans le visualiseur du navigateur.
- **I420** envoie la vidéo non compressée. Passez les images directement à une source vidéo WebRTC compatible sans décodage JPEG ni conversion des couleurs. Pour de meilleurs résultats, exécutez le bot et Shigusa sur la même machine pour garder le trafic à haute bande passante local.

Le bot synchronise la vidéo avec l'audio et diffuse les deux à l'appelant via un client WebRTC tel que le LiveKit SDK.

### Utilisation de CPU avec quatre sessions simultanées

Sur un Core i9-14900KF , les quatre connexions soutenaient **30 fps à 648 × 864** avec la démo pour 「いと」 . Le tableau montre l'utilisation moyenne du serveur CPU sur les quatre connexions.

| Format | 45° tourne activé | Désactivé (limite 21°) | CPU réduction |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | Processeurs logiques 1.10 | Processeurs logiques 0.84 | 24% |
| I420 | Processeurs logiques 1.09 | Processeurs logiques 0.96 | 12% |

Activez les virages 45° pour des mouvements plus larges. Pour les conversations principalement frontales, désactivez-les pour réduire l'utilisation de CPU. [Conditions d'essai et résultats de session unique](development.md#benchmarks)

<a id="download"></a>

## Télécharger

Commencez avec n'importe lequel des personnages 13. Aucun outil de développement ou clé API n'est requis.

Téléchargez la dernière version pour votre ordinateur. Pour un référentiel privé, connectez-vous à un compte GitHub avec accès.

| Ordinateur | Télécharger |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac (série M) | [Apple Silicon pour Mac][macos-arm64] |
| Mac （ Intel ） | [Version Intel pour Mac][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux (ARM 64 bit) | [Linux ARM64][linux-arm64] |

Vous pouvez vérifier votre type Mac en sélectionnant "A propos de ce Mac" dans le menu Apple en haut à gauche de l'écran.

[GitHub Releases](https://github.com/w-okada/shigusa/releases) fournit également des versions antérieures et le fichier `SHA256SUMS` pour vérifier les téléchargements.

<a id="start"></a>

## Démarrer le serveur

Avec [Docker](../../docker.md), exécutez `docker compose up --build` à la racine du dépôt, puis ouvrez l’adresse indiquée à l’étape 3.

1. Extraire l'archive (`.zip` sur Windows, `.tar.gz` sur Mac et Linux). Recherchez le dossier contenant `assets` et `shigusa` (`shigusa.exe` sur Windows).
2. Ouvrez un terminal à cet emplacement et exécutez l'une des commandes suivantes.
3. Gardez le terminal ouvert. Visitez [http://127.0.0.1:8090/](http://127.0.0.1:8090/) dans votre navigateur. Vous devriez voir 「いと」 .

**Windows ( PowerShell )**

Tapez `powershell` dans la barre d'adresse de l'Explorateur de fichiers et appuyez sur Entrée.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac et Linux**

Dans Terminal, tapez `cd` suivi d'un espace. Faites glisser le dossier extrait dans le terminal et appuyez sur Entrée.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

Pour quitter, appuyez sur **Ctrl + C** dans le terminal. La prochaine fois, commencez par l'étape 2 .

## Essayez les commandes

Choisissez **Demo** pour voir le personnage en conversation. Sélectionnez **Suivre le pointeur** pour revenir au contrôle de la souris. Utilisez le menu de langue en haut pour changer l'interface.

| Objectif | Action |
| -------------------------- | --------------------------------------------------------------------------------- |
| Changer l'expression | Choisissez une expression ou cliquez sur le caractère pour une expression aléatoire d'une durée d'environ trois secondes. |
| Zoom in | Sélectionnez Visage sous Cadrage ou utilisez la molette de la souris. |
| Déplacer l'image | Faites glisser avec le bouton droit de la souris. Choisissez Portrait pour réinitialiser la vue. |
| Marche | Sélectionnez Corps entier, puis Marcher sur place ou Marcher en avant (6 pas). |
| Afficher plusieurs caractères | Sélectionnez Ajouter une vue et choisissez un nom en haut de chaque vignette. |

[Aperçus et contrôles des personnages](guide.md) · [Enregistrer et charger des caractères](guide.md#transfer) · [Troubleshooting](guide.md#troubleshooting)

<a id="create"></a>

## Créer un personnage

[Configurer les outils de génération](guide.md#setup) , sélectionner Créer et fournir une image ou un texte. **Generation envoie des images et du texte à Google et encourt des frais Gemini API.**

Utilisez [Inspecter et réparer](guide.md#inspect) pour vérifier les clignotements et les virages. Enregistrez une copie réparée tout en conservant l'original.

<a id="developers"></a>

## Pour les développeurs

Contrôler un avatar depuis Node.js ou le navigateur en utilisant le TypeScript SDK. Cet exemple se connecte à un serveur Shigusa en cours d'exécution et reçoit des trames I420 d'un avatar souriant.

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

Vous pouvez également effectuer le rendu localement avec WebAssembly ( WASM ) en utilisant le même SDK sans exécuter un serveur.

- [Construire à partir de la source](development.md#build) · [Emballer une version](development.md#packaging)
- [Téléchargez le logiciel TypeScript SDK][typescript] ( `shigusa-client.tgz` ) · [Guide SDK](sdk.md)
- [WebSocket et WASM](development.md#typescript) · [Format d'image vidéo](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
