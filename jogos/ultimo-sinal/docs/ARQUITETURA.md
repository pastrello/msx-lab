# Arquitetura do jogo 0.1.0

## Plataforma e formato

ROM de 16 KiB com cabeçalho AB em 4000h e ponteiro INIT para boot. BIOS na página 0; cartucho simples na página 1; estado e buffers na RAM da página 3. Não altera os slots nem exige patches do MSX Lab. BIOS, cartucho e CPU devem executar normalmente.

Assembly Z80 foi escolhido para o primeiro protótipo porque permite produzir uma ROM pequena diretamente com o SjASMPlus disponível. A opção C/z88dk permanece possível para evoluções; não há migração necessária neste momento.

SCREEN 2: 256×192, três bancos de patterns e cores idênticos. Mapas usam caracteres 0..15 para cenário e ASCII maiúsculo para texto. Área jogável de 22 linhas de tiles; duas linhas inferiores para HUD. Rolagem por tiles a cada oito atualizações. Quatro sprites possíveis (nave, inimigo, tiro, bomba), todos de 16×16 e uma cor. Isso respeita o limite de quatro sprites por linha do MSX1.

## Execução

boot → configurar SCREEN 2 / carregar arte → título → aguardar A → partida → vitória ou derrota → aguardar uma nova pressão de A.

HALT sincroniza o loop com a interrupção de VBlank atendida pela BIOS. A partida lê GTSTCK/GTTRIG e teclado, move a nave, atualiza cenário e projéteis, resolve colisões, atualiza PSG/HUD e envia os buffers para VRAM com LDIRVM. A BIOS mantém teclado e serviços ativos.

A duração é 1.800 atualizações do jogo; não é um relógio de parede. PAL e NTSC, ou quadros gastos no upload, podem alterar a duração percebida. Não há dependência de chamadas do host.

PSG: um canal de efeitos curtos, sem trilha. O mixer preserva a direção das portas usadas pelos controles. Deve-se manter essa separação ao ampliar o áudio.

## Endereços

| RAM | Uso |
|---|---|
| C000 | Marcador A5 do verificador |
| C001 | Estado: 0 título, 1 partida, 2 derrota, 3 vitória |
| C002–C003 | X/Y da nave |
| C004–C005 | X/Y do inimigo |
| C006–C007 | X/Y do tiro; Y=255 inativo |
| C008–C009 | X/Y da bomba; Y=255 inativo |
| C00A–C00C | Contador de quadros, contador de rolagem, linha de mapa |
| C00D–C00F | Vidas, pontuação BCD (00–99), invulnerabilidade |
| C010 | Y do alvo terrestre; X fixo em 176, Y=255 inativo |
| C011–C012 | Tempo da partida em atualizações, little-endian |
| C013–C017 | Botões, borda de pressão, tempo de som, direção |
| C100–C3FF | Name table de 32×24 |
| C400–C410 | Atributos de quatro sprites e terminador |
| F000 para baixo | Pilha, preservando área de trabalho da BIOS |

VRAM: patterns 0000/0800/1000h; names 1800h; sprites SAT 1B00h; cores 2000/2800/3000h; padrões de sprite 3800h.

## Organização e testes

src/main.asm contém o programa e inclui assets/graphics.asm. build.ps1 e build.sh geram build/ultimo-sinal.rom e build/symbols.txt.

tools/verify é um consumidor externo do núcleo do MSX Lab: abre BIOS fornecida pelo usuário, insere a ROM, envia entradas, verifica estado e grava quadros PPM. Não é parte da ROM e não modifica o emulador. As regressões de colisão/derrota usam fixtures explícitas na RAM; boot, controles, rolagem e a missão completa até a vitória usam execução normal.

## Limites conhecidos

- Um inimigo aéreo ativo; sem disparos inimigos ou chefe.
- Movimento diagonal é mais rápido que horizontal; ajustar quando a sensação de controle estiver definida.
- Rolagem de 8 pixels visível e upload completo do mapa por atualização; otimizar depois de medir.
- Sem animações de explosão ou música, sem save interno.
- Compatibilidade independente ainda precisa de testes em openMSX/hardware real.
