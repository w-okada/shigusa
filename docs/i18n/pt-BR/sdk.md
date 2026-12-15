# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · Português (Brasil) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

SDK TypeScript comum para distribuição WebSocket e renderização local por WebAssembly (WASM). Pacote ESM para o Node.js 22 ou superior e navegadores compatíveis com Module Worker. Inclui definições de tipo e WASM, sem dependências adicionais do npm durante a execução.

## Incorporar no aplicativo

O [Obtenha a versão mais recente em GitHub Releases](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) e o `shigusa-client.tgz` são executados no mesmo local que o `package.json` do aplicativo. Não é necessária expansão ou instalação do Rust.

```sh
npm install ./shigusa-client.tgz
```

### Como empacotar a partir do código-fonte

O Rust e o Node.js devem ter 22 ou mais, e executar no repositório do Shigusa.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

O `shigusa-client-0.3.0.tgz` gerado é copiado para o projeto do aplicativo e instalado no lado do aplicativo. Não é necessária a publicação no registo do npm.

```sh
npm install ./shigusa-client-0.3.0.tgz
```

Se você estiver desenvolvendo na mesma máquina, você pode executar o `npm ci && npm run build` no lado do SDK e usar o `npm install /path/to/shigusa/sdk/typescript` no lado do aplicativo. Recompile o SDK depois de alterar a origem.

<a id="wasm"></a>

## Renderizar localmente no WASM

Copie o `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` incluído para o `assets/ito/` da aplicação. O tgz do SDK não contém nenhum material de personagem.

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

- O caminho relativo para Node.js é o diretório de trabalho padrão do processo. Você também pode especificar uma URL `file:` e uma URL HTTP(S).
- O navegador resolve o URL do material com base na página a ser distribuída. Para distribuição estática, coloque o `dist/` como está e importe-o do `./dist/index.js`. Por favor, forneça também `worker.js` e `shigusa.wasm`. O WASM em outro local pode ser especificado como `wasmUrl`. Observe o âmbito público, pois o navegador obterá o PNG.
- O `assets` especifica o directório onde o `avatar.json` está localizado. O nome do directório no final é o ID. Se houver vários, especifique `assets: { ito: "./assets/ito", other: "./assets/other" }` e escolha `character` ou `setCharacter()`. Ao carregar todos os materiais na conexão, ajuste o `timeoutMs` se eles forem grandes.
- WebSocket e `url` são omitidos. Cada cliente inicia um worker dedicado e termina no `close()`. WASM, `threads: 1` e `simd: false` são fixos. `processCpuPercent` é `null`. O JPEG usa o codificador jpeg do Rust, enquanto a versão nativa usa a libjpeg-turbo.

## Vídeo e operação

Inicia o servidor se for usado no WebSocket. `backend: "websocket"` pode ser omitido.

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

### Orientação do rosto e da parte superior do corpo

No modo manual, você pode especificar `headYaw` e `bodyYaw` separadamente. O `-1` está à esquerda, o `0` à frente e o `1` à direita. Todos os valores são baseados na frente. Por exemplo, para voltar o corpo para a direita e apenas o rosto para frente, chame `avatar.setParam("headYaw", 0)`. A rotação também pode ser usada para piscar automaticamente, expressões faciais, rosto e lip sync por `mouthOpen`.

`hello.hasPaintedViews` indica se o material está disponível para 45°. Ao contrário do que acontece com o `hello.view.painted`, o `true` tem um ângulo máximo de 45 graus. Em caso de não correspondência, `painted: true` é enviado e `false` permanece, com o limite superior da face sendo de 21°. O tamanho do rosto pode ser alterado para cada personagem. O limite superior pode ser obtido em graus em `hello.params.find(p => p.id === "headYaw")?.maxDegrees`. Os servidores mais antigos ignoram este campo. No modo de demonstração, a direção é controlada automaticamente.

O `avatar.setView({ painted: false })` pode mudar todos os personagens para o desenho tradicional. O limite superior do rosto é de 21° (se a configuração do personagem for menor que esse valor). Os corpos representam a orientação em largura e posição, e `maxDegrees` de `bodyYaw` é omitido. O `onHello` pode receber o limite máximo após a troca. Voltar ao desenho padrão no `painted: true`. Ao especificar `preset`, omitir `painted` retorna ao valor inicial para cada personagem, portanto, especifique- o como `avatar.setView({ preset: "face", painted: false })` para continuar com o desenho convencional.

