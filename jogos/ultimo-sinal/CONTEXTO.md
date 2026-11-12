# Ponto de retomada — Último Sinal

Atualizado em **2026-11-11**. Versão **0.1.0**, primeiro protótipo jogável.

**PAUSADO por pedido do usuário.** O usuário avaliou o protótipo como bom e pediu congelamento, documentação local e preservação do código/documentação em uma subpasta no GitHub. A lógica, os gráficos e a ROM permanecem os da entrega 0.1.0. Retomar somente mediante novo pedido.

## Decisão do usuário

Criar um jogo próprio de tiro vertical para MSX, inspirado em Zaxxon, Zanac e Xevious, com ficção científica. Nome de trabalho: Último Sinal. Pasta independente ao lado do MSX Lab, com Git local próprio. Em 11/11/2026, o usuário autorizou publicar código e documentação em `pastrello/msx-lab`, subpasta `jogos/ultimo-sinal`, como cópia de preservação. Não há sincronização automática entre os dois históricos Git.

Origem local: `C:\Users\pastrello\Documents\ChatGPT\Ultimo Sinal`. Commit do protótipo: `741bca2aa55254648c3410a34bc4be233bbf9c2c`. Procedimento completo de recuperação, dependências e pendências: [docs/RETOMADA.md](docs/RETOMADA.md).

## Entrega

- ROM original simples de 16 KiB, alvo MSX1; BIOS MSX2 também testada.
- Título, nave, setas/joystick, tiro A/Z/Espaço, bomba B/X.
- Costa com rolagem em tiles, um inimigo aéreo por vez, alvos no chão.
- Colisões, três vidas, invulnerabilidade após dano, pontos BCD, efeitos PSG.
- Derrota/reinício e vitória após 1.800 atualizações.
- Fontes Assembly Z80 + SjASMPlus 1.24.0. C/z88dk foi considerado; Assembly simplificou a primeira ROM com a ferramenta disponível.
- Gráficos e fonte originais provisórios, nenhum asset comercial importado.
- build.ps1/build.sh, launcher Windows, documentação e verificador Rust separado.

## Validação executada

Windows, MSX Lab 0.8.2, BIOS MSX1 e par BIOS/SUB-ROM MSX2 fornecidos pelo usuário. Boot real pela BIOS, título, movimento de joystick e teclado, limite esquerdo, rolagem, PSG, botões de tiro/bomba, colisão aérea e terrestre, quatro derrotas/reinícios e missão completa até vitória.

Os testes de colisão e derrota posicionam objetos pela RAM; os demais usam entradas normais. Capturas do título, partida e final são geradas pelo verificador. Build SjASMPlus sem erros/avisos, formatação e Clippy do verificador passaram. Não houve alterações no código do emulador. Linux, hardware real e openMSX permanecem sem validação.

ROM SHA-256:
A9487ECE6A62E84408D911E001413E4A64ED30D09FCDA562E7BDCF6DD0F7C1AF

## Próximo passo recomendado

Esta é uma proposta para quando o usuário solicitar a retomada; não é trabalho em andamento.

Transformar o trecho experimental em uma fase: ondas roteirizadas, disparos inimigos e chefe hangar. Depois melhorar arte, mira de bomba, explosões e música. Manter limite de sprites e compatibilidade MSX1; não apoiar o jogo nas opções de hardware expandido do emulador.

Antes de programar, ler docs/CONCEITO.md e docs/ARQUITETURA.md. Comandos de reprodução em docs/TESTES.md. O endereço C001 identifica o estado; demais variáveis estão documentadas na arquitetura.
