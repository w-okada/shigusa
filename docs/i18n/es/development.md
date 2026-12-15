# Guía de desarrollo de Shigusa

[English](../../development.md) · [日本語](../ja/development.md) · [简体中文](../zh-Hans/development.md) · [繁體中文](../zh-Hant/development.md) · [한국어](../ko/development.md) · Español · [Português (Brasil)](../pt-BR/development.md) · [Français](../fr/development.md) · [Deutsch](../de/development.md) · [Italiano](../it/development.md) · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · [Bahasa Indonesia](../id/development.md) · [Bahasa Melayu](../ms/development.md) · [বাংলা](../bn/development.md)

[Iniciar y descargar](README.md) · [Guía de Operación](guide.md) · [SDK](#typescript) · [Generación](#create) · [Distribución](#packaging) · [Verificación](#tests)

<a id="build"></a>

## Arrancar desde el código fuente

Ejecutar desde la raíz del proyecto.

Verificado en Rust 1.96. La compilación requiere CMake y un compilador C para compilar libjpeg-turbo. En × 86/× 86-64, la instalación de NASM antes de la compilación habilita la optimización SIMD de JPEG. No se necesitan las teclas Python y API si solo se mueven los caracteres asociados.

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

Abre [http://localhost:8090/](http://localhost:8090/). En primer lugar, se sigue el puntero. En el caso de los sistemas operativos, se puede utilizar la función "manual" para controlar la configuración de los parámetros. Para cambiar la respiración manualmente, apague "Respirar".

## Estructura del proyecto

Shigusa es un sistema de distribución que crea avatares 2D a partir de una imagen o texto y los ejecuta en un navegador. Existen dos maneras de ejecutar el motor de dibujo Rust en un servidor y distribuirlo en WebSocket, o ejecutarlo como WebAssembly (WASM) en un navegador o dentro del Worker de Node.js. La configuración predeterminada del navegador es JPEG (calidad 85). También se puede elegir I420 RAW sin compresión para el procesamiento de vídeo.

| Directorio | Contenido |
| --- | --- |
| [core/](../../../core/) | Librería `shigusa-core`. Materiales, animación, dibujo, manipulación, I420 y AVF1 |
| [wasm/](../../../wasm/) | El `shigusa-wasm` se ejecuta en el SDK Worker. JPEG comprimido en Rust . |
| [server/](../../../server/) | Archivos ejecutables de Rust `shigusa`, visor, material de personajes, pruebas de dibujo |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 La aplicación permite recibir video y controlar avatares . |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | Python Paquete `shigusa_gen`. Generación, inspección y transformación de materiales |
| [tools/verification/](../../../tools/verification/) | Comprobar la transmisión y el navegador |
| [docs/sdk.html](../../sdk.html?lang=es) | TypeScript SDK Guide (en inglés). Procedimientos de importación, ejemplos de ejecución, referencia API |
| `work/` | Datos y registros de producción. Crear en tiempo de ejecución y excluir de la gestión de Git |

## Visualización y materiales

La operación « Orientación de cara y cuerpo » cambia al modo manual. La izquierda, la derecha y la parte superior del cuerpo se pueden girar juntos con las teclas "izquierda", "frente" y "derecha", y cada ángulo se puede ajustar con dos controles deslizantes. El movimiento de la cara puede ser de hasta 45 grados para los personajes con materiales laterales y de hasta 21 grados para los personajes con materiales frontales. También puede usarse en el rostro, los labios y la boca. Si varias personas tienen diferentes ángulos máximos de cara, se mostrará la proporción de cada uno de ellos en relación con el límite superior.

En el caso de que sea necesario cambiar la dirección de la imagen, se puede hacer con el código **Retrato**. **Cuerpo entero, retrato y rostro** se puede cambiar con "Ángulos". La resolución de la transmisión no cambia. El "ajuste y parámetro de ángulos" permite ajustar la ampliación y la posición, y restablecer el ajuste si se vuelve a seleccionar el mismo ángulo.

**Usa un dibujo de 45 grados a la izquierda y a la derecha .** está activado inicialmente solo para los caracteres correspondientes. Si no hay material disponible, se apaga y queda en gris. En la mayoría de los casos, se trata de un proceso de selección de personajes, en el que cada uno de los personajes es elegido por su propia personalidad. Si se desactiva, todos los personajes cambian a un dibujo tradicional con el material de la cara. La inclinación de la cara es de 21° en modo manual y de 17,9° en modo puntero. El cuerpo representa la dirección cambiando su anchura y posición, y el control deslizante muestra la magnitud de la deformación entre -100% y 100%. Si cambias el ángulo de la pantalla, la marca permanecerá activada.

Cuando el cabello está cortado, el cabello de las orejas y el pelo de la frente se mantienen juntos, mientras que el cabello de la parte posterior de la cabeza se corta para que el cabello de las orejas y el pelo de la frente se mantengan separados. El pelo y las orejas de los gatos son cortos. El coeficiente de profundidad de la cara es 0,45 por defecto y 0,43 en 「いと」. `tuning.classicYawHeight` (0-1) de `avatar.json` solo se puede ajustar cuando está apagado. Si el valor es menor, el movimiento lateral de los ojos y la nariz será menor cuando se agita la cara. Si se omite, la `tuning.yawHeight` especificada tendrá prioridad sobre el valor predeterminado.

En 「いと」, cuando está activado, se intercalan las imágenes originales del frente y de la izquierda y la derecha en cualquier ángulo de la imagen en cuerpo entero, retrato o cara. También se utiliza en la pintura y la escultura. Cuando se muestra todo el cuerpo o se acerca hasta la cintura, se usa un dibujo completo de 45° a la izquierda y a la derecha, y se dibuja hasta el borde de la falda, las rodillas y los laterales de los zapatos para ajustarse a la orientación del cuerpo. La dirección de movimiento es la dirección de la cámara. Al cambiar el estado de visualización de las piezas, se deforman las piezas frontales para dibujarlas manteniendo el límite superior del ángulo.

El trazado de 「いと」 utiliza un punto de referencia dedicado y el de `avatar.json`, `"portraitRig": "ito-v2"`. Distribuya la `preview.png` original junto con las `parts/turn_left.png`, `parts/turn_right.png`, `parts/turn_full_left.png` y `parts/turn_full_right.png`. El formato antiguo `ito-v1` también se puede cargar con dibujos tradicionales. También se incluye en el ZIP de los personajes. Cuando se inicia el visor con el carácter correspondiente, el número de subprocesos se establece en un máximo de 4 dependiendo del número de núcleos lógicos del servidor.

Los personajes con orejas separadas en la parte superior de la cabeza se determinan automáticamente por la posición y el tamaño de las orejas durante la lectura. En el caso de los gatos, se puede usar el "oído" para tocar o mover las orejas. The ears are raised in smile or surprise, lowered in sadness or anger, and only one ear is lowered in wink. Cuando se desactiva la función "Shake", se detienen los movimientos de la cabeza y el zumbido ocasional de los oídos. Las orejas no se mueven en el pelo.

### Caminar y posicionarse

- El movimiento de todo el cuerpo se realiza utilizando piezas de las piernas izquierda y derecha, o materiales de todo el cuerpo que se dividen en las imágenes del torso. Este último estima la posición de los pies a partir de un espacio transparente en el pie con un material que contiene `fixedFromY`. Si no se puede distinguir por el vestido largo, no se muestran las operaciones de pierna.
- Si se trata de un movimiento completo del cuerpo, se puede ajustar el pie izquierdo y derecho de la pantalla por separado mientras se detiene. Cuando se mueve hacia la derecha, el pie derecho se inclina hacia adelante y el pie izquierdo se mueve hacia atrás.
- La marcha continúa hasta que se detiene. Si se presiona el botón "Adelante" (6 pasos), el jugador caminará desde la esquina de la pantalla que se ha desplazado un poco hacia adelante, y se detendrá automáticamente. Si se pulsa de nuevo, se reproduce desde el principio. La velocidad es de 0,5 a 1,8 veces.
- La marcha se puede ajustar con un deslizador entre "estándar" y "suave". También se puede cambiar el color de los botones. La primera escena de la película es "Las mentiras". Se colocan los pies en el suelo y se levantan los brazos y las piernas. El movimiento de los pies se puede cambiar a través de la "carrera" y, por lo tanto, el movimiento de la pierna también se puede cambiar.
- La "parada" detiene la caminata en la profundidad actual y regresa a la posición de las piernas establecida manualmente. El "retorno a la posición de pie" también reinicia los ajustes de las piernas y las devuelve a la posición anterior.

El ajuste de la posición de la cara inclinada se puede usar en `keyed-v1`. El valor se expresa en píxeles de una imagen estándar de 768 X920.

### ID del personaje

El servidor incluye los siguientes 13 servidores. La expresión inicial es 「いと」. Se puede cambiar de "carácter".

| Personajes (vista previa) | Nombre del directorio e ID del personaje |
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

### Enviar y recibir ZIP de caracteres

El archivo ZIP contiene `avatar.json`, imágenes de las partes de referencia y vistas previas. Los personajes cargados se guardan en el directorio `imported-…/` del directorio de materiales y pueden ser utilizados después de un reinicio.

 Puede obtener un ZIP en `GET /api/characters/<id>` y enviar el ZIP en `POST /api/characters`. `Content-Type` es `application/zip` cuando se envía. En caso de éxito, se devuelve un JSON con HTTP 201 y los nuevos `id` y `name`. En LAN, ambos especifican el código de generación en el encabezado `X-Avatar-Code`.

<a id="typescript"></a>

### Usar desde la aplicación TypeScript

Puede importar [TypeScript SDK](sdk.md) desde Node.js 22 o superior o desde una aplicación de navegador. Para ver ejemplos y cómo usar cada método, abra [Guía del SDK de TypeScript](../../sdk.html?lang=es) en un navegador. Si utiliza [SDK distribuido](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz), ejecute `npm install ./shigusa-client.tgz` en el directorio de la aplicación. Cuando se crea un SDK a partir de código fuente, se necesitan Rust y Node.js 22 o superiores, y se ejecuta lo siguiente en la raíz del repositorio.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Copie el `shigusa-client-<version>.tgz` generado en la aplicación y ejecute `npm install ./shigusa-client-*.tgz` en el lado de la aplicación. Con el servidor en ejecución, ESM puede usarlo de la siguiente manera:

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

El valor predeterminado para `backend` es `"websocket"`. Para dibujar con la mano, cambie el constructor anterior de la siguiente manera: Copie los directorios de materiales (`avatar.json` y `parts/`) a la aplicación.

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM puede usar el mismo API de vídeo y control sin iniciar el servidor Shigusa. Véase también [Especificación de materiales y procedimientos de medición](sdk.md#wasm). La transmisión y la sincronización de voz a LiveKit se implementan en el lado de la aplicación. Para pasar solo la imagen con un desplazamiento inicial de 0, use `frame.copyPayload()`. Véase también [Estructura del marco de AVF1](#avf1).

### Formato y calidad JPEG

En la sección "Formato de transmisión" de "Configuración de transmisión", puede cambiar entre JPEG y I420 RAW para cada conexión. JPEG puede ajustar la calidad de 1 a 100. Cuando se reduce el valor, generalmente se reduce la cantidad de transferencia. Se puede ver en la imagen de abajo el "capacidad de fotogramas" y el "receptor de banda". JPEG muestra Canvas 2D y I420 RAW en WebGL.

El cliente externo se conecta a `ws://localhost:8090/ws`. Para recibir I420 RAW desde el primer mensaje binario, especifique `ws://localhost:8090/ws?format=i420` en el lado del bot. La `hello.config` de la conexión incluye `format` y `jpegQuality`. Después de conectarse, puede enviar cualquiera de los siguientes mensajes de texto para cambiar entre ellos.

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

El ángulo inicial de WebSocket y WASM es `portrait`. En el comando `snapshot` también se puede omitir `--preset` para que sea vertical. El ángulo en WebSocket se especifica en `{"type":"view","preset":"face"}`. `full` (todo el cuerpo), `portrait` (retrato) y `face` (cara). Véase también [Especificación y ajuste de ángulos en el SDK](../../sdk.html?lang=es#framing).

<a id="avf1"></a>

#### Estructura del marco de AVF1

Cada mensaje binario WebSocket es un [Shigusa Encabezado AVF1 propio](../../../core/src/frame.rs) y una imagen. Todos los valores numéricos son sin signo, y los valores de múltiples bytes son pequeños indios. No es compatible con versiones anteriores de 16 bits. El servidor debe ser actualizado después de cada actualización. Los clientes externos deben cambiar de la antigua configuración `compression` a `format`.

| Posición de byte | Campo | Contenido |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0` es I420 RAW, `1` es JPEG |
| 5 | HeaderSize | Número de cabezas de ganado. Ahora es `32` . |
| 6〜7 | Flags | Área de reserva. Ahora es `0` . |
| 8〜9 | Width | Ancho (en píxeles) |
| 10〜11 | Height | Altura (en píxeles) |
| 12〜15 | DataSize | Bytes de datos de vídeo sin incluir encabezados |
| 16〜23 | FrameId | Número de trama que comienza con 1 por conexión |
| 24〜31 | TimestampUs | Valor en microsegundos del reloj incremental monofónico al iniciar el dibujo |

El receptor comprueba `HeaderSize >= 32` y `HeaderSize + DataSize == messageLength` y lee la imagen desde la posición de `HeaderSize`. El cambio de formato o resolución puede provocar que se reciban marcos ya enviados. Compruebe el encabezado cada vez. I420 es una línea sin espacios en los planos Y, U y V, de ancho x alto x 3/2 bytes. JPEG es una imagen que se puede decodificar por sí sola.

- `FrameId` es codificado antes de entrar en espera de transmisión. Si se cambia el formato, la resolución o los caracteres, la secuencia continúa. El marco roto se convierte en un marco sin número y vuelve a 1 cuando se reconecta.
- `TimestampUs` se mide desde un punto de partida común en el proceso, `CLOCK_MONOTONIC` en sistemas Unix y en otros sistemas. Diferente de la hora de Unix que representa la fecha y la hora. Para comparar la hora con un dispositivo que utiliza otro reloj, se necesita una referencia. JavaScript puede leer ambos valores de 64 bits en `DataView.getBigUint64(offset, true)`.
- El servidor mantiene un máximo de dos imágenes en espera de ser enviadas y, si está lleno, descarta la más antigua. Cuando se actualiza la información del personaje (`hello`), se eliminan las imágenes antiguas en espera de transmisión. Las notificaciones de control y las estadísticas se mantienen separadas de la imagen. El navegador deja la última imagen en espera de ser dibujada.
- En las estadísticas, `dropped` es el número de copias destruidas por el servidor durante el período de recopilación, y `encodeMs` es el tiempo promedio de creación de una fotograma incluyendo la cabecera. El intervalo de trazado del visor es la diferencia de tiempo entre los dos fotogramas recién recibidos dividida por la diferencia numérica.

<a id="benchmarks"></a>

### Carga de distribución de múltiples sesiones

Shigusa controla el movimiento del avatar y la configuración de dibujo para cada conexión WebSocket. Si se elige el mismo personaje, la imagen se dibujará de forma independiente para cada conexión.

Medido con Linux x64, Intel Core i9-14900KF y Shigusa v0.3.0 en la versión de compilación. El uso de CPU en la tabla es el tiempo de CPU de todos los procesos del servidor en todas las sesiones dividido por el tiempo transcurrido. 1.0 es el equivalente a seguir usando una CPU lógica.

| Formato de salida | Número de conexiones simultáneas | 45 grados a la izquierda y a la derecha | Apagado (máximo 21°) | Tasa de reducción de carga en apagado |
| --- | ---: | ---: | ---: | ---: |
| JPEG (calidad 85) | 1 | 0,39 puntos | 0,28 puntos porcentuales | Alrededor del 29% |
| JPEG (calidad 85) | 4 | 1,10 puntos | 0,84 puntos | Alrededor del 24% |
| I420 | 1 | 0,37 puntos | 0,26 puntos porcentuales | Alrededor del 30% |
| I420 | 4 | 1,09 puntos | 0,96 puntos | Alrededor del 12% |

En cada conexión se reproduce una demostración de 「いと」 en retrato, 648 × 864, 30 fps, dibujo 1 hilo. El ángulo es el límite superior de la orientación de la cara. Durante la demostración, el rostro cambia de dirección. En el SDK de TypeScript, se puede desactivar en `avatar.setView({ painted: false })`.

Conexión de Node.js a WebSocket en la misma máquina, esperando 3 segundos después de que todas las conexiones estuvieran completas, y mediciones durante 15 segundos en cada condición. En todas las condiciones, la velocidad de recepción de cada conexión fue de aproximadamente 30 fps y no faltaron números de fotogramas. La tasa de reducción se calcula a partir del uso de CPU antes de redondear.

No incluye el procesamiento del receptor, la generación de audio y la carga de la transmisión WebRTC. La carga real varía según la CPU, el personaje, el movimiento, la resolución y el número de hilos de dibujo.

## Configuración del servidor

<a id="lan"></a>

### Abrir en otro dispositivo

Por defecto, se escucha en todas las interfaces IPv4. Si el 8090 está siendo utilizado por otro servicio, inicie `server/` de la siguiente manera:

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

Desde un terminal en la misma LAN, abra la URL del lado LAN (por ejemplo `http://192.168.0.3:8091/`) mostrada en el registro de arranque. Si hay varias direcciones IP, el registro mostrará la dirección de la ruta predeterminada. WebSocket también usa el mismo host y puerto. Cada conexión tiene su propia imagen y configuración.

Para restringir la espera, especifique una dirección IP LAN en `--host` o una dirección IP local en `127.0.0.1`. No es necesario que sea una red de confianza, ya que no hay autenticación ni encriptación para la transmisión de vídeo. Desde fuera de la LAN, puede usar una conexión VPN o SSH existente. Si puede conectarse al servidor mediante SSH, ejecute `ssh -N -L 18091:127.0.0.1:8091 user@host` en su terminal y abra `http://127.0.0.1:18091/` durante la conexión.

### Iniciar como servicio de usuario Linux

Si ejecuta lo siguiente en `server/`, se iniciará como un servicio temporal `shigusa.service` de systemd. Ejecute con el puerto 8091 libre.

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

La parada es `systemctl --user stop shigusa.service`. El servicio temporal no está configurado para iniciarse automáticamente. Si se mueve un proyecto, deténgase antes de moverlo y repita los pasos anteriores en el destino.

### Imágenes fijas y medición

Ejecutar en `server/`. Si se omite `--character`, se utilizará el principio de la lista. Cuando se usan caracteres diferentes, `--character` puede especificar el nombre del directorio justo debajo de `assets/`.

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw` (cara) y `bodyYaw` (parte superior del cuerpo) son `-1` a la izquierda, `0` al frente y `1` a la derecha. Si el dibujo de 45 grados a la izquierda y a la derecha es válido, en el ejemplo anterior la cara está orientada 45 grados hacia la derecha y el cuerpo está orientado 22,5 grados hacia la derecha. En `tuning.yawDegrees` de `avatar.json` se puede establecer el ángulo máximo de la cara entre 0 y 45°. Para el material frontal solamente, el límite superior de la cara es el que sea menor entre esta configuración y 21°.

El último comando genera en `assets/test/` un personaje de prueba con todas las funciones, dibujado gráficamente. Reinicie el servidor después de agregarlo. Las opciones de cada subcomando se pueden ver en `--help`.

<a id="create"></a>

## Crear un personaje

A partir de aquí, se ejecutará en la ruta del proyecto. Requiere Python 3.11 o superior y uv.

### Crear desde el visor (de pago)

Detecta el `tools/shigusa-gen` del proyecto al iniciar el servidor. Puede utilizar el comando de inicio normal. Para arrancar desde su propio directorio de trabajo, especifique `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets`. La generación requiere Python 3.11 o superior, uv, `GEMINI_API_KEY` o `GOOGLE_API_KEY` del lado del servidor. El `.env` justo debajo del proyecto se carga cada vez que se crea.

1. Abre la ventana "Crear +" al lado de "Personaje" y especifica el nombre y el tipo del personaje. Los nuevos personajes se crean en 2K 9:16, y las criaturas se crean en 2K 3:4. Para usar dibujos de 45° a la izquierda y a la derecha en los personajes, marque la casilla "Generar también material para dibujos de 45° a la izquierda y a la derecha". El estado inicial es apagado.
2. Selecciona o suelta una imagen en "Desde una imagen" o introduce estilos y apariencias en "Desde solicitud". Las imágenes fijas pueden ser PNG, JPEG o WebP (10 MiB, 8192 píxeles de lado largo, hasta 24 megapíxeles) y el texto puede tener hasta 2000 caracteres. La imagen se corregirá, se eliminarán los metadatos y se convertirá a un formato PNG con un lado largo de menos de 2048 píxeles.
3. Si se abre una URL de retorno de bucle, como `http://127.0.0.1:8091/`, en el servidor, no se necesita código. Para crear y reiniciar desde una dirección LAN, introduzca el código para generar `work/generation/access-code.txt`, que será generado automáticamente por el servidor. La tecla API no se introduce en el navegador. HTTP no encripta el contenido de la comunicación, por lo que debe usarse con transferencias LAN o SSH confiables.
4. Selecciona el tipo de envío y la tarifa, y pulsa "Comenzar generación". Utiliza Gemini API para crear una matriz y extraer partes de un dibujo. Las entradas y los materiales se envían a Google, y los intentos de reiniciar se cobran. La generación de imágenes de personajes se realiza 19 veces desde una imagen y 20 veces desde un mensaje sin reintentar. Si se elige 45° a la izquierda y 45° a la derecha, cada uno de los ángulos se incrementa tres veces, hasta 22 y 23 veces respectivamente. El uso se registra en `usage.json` del directorio de trabajo.
5. La producción continúa en la actualidad. Las "partes extraídas" son miniaturas de los ojos y el cabello que han sido examinados, junto con los nombres en un nuevo orden. Por lo tanto, es posible que haya una diferencia entre el número de piezas y el número total de piezas en la imagen. El proceso no se detendrá al cerrar el diálogo. Si el navegador y la URL son los mismos, se puede ver el número de tareas completadas, los nombres de las partes en proceso y el número de intentos después de recargar. Después de terminar, presiona "Mostrar personajes". Las otras conexiones se mantendrán.
6. Si el usuario pulsa "Continuar" en caso de fallo, se recuperará el material guardado. Las piezas que faltan se vuelven a revisar localmente con candidatos anteriores y se reutilizan las imágenes aprobadas. La revisión es gratuita. Si no hay candidatos disponibles y se genera una nueva imagen, se aplicará la tarifa API.

Si selecciona 45° a la izquierda y 45° a la derecha, después de completar los elementos necesarios para la cara frontal, generará una sola imagen de la cara inclinada izquierda y derecha, incluyendo el cabello, los ojos y la boca, y una imagen del cuerpo a la izquierda y a la derecha. En la generación API, `painted=true` se agrega a la consulta en el inicio (solo `preset=human`, por defecto `false`).

Para los nuevos personajes creados, elija 45° a la izquierda y 45° a la derecha y use 「てん」 「ろく」 「こと」 「ジン」 `"portraitRig": "keyed-v1"`. Determina automáticamente los puntos correspondientes a los ojos, nariz, boca, mandíbula y cabello de la cara frontal y oblicua y los guarda en `headTurn` de `avatar.json`. Los cálculos y las comprobaciones de deformación se realizan en el servidor, sin llamadas API adicionales. Si falla en la comprobación de la orientación de la cara o de los puntos de correspondencia, se vuelve a intentar la inclinación de la cara antes de continuar con la generación del cuerpo. Después de la producción, compruebe el contorno y los párpados en el camino hacia la izquierda y la derecha.

Para la migración, utilice un ZIP que contenga `parts/turn_head.png` y `parts/turn_torso_left.png` y `parts/turn_torso_right.png` a la izquierda y derecha. También puede cargar un `layers-v1` existente. Las orejas de gato de 「こと」 「ジン」 se pueden mover individualmente en `earL` y `earR`, incluso cuando están inclinadas.

La generación es una por proceso de servidor a la vez. El material, la entrada, los registros y los resultados de las pruebas permanecen en `work/generation/generated-…/`. Los personajes terminados se registran por defecto en `server/assets/generated-…/` y pueden ser elegidos por todos los usuarios del mismo servidor. No publicar el código de generación, las imágenes originales o los textos de entrada.

[Comprobamos el movimiento y lo reparamos.](guide.md#inspect)

### Usar capas guardadas (sin costo)

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar` es un ajuste para superponer el cuello y la ropa de acuerdo con la forma del cuello de "Akari". `--sleeve-seams 308 652` separa las mangas izquierdas y derechas del cuerpo, evitando que se vean duplicadas con las capas de los brazos. Estos valores no se aplican a otros materiales, y solo se especifican si son necesarios para el material.

Este ejemplo es útil si tiene `work/akari/`. Para proteger el material de transmisión ajustado, la salida de la conversión es a `work/akari-preview/`. `work/akari/` es un dato de trabajo local. Se recomienda mantener la copia original, todas las pruebas, capas y cantidades de uso. En el caso de la transmisión, solo se utiliza el material convertido. El resultado de la comprobación es `report.json`, y la repetición y la diferencia son `preview/`. La conversión actualiza el archivo de salida con el mismo nombre.

### Nueva generación (de pago)

El valor predeterminado para los personajes es `--preset human --image-size 2K --aspect-ratio 9:16`. Recomendamos una pintura de todo el cuerpo desde la parte delantera. En la parte superior del cuerpo se encuentran los zapatos y el vestido. El personaje de 9:16 se convierte manteniendo las dimensiones de píxel de la capa generada, y la visualización inicial es un retrato. Para mostrar el cuerpo completo, utilice el "cuerpo completo" del visor o `setView({ preset: "full" })` del SDK. La resolución de la transmisión se puede configurar de forma diferente.

Para generar la parte superior de un personaje convencional, especifique `--aspect-ratio 1:1`. Al reutilizar una matriz cuadrada guardada, se selecciona automáticamente la proporción de aspecto habitual y se convierte a 960 × 1280 como de costumbre. Cuando cambie la configuración, utilice un nuevo directorio de trabajo para evitar mezclar las partes existentes.

Establezca la clave de Gemini API en la variable de entorno `GEMINI_API_KEY` o `GOOGLE_API_KEY`. Si se establece `.env` en la raíz, se cargará de la siguiente manera: Si se establece directamente en una variable de entorno, elimine `--env-file .env`. Las imágenes y las instrucciones se envían a la API de Google. Compruebe [Tabla de precios](https://ai.google.dev/gemini-api/docs/pricing) y [API de generación de imágenes](https://ai.google.dev/gemini-api/docs/image-generation) de antemano. También es posible volver a cargar la cuenta.

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

Si el personaje de 9:16 tiene un directorio de trabajo de generación en la parte delantera, el siguiente comando solo puede generar material adicional de 45° a la izquierda y a la derecha. Para combinar la nueva generación con la creación, especifique `generate` como `--steps master,parts,variants,turns,check`. `--painted` también es necesario para la conversión.

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

Si se detiene en el camino, ejecuta el mismo comando de nuevo. Se omiten las imágenes existentes y se vuelve a examinar los candidatos a `attempts/`, excepto las imágenes más antiguas que el origen de la extracción. Cuando cree una imagen diferente, especifique un directorio de trabajo diferente. `--force` omite la reverificación de candidatos y también reconstruye la salida existente del proceso seleccionado. `--only` comprime la capa de extracción, por lo que se usa `--steps` para mantener la imagen principal.

<a id="packaging"></a>

## Crear una distribución

[release.json](../../../release.json), justo debajo del repositorio, gestiona la versión del producto y los personajes incluidos en el servidor.

- Después de actualizar `version`, el siguiente `--sync` sincroniza las versiones de Rust, TypeScript SDK, herramientas de generación Python, archivos de bloqueo y ejemplos de instalación. AVF1 y las versiones de los formatos de material se gestionan por separado.
- `characters` especifica el nombre del directorio justo debajo de `server/assets/` en orden de visualización. Añada a Git las partes `avatar.json`, `preview.png` y PNG de referencia de la distribución. Los materiales locales no incluidos en la configuración se muestran al final de la lista y no se incluyen en la distribución.
- Cuando se recompile el servidor, se reflejará el nuevo orden. El tgz del SDK TypeScript contiene WASM, y los materiales se especifican por separado.

Este es un ejemplo de creación en Linux x64.

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

El nombre del archivo es `shigusa-v<version>-<platform>.tar.gz` (Windows es `.zip`). La versión se puede ver en `shigusa --version`, en la cabecera del visor y en `hello.version` del SDK.

### Distribución en GitHub Releases

[GitHub Actions](../../../.github/workflows/build.yml) compila y prueba mediante push, pull request y ejecución manual. Una versión solo se crea cuando se envía una etiqueta `vX.Y.Z` que coincide con la versión de `release.json`.

1. Actualice la versión de `release.json` y ejecute `python3 tools/release.py --sync`. Compruebe las diferencias, confirme los cambios y envíelos a `master`.
2. Ejecute el siguiente comando en la confirmación que desea distribuir. Introduzca el punto de cambio, ya que el mensaje de la etiqueta es una descripción de la versión.

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. [Lista de compilaciones](https://github.com/w-okada/shigusa/actions/workflows/build.yml) confirma el éxito del trabajo `release` y abre [Última versión](https://github.com/w-okada/shigusa/releases/latest).

Cuando todos los cinco tipos de servidores y SDK pasan las pruebas, el resultado de la misma compilación se registra con un nombre de archivo fijo. `releases/latest/download/…` en el README se refiere a la versión más reciente, por lo que no es necesario volver a escribir cada versión. Cada versión incluye un `SHA256SUMS` que registra seis archivos SHA-256.

<a id="tests"></a>

## Lo comprobaré.

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

A continuación, ejecute con el servidor local iniciado. Todas las pruebas automáticas no llaman a la API de generación.

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

Si utiliza un Chromium existente, puede establecer la ruta del ejecutable en `CHROMIUM`. La imagen de la operación se muestra en `work/browser/`. La actualización de la imagen base se ejecuta en `server/` después de comprobar visualmente los cambios deseados y luego en `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden`.