Quando `painted` estiver ligado e `hello.hasPaintedViews === true` estiver ligado, `full`, `portrait` e `face` poderão usar a imagem original em frente e 45° para a esquerda e para a direita. No formato antigo `layers-v1`, a base e o tronco do rosto eram separados. O WASM também deve fornecer os `parts/turn_face_left.png`, `parts/turn_face_right.png`, `parts/turn_torso_left.png` e `parts/turn_torso_right.png`.

O `keyed-v1` do novo personagem gerado, escolhendo 45° para a esquerda e para a direita, usa `parts/turn_head.png`, `parts/turn_torso_left.png` e `parts/turn_torso_right.png`, que capturam os rostos inclinados para a esquerda e para a direita. O WASM deve distribuir todos os três e manter o `headTurn` no `avatar.json`.

O 「いと」 incluído usa um desenho especial. Também é usado para caminhadas e passeios. Quando o corpo inteiro é mostrado ou quando o zoom é reduzido até a cintura, os desenhos originais de todo o corpo são usados, com um ângulo de 45 graus para a esquerda e para a direita, e as bordas das saias, joelhos, e as laterais dos sapatos são desenhados de acordo com a orientação do corpo. A direção do movimento é a direção da câmera. Alterar o modo de exibição das peças desenhará as peças de frente deformadas, mantendo o limite superior do ângulo. Se você estiver usando o WASM, adicione `preview.png`, `parts/turn_left.png` e `parts/turn_right.png`, e se você estiver usando o `ito-v2`, adicione `parts/turn_full_left.png` e `parts/turn_full_right.png`.

### Propriedade e tempo do quadro

- `frame.payload` é o `Uint8Array` excluindo o cabeçalho AVF1. Todas as informações devem ser da mesma fonte. Trate-o como somente leitura. `payload.buffer` também contém cabeçalhos.
- Use API para o deslocamento inicial de 0, ou `frame.copyPayload()` para transferência de propriedade. O número I420 tem Y, U e V em linha reta, com um comprimento de `width * height * 3 / 2`. Uma imagem que pode ser descodificada separadamente no JPEG.
- `frameId` e `timestampUs` são ambos `bigint`. O número começa com 1 para cada conexão, e pode ser perdido devido a quebra ou alteração de configuração. O tempo é um relógio incremental monofônico (µs) no início do desenho do servidor ou do trabalhador. Redefinir os critérios de diferença ao reconectar.
- A conversão do WebRTC para quadros de vídeo, gerenciamento de faixas, sincronização com áudio e processamento de interrupção são implementados no lado do aplicativo que importa o SDK. O tamanho da imagem é obtido a partir de cada quadro.
- Se você recebeu o WebSocket anterior, só pode importar o `parseAvf1(packet)`. Os argumentos são `ArrayBuffer` ou `Uint8Array` (incluindo o buffer de Node.js). Enviar excepções para cabeçalhos ou tamanhos inválidos.

## Conexões e notificações

| API | Movimento |
| --- | --- |
| `new ShigusaClient(options?)` | URL padrão `ws://127.0.0.1:8090/ws` 。 A ordem de preferência do formato é `format`, consulta de URL, e JPEG padrão do servidor. O `character` pode ser usado para definir o ID e as configurações de imagem no nível superior. |
| `await connect()` | Espera pelo olá do personagem selecionado e pela primeira imagem que corresponde ao formato e tamanho especificados, retornando `Hello`. Além disso, o vídeo deve ser gravado antes de ser exibido. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | Atualização parcial. Além disso, o formato e o tamanho do bloco devem ser adaptados às mudanças. O AVF1 não pode verificar fps, qualidade, etc., portanto a aplicação não é garantida. |
| `await setCharacter(id)` | Depois de escolher, esperar pelo olá e pela imagem. `Hello` Retornamos. Se o mesmo ID for selecionado, retorna o hello atual sem selecionar novamente. |
| `connected` / `hello` | Ao final da ligação, o usuário recebe a última mensagem recebida. O hello não representa o valor atual de todas as operações. |
| `onHello` / `onStats` / `onWalk` | A cada 10 segundos, o computador envia uma mensagem para o usuário, informando-o sobre o estado do sistema. Além disso, a atualização da lista de personagens também inclui o Hello. |
| `onFrame` | Chama-se a cada um de nós. O processo de processamento do Promise retornado por um ouvinte mantém apenas a última mensagem em espera para esse ouvinte. |
| `droppedFrames` | O número de substituições durante o processo. O primeiro passo é iniciar a ligação de todas as conexões. O número de destruição do lado do servidor ou do trabalhador é `stats.dropped`. |
| `onError` / `onDisconnect` | Além disso, é necessário analisar os erros de transcrição e transcrição incorreta, bem como os erros de codificação. A falha de uma conexão ou alteração de configuração pode resultar na rejeição da promessa, mesmo que a chamada tenha sido feita. |
| `close()` | O processo de recuperação e recuperação é interrompido. A re-conexão manual pode usar a mesma instância. |

