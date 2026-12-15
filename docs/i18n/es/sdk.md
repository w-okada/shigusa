# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · Español · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

Este es el SDK de TypeScript común para la distribución WebSocket y el dibujo local por WebAssembly (WASM). Paquete ESM para navegadores compatibles con Node.js 22 o superior y Module Worker. Incluir definiciones de tipo y WASM, sin dependencias adicionales de npm durante la ejecución.

## Insertar en la aplicación

Para ejecutar [Descargar la última versión desde GitHub Releases](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz), coloque `shigusa-client.tgz` en la misma ubicación que `package.json` de la aplicación. No se requiere instalación de Rust ni expansión.

```sh
npm install ./shigusa-client.tgz
```

### Cómo empaquetar desde el código fuente

Prepárese para Rust y Node.js 22 o superior, y ejecútelo en el repositorio de Shigusa.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Copie el `shigusa-client-0.3.0.tgz` generado en el proyecto de la aplicación e instálelo en la aplicación. No es necesario publicar en el registro de npm.

```sh
npm install ./shigusa-client-0.3.0.tgz
```

Si se desarrolla en la misma máquina, se puede ejecutar `npm ci && npm run build` en el lado SDK y `npm install /path/to/shigusa/sdk/typescript` en el lado de la aplicación. Recompile el SDK después de cambiar el origen.

<a id="wasm"></a>

## Dibujar localmente en WASM

Copie el `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` incluido en el `assets/ito/` de la aplicación. El archivo tgz del SDK no contiene ningún material de personajes.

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

- La ruta relativa de Node.js es el directorio de trabajo estándar del proceso. También puede especificar una URL `file:` y una URL HTTP(S).
- El navegador resuelve la URL del material en función de la página que se va a distribuir. Para una distribución estática, coloque `dist/` como está e importe desde `./dist/index.js`. Por favor, proporcione también `worker.js` y `shigusa.wasm`. Puede especificar WASM en otra ubicación como `wasmUrl`. Tenga cuidado con el alcance público, ya que el navegador obtendrá el PNG.
- `assets` especifica el directorio donde se encuentra `avatar.json`. El nombre del directorio al final es el ID. Si hay más de una, especifique `assets: { ito: "./assets/ito", other: "./assets/other" }` y seleccione `character` o `setCharacter()`. Se cargará todo el material al conectarse, por lo que ajuste `timeoutMs` si es grande.
- Se omite `url` de WebSocket. Cada cliente inicia un worker dedicado y termina en `close()`. WASM es fijo para `threads: 1` y `simd: false`. `processCpuPercent` es `null`. JPEG utiliza el codificador jpeg de Rust, mientras que la versión nativa usa libjpeg-turbo.

## Vídeo y control

Inicia el servidor si se usa en WebSocket. `backend: "websocket"` puede omitirse.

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

### Orientación de la cara y el torso

En el modo manual, puede especificar `headYaw` y `bodyYaw` de forma independiente. En ambos casos, `-1` se encuentra a la izquierda de la pantalla, `0` en el frente y `1` a la derecha. Todos los valores se basan en la cara frontal. Por ejemplo, si quieres que el cuerpo se mueva hacia la derecha y solo la cara se mueva hacia delante, llama a `avatar.setParam("headYaw", 0)`. Durante la rotación, se pueden usar parpadeos automáticos, expresiones faciales, expresiones faciales y sincronización de labios por `mouthOpen`.

`hello.hasPaintedViews` muestra si hay material disponible para 45° a la izquierda y a la derecha. En el personaje correspondiente, `hello.view.painted` se convierte en `true`, y el ángulo máximo es de 45°. Si no responde , ¿ qué pasa ? `painted: true` Puedes enviarme un mensaje. `false` El ángulo de inclinación máximo es de 21 grados. El tamaño de la cara puede variar según el personaje. En `hello.params.find(p => p.id === "headYaw")?.maxDegrees` se puede obtener el límite superior en grados. Este campo se omite en servidores antiguos. En el caso de los motores de tracción trasera, la dirección se controla automáticamente.

`avatar.setView({ painted: false })` permite cambiar todos los personajes a dibujos convencionales. El límite superior de la cara es de 21° a la izquierda y a la derecha (si el personaje está configurado para menos de esto). El cuerpo representa la orientación en anchura y posición, y `maxDegrees` de `bodyYaw` se omite. `onHello` puede recibir el límite de la conmutación. Vuelve a la representación estándar en `painted: true`. Si especifica `preset` y omite `painted`, se restablecerán los valores iniciales para cada carácter. Por lo tanto, especifíquelo como `avatar.setView({ preset: "face", painted: false })` para continuar con el dibujo tradicional.

