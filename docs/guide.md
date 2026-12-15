# Shigusa user guide

English · [日本語](i18n/ja/guide.md) · [简体中文](i18n/zh-Hans/guide.md) · [繁體中文](i18n/zh-Hant/guide.md) · [한국어](i18n/ko/guide.md) · [Español](i18n/es/guide.md) · [Português (Brasil)](i18n/pt-BR/guide.md) · [Français](i18n/fr/guide.md) · [Deutsch](i18n/de/guide.md) · [Italiano](i18n/it/guide.md) · [Русский](i18n/ru/guide.md) · [العربية](i18n/ar/guide.md) · [हिन्दी](i18n/hi/guide.md) · [Bahasa Indonesia](i18n/id/guide.md) · [Bahasa Melayu](i18n/ms/guide.md) · [বাংলা](i18n/bn/guide.md)

[Download and start](../README.md) · [Create a character](#setup) · [Repair](#inspect) · [Troubleshooting](#troubleshooting)

## Choose a character

The viewer starts with 「いと」. Choose another character in the control panel. Select a name below to see a full-body preview. Use the language menu at the top to change the interface without interrupting the stream.

| Maximum turn | Characters |
| --- | --- |
| Maximum 45° | [いと](../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png), [こと](../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png), [ジン](../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png), [ろく](../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png), [てん](../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png), [りき](../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png), [ふみ](../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png), [かい](../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) |
| Maximum 21° | [たろう](../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png), [はる](../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png), [とわ](../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png), [あい](../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png), [かつ](../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) |

## Move the face and body

- **Follow pointer** turns the head toward your mouse pointer.
- **Demo** plays the expressions and movements of a conversation.
- **Manual** lets you turn the face and body independently. Use Left, Front or Right to turn both together. Adjusting the direction switches to manual mode.
- With 「こと」 and 「ジン」, use the sliders to move each cat ear. Changing the expression also moves the ears.

Characters with the required assets start with 45° turns enabled. Disable this option to reduce CPU usage and limit head turns to 21° on each side.

### Framing

Choose Full body, Portrait or Face. The default is Portrait. Use the fine adjustments to change zoom and position.

### Mouse controls

Mouse controls affect only the tile under the pointer.

| Input | Action |
| --- | --- |
| Mouse wheel | Zoom around the pointer. |
| Right drag | Move the image. |
| Left click | Show a random expression for about three seconds, then restore the selected expression. The default is Neutral. |

Select a framing preset again to reset the zoom and position of all characters.

### Walking

Choose Full body to see the feet.

- **Walk in place** continues until you press Stop.
- **Walk forward (6 steps)** moves the character toward you. Press again to repeat from the beginning.
- **Stop** keeps the character in place. Choose Reset position to return to the starting point.

Adjust the gait from standard to flexible and the speed from 0.5 to 1.8 times normal. Upper-body characters show arm swings and vertical movement.

### Show multiple characters

Choose Add view. The viewer arranges tiles to fit the screen. Choose a character at the top of each tile. The close button removes that tile and closes its connection. At least one tile stays open.

- A green border marks the selected tile. Character selection, downloads and stream statistics apply to that tile.
- Framing, expressions, walking and stream settings apply to all tiles. Ear and leg controls only affect compatible characters.
- Each tile has its own WebSocket connection. Reduce the resolution or frame rate if performance drops.

<a id="transfer"></a>

### Download and upload characters

1. Select a character and choose Download to save it as a ZIP file.
2. On the destination server, choose Upload and select the ZIP file without extracting it. Duplicate names receive a number.
3. The viewer switches to the new character. Everyone on this server can select it.

Transfers are free. The ZIP file excludes the original input and generation history. The size limit is 64 MiB both before and after extraction.

<a id="setup"></a>

## Set up character generation

You need Python 3.11 or later, uv and a Gemini API key. Follow these steps for the downloaded server.

1. Extract the [source archive](https://github.com/w-okada/shigusa/archive/refs/heads/master.zip). Copy the `tools` folder next to `shigusa` or `shigusa.exe`. Check that `tools/shigusa-gen/` exists.
2. Create a file named `.env` next to the executable. Add `GEMINI_API_KEY=YOUR_KEY` with your key. Skip this step if you already set the `GEMINI_API_KEY` or `GOOGLE_API_KEY` environment variable. Keep the key private and never enter it in the viewer.
3. [Restart the server](../README.md#start) and select Create.

If you [run from source](development.md#build), skip the copy step. Put `.env` at the project root.

### Create from an illustration or text

**Google receives your images and text. The Gemini API charges for new images and retries.** Check [Gemini API pricing](https://ai.google.dev/gemini-api/docs/pricing).

1. Select Create and enter a character name and type. For human characters, you can also enable 45° turns.
2. Upload a front view showing the entire character or describe the appearance and clothing in a text prompt.
3. Review the input and cost, then start generation. The preview shows parts such as hair and eyes as they pass inspection.
4. Select View character. To check the movement, open Inspect and repair.

Estimated image generation calls per human character, excluding retries.

| Input | Front view only | Including 45° turns |
| --- | --- | --- |
| Illustration | 19 | 22 |
| Text | 20 | 23 |

The server keeps working after you close the window. Open the same URL in the same browser to check progress. If generation fails, choose Resume to reuse saved assets. Checking saved candidates is free.

<a id="inspect"></a>

## Inspect and repair movement

Open Inspect and repair from the character panel or after generation. This preview uses a separate session for the selected character. Moving the preview leaves the live stream unchanged. Remote access requires a generation code.

1. Choose an expression, a blink, an open mouth, a full-body view or walking if supported. Play the animation or pause using the slider or angle buttons. Characters with 45° turns have 13 views including the front and six angles on each side.
2. Select a warning to see the relevant movement and angle. Check the outline, neck, eyebrows, eyelids, mouth, clothing and walking. Also inspect the hair and expressions at intermediate angles.
3. Choose a repair method and preview the result. Compare both versions at the same angle. To return later, open the same character in the same browser at the same URL.
4. Save as a new character to keep both versions without restarting the server. Discard the preview to try again.

| Repair method | Effect |
|---|---|
| Adjust position | Move the neck, closed eyes, open mouth or eyebrows vertically relative to face width. |
| Align angled faces | Adjust horizontal offsets separately and set a shared height. |
| Fix overlapping clothing | Align collars and buttons with the front view and retain shading from the angled view. |
| Rebuild from saved assets | Rebuild from the original image and parts. Recalculate landmarks for angled faces. |
| Regenerate one part (paid) | After consent, the server sends the source and reference images to Google for one Gemini API call. Charges may apply even if inspection fails. There is no automatic retry. |

Automatic inspection and free repairs run locally. Clothing correction, rebuilding and regeneration require the generation tools. Rebuilding and regeneration also require the original assets and generation history and reset manual adjustments. ZIP imports lack this history. The viewer shows only available actions. Usage records for discarded paid repairs remain in `work/generation/repair-usage/`.

<a id="troubleshooting"></a>

## Troubleshooting

To create, repair or transfer characters from another device, use the generation code in `work/generation/access-code.txt` on the server. The code authorizes paid operations. Share it only with trusted people.

| Problem | What to check |
| --- | --- |
| Cannot open the viewer | Keep the terminal open and check the displayed URL. If port 8090 is busy, add `--port 8091` to the command and open [the viewer](http://127.0.0.1:8091/). |
| Cannot find `assets` | Extract the inner archive too. Keep the executable next to `assets`. |
| Create is unavailable | Check [the setup instructions](#setup) and restart the server. |
| A generation code is required | Open `http://127.0.0.1:8090/` on the server itself or ask the administrator for the code when connecting remotely. |
| Slow animation | Reduce the resolution or the number of tiles. |

[Connect from another device](development.md#lan) · [Back to README](../README.md)
