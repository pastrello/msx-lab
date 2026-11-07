# MSX Lab

Emulador experimental **MSX1 e MSX2 em Rust**, separado do Retro BASIC. Versão 0.5.2, 03/11/2026.

No Windows, `msx-lab.exe` abre apenas a janela gráfica, sem console. Para terminal, `--help`, scripts e logs, use `msx-lab-console.exe`; os dois compartilham `msx-lab.ini`. O build padrão desktop usa o subsistema Windows; compile com `cargo build --release --features console` para manter console/stdout/stderr. Builds sem frontend e Linux preservam o comportamento de terminal. Erros fatais do executável gráfico aparecem em diálogo.

Boot local verificado em MSX BASIC 1.0 e 2.1. O MSX2 passou por testes de teclado, texto de 80 colunas, SCREEN 5–8, LINE, PSET, PUT SPRITE e geração de áudio por SOUND. Aceita cartuchos simples, MegaROMs ASCII8/16 e Konami/SCC, com joystick e áudio PSG + SCC. Gradius, Maze of Galious e Parodius exibiram partidas em MSX1/MSX2. Salamander passou pela verificação estendida no MSX2: nave/inimigos, tiros, perda de vidas, Game Over e continuação com F5. A captura escura anterior coincidiu com uma transição entre vidas; não foi observado defeito persistente nesse trecho. Isso ainda **não garante compatibilidade geral com jogos**. Nenhuma ROM de fabricante está incluída.

Para retomar o desenvolvimento, comece pelo [estado da versão](CONTEXTO.md), pelo [mapa da arquitetura](docs/01-ARQUITETURA.md) e pelo [roteiro de compilação e testes](docs/07-COMPILACAO.md).

## BIOS salvas — configurar uma vez

Depois de carregar uma BIOS válida, o emulador salva seus caminhos automaticamente em **msx-lab.ini**, ao lado do executável. MSX1 e MSX2 têm configurações separadas; MSX2 guarda o par BIOS + EXT. Na próxima execução, abre o último modelo usado com suas BIOS, sem pedir os arquivos novamente. O arquivo contém apenas caminhos absolutos, não as ROMs.

No Windows, use **Maquina → Configurar / abrir BIOS MSX1** ou **Configurar / abrir MSX2 (BIOS + EXT)** para escolher/substituir os arquivos. **Usar BIOS salva MSX1/MSX2** troca de modelo sem diálogos de seleção. Cancelar ou fornecer BIOS inválida preserva a configuração anterior.

Na CLI, `--machine msx1` ou `--machine msx2` escolhe o perfil salvo; `--cart JOGO.rom` usa a BIOS desse perfil. `--rom` tem prioridade e também salva o caminho após carregamento válido; um par MSX2 explícito exige `--subrom`, sem combinar silenciosamente BIOS nova com EXT antiga. `--demo` ignora as BIOS salvas nessa execução. `--config CAMINHO` permite compartilhar outro arquivo de configuração entre builds. Sem configuração, permanece a demo original.

Mantenha o executável e o arquivo ini em uma pasta gravável. Se as ROMs forem movidas, configure os caminhos novamente. Uma BIOS salva indisponível abre um aviso e a demo na interface, permitindo corrigir pelo menu; na CLI headless ou com cartucho solicitado, retorna erro. O cartucho e o estado do jogo não são restaurados automaticamente.

## RAM Lab — buscar vidas, fases e editar memória

**F11** abre/fecha uma janela independente; no Windows também há **Maquina → RAM: buscar / editar**. `--ram-tool` abre a ferramenta junto com o jogo. O jogo continua rodando com a ferramenta aberta; **F6** pausa/retoma em qualquer uma das janelas. A digitação na ferramenta não chega ao teclado do MSX.

1. Durante a partida, abra F11 e clique em **Nova busca** para guardar a RAM atual.
2. Volte ao jogo e perca uma vida. Clique em **Diminuiu 1**: a busca compara automaticamente todos os candidatos com a captura anterior. Para fases, experimente **Aumentou 1**.
3. Repita o evento e o filtro para eliminar contadores sem relação. Também há **Mudou**, **Não mudou**, **Menor**, **Maior** e **Igual ao valor** (usa o campo Valor dec).
4. Clique em uma linha, digite um valor decimal de **0 a 255** e pressione **Enter** ou **Gravar byte**. Para um endereço conhecido, preencha diretamente **RAM hex** e **Valor dec**. Ao selecionar um campo, o primeiro dígito substitui seu conteúdo; Tab alterna os campos.