Cuando `painted` está activado y `hello.hasPaintedViews === true` está activado, `full`, `portrait` y `face` pueden usar la imagen original de frente y 45° a la izquierda y a la derecha. En el antiguo formato `layers-v1`, la base de la cara y el tronco se intercalaban individualmente. En WASM, por favor también distribuya `parts/turn_face_left.png`, `parts/turn_face_right.png`, `parts/turn_torso_left.png` y `parts/turn_torso_right.png`.

El `keyed-v1` de la nueva figura generada selecciona 45° a la izquierda y a la derecha y usa `parts/turn_head.png`, `parts/turn_torso_left.png` y `parts/turn_torso_right.png` para capturar las caras inclinadas a la izquierda y a la derecha. En WASM, distribuya estas tres imágenes y mantenga `headTurn` en `avatar.json`.

El 「いと」 incluido utiliza un dibujo especial. También se utiliza en la pintura y la escultura. Cuando se muestra todo el cuerpo o se acerca hasta la cintura, se usa un dibujo completo de 45° a la izquierda y a la derecha, y se dibuja hasta el borde de la falda, las rodillas y los laterales de los zapatos para ajustarse a la orientación del cuerpo. La dirección de movimiento es la dirección de la cámara. Al cambiar el estado de visualización de las piezas, se deforman las piezas frontales para dibujarlas manteniendo el límite superior del ángulo. Para WASM, proporcione `preview.png`, `parts/turn_left.png` y `parts/turn_right.png`, y para `ito-v2`, proporcione `parts/turn_full_left.png` y `parts/turn_full_right.png`.

### Propiedad y hora de la trama

- `frame.payload` es `Uint8Array` excepto el encabezado AVF1. Todos los receptores reciben los mismos datos. Tratarlo como solo lectura. `payload.buffer` también puede contener encabezados.
- Para API, que requiere un desplazamiento inicial de 0, y para `frame.copyPayload()`, para transferir la propiedad. En I420, Y, U y V están en línea recta, y la longitud es `width * height * 3 / 2`. Es una imagen que puede ser decodificada por sí sola en JPEG.
- `frameId` y `timestampUs` son ambos `bigint` . Los números comienzan con 1 para cada conexión, y pueden faltar debido a la destrucción o cambios en la configuración. La hora es el incremento monofónico del reloj (µs) cuando el servidor o el trabajador comienza a dibujar. Restablezca los criterios de diferencia cuando se vuelva a conectar.
- La conversión de WebRTC a fotogramas de vídeo, la gestión de pistas, la sincronización con audio y el procesamiento de interrupciones se implementan en el lado de la aplicación que importa el SDK. El tamaño de la imagen se obtiene de cada fotograma.
- Si recibió el mensaje en su WebSocket anterior, solo puede importar el `parseAvf1(packet)`. Los argumentos son `ArrayBuffer` o `Uint8Array` (incluyendo el búfer de Node.js). Enviar excepciones para encabezados y tamaños incorrectos.

## Conexiones y notificaciones

| API | Acción |
| --- | --- |
| `new ShigusaClient(options?)` | La URL predeterminada es `ws://127.0.0.1:8090/ws`. El orden de prioridad de los formatos es `format`, consulta URL, y JPEG predeterminado por el servidor. `character`: identificación y configuración de vídeo en el nivel superior. |
| `await connect()` | Espera a que el hello del personaje seleccionado y la primera imagen que coincida con el formato y tamaño especificados, y devuelve `Hello`. También es posible que se requiera una suscripción previa para acceder a los contenidos. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | Actualización parcial. Se trata de un cambio de forma y tamaño. El FPS, la calidad, etc. no pueden ser verificados por AVF1, por lo que no se garantiza la aplicación completa. |
| `await setCharacter(id)` | Espera a que se seleccione un hello y una imagen, y devuelve `Hello`. Si la misma ID es seleccionada, devuelve el hello actual sin volver a seleccionar. |
| `connected` / `hello` | La información que se recibe es la que se ha recibido de la última fuente. El hello no muestra el valor actual de todas las operaciones. |
| `onHello` / `onStats` / `onWalk` | La información de los personajes elegidos, aproximadamente cada segundo, y el estado de marcha. En la lista de actualizaciones de la lista de personajes aparece Hello. |
| `onFrame` | Llama a cada uno de los personajes. El proceso de procesamiento de la Promise devuelta por el oyente, solo deja en espera la última Promise para ese oyente. |
| `droppedFrames` | Reemplazo de los números en espera. Se inician todas las conexiones de suscripción. El número de destrucciones en el lado servidor o trabajador es `stats.dropped`. |
| `onError` / `onDisconnect` | El análisis de los errores y las interrupciones no intencionales. El fracaso de la conexión y el cambio de configuración también se maneja como una negativa de la promesa. |
| `close()` | Reemplazar y restablecer el control de acceso en caso de fallo. Para la reconexión manual se puede utilizar la misma instancia. |

