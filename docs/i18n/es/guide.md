# Guía del usuario de Shigusa

[English](../../guide.md) · [日本語](../ja/guide.md) · [简体中文](../zh-Hans/guide.md) · [繁體中文](../zh-Hant/guide.md) · [한국어](../ko/guide.md) · Español · [Português (Brasil)](../pt-BR/guide.md) · [Français](../fr/guide.md) · [Deutsch](../de/guide.md) · [Italiano](../it/guide.md) · [Русский](../ru/guide.md) · [العربية](../ar/guide.md) · [हिन्दी](../hi/guide.md) · [Bahasa Indonesia](../id/guide.md) · [Bahasa Melayu](../ms/guide.md) · [বাংলা](../bn/guide.md)

[Descargar y empezar](README.md) · [Crear un personaje](#setup) · [Reparación](#inspect) · [Solución de problemas](#troubleshooting)

## Elige un personaje

El visor comienza con 「いと」. Elija otro personaje en el panel de control. Seleccione un nombre a continuación para ver una vista previa de cuerpo completo. Utilice el menú de idiomas en la parte superior para cambiar la interfaz sin interrumpir la transmisión.

| Gire el máximo | Personajes |
| --- | --- |
| Máximo 45° | [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png), [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png), [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png), [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png), [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png), [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png), [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png), [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) |
| Máximo 21° | [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png), [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png), [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png), [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png), [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) |

## Mover la cara y el cuerpo

- **Seguir el puntero** gira la cabeza hacia el puntero del ratón.
- **Demostración** reproduce las expresiones y movimientos de una conversación.
- **Manual** le permite girar la cara y el cuerpo de forma independiente. Utilice Izquierda, Frente o Derecha para girar ambos juntos. Al ajustar la dirección, el interruptor cambia al modo manual.
- Con 「こと」 y 「ジン」, use los controles deslizantes para mover cada oreja de gato. Cambiar la expresión también mueve los oídos.

Los personajes con los activos requeridos comienzan con los turnos 45° habilitados. Desactive esta opción para reducir el uso de CPU y limitar los giros de cabeza a 21° en cada lado.

### Framing

Elige Cuerpo completo, Retrato o Cara. El valor predeterminado es Vertical. Utilice los ajustes finos para cambiar el zoom y la posición.

### Controles del ratón

Los controles del ratón solo afectan al mosaico bajo el puntero.

| Input | Acción |
| --- | --- |
| Rueda del ratón | Zoom alrededor del puntero. |
| Arrastrar a la derecha | Mueva la imagen. |
| Clic izquierdo | Muestra una expresión aleatoria durante aproximadamente tres segundos y luego restaura la expresión seleccionada. El valor predeterminado es Neutral. |

Seleccione de nuevo un ajuste preestablecido de encuadre para restablecer el zoom y la posición de todos los caracteres.

### Caminando

Elija Cuerpo completo para ver los pies.

- **Caminar en el lugar** continúa hasta que presione Stop.
- **Caminar hacia adelante (6 pasos)** mueve al personaje hacia ti. Pulse de nuevo para repetir desde el principio.
- **Stop** mantiene el carácter en su lugar. Seleccione Restablecer posición para volver al punto de inicio.

Ajuste la marcha de estándar a flexible y la velocidad de 0.5 a 1.8 veces normal. Los personajes de la parte superior del cuerpo muestran movimientos de brazos y movimiento vertical.

### Mostrar múltiples caracteres

Elija Agregar vista. El espectador organiza los mosaicos para que se ajusten a la pantalla. Elige un personaje en la parte superior de cada azulejo. El botón de cerrar elimina ese mosaico y cierra su conexión. Al menos una ficha permanece abierta.

- Un borde verde marca el mosaico seleccionado. La selección de personajes, las descargas y las estadísticas de transmisión se aplican a ese mosaico.
- Los ajustes de encuadre, expresiones, caminata y flujo se aplican a todos los mosaicos. Los controles de oreja y pierna solo afectan a los personajes compatibles.
- Cada azulejo tiene su propia conexión WebSocket. Reduzca la resolución o la velocidad de fotogramas si el rendimiento disminuye.

<a id="transfer"></a>

### Descargar y subir personajes

1. Seleccione un personaje y elija Descargar para guardarlo como archivo ZIP.
2. En el servidor de destino, elija Cargar y seleccione el archivo ZIP sin extraerlo. Los nombres duplicados reciben un número.
3. El espectador cambia al nuevo personaje. Cualquier persona en este servidor puede seleccionarlo.

Los traslados son gratuitos. El archivo ZIP excluye la entrada original y el historial de generación. El límite de tamaño es 64 MiB tanto antes como después de la extracción.

<a id="setup"></a>

## Configurar la generación de personajes

Necesita Python 3.11 o posterior, uv y una clave Gemini API. Siga estos pasos para el servidor descargado.

1. Extraiga el [Archivo de fuente](https://github.com/w-okada/shigusa/archive/refs/heads/master.zip). Copie la carpeta `tools` junto a `shigusa` o `shigusa.exe`. Compruebe que `tools/shigusa-gen/` existe.
2. Crea un archivo llamado `.env` junto al ejecutable. Añade `GEMINI_API_KEY=YOUR_KEY` con tu clave. Omita este paso si ya ha establecido la variable de entorno `GEMINI_API_KEY` o `GOOGLE_API_KEY`. Mantenga la clave privada y nunca la ingrese en el visor.
3. [Reiniciar el servidor](README.md#start) y seleccione Crear.

Si [Ejecutar desde el código fuente](development.md#build) , omita el paso de copia. Coloque `.env` en la raíz del proyecto.

### Crear a partir de una ilustración o texto

**Google recibe sus imágenes y texto. El Gemini API cobra por nuevas imágenes y reintentos.** Consulte [Precios de Gemini API](https://ai.google.dev/gemini-api/docs/pricing) .

1. Seleccione Crear e introduzca un nombre y un tipo de personaje. Para los personajes humanos, también puedes habilitar los turnos 45°.
2. Sube una vista frontal que muestre a todo el personaje o describe la apariencia y la ropa en un mensaje de texto.
3. Revise la entrada y el costo, luego inicie la generación. La vista previa muestra partes como el cabello y los ojos a medida que pasan la inspección.
4. Selecciona Ver personaje. Para comprobar el movimiento, abre Inspeccionar y reparar.

Llamada estimada de generación de imagen por personaje humano, excluyendo reintentos.

| Input | Vista frontal solamente | Incluyendo 45° vueltas |
| --- | --- | --- |
| Ilustración | 19 | 22 |
| Texto | 20 | 23 |

El servidor sigue funcionando después de cerrar la ventana. Abra el mismo URL en el mismo navegador para comprobar el progreso. Si la generación falla, elija Reanudar para reutilizar los activos guardados. Comprobar los candidatos guardados es gratis.

<a id="inspect"></a>

## Inspeccionar y reparar el movimiento

Abra Inspeccionar y reparar desde el panel de caracteres o después de la generación. Esta vista previa utiliza una sesión separada para el personaje seleccionado. Al mover la vista previa, la transmisión en vivo no cambia. El acceso remoto requiere un código de generación.

1. Elija una expresión, un parpadeo, una boca abierta, una vista de cuerpo completo o caminar si es compatible. Reproduce la animación o haz una pausa con el control deslizante o los botones de ángulo. Los personajes con giros 45° tienen vistas 13 incluyendo el frente y seis ángulos en cada lado.
2. Seleccione una advertencia para ver el movimiento y el ángulo relevantes. Revise el contorno, cuello, cejas, párpados, boca, ropa y caminar. También inspeccione el cabello y las expresiones en ángulos intermedios.
3. Elija un método de reparación y obtenga una vista previa del resultado. Compara ambas versiones en el mismo ángulo. Para volver más tarde, abra el mismo carácter en el mismo navegador en el mismo URL .
4. Guardar como un nuevo personaje para mantener ambas versiones sin reiniciar el servidor. Descarte la vista previa para volver a intentarlo.

| Método de reparación | Efecto |
| --- | --- |
| Ajustar la posición | Mueva el cuello, los ojos cerrados, la boca abierta o las cejas verticalmente en relación con el ancho de la cara. |
| Alinear caras en ángulo | Ajusta los desplazamientos horizontales por separado y establece una altura compartida. |
| Arreglar ropa superpuesta | Alinee los cuellos y los botones con la vista frontal y conserve el sombreado de la vista en ángulo. |
| Reconstruir desde activos guardados | Reconstruir a partir de la imagen original y las piezas. Recalcular puntos de referencia para caras en ángulo. |
| Regenerar una pieza (de pago) | Después del consentimiento, el servidor envía las imágenes de origen y referencia a Google para una llamada Gemini API. Pueden aplicarse cargos incluso si la inspección falla. No hay reintento automático. |

La inspección automática y las reparaciones gratuitas se realizan localmente. La corrección de la ropa, la reconstrucción y la regeneración requieren las herramientas de generación. La reconstrucción y regeneración también requieren los activos originales y el historial de generación, así como ajustes manuales de restablecimiento. Las importaciones ZIP carecen de este historial. El visor muestra solo las acciones disponibles. Los registros de uso para reparaciones pagadas descartadas permanecen en `work/generation/repair-usage/` .

<a id="troubleshooting"></a>

## Solución de problemas

Para crear, reparar o transferir caracteres desde otro dispositivo, utilice el código de generación en `work/generation/access-code.txt` en el servidor. El código autoriza operaciones de pago. Compártelo solo con personas de confianza.

| Problema | Qué comprobar |
| --- | --- |
| No se puede abrir el visor | Mantenga la terminal abierta y compruebe el URL que se muestra. Si el puerto 8090 está ocupado, agregue `--port 8091` al comando y abra [Para el espectador](http://127.0.0.1:8091/) . |
| No se puede encontrar `assets` | Extraiga también el archivo interno. Mantenga el ejecutable junto a `assets`. |
| Crear no está disponible | Compruebe [Las instrucciones de configuración](#setup) y reinicie el servidor. |
| Se requiere un código de generación | Abra `http://127.0.0.1:8090/` en el propio servidor o pida al administrador el código cuando se conecte remotamente. |
| Animación lenta | Reduzca la resolución o el número de mosaicos. |

[Conectarse desde otro dispositivo](development.md#lan) · [Volver a README](README.md)