Cada filtro atualiza a base para a próxima comparação. A coluna **Base** mostra essa última captura; **Atual** e **Delta** acompanham o jogo ao vivo. Nova busca recomeça com toda a RAM. Fechar a janela preserva a pesquisa; reset, troca de BIOS/demo ou inserção/ejeção de cartucho limpam a pesquisa e os campos.

A busca usa **RAM física**, 64 KiB no MSX1 e 128 KiB no MSX2, incluindo bancos temporariamente fora do espaço da CPU. Endereço e banco:offset são hexadecimais; **CPU agora** informa o primeiro endereço atualmente mapeado (`+` indica outros espelhos; `----` significa não mapeado). RAM física não deve ser confundida com endereço Z80: mudanças do mapper não contam como alterações de bytes. A edição não escreve em ROM, VRAM, registradores de slots ou SCC.

Esta versão procura bytes sem sinal, sem wrap: 0 → 255 não é “diminuiu 1”. BCD, valores de 16 bits, vidas codificadas e contadores indiretos podem exigir filtros diferentes ou suporte futuro. Alterar um número de fase não necessariamente dispara o carregamento da fase. A gravação é única: o jogo pode reescrever o byte; ainda não há congelamento, desfazer ou persistência de cheats. Reset permite recomeçar se uma edição deixar o jogo inconsistente.

Executável Windows atual: `target/v052/release/msx-lab.exe`; variante console em `target/v052-console/release/msx-lab.exe`. Na entrega Windows os dois executáveis ficam junto de `msx-lab.ini`. Versões anteriores preservadas. CLI e build sem frontend continuam disponíveis; a janela requer o frontend desktop.

## Correções da 0.4.1

O vídeo agora preserva o estado de cada linha: página da VRAM, scroll, paleta e habilitação dos sprites. Uma interrupção horizontal desabilitada também deixa de ficar pendente para disparar indevidamente durante o intervalo vertical. Isso corrigiu os defeitos principais reproduzidos em **Zanac Ex (Japan)** (partida embaralhada) e **Xevious - Fardraut Saga (Japan)** (cenário ausente/placar incorreto), ambos detectados como ASCII16. Capturas de partida foram inspecionadas; não houve comparação pixel a pixel com hardware.

A verificação de Salamander acrescentou testes e documentação, sem exigir correção no núcleo. A versão 0.4.1 permanece em `target/release/msx-lab.exe` e `target/v041/release/msx-lab.exe`. Os testes incluem divisões de tela, mudanças de paleta/VRAM entre linhas, sprites desabilitados parcialmente e IRQ horizontal com scroll e na borda inferior.

## Executar

```sh
cargo run --release
cargo run --release -- --rom caminho/MSX.ROM
cargo run --release -- --rom caminho/MSX.ROM --cart caminho/JOGO.ROM
cargo run --release -- --rom caminho/MSX.ROM --cart caminho/JOGO.ROM --ram-tool
cargo run --release -- --rom caminho/MSX.ROM --cart caminho/JOGO.ROM --mapper konami-scc
cargo run --release -- --machine msx2 --rom caminho/MSX2.ROM --subrom caminho/MSX2EXT.ROM
cargo run --release -- --machine msx2 --demo
cargo run --release -- --headless --frames 120 --capture tela.ppm
```

Sem argumentos abre o último perfil de BIOS salvo; sem configuração, abre a demo MSX1. As duas demos são programas Z80 próprios: a primeira mostra texto, padrões e um sprite; a segunda gera faixas no SCREEN 5 através dos comandos do V9938. Segure **Espaço** para ouvir um tom. O BASIC é executado pela BIOS na CPU emulada, sem reinterpretar seus comandos no host.