Cada `on…(listener)` devuelve una función de cancelación de suscripción. La suscripción continúa después de la reconexión. No interrumpe el procesamiento de aplicaciones que ya están en ejecución.

Seleccionar una opción de configuración, cambiar la configuración y seleccionar un personaje. El valor predeterminado de `timeoutMs` es 5.000 ms cada uno. Cierra las conexiones desconocidas cuando se agote el tiempo de espera. El rango de configuración de la imagen es un número par de 64 a 2048 en anchura y altura, fps de 1 a 120, threads de 1 a 32, maxError de 0 a 4, jpegQuality de 1 a 100, y simd es verdadero o falso.

`reconnect: true` intentará volver a conectarse después de una conexión inicial exitosa, con un tiempo de espera duplicado de 250 ms a un máximo de 5 segundos por desconexión inesperada. Por defecto está desactivado. Si la conexión inicial falla, devuelve un error a la aplicación. Cuando se vuelve a conectar, el personaje y la configuración de la imagen se restablecen y se reanuda la última acción enviada. No se repite el avance, la posición en el camino o la hora de la animación.

## Operaciones

Se usa después de la conexión. Los ID no válidos o los valores numéricos fuera de rango provocarán una excepción antes de enviarse. El servidor no devuelve una respuesta por cada operación exitosa.

| Métodos | Ejemplos y usos |
| --- | --- |
| `setMode("manual")` | `pointer` (predeterminado), `manual`, `demo`. Cuando el bot se dirige hacia la cara, se indica manual. |
| `setPointer(0.3, -0.2)` | X y Y son iguales a 1. Arriba y arriba. |
| `setView({ preset: "portrait" })` | `full` (todo el cuerpo), `portrait` (retrato), `face` (cara). La conexión y el cambio de personaje son `portrait`. Al volver a seleccionar, se restablecerán los ajustes. |
| `setView({ zoom: 1.2, panY: -0.4 })` | Ajusta el ángulo de la imagen seleccionada al estándar. El zoom es de 0.2 a 4, panX y panY son -2 a 2. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | Actualización parcial del sistema operativo. El manual también está disponible. |
| `setExpression("smile")` | Selecciona `hello.expressions`. |
| `setMouthShape("rest")` | Selecciona `hello.mouthShapes`. La forma y la expresión de la boca son las que más se destacan. |
| `setParam("mouthOpen", 0.5)` | Utilizar el ID y el rango de `hello.params`. Si se cambia la posición de la puerta, se abre la puerta. |
| `setPart("hair_back", false)` | `hello.parts` es el ID y el valor de visualización. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | Si `hello.canWalkInPlace` o `hello.canWalk` es verdadero, se pueden usar walk, stop y reset. Para el manejo manual de forward y foot se requiere `hello.canWalk`. Velocidad: 0.5-1.8, suavidad: 0-1. |
| `reset()` | El primer paso es la preparación manual y el entrenamiento de los pies. La vista, el modo, las partes y la configuración automática se mantienen. |

## Desarrollo y pruebas

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

La prueba de servidor real selecciona los personajes existentes en la conexión dentro de su propia sesión. No se utiliza la generación API.

`test:parity` es un tamaño de salida diferente con tres ángulos de visión, y compara los bytes de I420 con pose manual. `bench` mide WASM y `SHIGUSA_URL` mide la versión nativa. Registre el 「いと」 incluido en el servidor con la ID original. Ejecute `uv run ../../tools/verification/wasm.py` después de `uv run --with playwright playwright install chromium` para verificar el navegador.

<a id="measurements"></a>

### Ejemplos de medición

Linux x64, Core i9-14900KF, Node.js 24.22.1, incluido 「いと」, cuerpo completo, demo, 648 × 864, 30 fps, dibujo 1 hilo, JPEG calidad 85. Es un promedio de aproximadamente 3 segundos, excepto el intervalo inmediatamente después del inicio. El tiempo de procesamiento es la suma de los tiempos de transformación, dibujo y codificación, sin incluir los tiempos de transmisión o procesamiento en el lado de aplicación.

| Entorno de ejecución | I420 | JPEG |
| --- | ---: | ---: |
| Native (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

Con Chromium 158 en la misma máquina, I420 de WASM fue de 9.14 ms (30.2 fps) y JPEG fue de 12.55 ms (30.0 fps) aproximadamente un segundo después del calentamiento. Los números varían según la CPU, el navegador, el material y el número de ejecuciones simultáneas.
