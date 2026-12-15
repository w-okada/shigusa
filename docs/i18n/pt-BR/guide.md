# Guia do usuário Shigusa

[English](../../guide.md) · [日本語](../ja/guide.md) · [简体中文](../zh-Hans/guide.md) · [繁體中文](../zh-Hant/guide.md) · [한국어](../ko/guide.md) · [Español](../es/guide.md) · Português (Brasil) · [Français](../fr/guide.md) · [Deutsch](../de/guide.md) · [Italiano](../it/guide.md) · [Русский](../ru/guide.md) · [العربية](../ar/guide.md) · [हिन्दी](../hi/guide.md) · [Bahasa Indonesia](../id/guide.md) · [Bahasa Melayu](../ms/guide.md) · [বাংলা](../bn/guide.md)

[Baixar e iniciar](README.md) · [Criar um personagem](#setup) · [Reparação](#inspect) · [Resolução de problemas](#troubleshooting)

## Escolha um personagem

O visualizador começa com 「いと」 . Escolha outro personagem no painel de controle. Selecione um nome abaixo para ver uma visualização de corpo inteiro. Use o menu de idioma no topo para alterar a interface sem interromper o fluxo.

| Máximo de volta | Caracteres |
| --- | --- |
| Máximo de 45° | [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png), [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png), [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png), [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png), [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png), [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png), [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png), [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) |
| Máximo de 21° | [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png), [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png), [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png), [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png), [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) |

## Mova o rosto e o corpo

- **Siga o ponteiro** vira a cabeça para o ponteiro do mouse.
- O **Demonstração** reproduz as expressões e movimentos de uma conversa.
- **Manual** permite que você gire o rosto e corpo de forma independente. Use Esquerda, Frente ou Direita para virar ambos juntos. Ajustando a direção de interruptores para o modo manual.
- Com 「こと」 e 「ジン」, use os controles deslizantes para mover cada orelha de gato. Mudar a expressão também move os ouvidos.

Personagens com os ativos necessários começam com 45° turnos ativados. Desative esta opção para reduzir o uso de CPU e limitar as rotações da cabeça para 21° em cada lado.

### Enquadramento

Escolha Corpo inteiro, Retrato ou Rosto. O padrão é Retrato. Use os ajustes finos para alterar o zoom e a posição.

### Controles do rato

Os controles do mouse afetam apenas o bloco abaixo do ponteiro.

| Entrada | Ação |
| --- | --- |
| Roda do rato | Zoom ao redor do ponteiro. |
| Arrastar para a direita | Mova a imagem. |
| Clique esquerdo do rato | Mostrar uma expressão aleatória por cerca de três segundos e, em seguida, restaurar a expressão selecionada. O padrão é Neutro. |

Selecione uma predefinição de enquadramento novamente para redefinir o zoom e a posição de todos os caracteres.

### Caminhando

Escolha Corpo inteiro para ver os pés.

- **Caminhe no lugar** continua até que você pressione Stop.
- **Caminhe para a frente (6 passos)** move o personagem em direção a você. Pressione novamente para repetir do início.
- **Pare!** mantém o personagem no lugar. Escolha Redefinir posição para retornar ao ponto inicial.

Ajuste a marcha do padrão ao flexível e a velocidade de 0.5 a 1.8 vezes normais. Personagens da parte superior do corpo mostram balanços de braço e movimento vertical.

### Mostrar múltiplos caracteres

Escolha Adicionar exibição. O visualizador organiza os blocos para caber na tela. Escolha um personagem no topo de cada peça. O botão fechar remove esse bloco e fecha sua conexão. Pelo menos uma peça permanece aberta.

- Uma borda verde marca o bloco selecionado. Seleção de personagens, downloads e estatísticas de streaming se aplicam a esse bloco.
- As configurações de enquadramento, expressões, caminhada e fluxo se aplicam a todos os blocos. Os controles de orelha e perna afetam apenas caracteres compatíveis.
- Cada bloco tem sua própria conexão WebSocket. Reduza a resolução ou a taxa de quadros se o desempenho cair.

<a id="transfer"></a>

### Baixar e carregar personagens

1. Selecione um personagem e escolha Download para salvá-lo como um arquivo ZIP.
2. No servidor de destino, escolha Carregar e selecione o arquivo ZIP sem extraí-lo. Nomes duplicados recebem um número.
3. O visualizador muda para o novo personagem. Todos neste servidor podem selecioná-lo.

As transferências são gratuitas. O arquivo ZIP exclui a entrada original e o histórico de geração. O limite de tamanho é 64 MiB antes e depois da extração.

<a id="setup"></a>

## Configurar a geração de personagens

Você precisa de Python 3.11 ou posterior, uv e uma chave Gemini API. Siga estas etapas para o servidor baixado.

1. Extraia o [Arquivo de fonte](https://github.com/w-okada/shigusa/archive/refs/heads/master.zip). Copie a pasta `tools` ao lado de `shigusa` ou `shigusa.exe` . Verifique se o `tools/shigusa-gen/` existe.
2. Crie um arquivo chamado `.env` ao lado do executável. Adicione `GEMINI_API_KEY=YOUR_KEY` com sua chave. Ignore esta etapa se você já definir a variável de ambiente `GEMINI_API_KEY` ou `GOOGLE_API_KEY`. Mantenha a chave privada e nunca a insira no visualizador.
3. [Reinicie o servidor](README.md#start) e selecione Criar.

Se você [executar a partir da fonte](development.md#build) , ignore a etapa de cópia. Coloque `.env` na raiz do projeto.

### Criar a partir de uma ilustração ou texto

**Google recebe suas imagens e texto. O Gemini API cobra por novas imagens e tentativas.** Verifique o [Preços do Gemini API](https://ai.google.dev/gemini-api/docs/pricing) .

1. Selecione Criar e insira um nome e tipo de personagem. Para personagens humanos, você também pode habilitar turnos 45°.
2. Carregue uma vista frontal mostrando todo o personagem ou descreva a aparência e roupas em um prompt de texto.
3. Revise a entrada e o custo e, em seguida, inicie a geração. A pré-visualização mostra partes como cabelo e olhos à medida que passam pela inspeção.
4. Selecione View character. Para verificar o movimento, abra Inspecionar e reparar.

Chamadas estimadas de geração de imagem por personagem humano, excluindo retentações.

| Entrada | Vista frontal somente | Incluindo 45° voltas |
| --- | --- | --- |
| Ilustração | 19 | 22 |
| Texto | 20 | 23 |

O servidor continua a funcionar depois de fechar a janela. Abra o mesmo URL no mesmo navegador para verificar o progresso. Se a geração falhar, escolha Retomar para reutilizar os ativos salvos. Verificar candidatos salvos é gratuito.

<a id="inspect"></a>

## Inspecionar e reparar movimento

Abra Inspecionar e reparar no painel de caracteres ou após a geração. Essa visualização usa uma sessão separada para o personagem selecionado. Mover a pré-visualização deixa a transmissão ao vivo inalterada. O acesso remoto requer um código de geração.

1. Escolha uma expressão, um piscar de olhos, uma boca aberta, uma visão de corpo inteiro ou caminhar, se suportado. Reproduza a animação ou pause usando o controle deslizante ou os botões de ângulo. Personagens com giros 45° têm vistas 13 incluindo a frente e seis ângulos em cada lado.
2. Selecione um aviso para ver o movimento e ângulo relevantes. Verifique o contorno, pescoço, sobrancelhas, pálpebras, boca, roupas e caminhada. Inspecione também o cabelo e as expressões em ângulos intermediários.
3. Escolha um método de reparo e visualize o resultado. Compare as duas versões no mesmo ângulo. Para voltar mais tarde, abra o mesmo personagem no mesmo navegador no mesmo URL .
4. Salve como um novo personagem para manter ambas as versões sem reiniciar o servidor. Descarte a visualização para tentar novamente.

| Método de reparação | Efeito |
| --- | --- |
| Ajustar a posição | Mova o pescoço, olhos fechados, boca aberta ou sobrancelhas verticalmente em relação à largura do rosto. |
| Alinhar faces angulares | Ajuste os deslocamentos horizontais separadamente e defina uma altura compartilhada. |
| Corrigir roupas sobrepostas | Alinhe colarinhos e botões com a vista frontal e mantenha o sombreamento da vista angular. |
| Reconstruir a partir de ativos salvos | Reconstruir a partir da imagem original e peças. Recalcular marcos para faces angulares. |
| Regenerar uma peça (pago) | Após o consentimento, o servidor envia as imagens de origem e referência para Google para uma chamada Gemini API. Podem ser aplicadas taxas mesmo se a inspeção falhar. Não há tentativa automática. |

Inspeção automática e reparos gratuitos executados localmente. Correção de roupas, reconstrução e regeneração requerem as ferramentas de geração. A reconstrução e a regeneração também exigem os ativos originais e o histórico de geração e redefinir ajustes manuais. As importações ZIP não possuem esse histórico. O visualizador mostra apenas as ações disponíveis. Os registros de uso para reparos pagos descartados permanecem no `work/generation/repair-usage/` .

<a id="troubleshooting"></a>

## Resolução de problemas

Para criar, reparar ou transferir caracteres de outro dispositivo, use o código de geração no `work/generation/access-code.txt` no servidor. O código autoriza operações pagas. Compartilhe apenas com pessoas confiáveis.

| Problema | O que verificar |
| --- | --- |
| Não é possível abrir o visualizador | Mantenha o terminal aberto e verifique o URL exibido. Se a porta 8090 estiver ocupada, adicione `--port 8091` ao comando e abra [o espectador](http://127.0.0.1:8091/) . |
| Não é possível encontrar `assets` | Extraia o arquivo interno também. Mantenha o executável ao lado de `assets` . |
| Criar está indisponível | Verifique [as instruções de configuração](#setup) e reinicie o servidor. |
| É necessário um código de geração | Abra o `http://127.0.0.1:8090/` no próprio servidor ou peça ao administrador o código ao se conectar remotamente. |
| Animação lenta | Reduza a resolução ou o número de blocos. |

[Conecte-se a partir de outro dispositivo](development.md#lan) · [Voltar para README](README.md)