Cada `on…(listener)` retorna uma função de cancelamento de assinatura. A assinatura continuará após a reconexão. Não interrompe o processamento de aplicações já em execução.

A mudança de personagem e a escolha de um personagem é uma tarefa complicada. O padrão para `timeoutMs` é 5.000 ms cada. Fechar as ligações não confirmadas quando o tempo de espera expirar. O intervalo de configurações de vídeo é um número par de largura e altura de 64 a 2048, fps é 1 a 120, threads é 1 a 32, maxError é 0 a 4, jpegQuality é 1 a 100 e simd é verdadeiro ou falso.

O `reconnect: true` tentará novamente após uma conexão inicial bem-sucedida, com um tempo de espera duplicado de 250 ms para até 5 segundos em caso de desconexão inesperada. O padrão é desligado. Quando a conexão falha, retorna um erro para o aplicativo. Ao se reconectar, o personagem e as configurações de imagem são redefinidos e a última ação enviada é restaurada. Não há reposição de movimentos para a frente, posição no caminho ou tempo de animação.

## Operação

Usado após a conexão. IDs inválidos ou valores fora do intervalo serão excluídos antes de serem enviados. O servidor não retorna uma resposta para cada operação bem-sucedida.

| Métodos | Exemplos e usos |
| --- | --- |
| `setMode("manual")` | «`pointer`, `manual`, `demo`» (em inglês). Quando o botão é pressionado, o rosto do usuário é mostrado. |
| `setPointer(0.3, -0.2)` | O x e o y são 1 e 0. Acima e à direita. |
| `setView({ preset: "portrait" })` | `full` (corpo inteiro), `portrait` (retrato), `face` (face). Ao se conectar e trocar de personagem, `portrait` é usado. A re- selecção irá repor os ajustes. |
| `setView({ zoom: 1.2, panY: -0.4 })` | Ajusta o ângulo da imagem seleccionada para a base. O zoom é de 0,2 a 4, panX e panY são -2 a 2. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | Atualizações automáticas. O manual também é válido. |
| `setExpression("smile")` | A partir de `hello.expressions`. |
| `setMouthShape("rest")` | A partir de `hello.mouthShapes`. A forma e a expressão da boca são determinadas posteriormente. |
| `setParam("mouthOpen", 0.5)` | `hello.params` Usar o ID e o alcance. Se a abertura for alterada, apenas a abertura será alterada. |
| `setPart("hair_back", false)` | O valor verdadeiro ou falso da ID `hello.parts`. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | Se `hello.canWalkInPlace` ou `hello.canWalk` for verdadeiro, walk, stop e reset podem ser usados. A operação manual de forward e foot requer o `hello.canWalk`. Velocidade: 0,5 a 1,8 m/s. |
| `reset()` | O primeiro passo é a preparação e o preparo manual. Apresentação, execução, configuração e manutenção do sistema operacional. |

## Desenvolvimento e testes

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

O teste de servidor real seleciona os personagens existentes na conexão dentro de sua própria sessão. Não é usada a geração API.

O `test:parity` compara o byte do I420 com uma pose manual, com tamanhos de saída diferentes e três ângulos de visão. O `bench` mede o WASM e o `SHIGUSA_URL` mede a versão nativa. Registe o 「いと」 fornecido com a ID original no servidor. Para verificar o navegador, execute `uv run ../../tools/verification/wasm.py` após `uv run --with playwright playwright install chromium`.

<a id="measurements"></a>

### Exemplos de medição

Linux x64, Core i9-14900KF, Node.js 24.22.1, 「いと」 incluído, corpo inteiro, demonstração, 648 × 864, 30 fps, desenho de um thread, JPEG qualidade 85. Média de cerca de 3 segundos, excluindo o intervalo imediatamente após a inicialização. O tempo de processamento é a soma dos tempos de transformação, desenho e codificação, não incluindo o tempo de transferência ou processamento do lado do aplicativo.

| Ambiente de execução | I420 | JPEG |
| --- | ---: | ---: |
| Nativo (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

Com o Chromium 158 na mesma máquina, em cerca de um segundo após o aquecimento, o I420 do WASM foi de 9,14 ms (30,2 fps) e o JPEG foi de 12,55 ms (30,0 fps). Os números variam de acordo com a CPU, o navegador, o material e o número de execuções simultâneas.
