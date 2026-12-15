# Guia de Desenvolvimento Shigusa

[English](../../development.md) · [日本語](../ja/development.md) · [简体中文](../zh-Hans/development.md) · [繁體中文](../zh-Hant/development.md) · [한국어](../ko/development.md) · [Español](../es/development.md) · Português (Brasil) · [Français](../fr/development.md) · [Deutsch](../de/development.md) · [Italiano](../it/development.md) · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · [Bahasa Indonesia](../id/development.md) · [Bahasa Melayu](../ms/development.md) · [বাংলা](../bn/development.md)

[Iniciar e baixar](README.md) · [Guia de operação](guide.md) · [SDK](#typescript) · [Geração](#create) · [Distribuição](#packaging) · [Verificação](#tests)

<a id="build"></a>

## Iniciar a partir da fonte

Executar a partir da raiz do projecto.

Verificado no Rust 1.96. A compilação requer o CMake e o compilador C para compilar a libjpeg- turbo. Em × 86 / × 86-64, a instalação do NASM antes da compilação habilita a otimização SIMD do JPEG. Não é necessário utilizar as teclas Python e API se pretender apenas mover os caracteres associados.

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

Abra o [http://localhost:8090/](http://localhost:8090/). O primeiro passo é seguir o ponteiro. Ao invés disso, o usuário pode escolher entre "manual" e "demo" para testar a operação. Para alterar a respiração manualmente, desligue "Respirar".

## Composição do projeto

O Shigusa é um sistema de distribuição que cria avatares 2D a partir de uma imagem ou texto e executa-os em um navegador. Existem duas maneiras de executar o mecanismo de renderização do Rust no servidor e distribuí-lo para o WebSocket, ou executá-lo como WebAssembly (WASM) em um navegador ou dentro do Worker do Node.js. A configuração padrão do navegador é JPEG (qualidade 85). Também é possível escolher I420 RAW não comprimido para processamento de vídeo.

| Directório | Conteúdo |
| --- | --- |
| [core/](../../../core/) | «`shigusa-core`» (em inglês). Materiais, animação, desenho, manipulação, I420 e AVF1 |
| [wasm/](../../../wasm/) | O `shigusa-wasm` é executado no Worker do SDK. O JPEG é comprimido pelo Rust . |
| [server/](../../../server/) | Executáveis Rust `shigusa`, visualizadores, materiais de personagens, testes de desenho |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 Você pode receber vídeos e controlar seus avatares através de um aplicativo . |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | «Python - `shigusa_gen`» (em inglês). Criação, inspeção e transformação de materiais |
| [tools/verification/](../../../tools/verification/) | Verificação do fluxo e do navegador |
| [docs/sdk.html](../../sdk.html?lang=pt-BR) | TypeScript SDK Guide (em inglês). Procedimentos de importação, exemplos de execução, referência API |
| `work/` | Dados e relatórios em tempo real. Criar em tempo de execução e excluir da gestão do Git |

## Exibição e material

A operação "Orientação do rosto e do corpo" muda para o modo manual. A direita e a esquerda, ou seja, o lado direito e o lado esquerdo, podem ser alternados entre si. A inclinação máxima permitida é de 45 graus, e a inclinação mínima é de 21 graus. Também pode ser usado para expressar emoções, pensamentos e sentimentos. Se várias pessoas tiverem diferentes ângulos máximos de rosto, mostrar a proporção em relação ao limite superior.

A primeira vez que o personagem aparece em um jogo é em **Retrato**. Você pode alternar entre **Corpo inteiro, retrato e rosto** e "Canto da tela". A resolução da transmissão não muda. O "Ajustes e parâmetros de ângulo" permite ajustar a ampliação e a posição, e redefinir o ajuste ao escolher o mesmo ângulo novamente.

**Use 45° drawing** é ativado inicialmente apenas para o personagem correspondente. Se não houver nenhum material, desliga-se e fica cinzento. A maioria dos personagens tem uma personalidade forte, o que faz com que todos os personagens tenham uma personalidade forte. Quando desligado, todos os personagens mudam para o desenho padrão com materiais de frente. O rosto é inclinado para a esquerda e direita em até 21 graus, e para o lado esquerdo e direito em até 17,9 graus. O corpo muda de largura e posição para representar a direção, e o controle deslizante mostra a intensidade da deformação em -100% a 100%. Se você mudar o ângulo da tela, a caixa de seleção permanecerá marcada.

Quando o cabelo é cortado, a cabeça e o pescoço são cortados, deixando apenas as orelhas e o nariz. Cabelo curto e orelhas de gato são excluídos. O coeficiente de profundidade da face está sujeito a correção e é 0,45 por padrão e 0,43 em 「いと」. O `tuning.classicYawHeight` (0-1) de `avatar.json` pode ser ajustado apenas quando desligado. Ao diminuir o valor, o movimento lateral dos olhos e do nariz é menor quando o rosto é agitado. Quando omitido, o `tuning.yawHeight` especificado tem prioridade sobre o padrão.

Quando 「いと」 estiver ativado, a imagem original da frente e da esquerda serão intercaladas em qualquer canto da imagem em corpo inteiro, retrato ou rosto. Também é usado para caminhadas e passeios. Quando o corpo inteiro é mostrado ou quando o zoom é reduzido até a cintura, os desenhos originais de todo o corpo são usados, com um ângulo de 45 graus para a esquerda e para a direita, e as bordas das saias, joelhos, e as laterais dos sapatos são desenhados de acordo com a orientação do corpo. A direção do movimento é a direção da câmera. Alterar o modo de exibição das peças desenhará as peças de frente deformadas, mantendo o limite superior do ângulo.

O desenho do 「いと」 usa um ponto de correspondência dedicado e o `"portraitRig": "ito-v2"` do `avatar.json`. Distribua o `preview.png` original e os `parts/turn_left.png`, `parts/turn_right.png`, `parts/turn_full_left.png` e `parts/turn_full_right.png` juntos. O formato antigo `ito-v1` também pode ser carregado com um desenho convencional. Também está incluído no ZIP do personagem. Quando o visualizador é iniciado com o caractere correspondente, o número de threads é definido para até 4, dependendo do número de núcleos lógicos do servidor.

A pessoa com as orelhas separadas acima da cabeça é automaticamente identificada pela posição e tamanho das orelhas durante a leitura. Além disso, os jogadores podem usar a "orelha de gato" para se mover entre os níveis. The ears are raised in smile or surprise, lowered in sadness or anger, and only one ear is lowered in wink. Ao desligar o "Shake", os movimentos da cabeça e, às vezes, o zumbido das orelhas são interrompidos. As orelhas não são desenhadas no cabelo.

### Caminhada e posicionamento

- A caminhada de corpo inteiro é usada em peças de perna esquerda e direita, ou em materiais que mostram as pernas separadas em imagens do corpo. O último estima a posição do pé a partir de um espaço transparente na base do pé, que é um material com `fixedFromY`. Se você não pode ver o vestido longo, por exemplo, não mostre as operações de perna.
- Ao se mover para a esquerda ou direita, o jogador pode alternar entre os dois lados da tela. Ao se mover para a direita, o joelho é dobrado e a perna é levantada.
- A "caminhada" continua até que o caminhão pare. Se você pressionar o botão "Avançar" (6 passos), ele irá caminhar para frente a partir de um canto da tela, e parar automaticamente. Se você pressionar novamente, o jogo começará do início. A velocidade é de 0,5 a 1,8 vezes.
- O caminho pode ser ajustado com um controle deslizante entre "padrão" e "suave". Também é possível alternar entre os dois botões. O primeiro episódio da série foi intitulado "O Início". Ao mesmo tempo, a perna deve ser esticada e os braços e pernas devem ser esticados. O movimento pode ser feito de frente para trás ou de frente para trás, dependendo do movimento.
- Parar para parar a caminhada na profundidade atual e retornar à posição de perna definida manualmente. O "retorno à posição inicial" também reinicializa as configurações das pernas e retorna-as à posição inicial.

O ajuste da posição da face inclinada pode ser usado em `keyed-v1`. O valor é dado em pixels de uma imagem padrão de 768 X920.

### ID do personagem associado

O servidor possui 13 servidores. A exibição inicial é 「いと」. É possível alternar entre os personagens.

| Personagem (Pré-Visualização) | Nome da pasta e ID do personagem |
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

### Enviar e receber caracteres ZIP

O ZIP contém o `avatar.json`, imagens das partes referenciadas e uma pré-visualização. Os personagens carregados são salvos no diretório `imported-…/` do diretório de materiais e podem ser usados após o reinício.

 Você pode obter o ZIP no `GET /api/characters/<id>` e enviar o ZIP no `POST /api/characters`. O `Content-Type` é `application/zip` quando enviado. Em caso de sucesso, retorna HTTP 201 e um JSON contendo os novos `id` e `name`. Em LAN, ambos especificam o código a ser gerado no cabeçalho `X-Avatar-Code`.

<a id="typescript"></a>

### Utilizar a aplicação TypeScript

Você pode importar o [TypeScript SDK](sdk.md) a partir do Node.js 22 ou posterior ou de um aplicativo de navegador. Para exemplos e instruções sobre como usar cada método, abra o [Guia do TypeScript SDK](../../sdk.html?lang=pt-BR) em um navegador. Se você estiver usando o [SDK distribuído](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz), execute o `npm install ./shigusa-client.tgz` no diretório do aplicativo. Para criar um SDK a partir do código-fonte, você precisará de Rust e Node.js 22 ou superiores e executar o seguinte comando na raiz do repositório.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Copie o `shigusa-client-<version>.tgz` gerado para o aplicativo e execute o `npm install ./shigusa-client-*.tgz` no lado do aplicativo. Com o servidor iniciado, você pode usar o ESM da seguinte forma:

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

O padrão para `backend` é `"websocket"`. Para desenhar na mão, altere o construtor acima da seguinte forma: Copie os diretórios de materiais (`avatar.json` e `parts/`) para a aplicação.

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

O WASM pode usar o mesmo API de vídeo e operação sem iniciar o servidor Shigusa. Veja também [Especificação de materiais e procedimentos de medição](sdk.md#wasm). A conversão, transmissão e sincronização de áudio para LiveKit são implementadas no lado do aplicativo. Para passar apenas o vídeo com um deslocamento inicial de 0, use `frame.copyPayload()`. Veja também [Estrutura de quadro AVF1](#avf1).

### Formato de distribuição e qualidade JPEG

O formato de transferência em Configurações de Distribuição permite alternar entre JPEG e I420 RAW para cada conexão. O JPEG pode ajustar a qualidade de 1 a 100. Ao diminuir o valor, a taxa de transferência geralmente diminui. O efeito pode ser visto na "capacidade de quadro" e "banda de recepção" abaixo do vídeo. JPEG mostra Canvas 2D, I420 RAW mostra WebGL.

O cliente externo liga-se ao `ws://localhost:8090/ws`. Para receber o I420 RAW da primeira mensagem binária, especifique `ws://localhost:8090/ws?format=i420` no lado do bot. O `hello.config` na conexão inclui `format` e `jpegQuality`. Após a conexão, você pode alternar entre as seguintes opções enviando uma mensagem de texto.

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

O ângulo de visão inicial para WebSocket e WASM é `portrait`. O comando `snapshot` também usa o retrato, se omitir o `--preset`. O ângulo em WebSocket é especificado em `{"type":"view","preset":"face"}`. O `full` (corpo inteiro), o `portrait` (retrato) e o `face` (face) são suportados. Veja também [Especificação e ajuste de ângulo no SDK](../../sdk.html?lang=pt-BR#framing).

<a id="avf1"></a>

#### Estrutura de quadro AVF1

Cada mensagem binária WebSocket é um [Cabeçalho AVF1 exclusivo do Shigusa](../../../core/src/frame.rs) e uma imagem. Todos os números são sem sinal, e os valores de vários bytes são pequenos índios. A versão de 16 bits não é compatível com a versão de 32 bits. O servidor deve ser atualizado após o lançamento. Os clientes externos devem mudar da configuração `compression` antiga para a `format`.

| Posição do byte | Campo | Conteúdo |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0` é I420 RAW, `1` é JPEG. |
| 5 | HeaderSize | Número de cabeçalhos. Agora é `32` . |
| 6〜7 | Flags | Área de reserva. Agora é `0` . |
| 8〜9 | Width | Largura em pixels |
| 10〜11 | Height | Altura em pixels |
| 12〜15 | DataSize | Número de bytes de dados de vídeo, excluindo cabeçalhos |
| 16〜23 | FrameId | Número de quadros por conexão, começando com 1 |
| 24〜31 | TimestampUs | Valor do relógio incremental monofónico em microssegundos no início do desenho |

O receptor verifica `HeaderSize >= 32` e `HeaderSize + DataSize == messageLength` e lê a imagem a partir da posição de `HeaderSize`. Após a alteração do formato ou resolução, um quadro já enviado pode ser recebido. Verifique sempre o cabeçalho. I420 é um plano Y, U e V sem espaços, com largura x altura x 3/2 bytes. JPEG é uma imagem que pode ser descodificada sozinha.

- `FrameId` é codificado antes de entrar em espera de transmissão. Se o formato, resolução e caracteres forem alterados, a sequência continuará. O quadro quebrado fica com um número de erro e volta a 1 quando é reconectado.
- O `TimestampUs` é medido a partir de um ponto inicial comum dentro do processo, o `CLOCK_MONOTONIC` em sistemas Unix e em outros sistemas. Não é o mesmo que a hora do Unix, que representa a data e hora. Para comparar o tempo com um dispositivo que usa um relógio diferente, é necessário um ajuste de referência. O JavaScript pode ler ambos os valores de 64 bits no `DataView.getBigUint64(offset, true)`.
- O servidor mantém um máximo de duas imagens pendentes e, se estiver cheio, descarta a mais antiga. Ao atualizar a informação do personagem (`hello`), remova as imagens antigas em espera. O controle de notificações e estatísticas são mantidos separados do vídeo. O navegador deixa a última imagem pendente para desenhar.
- `dropped` é o número de quadros destruídos pelo servidor durante o período de coleta, e `encodeMs` é o tempo médio de criação de quadros, incluindo cabeçalhos. O "intervalo de desenho" do visualizador é a diferença de tempo entre os dois quadros recebidos mais recentes dividida pela diferença numérica.

<a id="benchmarks"></a>

### Carga de distribuição de várias sessões

O Shigusa controla o movimento do avatar e as definições de desenho para cada ligação WebSocket. Além disso, se você escolher o mesmo personagem, ele será desenhado separadamente para cada conexão.

Medido com o Linux x64, Intel Core i9-14900KF e Shigusa v0.3.0. O Uso da CPU na tabela é o tempo de CPU dos processos do servidor dividido pelo tempo decorrido. 1.0 corresponde a continuar usando uma CPU lógica.

| Formato de saída | Número de conexões simultâneas | 45 graus à esquerda e à direita , desenho ativado . | Desligado (máx. 21°) | Taxa de redução de carga |
| --- | ---: | ---: | ---: | ---: |
| JPEG (qualidade 85) | 1 | 0,39 pontos | 0,28 pontos | Cerca de 29%. |
| JPEG (qualidade 85) | 4 | 1,10 pontos | 0,84 pontos | Cerca de 24%. |
| I420 | 1 | 0,37 pontos | 0,26 pontos | Cerca de 30%. |
| I420 | 4 | 1,09 pontos | 0,96 pontos | Cerca de 12%. |

Em cada conexão, uma demonstração do 「いと」 foi reproduzida em retrato, 648 × 864, 30 fps, desenho de um segmento. O ângulo é o limite superior da orientação do rosto. Durante a demonstração, o rosto muda de direção. No SDK do TypeScript, pode ser desativado no `avatar.setView({ painted: false })`.

Conectando Node.js a WebSocket na mesma máquina, esperando 3 segundos até que todas as conexões estivessem completas, e medindo por 15 segundos em cada condição. Em todas as condições, a velocidade de recebimento de cada conexão foi de cerca de 30 fps, e nenhum número de quadros estava faltando. A taxa de redução é calculada a partir da utilização da CPU antes do arredondamento.

Não inclui processamento do lado do receptor, geração de áudio e carga de distribuição WebRTC. A carga real varia de acordo com a CPU, personagem, movimento, resolução e número de threads de desenho.

## Configuração do servidor

<a id="lan"></a>

### Abrir em outro dispositivo

Por predefinição, todas as interfaces IPv4 são escutadas. Se o número 8090 estiver a ser utilizado por outro serviço, inicie o `server/` da seguinte forma:

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

A partir de um terminal na mesma LAN, abra o URL do lado da LAN (por exemplo, `http://192.168.0.3:8091/`) mostrado no registo de arranque. Se houver vários endereços IP, o registo mostra o endereço da rota predefinida. O WebSocket também usa o mesmo host e porta. Cada conexão tem um vídeo e configurações independentes.

Para restringir a espera, especifique um endereço IP LAN para o `--host` ou um endereço IP local para o `127.0.0.1`. Não é necessário que o usuário tenha acesso a uma rede de computadores confiáveis para executar o programa. A partir de fora da LAN, você pode usar uma conexão VPN ou SSH existente. Se você pode se conectar ao servidor via SSH, execute o `ssh -N -L 18091:127.0.0.1:8091 user@host` em seu terminal e abra o `http://127.0.0.1:18091/` durante a conexão.

### Iniciar como um serviço de utilizador Linux

Se você executar o seguinte comando no `server/`, ele será iniciado como um serviço temporário `shigusa.service` do systemd. Execute com a porta 8091 livre.

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

A parada é `systemctl --user stop shigusa.service`. O serviço temporário não está configurado para iniciar automaticamente. Se você mover o projeto, pare antes de movê- lo e repita os passos acima no destino.

### Imagens estáticas e medição

Executar no `server/`. Se `--character` for omitido, o início da lista será usado. Ao usar um caractere diferente, você pode especificar o nome do diretório imediatamente abaixo de `assets/` para `--character`.

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw` (face) e `bodyYaw` (parte superior do corpo) são `-1` à esquerda, `0` à frente e `1` à direita. Se o desenho de 45 graus para a esquerda e para a direita for válido, no exemplo acima, o rosto está virado para a direita em 45 graus e o corpo está virado para a direita em 22,5 graus. `tuning.yawDegrees` em `avatar.json` permite definir o ângulo máximo do rosto entre 0 e 45°. Para materiais de frente apenas, o limite superior da face é o menor entre esta definição e 21°.

O último comando gera um personagem de teste com todas as funções, desenhado graficamente no `assets/test/`. Após a adição, reinicie o servidor. As opções para cada subcomando podem ser verificadas no `--help`.

<a id="create"></a>

## Criar um personagem

A partir daqui, ele será executado na rota do projeto. Python 3.11 ou superior e uv necessários.

### Criar a partir do visualizador (pago)

Detectar o `tools/shigusa-gen` do projecto na inicialização do servidor. Você pode usar os comandos de inicialização normais. Para iniciar a partir do seu próprio directório de trabalho, especifique `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets`. A geração requer Python 3.11 ou superior, uv, `GEMINI_API_KEY` ou `GOOGLE_API_KEY` do lado do servidor. O `.env` logo abaixo do projecto é carregado sempre que é criado.

1. Ao lado de "Personagens", clique em "Criar +" e especifique o nome e o tipo do personagem. Os novos personagens são criados em 2K 9:16, enquanto as criaturas são criadas em 2K 3:4. Para usar um desenho de 45° para a esquerda e para a direita com personagens, marque a opção "Gerir também material para desenhos de 45° para a esquerda e para a direita". O estado inicial é desligado.
2. A partir de uma imagem, selecione ou solte uma imagem, ou a partir de um prompt, digite estilos e aparências. As imagens podem ser PNG, JPEG ou WebP (10 MiB, 8192 px, até 24 megapixels) e o texto pode ter até 2000 caracteres. A imagem será redimensionada, removida os metadados e convertida para um formato PNG com 2048 px de largura.
3. Se você abrir uma URL de loopback, como `http://127.0.0.1:8091/`, no servidor, o código não é necessário. Para criar e reiniciar a partir de um endereço LAN, digite o código para gerar o `work/generation/access-code.txt`, que será gerado automaticamente pelo servidor. A tecla API não é introduzida no navegador. O HTTP não criptografa o conteúdo da comunicação, portanto use-o em transferências LAN ou SSH confiáveis.
4. Adicione o nome e o endereço de e-mail e clique em "Criar". Use o Gemini API para criar um master e extrair partes de uma única imagem. A entrada e os materiais são enviados para Google, e as tentativas de repetição são cobradas. A imagem do personagem é gerada 19 vezes a partir de uma imagem e 20 vezes a partir de um prompt, sem nenhuma tentativa. A escolha de 45° para a esquerda e 45° para a direita aumenta três vezes cada, para 22 e 23, respectivamente. A utilização é registada no `usage.json` do directório de trabalho.
5. Além disso, a produção continua. As "peças extraídas" contêm miniaturas de cabelos e olhos que passaram pelo teste, juntamente com nomes em uma nova ordem. Além disso, a quantidade de imagens que podem ser exibidas depende do tamanho da imagem e do número de pixels. Fechar a caixa de diálogo não interrompe o processamento. Com o mesmo navegador e URL, você pode ver o número de processos concluídos, os nomes das partes em processamento e o número de tentativas depois de recarregar. Depois de terminar, pressione "Mostrar personagem" para alternar. A exibição de outras conexões será mantida.
6. Se você clicar em "Recomeçar a partir do início" quando falhar, o material salvo será recuperado. As peças em falta são reavaliadas localmente, e as imagens aprovadas são reutilizadas. O exame é gratuito. Se não houver candidatos disponíveis, será cobrada uma taxa API para gerar uma nova imagem.

Se você escolher 45 graus para a esquerda e 45 graus para a direita, depois que os materiais necessários para a frente estiverem prontos, o rosto inclinado esquerdo e direito, incluindo cabelos, olhos e boca, será combinado em uma única imagem e um corpo será gerado para cada lado. A geração API adiciona `painted=true` à consulta na inicialização (somente `preset=human`, o padrão é `false`).

E se escolhermos 45 graus para a esquerda e para a direita, 「てん」 「ろく」 「こと」 「ジン」 - O mesmo. `"portraitRig": "keyed-v1"` Use-o. O `headTurn` é um arquivo `avatar.json` que contém os pontos de correspondência para olhos, nariz, boca, mandíbula e cabelo. O cálculo e a verificação de deformações são feitos no servidor, sem chamadas API adicionais. Se a orientação do rosto ou o ponto de correspondência falharem, o rosto inclinado é testado novamente antes de continuar com a criação do corpo. Ao longo do caminho, é possível observar a construção de pontes e viadutos.

Use um ZIP contendo o `parts/turn_head.png` e os `parts/turn_torso_left.png` e `parts/turn_torso_right.png` à esquerda e à direita para migrar. O `layers-v1` existente também pode ser carregado. O 「こと」 e o 「ジン」 podem ser movidos individualmente em `earL` e `earR`.

A criação é uma por processo de servidor por vez. Material, entradas, logs e resultados de testes permanecem no `work/generation/generated-…/`. Os personagens acabados são registrados no `server/assets/generated-…/` por padrão e podem ser escolhidos por todos os usuários do mesmo servidor. Não é permitida a publicação de imagens, imagens originais ou cópias de arquivos.

[Vamos verificar o movimento e consertá-lo.](guide.md#inspect)

### Usar camadas guardadas (sem custos)

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar` é uma configuração para sobrepor o pescoço e a roupa de acordo com a forma do colarinho de "Akari". `--sleeve-seams 308 652` separa as mangas esquerda e direita do corpo, evitando que elas sejam duplicadas com as camadas dos braços. Estes valores não são transferidos para outros materiais e só são especificados se necessário.

Este exemplo pode ser usado se o `work/akari/` estiver disponível. Para proteger o material de distribuição ajustado, a saída da conversão é para o `work/akari-preview/`. O `work/akari/` é um dado de trabalho local. Além disso, é necessário manter o registro de todas as operações de teste e de todos os testes. Além disso, a transcrição é feita somente com o material que está sendo convertido. O resultado da verificação é `report.json`, e a repetição e diferença são `preview/`. A conversão atualiza o ficheiro de saída com o mesmo nome.

### Criar novo (pago)

O personagem padrão é `--preset human --image-size 2K --aspect-ratio 9:16`. É uma pintura que retrata o corpo inteiro. Além disso, o modelo não possui roupas ou sapatos. O personagem 9:16 é convertido mantendo as dimensões de pixel da camada gerada, e a exibição inicial é um retrato. Para exibir o corpo inteiro, use o "corpo inteiro" do visualizador ou o `setView({ preset: "full" })` do SDK. A resolução de transmissão pode ser definida separadamente.

Para gerar a parte superior de um personagem convencional, especifique `--aspect-ratio 1:1`. Ao reutilizar um modelo quadrado guardado, a proporção padrão é automaticamente seleccionada e convertida para 960 × 1280. Ao alterar a configuração, use um novo diretório de trabalho para evitar misturar as partes existentes.

Defina a chave Gemini API para a variável de ambiente `GEMINI_API_KEY` ou `GOOGLE_API_KEY`. Se estiver definido para `.env` na raiz, será carregado da seguinte forma: Desmarque `--env-file .env` se estiver definido directamente numa variável de ambiente. Imagens e instruções são enviadas para a API Google. Verifique [Tabela de preços](https://ai.google.dev/gemini-api/docs/pricing) e [API de geração de imagem](https://ai.google.dev/gemini-api/docs/image-generation) com antecedência. Além disso, o pagamento de taxas é obrigatório.

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

Se o personagem de 9:16 ainda tiver um diretório de trabalho de criação na frente, o seguinte comando pode gerar apenas materiais adicionais de 45° para a esquerda e para a direita. Para combinar a criação com a nova criação, especifique `--steps master,parts,variants,turns,check` para `generate`. O `--painted` também é necessário para a conversão.

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

Se você parar no meio do caminho, execute o mesmo comando novamente. A imagem existente é ignorada, e as partes em falta são verificadas novamente para o candidato `attempts/`, exceto imagens mais antigas do que a fonte de extração. Quando criar uma imagem diferente, especifique um directório de trabalho diferente. O `--force` também recria a saída existente do processo selecionado, ignorando a reverificação dos candidatos. O `--only` comprime a camada de extração, portanto o `--steps` é usado para manter a imagem principal.

<a id="packaging"></a>

## Criar uma distribuição

O [release.json](../../../release.json), logo abaixo do repositório, gerencia a versão do produto e os personagens que serão incluídos no servidor.

- Após a atualização do `version`, o `--sync` abaixo sincroniza as versões, arquivos de bloqueio e exemplos de instalação dos SDKs Rust, TypeScript e das ferramentas de criação Python. O AVF1 e as versões do formato de material são gerenciados separadamente.
- `characters` especifica o nome do directório imediatamente abaixo do `server/assets/`, na ordem de exibição. Adicione ao Git as partes `avatar.json`, `preview.png` e PNG de referência da distribuição. Os materiais locais não incluídos na configuração são mostrados no final da lista e não são incluídos na distribuição.
- Se você recompilar o servidor, a nova ordem será refletida. O tgz do TypeScript SDK contém o WASM, e os materiais são especificados separadamente.

Linux O exemplo abaixo é para x64.

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

O nome do arquivo é `shigusa-v<version>-<platform>.tar.gz` (Windows é `.zip`). A versão pode ser verificada no `shigusa --version`, no cabeçalho do visualizador e no `hello.version` do SDK.

### Distribuir para GitHub Releases

O [GitHub Actions](../../../.github/workflows/build.yml) compila e testa por push, pull request e execução manual. Uma versão é criada somente quando uma tag `vX.Y.Z` que corresponde à versão do `release.json` é enviada.

1. Atualize a versão do `release.json` e execute o `python3 tools/release.py --sync`. Verifique as diferenças, confirme as alterações e envie para o `master`.
2. Execute o seguinte comando no commit que você deseja distribuir. A mensagem da tag é a descrição do lançamento, por isso escreva o ponto de alteração.

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. O [Lista de compilações](https://github.com/w-okada/shigusa/actions/workflows/build.yml) confirma o sucesso da tarefa `release` e abre o [A versão mais recente](https://github.com/w-okada/shigusa/releases/latest).

Quando todos os cinco tipos de servidor e SDK são testados, o resultado da mesma compilação é registrado com um nome de arquivo fixo. O `releases/latest/download/…` do README é a versão mais recente, portanto não é necessário reescrevê-lo a cada lançamento. Cada versão inclui um `SHA256SUMS` que registra seis arquivos SHA-256.

<a id="tests"></a>

## - Vou verificar.

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

Em seguida, execute-o com o servidor local iniciado. Todos os testes automáticos não chamam a API de geração.

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

Se você estiver usando um Chromium existente, você pode definir o caminho do executável para `CHROMIUM`. A imagem da operação é enviada para o `work/browser/`. A atualização da imagem de base é executada em `server/` e `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden` após a verificação visual das alterações pretendidas.