MSX1 aceita BIOS/BASIC de 32 KiB. MSX2 exige BIOS/BASIC de 32 KiB mais a SUB-ROM de 16 KiB da mesma configuração. Não escolher ROM MSX2+ ou de disco no lugar desses arquivos.

No Windows, **Maquina → Configurar / abrir MSX2 (BIOS + EXT)** pede os dois arquivos na configuração inicial. Cancelar qualquer diálogo mantém a máquina atual. O menu também oferece os perfis salvos, MSX1, demos, pausa, reset, velocidade e áudio.

Para jogar, carregue a BIOS e escolha **Maquina → Inserir cartucho ROM**. Inserir, trocar ou ejetar um cartucho reinicia a máquina e apaga seu estado de RAM. F7 reinicia mantendo o cartucho. Carregar outra BIOS ou uma demo remove o cartucho atual. Arquivo inválido ou cancelamento mantém a máquina anterior.

**Extraia o arquivo .ROM do ZIP antes de abrir.** O cartucho ocupa o slot primário 1 e precisa de cabeçalho AB no início. Tamanhos aceitos são potências de dois, a partir de 16 KiB, até o limite de cada mapper:

| `--mapper` | Cartucho / limite |
| --- | --- |
| `auto` | Padrão; detecta por tamanho e endereços de escrita encontrados na ROM |
| `plain` | Simples 16/32 KiB; 4000h–BFFFh, 16 KiB repetidos na segunda página |
| `ascii8` | Bancos de 8 KiB; até 2 MiB |
| `ascii16` | Bancos de 16 KiB; até 4 MiB |
| `konami` | Bancos de 8 KiB, primeiro fixo; até 256 KiB |
| `konami-scc` | Bancos de 8 KiB e áudio SCC; até 512 KiB |

A detecção automática é uma **heurística**, não uma garantia: se falhar, use `--mapper` ou o menu Windows **Mapper (proximo cartucho)** antes de inserir novamente. A seleção manual do menu vale para a próxima inserção; o diálogo mostra essa escolha, e a janela mostra o mapper do cartucho em execução. Empates/ausência de evidência em MegaROMs geram erro explicativo. Cartuchos de até 32 KiB são classificados como `plain` em modo automático; layouts especiais exigem seleção manual quando compatíveis. Variantes com SRAM, SCC+ e outros mappers continuam ausentes.

### Joystick

Setas + **Z/X** controlam joystick 1 (direções e gatilhos A/B). As teclas continuam chegando à matriz normal MSX; desligue o joystick pelo teclado com F10 ou `--no-joystick-keys` quando desejar. Controles USB compatíveis com Gilrs usam D-pad/analógico esquerdo e botões **South/East** (A/B no Xbox, cruz/círculo no PlayStation). Os primeiros dois controles conectados ocupam portas 1 e 2; reconexão preenche portas vagas sem deslocar o controle restante.

Falta de foco, pausa e desconexão liberam as entradas do joystick. Teclado e controle da porta 1 são combinados; direções opostas se cancelam. `--no-gamepad` desativa a leitura USB e `--list-gamepads` lista dispositivos detectados. Nenhum controle estava conectado na validação desta sessão: o backend inicializou, mas botões físicos/hotplug ainda precisam de teste humano. Alguns jogos exigem Espaço/1 para começar mesmo usando joystick durante a partida.

| Tecla | Ação |
| --- | --- |
| F6 | Pausar / continuar a emulação |
| F7 | Reset da máquina |
| F8 | Velocidade 1x / 2x (também acelera o som) |
| F9 | Som / mudo |
| F10 | Joystick pelo teclado ligado / desligado |
| F11 | Abrir / fechar a janela RAM Lab |
| F12 | Sair do emulador |
| Pause | STOP do MSX |
| Ctrl + Pause | Ctrl + STOP: interromper programa BASIC |

`--mute` inicia sem áudio. A falta de dispositivo de áudio não impede a emulação. `--scale 1|2|3|4` define o tamanho inicial; a janela pode ser redimensionada. Modos de 512 pontos duplicam as linhas apenas na apresentação para manter a proporção. Capturas guardam a resolução original.

