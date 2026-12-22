# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · [Español](../es/README.md) · Português (Brasil) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**Dê ao seu agente AI um rosto.**

Shigusa é um servidor de vídeo leve que anima um avatar 2D a partir de uma única ilustração. Seu assistente de voz pode mover os lábios enquanto fala e mudar a expressão enquanto ouve.

**Um servidor pode transmitir várias sessões usando apenas o CPU.** Cada conexão WebSocket controla seu próprio avatar. Diferentes usuários podem falar com o mesmo personagem ou com personagens diferentes ao mesmo tempo.

Seu aplicativo recebe vídeo renderizado sobre WebSocket . Use **JPEG** para exibição no navegador ou **I420** para entrada de vídeo WebRTC.

[Baixar](#download) · [Iniciar o servidor](#start) · [Guia do usuário](guide.md) · [Criar um personagem](#create) · [TypeScript SDK](#developers)

![O visualizador Shigusa mostrando quatro caracteres e os controles para expressões e movimentos da cabeça](../../viewer.png)

## O que você pode construir?

| Caso de uso | Como funciona? |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI recepcionista ou professor de línguas | Combine a boca do avatar com a fala e envie áudio e vídeo para o chamador pelo WebRTC. |
| Guia do site | Exibir quadros JPEG recebidos no navegador. Shigusa lida com os ativos e renderização no servidor. |
| Uma conversa entre agentes AI | Abra um WebSocket por personagem. Anime a boca do orador e vire o ouvinte para ele. |

## Como o streaming funciona

Crie o personagem uma vez a partir de uma ilustração ou um prompt de texto. Durante o streaming, o renderizador Rust é executado no CPU sem uma chamada GPU ou gerativa AI.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** comprime quadros para reduzir a largura de banda. Este é o padrão no visualizador do navegador.
- **I420** envia vídeo não comprimido. Passe os quadros diretamente para uma fonte de vídeo WebRTC compatível sem decodificação JPEG ou conversão de cor. Para melhores resultados, execute o bot e o Shigusa na mesma máquina para manter o tráfego de alta largura de banda local.

O bot sincroniza o vídeo com áudio e transmite ambos para o chamador através de um cliente WebRTC, como o LiveKit SDK.

### Uso do CPU com quatro sessões simultâneas

Em um Core i9-14900KF , todas as quatro conexões sustentavam o **sobre 30 fps em 648 × 864** com a demonstração para o 「いと」 . A tabela mostra o uso médio do servidor CPU em todas as quatro conexões.

| Formato | 45° vira habilitado | Desabilitado (21° limite) | Redução de CPU |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | CPUs lógicas 1.10 | CPUs lógicas 0.84 | 24% |
| I420 | CPUs lógicas 1.09 | CPUs lógicas 0.96 | 12% |

Ative as voltas 45° para movimentos mais amplos. Para conversas principalmente voltadas para a frente, desative-as para reduzir o uso do CPU. [Condições de teste e resultados de sessão única](development.md#benchmarks)

<a id="download"></a>

## Baixar

Comece com qualquer um dos personagens do pacote 13. Nenhuma ferramenta de desenvolvimento ou chave API são necessárias.

Baixe a compilação mais recente para seu computador. Para um repositório privado, faça login em uma conta GitHub com acesso.

| Computador | Baixar |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac (série de M) | [Apple Silicon para Mac][macos-arm64] |
| Mac （ Intel ） | [Versão Intel para Mac][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux (bit do ARM 64) | [Linux ARM64][linux-arm64] |

Você pode verificar seu tipo Mac selecionando "Sobre este Mac" no menu Apple no canto superior esquerdo da tela.

O [Lançamentos do GitHub](https://github.com/w-okada/shigusa/releases) também fornece versões anteriores e o arquivo `SHA256SUMS` para verificar downloads.

<a id="start"></a>

## Iniciar o servidor

Para usar o [Docker](../../docker.md), execute `docker compose up --build` na raiz do repositório e abra o endereço da etapa 3.

1. Extraia o arquivo ( `.zip` em Windows , `.tar.gz` em Mac e Linux ). Encontre a pasta que contém `assets` e `shigusa` (`shigusa.exe` em Windows).
2. Abra um terminal nesse local e execute um dos seguintes comandos.
3. Mantenha o terminal aberto. Visite o [http://127.0.0.1:8090/](http://127.0.0.1:8090/) no seu navegador. Você deve ver 「いと」 .

**Windows ( PowerShell )**

Digite `powershell` na barra de endereços do File Explorer e pressione Enter.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac e Linux**

No Terminal, digite `cd` seguido de um espaço. Arraste a pasta extraída para o terminal e pressione Enter.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

Para sair, pressione **Ctrl + C** no terminal. Da próxima vez, comece com o passo 2 .

## Experimente os controles

Escolha **Demonstração** para ver o personagem em conversa. Selecione **Siga o ponteiro** para voltar ao controle do mouse. Use o menu de idioma no topo para alterar a interface.

| Objetivo | Ação |
| -------------------------- | --------------------------------------------------------------------------------- |
| Alterar a expressão | Escolha uma expressão ou clique no caractere para uma expressão aleatória com duração de cerca de três segundos. |
| Zoom em cima | Selecione Face em Framing ou use a roda do mouse. |
| Mover a imagem | Arraste com o botão direito do mouse. Escolha Retrato para redefinir a visualização. |
| Caminhe. | Selecione Corpo inteiro, depois Caminhe no lugar ou Caminhe para a frente (6 passos). |
| Mostrar vários caracteres | Selecione Adicionar exibição e escolha um nome na parte superior de cada bloco. |

[Pré-visualizações e controles de personagens](guide.md) · [Salvar e carregar caracteres](guide.md#transfer) · [Resolução de problemas](guide.md#troubleshooting)

<a id="create"></a>

## Criar um personagem

[Configurar as ferramentas de geração](guide.md#setup) , selecione Criar e forneça uma imagem ou texto. **A geração envia imagens e texto para Google e incorre em cobranças de Gemini API.**

Use [Inspecionar e reparar](guide.md#inspect) para verificar piscar e virar. Salve uma cópia reparada mantendo o original.

<a id="developers"></a>

## Para os desenvolvedores

Controle um avatar do Node.js ou do navegador usando o TypeScript SDK. Este exemplo se conecta a um servidor Shigusa em execução e recebe quadros I420 de um avatar sorridente.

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

Você também pode renderizar localmente com WebAssembly ( WASM ) usando o mesmo SDK sem executar um servidor.

- [Compilar a partir do código-fonte](development.md#build) · [Empacotar uma versão](development.md#packaging)
- [Baixar o programa TypeScript SDK][typescript] ( `shigusa-client.tgz` ) · [Guia do SDK](sdk.md)
- [WebSocket e WASM](development.md#typescript) · [Formato de quadro de vídeo](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
