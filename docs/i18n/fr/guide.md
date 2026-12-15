# Guide de l'utilisateur Shigusa

[English](../../guide.md) · [日本語](../ja/guide.md) · [简体中文](../zh-Hans/guide.md) · [繁體中文](../zh-Hant/guide.md) · [한국어](../ko/guide.md) · [Español](../es/guide.md) · [Português (Brasil)](../pt-BR/guide.md) · Français · [Deutsch](../de/guide.md) · [Italiano](../it/guide.md) · [Русский](../ru/guide.md) · [العربية](../ar/guide.md) · [हिन्दी](../hi/guide.md) · [Bahasa Indonesia](../id/guide.md) · [Bahasa Melayu](../ms/guide.md) · [বাংলা](../bn/guide.md)

[Télécharger et démarrer](README.md) · [Créer un personnage](#setup) · [Réparation](#inspect) · [Troubleshooting](#troubleshooting)

## Choisissez un personnage

La visionneuse commence avec 「いと」 . Choisissez un autre personnage dans le panneau de contrôle. Sélectionnez un nom ci-dessous pour voir un aperçu complet. Utilisez le menu de langue en haut pour changer l'interface sans interrompre le flux.

| Tour maximum | Caractères |
| --- | --- |
| Maximum 45° | [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png), [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png), [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png), [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png), [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png), [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png), [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png), [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) |
| Maximum 21° | [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png), [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png), [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png), [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png), [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) |

## Déplacer le visage et le corps

- **Suivre le pointeur** tourne la tête vers le pointeur de votre souris.
- **Demo** joue les expressions et les mouvements d'une conversation.
- **Manuel** vous permet de tourner le visage et le corps indépendamment. Utilisez Gauche, Avant ou Droite pour tourner les deux ensemble. Réglage des commutateurs de direction en mode manuel.
- Avec 「こと」 et 「ジン」, utilisez les curseurs pour déplacer chaque oreille de chat. Changer l'expression déplace également les oreilles.

Les personnages avec les actifs requis commencent avec 45° tours activés. Désactivez cette option pour réduire l'utilisation de CPU et limiter les tours de tête à 21° de chaque côté.

### Framing

Choisissez Corps entier, Portrait ou Visage. La valeur par défaut est Portrait. Utilisez les réglages fins pour modifier le zoom et la position.

### Contrôles de souris

Les commandes de la souris n’affectent que la vignette sous le pointeur.

| Entrées | Action |
| --- | --- |
| Roue de souris | Zoom autour du pointeur. |
| Faites glisser à droite | Déplacez l'image. |
| Clic gauche | Afficher une expression aléatoire pendant environ trois secondes, puis restaurer l'expression sélectionnée. La valeur par défaut est Neutre. |

Sélectionnez à nouveau un paramètre prédéfini de cadrage pour réinitialiser le zoom et la position de tous les caractères.

### Marche

Choisissez Corps entier pour voir les pieds.

- **Marcher en place** continue jusqu'à ce que vous appuyiez sur Stop.
- **Marcher en avant (6 pas)** déplace le personnage vers vous. Appuyez à nouveau pour répéter depuis le début.
- **Stop** maintient le caractère en place. Choisissez Réinitialiser la position pour revenir au point de départ.

Ajustez la démarche de standard à flexible et la vitesse de 0.5 à 1.8 fois normale. Les personnages du haut du corps montrent des oscillations de bras et un mouvement vertical.

### Afficher plusieurs caractères

Choisissez Ajouter une vue. Le spectateur arrange les tuiles pour s'adapter à l'écran. Choisissez un personnage en haut de chaque tuile. Le bouton de fermeture supprime cette tuile et ferme sa connexion. Au moins une tuile reste ouverte.

- Une bordure verte marque la tuile sélectionnée. La sélection de personnages, les téléchargements et les statistiques de diffusion s'appliquent à cette vignette.
- Les paramètres de cadrage, d'expression, de marche et de flux s'appliquent à toutes les tuiles. Les commandes Ear et Leg affectent uniquement les caractères compatibles.
- Chaque tuile a sa propre connexion WebSocket. Réduisez la résolution ou la fréquence d'images si les performances diminuent.

<a id="transfer"></a>

### Télécharger et télécharger des personnages

1. Sélectionnez un personnage et choisissez Télécharger pour l'enregistrer en tant que fichier ZIP.
2. Sur le serveur de destination, choisissez Télécharger et sélectionnez le fichier ZIP sans l’extraire. Les noms en double reçoivent un numéro.
3. Le spectateur passe au nouveau personnage. Tout le monde sur ce serveur peut le sélectionner.

Les transferts sont gratuits. Le fichier ZIP exclut l'entrée originale et l'historique de génération. La limite de taille est 64 MiB avant et après extraction.

<a id="setup"></a>

## Configurer la génération de personnage

Vous avez besoin de Python 3.11 ou plus tard, uv et une clé Gemini API. Suivez ces étapes pour le serveur téléchargé.

1. Extraire le [Source archive](https://github.com/w-okada/shigusa/archive/refs/heads/master.zip). Copiez le dossier `tools` à côté de `shigusa` ou `shigusa.exe` . Vérifiez que `tools/shigusa-gen/` existe.
2. Créez un fichier nommé `.env` à côté de l'exécutable. Ajoutez `GEMINI_API_KEY=YOUR_KEY` avec votre clé. Ignorez cette étape si vous avez déjà défini la variable d'environnement `GEMINI_API_KEY` ou `GOOGLE_API_KEY`. Gardez la clé privée et ne la saisissez jamais dans le visualiseur.
3. [Redémarrez le serveur](README.md#start) et sélectionnez Créer.

Si vous [Exécuter depuis la source](development.md#build) , sautez l'étape de copie. Mettez `.env` à la racine du projet.

### Créer à partir d'une illustration ou d'un texte

**Google reçoit vos images et texte. Le Gemini API facture les nouvelles images et les réessais.** Vérifiez [Gemini API pricing](https://ai.google.dev/gemini-api/docs/pricing) .

1. Sélectionnez Créer et saisissez un nom de personnage et un type. Pour les personnages humains, vous pouvez également activer les tours 45°.
2. Téléchargez une vue de face montrant l'ensemble du personnage ou décrivez l'apparence et les vêtements dans une invite de texte.
3. Passez en revue les entrées et les coûts, puis démarrez la génération. L'aperçu montre les parties telles que les cheveux et les yeux comme ils passent l'inspection.
4. Sélectionnez Afficher le caractère. Pour vérifier le mouvement, ouvrez Inspecter et réparer.

Estimation des appels de génération d'image par personnage humain, excluant les réessais.

| Entrées | Vue de face seulement | Y compris les virages 45° |
| --- | --- | --- |
| Illustration | 19 | 22 |
| Texte | 20 | 23 |

Le serveur continue de fonctionner après la fermeture de la fenêtre. Ouvrez le même URL dans le même navigateur pour vérifier la progression. Si la génération échoue, choisissez Reprendre pour réutiliser les ressources enregistrées. La vérification des candidats enregistrés est gratuite.

<a id="inspect"></a>

## Inspecter et réparer le mouvement

Ouvrez Inspectionner et réparer à partir du panneau Caractère ou après génération. Cet aperçu utilise une session distincte pour le personnage sélectionné. Le déplacement de l'aperçu laisse le flux en direct inchangé. L'accès à distance nécessite un code de génération.

1. Choisissez une expression, un clin d’œil, une bouche ouverte, une vue de tout le corps ou une marche si prise en charge. Lisez l'animation ou mettez-la en pause à l'aide du curseur ou des boutons d'angle. Les personnages avec des tours 45° ont des vues 13 incluant le front et six angles de chaque côté.
2. Sélectionnez un avertissement pour voir le mouvement et l'angle correspondants. Vérifiez le contour, le cou, les sourcils, les paupières, la bouche, les vêtements et la marche. Inspectez également les cheveux et les expressions sous des angles intermédiaires.
3. Choisissez une méthode de réparation et prévisualiser le résultat. Comparez les deux versions sous le même angle. Pour revenir plus tard, ouvrez le même personnage dans le même navigateur au même URL.
4. Enregistrer en tant que nouveau personnage pour conserver les deux versions sans redémarrer le serveur. Ignorez l'aperçu pour réessayer.

| Méthode de réparation | Effet |
| --- | --- |
| Ajuster la position | Déplacez le cou, les yeux fermés, la bouche ouverte ou les sourcils verticalement par rapport à la largeur du visage. |
| Aligner les faces inclinées | Ajustez les décalages horizontaux séparément et définissez une hauteur partagée. |
| Fixer les vêtements qui se chevauchent | Aligner les cols et les boutons avec la vue de face et conserver l'ombrage de la vue inclinée. |
| Reconstruire à partir des ressources enregistrées | Reconstruire à partir de l'image originale et des pièces. Recalcul des repères pour les faces inclinées. |
| Régénération d'une pièce (payée) | Après consentement, le serveur envoie les images source et de référence à Google pour un appel Gemini API. Des frais peuvent s'appliquer même si l'inspection échoue. Il n'y a pas de réessai automatique. |

L'inspection automatique et les réparations gratuites sont effectuées localement. La correction des vêtements, la reconstruction et la régénération nécessitent les outils de génération. La reconstruction et la régénération nécessitent également les actifs d'origine et l'historique de génération, ainsi que la réinitialisation des réglages manuels. Les importations ZIP manquent de cet historique. La visionneuse affiche uniquement les actions disponibles. Les enregistrements d'utilisation pour les réparations payées abandonnées restent dans `work/generation/repair-usage/` .

<a id="troubleshooting"></a>

## Troubleshooting

Pour créer, réparer ou transférer des caractères depuis un autre périphérique, utilisez le code de génération dans `work/generation/access-code.txt` sur le serveur. Le code autorise les opérations payantes. Partagez-le uniquement avec des personnes de confiance.

| Problème | Que vérifier |
| --- | --- |
| Impossible d'ouvrir la visionneuse | Gardez le terminal ouvert et vérifiez le URL affiché. Si le port 8090 est occupé, ajoutez `--port 8091` à la commande et ouvrez [Pour le spectateur](http://127.0.0.1:8091/). |
| Impossible de trouver `assets` | Extraire l'archive interne aussi. Gardez l'exécutable à côté de `assets` . |
| Créer est indisponible | Vérifiez [Les instructions d'installation](#setup) et redémarrez le serveur. |
| Un code de génération est requis | Ouvrez `http://127.0.0.1:8090/` sur le serveur lui-même ou demandez à l'administrateur le code lors de la connexion à distance. |
| Animation lente | Réduire la résolution ou le nombre de tuiles. |

[Se connecter à partir d'un autre appareil](development.md#lan) · [Retour à README](README.md)