`--headless` não abre janela nem dispositivo de áudio e executa 60 quadros por padrão. `--frames N` limita quadros (na interface, atualizações da janela, inclusive pausadas). `--capture arquivo.ppm` grava a imagem final.

## Hardware implementado

| Subsistema | Estado |
| --- | --- |
| CPU | Núcleo z80 2.0.0, adaptador MSX com IM0/IM1/IM2, atraso EI e avanço em HALT |
| Cartucho | Simples 16/32 KiB, ASCII8/16, Konami e Konami SCC no slot 1; inserção/ejeção com reset |
| Joystick | Duas portas via PSG 14/15; teclado e backend USB Gilrs |
| MSX1 | ROM no slot 0, RAM 64 KiB no slot 3, TMS9918 com VRAM 16 KiB |
| MSX2 | ROM no slot 0; slot 3 expandido: SUB-ROM em 3-0 e RAM mapper 128 KiB em 3-3 |
| Mapper RAM | Portas FC–FF, páginas de 16 KiB, 8 segmentos; não é mapper de cartucho |
| V9938 | VRAM 128 KiB, portas 98–9B, registradores diretos/indiretos, paleta RGB de 512 cores |
| Vídeo | Texto 40/80 colunas, SCREEN 1–4 por padrões, SCREEN 5–8 bitmap, 192/212 linhas, scroll vertical |
| Comandos VDP | POINT/PSET, SRCH, LINE, LMMV/LMMM, LMCM/LMMC, HMMV/HMMM/YMMM/HMMC; execução aproximada |
| Sprites | 8×8/16×16, ampliação 2x, prioridade, early clock, colisão e limite de 4/8 por linha; cores por linha e CC/IC no modo 2 |
| PSG | 3 canais de tom, ruído, envelope AY-3-8910, síntese a 48 kHz e saída CPAL |
| SCC | 5 canais de ondas de 32 amostras, ondas 4/5 compartilhadas; mistura mono com PSG a 48 kHz |
| Teclado/PPI | Matriz internacional ativa em nível baixo, modificadores e foco da janela |
| RTC | Bancos de registradores mínimos para BIOS; sem relógio real nem persistência |

## Limitações conhecidas

- Sem variantes de mapper com SRAM, SCC+, disco/fita, FM-PAC, MSX2+, save states ou persistência de programas. SAVE/LOAD do BASIC dependem de dispositivos ainda ausentes.
- CPU substituída: IM0/IM1/IM2 são testados na configuração MSX (barramento de interrupção FF; IM0 executa RST 38). Ainda não há suíte completa de conformidade do sistema nem NMI/periféricos de interrupção externos.
- Imagem, sprites e colisões são avaliados por linha; a saída usa o último quadro completo. Timing NTSC/PAL e posição horizontal da IRQ ainda são aproximados. Não há alterações por pixel dentro da mesma linha, arbitragem de VRAM ou wait states.
- Comandos VDP executam imediatamente, exceto transferências CPU/VRAM. Duração, efeitos nos registradores de coordenadas, memória de expansão e casos extremos precisam validação contra hardware.
- Interlace, alternância automática de páginas por campo, blink de texto, ajuste de bordas, coordenadas de colisão e detalhes não usuais de máscaras de tabelas ainda não são completos. Trocas explícitas de página por R2 durante o quadro são preservadas. SCREEN 4 não recebeu a mesma validação de integração que SCREEN 5–8.
- Curva de volume, filtro analógico, equilíbrio PSG/SCC e reamostragem são aproximados. SCC implementa frequência, volume, habilitação, ondas compartilhadas e registros de deformação básicos; distorção de barramento dos modos de teste e efeitos analógicos não são reproduzidos. A saída audível precisa de avaliação humana; testes de onda não comprovam fidelidade sonora.
- A configuração genérica não replica todos os periféricos de cada fabricante. Layouts de teclado regionais ainda precisam de testes.

