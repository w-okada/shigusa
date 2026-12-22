# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · Español · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**Dale un rostro a tu agente AI.**

Shigusa es un servidor de vídeo ligero que anima un avatar 2D a partir de una sola ilustración. Tu asistente de voz puede mover los labios mientras habla y cambiar la expresión mientras escucha.

**Un servidor puede transmitir múltiples sesiones utilizando solo el CPU.** Cada conexión WebSocket controla su propio avatar. Diferentes usuarios pueden hablar con el mismo personaje o con diferentes personajes al mismo tiempo.

Tu app recibe vídeo renderizado a través de WebSocket . Utilice **JPEG** para la visualización del navegador o **I420** para la entrada de vídeo WebRTC.

[Descargar](#download) · [Iniciar el servidor](#start) · [Guía del usuario](guide.md) · [Crear un personaje](#create) · [TypeScript SDK](#developers)

![El visor Shigusa mostrando cuatro caracteres y los controles para expresiones y movimientos de cabeza](../../viewer.png)

## ¿Qué puedes construir?

| Caso de uso | ¿Cómo funciona? |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI recepcionista o tutor de idiomas | Coincide la boca del avatar con el habla y envía audio y video a la persona que llama a través de WebRTC. |
| Guía del sitio web | Muestra los marcos JPEG entrantes en el navegador. Shigusa maneja los activos y la renderización en el servidor. |
| Una conversación entre agentes de AI | Abre un WebSocket por personaje. Anima la boca del orador y gira al oyente hacia él. |

## Cómo funciona el streaming

Cree el personaje una vez a partir de una ilustración o un mensaje de texto. Durante la transmisión, el renderizador Rust se ejecuta en el CPU sin una llamada GPU o generativa AI.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** comprime cuadros para reducir el ancho de banda. Este es el valor predeterminado en el visor del navegador.
- **I420** envía vídeo sin comprimir. Pase los fotogramas directamente a una fuente de vídeo WebRTC compatible sin decodificación JPEG o conversión de color. Para obtener los mejores resultados, ejecute el bot y Shigusa en la misma máquina para mantener el tráfico de alto ancho de banda local.

El bot sincroniza el video con audio y transmite ambos a la persona que llama a través de un cliente WebRTC como el LiveKit SDK.

### Uso de CPU con cuatro sesiones simultáneas

En un Core i9-14900KF, las cuatro conexiones sostenían **sobre 30 fps en 648 × 864** con la demostración para 「いと」. La tabla muestra el uso promedio del servidor CPU en las cuatro conexiones.

| Formato | 45° se vuelve habilitado | Desactivado (límite 21°) | Reducción de CPU |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | CPU lógicas 1.10 | CPU lógicas 0.84 | 24% |
| I420 | CPU lógicas 1.09 | CPU lógicas 0.96 | 12% |

Habilitar giros 45° para movimientos más amplios. Para las conversaciones principalmente orientadas hacia adelante, deshabilitelas para reducir el uso de CPU. [Condiciones de prueba y resultados de una sola sesión](development.md#benchmarks)

<a id="download"></a>

## Descargar

Comienza con cualquiera de los personajes incluidos en 13. No se requieren herramientas de desarrollo ni clave API.

Descargue la versión más reciente para su computadora. Para un repositorio privado, inicie sesión en una cuenta GitHub con acceso.

| Computadoras | Descargar |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac (serie M) | [Apple Silicon para Mac][macos-arm64] |
| Mac （ Intel ） | [Versión Intel para Mac][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux (ARM 64 bit) | [Linux ARM64][linux-arm64] |

Puedes verificar tu tipo de Mac seleccionando "Acerca de este Mac" en el menú Apple en la parte superior izquierda de la pantalla.

[Lanzamientos de GitHub](https://github.com/w-okada/shigusa/releases) también proporciona versiones anteriores y el archivo `SHA256SUMS` para verificar las descargas.

<a id="start"></a>

## Iniciar el servidor

Para usar [Docker](../../docker.md), ejecuta `docker compose up --build` en la raíz del repositorio y abre la dirección del paso 3.

1. Extraiga el archivo (`.zip` en Windows, `.tar.gz` en Mac y Linux). Busque la carpeta que contiene tanto `assets` como `shigusa` (`shigusa.exe` en Windows).
2. Abra una terminal en esa ubicación y ejecute uno de los siguientes comandos.
3. Mantenga la terminal abierta. Visite [http://127.0.0.1:8090/](http://127.0.0.1:8090/) en su navegador. Debería ver 「いと」.

**Windows ( PowerShell )**

Escriba `powershell` en la barra de direcciones del Explorador de archivos y presione Intro.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac y Linux**

En Terminal, escribe `cd` seguido de un espacio. Arrastra la carpeta extraída a la terminal y presiona Enter.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

Para salir, presione **Ctrl + C** en el terminal. La próxima vez, comience con el paso 2 .

## Prueba los controles

Elige **Demostración** para ver al personaje en conversación. Seleccione **Seguir el puntero** para volver al control del ratón. Utilice el menú de idiomas en la parte superior para cambiar la interfaz.

| Objetivo | Acción |
| -------------------------- | --------------------------------------------------------------------------------- |
| Cambiar la expresión | Elige una expresión o haz clic en el carácter para obtener una expresión aleatoria que dura aproximadamente tres segundos. |
| Zoom en la imagen | Seleccione Cara en Encuadre o utilice la rueda del ratón. |
| Mover la imagen | Arrastre con el botón derecho del ratón. Seleccione Retrato para restablecer la vista. |
| Caminar | Seleccione Cuerpo completo, luego Caminar en el lugar o Caminar hacia adelante (6 pasos). |
| Mostrar varios caracteres | Seleccione Agregar vista y elija un nombre en la parte superior de cada mosaico. |

[Vistas previas y controles de personajes](guide.md) · [Guardar y cargar caracteres](guide.md#transfer) · [Solución de problemas](guide.md#troubleshooting)

<a id="create"></a>

## Crear un personaje

[Configurar las herramientas de generación](guide.md#setup) , seleccione Crear y proporcione una imagen o texto. **Generación envía imágenes y texto a Google e incurre en cargos de Gemini API.**

Utilice [Inspeccionar y reparar](guide.md#inspect) para comprobar parpadeos y giros. Guarde una copia reparada mientras mantiene el original.

<a id="developers"></a>

## Para los desarrolladores

Controle un avatar desde Node.js o el navegador utilizando el TypeScript SDK . Este ejemplo se conecta a un servidor Shigusa en ejecución y recibe tramas I420 de un avatar sonriente.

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

También puede renderizar localmente con WebAssembly ( WASM ) usando el mismo SDK sin ejecutar un servidor.

- [Construir desde el código fuente](development.md#build) · [Empaquetar una versión](development.md#packaging)
- [Descargar el programa TypeScript SDK][typescript] ( `shigusa-client.tgz` ) · [Guía de SDK](sdk.md)
- [WebSocket y WASM](development.md#typescript) · [Formato de fotograma de vídeo](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
