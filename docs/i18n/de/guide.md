# Shigusa Benutzerhandbuch

[English](../../guide.md) · [日本語](../ja/guide.md) · [简体中文](../zh-Hans/guide.md) · [繁體中文](../zh-Hant/guide.md) · [한국어](../ko/guide.md) · [Español](../es/guide.md) · [Português (Brasil)](../pt-BR/guide.md) · [Français](../fr/guide.md) · Deutsch · [Italiano](../it/guide.md) · [Русский](../ru/guide.md) · [العربية](../ar/guide.md) · [हिन्दी](../hi/guide.md) · [Bahasa Indonesia](../id/guide.md) · [Bahasa Melayu](../ms/guide.md) · [বাংলা](../bn/guide.md)

[Download und Start](README.md) · [Einen Charakter erstellen](#setup) · [Repair](#inspect) · [Fehlerbehebung](#troubleshooting)

## Wählen Sie einen Charakter

Der Viewer beginnt mit 「いと」 . Wählen Sie im Bedienfeld einen anderen Charakter aus. Wählen Sie unten einen Namen aus, um eine Volltextvorschau zu sehen. Verwenden Sie das Sprachenmenü oben, um die Oberfläche zu ändern, ohne den Stream zu unterbrechen.

| Maximale Drehzahl | Zeichen |
| --- | --- |
| Maximum 45° | [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png), [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png), [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png), [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png), [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png), [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png), [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png), [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) |
| Maximum 21° | [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png), [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png), [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png), [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png), [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) |

## Gesicht und Körper bewegen

- **Folgen Sie dem Zeiger** dreht den Kopf in Richtung Ihres Mauszeigers.
- **Demo** spielt die Ausdrücke und Bewegungen eines Gesprächs ab.
- Mit **Handbuch** können Sie Gesicht und Körper unabhängig voneinander drehen. Verwenden Sie Links, Vorne oder Rechts, um beide zusammen zu drehen. Einstellen der Richtungsschalter auf den manuellen Modus.
- Bei 「こと」 und 「ジン」 verwenden Sie die Schieberegler, um jedes Katzenohr zu verschieben. Die Veränderung des Ausdrucks bewegt auch die Ohren.

Charaktere mit den erforderlichen Assets starten mit aktivierten 45°-Zügen. Deaktivieren Sie diese Option, um die Verwendung von CPU zu reduzieren und Kopfdrehungen auf 21° auf jeder Seite zu begrenzen.

### Framing

Wählen Sie Ganzkörper, Hochformat oder Gesicht. Die Standardeinstellung ist Hochformat. Verwenden Sie die Feineinstellungen, um Zoom und Position zu ändern.

### Maus-Steuerung

Maussteuerungen wirken sich nur auf die Kachel unter dem Mauszeiger aus.

| Input | Action |
| --- | --- |
| Mausrad | Zoomen Sie um den Zeiger herum. |
| Ziehen nach rechts | Verschieben Sie das Bild. |
| Linksklick | Zeigt für etwa drei Sekunden einen zufälligen Ausdruck an und stellt dann den ausgewählten Ausdruck wieder her. Der Standardwert ist Neutral. |

Wählen Sie erneut eine Framing-Vorgabe aus, um Zoom und Position aller Zeichen zurückzusetzen.

### Walking

Wählen Sie Ganzkörper, um die Füße zu sehen.

- **Spaziergang an Ort und Stelle** läuft weiter, bis Sie Stop drücken.
- **Gehen Sie vorwärts (6 Schritte)** bewegt den Charakter auf dich zu. Drücken Sie erneut, um von Anfang an zu wiederholen.
- **Stop** hält das Zeichen an Ort und Stelle. Wählen Sie Position zurücksetzen, um zum Ausgangspunkt zurückzukehren.

Passen Sie den Gang von Standard zu flexiblen und die Geschwindigkeit von 0.5 bis 1.8 mal normal. Oberkörperfiguren zeigen Armschwingungen und vertikale Bewegungen.

### Mehrere Zeichen anzeigen

Wählen Sie Ansicht hinzufügen. Der Betrachter ordnet die Kacheln so an, dass sie auf den Bildschirm passen. Wählen Sie einen Charakter oben auf jeder Kachel. Die Schließen-Schaltfläche entfernt diese Kachel und schließt ihre Verbindung. Mindestens eine Kachel bleibt offen.

- Ein grüner Rahmen markiert die ausgewählte Kachel. Charakterauswahl, Downloads und Stream-Statistiken gelten für diese Kachel.
- Die Einstellungen für Framing, Expression, Walking und Stream gelten für alle Kacheln. Ohr- und Beinkontrollen wirken sich nur auf kompatible Zeichen aus.
- Jede Kachel hat eine eigene WebSocket-Verbindung. Reduzieren Sie die Auflösung oder Bildrate, wenn die Leistung sinkt.

<a id="transfer"></a>

### Charaktere herunterladen und hochladen

1. Wählen Sie einen Charakter aus und wählen Sie Download, um ihn als ZIP-Datei zu speichern.
2. Wählen Sie auf dem Zielserver die Option Hochladen aus, und wählen Sie die ZIP-Datei aus, ohne sie zu extrahieren. Doppelte Namen erhalten eine Nummer.
3. Der Betrachter wechselt zum neuen Zeichen. Jeder auf diesem Server kann es auswählen.

Transfers sind kostenlos. Die ZIP-Datei schließt die ursprüngliche Eingabe- und Generierungshistorie aus. Die Größenbegrenzung ist 64 MiB sowohl vor als auch nach der Extraktion.

<a id="setup"></a>

## Charaktergenerierung einrichten

Sie benötigen Python, 3.11 oder höher, uv und einen Gemini API-Schlüssel. Führen Sie diese Schritte für den heruntergeladenen Server aus.

1. Entnehmen Sie die [Quellenarchiv](https://github.com/w-okada/shigusa/archive/refs/heads/master.zip) . Kopieren Sie den Ordner `tools` neben `shigusa` oder `shigusa.exe`. Überprüfen Sie, ob `tools/shigusa-gen/` existiert.
2. Erstellen Sie eine Datei mit dem Namen `.env` neben der ausführbaren Datei. Fügen Sie `GEMINI_API_KEY=YOUR_KEY` mit Ihrem Schlüssel hinzu. Überspringen Sie diesen Schritt, wenn Sie die Umgebungsvariable `GEMINI_API_KEY` oder `GOOGLE_API_KEY` bereits festgelegt haben. Halten Sie den Schlüssel privat und geben Sie ihn nie im Viewer ein.
3. [Den Server neu starten](README.md#start) und wählen Sie Erstellen.

Wenn Sie [Aus der Quelle ausführen](development.md#build) , überspringen Sie den Kopierschritt. Setzen Sie `.env` im Projektstamm.

### Aus einer Illustration oder einem Text erstellen

**Google empfängt Ihre Bilder und Text. Der Gemini API berechnet für neue Bilder und Wiederholungen.** Siehe [Gemini API Preisgestaltung](https://ai.google.dev/gemini-api/docs/pricing) .

1. Wählen Sie Erstellen und geben Sie einen Charakternamen und einen Typ ein. Für menschliche Charaktere können Sie auch 45°-Züge aktivieren.
2. Laden Sie eine Frontansicht hoch, die den gesamten Charakter zeigt, oder beschreiben Sie das Aussehen und die Kleidung in einer Textaufforderung.
3. Überprüfen Sie Input und Kosten und starten Sie dann die Generierung. Die Vorschau zeigt Teile wie Haare und Augen, wie sie die Inspektion bestehen.
4. Wählen Sie Zeichen anzeigen. Um die Bewegung zu überprüfen, öffnen Sie Überprüfen und reparieren.

Geschätzte Bildgenerierungsaufrufe pro menschlichem Charakter, ohne Wiederholungen.

| Input | Frontansicht nur | Einschließlich 45° Turns |
| --- | --- | --- |
| Illustration | 19 | 22 |
| Text | 20 | 23 |

Der Server arbeitet weiter, nachdem Sie das Fenster geschlossen haben. Öffnen Sie das gleiche URL im gleichen Browser, um den Fortschritt zu überprüfen. Wenn die Generierung fehlschlägt, wählen Sie Fortsetzen aus, um gespeicherte Assets wiederzuverwenden. Die Überprüfung der gespeicherten Kandidaten ist kostenlos.

<a id="inspect"></a>

## Bewegung inspizieren und reparieren

Öffnen Sie Inspektion und Reparatur aus dem Zeichenfenster oder nach der Generierung. Diese Vorschau verwendet eine separate Sitzung für den ausgewählten Charakter. Beim Verschieben der Vorschau bleibt der Livestream unverändert. Für den Fernzugriff ist ein Generierungscode erforderlich.

1. Wählen Sie einen Gesichtsausdruck, ein Augenzwinkern, einen offenen Mund, eine Ganzkörperansicht oder Gehen, wenn unterstützt. Spielen Sie die Animation ab oder pausieren Sie sie mithilfe der Schieberegler- oder Winkeltasten. Charaktere mit 45°-Turns haben 13-Ansichten einschließlich der Front und sechs Winkel auf jeder Seite.
2. Wählen Sie eine Warnung aus, um die entsprechende Bewegung und den Winkel zu sehen. Überprüfen Sie die Kontur, Hals, Augenbrauen, Augenlider, Mund, Kleidung und Gehen. Untersuchen Sie auch die Haare und Ausdrücke in Zwischenwinkeln.
3. Wählen Sie eine Reparaturmethode und sehen Sie sich das Ergebnis an. Vergleichen Sie beide Versionen aus dem gleichen Winkel. Um später zurückzukehren, öffnen Sie das gleiche Zeichen in demselben Browser bei der gleichen URL .
4. Als neuen Charakter speichern, um beide Versionen zu behalten, ohne den Server neu zu starten. Verwerfen Sie die Vorschau, um es erneut zu versuchen.

| Reparaturmethode | Effekt |
| --- | --- |
| Position anpassen | Bewegen Sie den Hals, die geschlossenen Augen, den offenen Mund oder die Augenbrauen vertikal im Verhältnis zur Gesichtsbreite. |
| Ausrichten von abgewinkelten Flächen | Passen Sie horizontale Offsets separat an und legen Sie eine gemeinsame Höhe fest. |
| Fixieren Sie überlappende Kleidung | Richten Sie Kragen und Knöpfe mit der Frontansicht aus und behalten Sie die Schattierung aus der abgewinkelten Ansicht bei. |
| Neuerstellen aus gespeicherten Assets | Wiederaufbau aus dem Originalbild und Teilen. Orientierungspunkte für abgewinkelte Flächen neu berechnen. |
| Ein Teil regenerieren (kostenpflichtig) | Nach Zustimmung sendet der Server die Quell- und Referenzbilder an Google für einen Gemini API-Aufruf. Gebühren können auch dann anfallen, wenn die Inspektion fehlschlägt. Es gibt keinen automatischen Wiederholungsversuch. |

Automatische Inspektion und kostenlose Reparaturen laufen vor Ort. Bekleidungskorrektur, Wiederaufbau und Regeneration erfordern die Generationswerkzeuge. Wiederaufbau und Regeneration erfordern auch die ursprünglichen Assets und den Generationsverlauf und manuelle Anpassungen zurücksetzen. Bei ZIP-Importe fehlt diese Historie. Der Viewer zeigt nur verfügbare Aktionen an. Nutzungsdatensätze für verworfene kostenpflichtige Reparaturen bleiben in `work/generation/repair-usage/` erhalten.

<a id="troubleshooting"></a>

## Fehlerbehebung

Um Zeichen von einem anderen Gerät zu erstellen, zu reparieren oder zu übertragen, verwenden Sie den Generierungscode in `work/generation/access-code.txt` auf dem Server. Der Code autorisiert bezahlte Operationen. Teilen Sie es nur mit vertrauenswürdigen Personen.

| Problem | Was zu überprüfen |
| --- | --- |
| Der Viewer kann nicht geöffnet werden | Lassen Sie das Terminal offen und überprüfen Sie die angezeigte URL . Wenn Port 8090 belegt ist, fügen Sie dem Befehl `--port 8091` hinzu und öffnen Sie [Der Betrachter](http://127.0.0.1:8091/) . |
| Kann `assets` nicht finden | Entpacken Sie auch das innere Archiv. Behalten Sie die ausführbare Datei neben `assets`. |
| Diese Seite ist nicht verfügbar | Überprüfen Sie [Die Setup-Anleitung](#setup) und starten Sie den Server neu. |
| Ein Generationscode ist erforderlich | Öffnen Sie `http://127.0.0.1:8090/` auf dem Server selbst oder fragen Sie den Administrator nach dem Code, wenn Sie sich remote verbinden. |
| Langsame Animation | Reduzieren Sie die Auflösung oder die Anzahl der Kacheln. |

[Verbinden von einem anderen Gerät](development.md#lan) · [Zurück zu README](README.md)