## Desenvolvimento e testes

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo test --no-default-features
cargo build --release
```

Build sem frontend mantém CPU, vídeo e síntese, sem depender de dispositivo de som:

```sh
cargo run --release --no-default-features -- --headless --frames 120
```

Integração opcional com ROMs locais, executando comandos pela matriz de teclado:

```sh
cargo run --release --no-default-features --example verify_bios -- caminho/MSX.ROM
cargo run --release --no-default-features --example verify_bios -- caminho/MSX2.ROM caminho/MSX2EXT.ROM
cargo run --release --no-default-features --example verify_cartridge -- caminho/MSX.ROM
cargo run --release --no-default-features --example verify_cartridge -- caminho/MSX2.ROM caminho/MSX2EXT.ROM
cargo run --release --no-default-features --example verify_mappers -- caminho/MSX.ROM
cargo run --release --no-default-features --example verify_mappers -- caminho/MSX2.ROM caminho/MSX2EXT.ROM
cargo run --release --no-default-features --example smoke_game -- caminho/MSX.ROM caminho/JOGO.ROM
cargo run --release --no-default-features --example smoke_game -- caminho/MSX2.ROM caminho/Salamander.ROM caminho/MSX2EXT.ROM --extra-frames 1200
cargo run --release --no-default-features --example verify_salamander -- caminho/MSX2.ROM caminho/Salamander.ROM caminho/MSX2EXT.ROM
```

O teste MSX2 verifica modos/pixels e deixa capturas em `captures/`. `verify_bios` também verifica STICK/STRIG pela BIOS. `verify_cartridge` gera cartuchos de teste originais em memória e verifica boot pela BIOS, joystick, reset e ejeção. `verify_mappers` gera quatro MegaROMs originais e verifica boot, troca de bancos, reset e SCC pela BIOS. `smoke_game` envia teclado/joystick e salva capturas de título, partida e evolução, separadas por modelo; não é uma certificação automática de compatibilidade. `--extra-frames N` prolonga o roteiro com capturas a cada 60 quadros. `verify_salamander` testa o cenário MSX2 até 4128 quadros, com F5, setas e Espaço; verifica progressão de imagem e geração SCC, exigindo inspeção visual das capturas. ROMs externas não fazem parte dos testes redistribuíveis. Leia [docs/CONTEXTO.md](docs/CONTEXTO.md) para hashes e evidências locais.

Windows é a plataforma validada nesta sessão. Linux permanece como alvo, ainda sem build verificado; minifb utiliza X11/Wayland, CPAL utiliza ALSA e Gilrs utiliza evdev/libudev. O build desktop necessita das bibliotecas de desenvolvimento correspondentes e pkg-config. O build `--no-default-features` dispensa dependências gráficas/sonoras/USB. São 47 testes com frontend e 46 sem frontend nesta versão, além das integrações opcionais com ROMs locais.

## Referências

- [V9938 Technical Data Book](https://map.grauw.nl/resources/video/v9938/v9938.pdf), [MSX I/O ports](https://map.grauw.nl/resources/msx_io_ports.php).
- [TMS9918A Data Manual](https://www.bitsavers.org/components/ti/TMS9900/TMS9918A_TMS9928A_TMS9929A_Video_Display_Processors_Data_Manual_Nov82.pdf), [AY-3-8910](https://www.cselettronica.com/datasheet/AY3-8910.pdf).
- Referência de comportamentos de VRAM/sprites: [openMSX](https://github.com/openMSX/openMSX), [MAME V9938](https://github.com/mamedev/mame/blob/master/src/devices/video/v9938.cpp).
- Semântica dos mappers/SCC consultada no [openMSX (memória)](https://github.com/openMSX/openMSX/tree/master/src/memory) e [SCC](https://github.com/openMSX/openMSX/blob/master/src/sound/SCC.cc); implementação Rust própria.
- Dependências: [z80](https://github.com/kirjavascript/z80) (MIT), [Gilrs](https://gitlab.com/gilrs-project/gilrs) (MIT/Apache-2.0), [minifb](https://github.com/emoon/rust_minifb) (MIT/Apache-2.0), [CPAL](https://github.com/RustAudio/cpal) (Apache-2.0), [rfd](https://github.com/PolyMeilex/rfd) (MIT).

Código próprio sob MIT; dependências mantêm suas licenças. Demos e glifos são originais. Leia [AGENTS.md](AGENTS.md) antes de continuar. O histórico de desenvolvimento continua em [CONTEXTO.md](CONTEXTO.md).

