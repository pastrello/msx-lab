# Continuidade — MSX Lab

Registro histórico até 03/11/2026. Para o ponto de retomada no GitHub, leia [CONTEXTO.md](../CONTEXTO.md). Os caminhos de instalação variam por máquina.

## Entrega — v0.5.2 (03/11/2026)

Usuário pediu remover a janela preta de console ao abrir o emulador. O binário desktop Windows padrão agora usa `windows_subsystem = "windows"`; erros fatais aparecem via diálogo rfd. Feature `console` mantém o subsistema console para terminal/scripts/stdout/stderr. Builds sem frontend e Linux continuam como antes. Não usar FreeConsole nem ocultar console existente do usuário.

Entrega na pasta `<pasta de entrega>`: `msx-lab.exe` gráfico e `msx-lab-console.exe` para CLI, compartilhando o mesmo msx-lab.ini. Compilados respectivamente em target/v052 e target/v052-console (segundo com --features console). Executáveis atualizados sem processos de entrega em uso; ini preservado.

Validação: 47 testes desktop e 46 sem frontend passaram; fmt e Clippy --all-targets --all-features com warnings negados aprovados. Ambos os builds release passaram. Cabeçalhos PE conferidos diretamente: subsistema 2 (Windows GUI) no padrão e 3 (Windows CUI) na variante console; isso evita a criação automática de terminal no duplo clique do padrão. CLI --help 0.5.2 e demo headless de 5 quadros aprovadas; hash do ini permaneceu igual. Sem automação gráfica nesta alteração.

## Histórico — v0.5.1 (03/11/2026)

Usuário pediu lembrar BIOS para não selecionar arquivos a cada execução. Implementado `src/settings.rs` no binário: arquivo UTF-8 `msx-lab.ini` ao lado do executável, com machine, msx1, msx2 e msx2_ext. Grava somente caminhos absolutos, após BIOS válida; preserva o perfil do outro modelo. Escrita por arquivo temporário exclusivo e rename; falhas de gravação são informadas. Sem dependências novas.

Inicialização: sem --rom/--demo, usa perfil salvo e último modelo; --machine seleciona perfil explicitamente. --rom sobrepõe e salva após sucesso; BIOS MSX2 explícita exige EXT explícita, sem misturar pares. --demo ignora perfis sem apagar preferências. --config PATH permite arquivo alternativo. --cart aceita BIOS salva. Sem configuração, continua a demo. BIOS salva ausente/inválida em execução gráfica sem cartucho abre aviso/demo para recuperar pelo menu; headless ou cartucho solicitado retornam erro. Arquivo ini malformado retorna erro com caminho. Caminhos editados manualmente devem ser absolutos.

Menu Windows: Configurar / abrir BIOS MSX1 ou MSX2 guarda escolhas; Usar BIOS salva MSX1/MSX2 abre perfil sem seletor e o torna padrão. Cancelamentos e falhas de carregamento preservam configuração/máquina. Troca bem-sucedida reinicia a máquina e limpa RAM Lab como antes. Cartucho não é persistido.

Build: `target/v051/release/msx-lab.exe`. Entrega estável na nova pasta de trabalho `<pasta de entrega>\msx-lab.exe`, com ini ao lado, já configurado para <acervo local>\bios\MSX.ROM, MSX2.ROM e MSX2EXT.ROM; MSX2 é o padrão final. Não foram copiadas ROMs. O código-fonte continua neste projeto original: `<diretório original de desenvolvimento>`. A nova pasta de trabalho recebeu executável/configuração e notas, sem mover/duplicar as fontes. Nas próximas entregas, preservar ini e atualizar a cópia do executável somente se não estiver em uso.

Validação Windows: 47 testes com frontend e 46 sem; fmt, Clippy --all-targets -D warnings e build release aprovados. Cobertura nova: round-trip de caminhos Unicode/com espaços/=, substituição de config existente, parsing inválido, precedência CLI/demo/perfis e proibição de pares MSX2 misturados. Ambos os modelos rodaram 300 quadros com caminhos explícitos e, em processos novos executados de outro diretório, apenas com perfis salvos: hashes das capturas PPM idênticos por modelo. Salamander carregou usando só --cart e a BIOS salva. Capturas em captures/config-msx{1,2}-{explicit,saved}.ppm. Menus foram compilados, sem automação gráfica nesta sessão; Linux segue sem execução local.

## Histórico — v0.5.0 (01/11/2026)

Pedido: janela opcional para localizar e editar RAM em jogos, comparando mudanças após perder vidas (-1) ou avançar fases (+1). Implementado RAM Lab, aberto/fechado por F11, menu Windows ou --ram-tool na CLI. Recurso de uso local, sem rede, sem alteração de ROMs.

- `src/ram_search.rs`: snapshot de toda a RAM física e candidatos por offset; filtros delta exato assinado, maior/menor, mudou/não mudou, valor exato. Cada filtro reduz candidatos e avança a base; sem wrap de 8 bits. API disponível também na lib sem frontend.
- `Bus::debug_ram/debug_write_ram/debug_ram_aliases`: acesso físico limitado à RAM (64/128 KiB); sem efeitos colaterais de peek/poke ou escrita de SCC/mapper/FFFF. Aliases respeitam slots primários, subslots e mapper; FFFF no MSX2 é registrador, não alias de RAM. Bancos fora da CPU continuam pesquisáveis/editáveis.
- `src/ram_window.rs`: segunda janela minifb, desenho de fonte original, sem nova dependência. Botões de busca, lista paginada, seleção por clique, offset hexadecimal e valor decimal, Enter/gravar. Atualiza valores ao vivo, F6 pausa/retoma; F11/Esc/X fecham só a ferramenta. Fechar preserva busca; reset e trocas de máquina/cartucho bem-sucedidas invalidam busca/campos, inclusive se a ferramenta estiver fechada. Cancelamentos/erros de loader preservam estado. Uma única janela controla o ritmo de frames.
- Atalhos da janela principal dependem de foco; teclado/joysticks não recebem edição de texto da ferramenta. Acesso à RAM ocorre entre frames, no mesmo thread da emulação. Não há thread concorrente de edição.
- Limites deliberados: bytes 0..255, sem palavras de 16 bits/BCD, congelamento, undo ou persistência. Usuário marca a captura inicial e solicita o filtro depois do evento: a comparação de candidatos é automática, mas não há interpretação semântica de “perdeu vida” dentro do jogo. Mudar contador de fase pode não disparar rotina de carregamento.
- Entrega compilada em `target/v05/release/msx-lab.exe`; versão 0.5.0. Preservar executáveis antigos e qualquer sessão em uso. Documentação de uso no README. Nenhum remoto publicado.

### Validação da 0.5.0

45 testes com frontend e 44 sem frontend passaram; fmt, Clippy --all-targets com warnings negados e build release desktop passaram. Testes cobrem refinamento sucessivo -1, +1/limites sem wrap, filtros, edição física/bancos/FFFF/ROM, limites de escrita, fluxo do editor e limpeza da busca. A interface do emulador iniciou; a inspeção completa da janela RAM não foi concluída: houve interação humana nas janelas e o usuário interrompeu Computer Use com Escape. Não alegar validação visual dos botões nem teste humano do editor. Linux permanece sem validação local.

## Histórico — v0.4.1 (01/11/2026)

### Recompilação solicitada após Salamander

Usuário pediu recriar o executável e implementar eventuais detalhes faltantes. Revisão não identificou correção de núcleo pendente no trecho de Salamander testado; F5, setas, Espaço e SCC já estão ligados ao frontend. Não interpretar este pedido como implementação de todo o roadmap de hardware.

Executável atual: `target/release/msx-lab.exe`, recompilado com `cargo build --release` e features padrão (desktop, áudio e joystick). Versão mantida em 0.4.1; entrega anterior preservada em `target/v041/release/msx-lab.exe`. fmt e Clippy passaram; 41 testes passaram em cada configuração, com e sem frontend. O novo executável rodou Salamander/MSX2 por 900 quadros via CLI, detectou Konami SCC e gerou `captures/salamander-rebuild-title.ppm`. `--list-gamepads` executou o backend desktop e informou nenhum controle conectado. Nesta recompilação não foi repetido o teste interativo da janela nem a avaliação auditiva. As limitações gerais continuam no README.

### Contexto da correção de vídeo

Validação humana confirmada em 01/11/2026: usuário testou a versão e respondeu “zanac e xevius ok!”. Os defeitos visuais relatados nesses dois jogos foram aprovados como resolvidos pelo usuário. Isso não certifica todas as fases nem os demais títulos. A confirmação isolada não autorizou outra implementação; depois o usuário pediu a verificação de Salamander, registrada abaixo.

Usuário relatou defeitos visuais em ROMs MSX2, com música funcionando e sem travamento. Autorizou v0.4.1 e forneceu `<acervo local>\Microsoft - MSX2`. Zanac Ex e Xevious - Fardraut Saga foram encontrados ali; BIOS e jogos antigos agora estão sob `<acervo local>` (os caminhos antigos `games\msx` não existem nesta sessão).

### Verificação de Salamander concluída (01/11/2026)

Após a confirmação de Zanac/Xevious, o usuário autorizou verificar Salamander e usar ROMs nas pastas `<acervo local>\Microsoft - MSX` e `Microsoft - MSX2`. Encontrada apenas `Microsoft - MSX\Salamander (Japan).rom`, SHA256 `EDBBBA820AC67D6A55B9DC5DA9309E45979936D5620C07D09793EFAF077E86B9`, mapper automático Konami SCC. Testado na configuração MSX2 com BIOS/EXT do diretório bios. Este resultado supera a pendência histórica descrita abaixo.

- Sem alteração no núcleo nem no executável 0.4.1. A tela escura de quadro 2100 não persistiu: o jogo retomou a nave e os inimigos, perdeu vidas e chegou a Game Over. Interpretação sustentada pela sequência visual: transição após morte/antes de reaparecer, não cenário permanentemente ausente. Não extrapolar para todas as fases ou fidelidade total.
- `smoke_game --extra-frames 1200` prolongou o roteiro de 2100 a 3300 quadros, capturando a cada 60. Na área acima do placar, quadros 2100–2220 estavam pretos; 2280 mostrou nave/estrelas; 2400–2520 mostraram formação de inimigos; 2640–2700 nova transição; 2760–3060 outra tentativa; 3120–3300 Game Over. Capturas inspecionadas.
- Novo exemplo opcional `examples/verify_salamander.rs`, específico para MSX2 e ROM SCC: repete o início, captura Game Over em 3300, pressiona F5, aguarda 600 quadros e captura continuação em 3908. Em 3928, seta direita + Espaço moveram a nave para a direita e produziram tiros; seta esquerda + Espaço a trouxeram de volta em 3948. Captura final em 4128; SCC pico 0.294752. Teste final de movimento foi feito somente por teclado (sem depender de joystick físico).
- Os asserts desse exemplo verificam mudanças de imagem e geração SCC; a confirmação da direção/tiros vem da inspeção das capturas. Não confundir diferença de pixels com prova automática de controle ou compatibilidade. Evitar identificar a nave por um padrão fixo da tabela de sprites: padrões também representam explosões e R5/tabelas podem alternar; estado instantâneo de VRAM não corresponde necessariamente ao quadro completo exibido.
- Artefatos ignorados: `captures/Salamander (Japan)-Msx2-frame-*.png`, `captures/salamander-check-Msx2-game-over.png`, `continued.png`, `right-fire.png`, `left-fire.png`, `after-input.png` (os últimos nomes mantêm o prefixo `salamander-check-Msx2-`), e PPMs correspondentes. Reproduzir com `cargo run --release --no-default-features --example verify_salamander -- BIOS.ROM Salamander.ROM EXT.ROM`.
- 41 testes unitários continuam passando com e sem frontend; fmt/Clippy limpos e exemplos compilados em release. Nenhuma ROM copiada ao projeto. A verificação não exigiu nova versão; posteriormente o usuário pediu recompilar o executável, conforme registro no início deste documento. Áudio foi verificado por amostras, sem comparação auditiva com hardware. Partida completa e fases posteriores não foram testadas.

### Causas reproduzidas e correções

1. `Vdp::render` usava os registradores/VRAM do final do quadro para desenhar toda a tela. Esses jogos trocam R2 (página), R23 (scroll) e R8 (sprites) durante interrupções de linha para separar placar e cenário. Resultado anterior: Zanac mostrava tabelas gráficas embaralhadas; Xevious mostrava só placar/fundo. Agora `advance` percorre cada fronteira de linha, captura pixels com o estado daquele momento e publica um quadro completo em vblank. Paleta, VRAM e habilitação dos sprites ficam preservadas por linha. Sprites/colisão/overflow também são avaliados por linha.
2. FH ficava latched mesmo quando IE1 estava desabilitado. Em Xevious, rastreamento temporário mostrou a ISR de divisão de tela disparando indevidamente perto da linha 218 após reabilitar IE1 em vblank: R2 voltava de FF a 1F e R23 de FE a F6, eliminando o placar no quadro seguinte. Corrigido: só latchear IRQ com IE1 ativo; desabilitar IE1 limpa pendência; com IE1 desligado S1 apresenta apenas pulso curto do comparador. Ler S1 com IE1 ativo reconhece IRQ. Comparação `(linha + R23) & 255 == R19` também funciona na borda inferior, até linha 255, não só na área visível.
3. `render()` agora retorna o último quadro completo (snapshot direto somente antes do primeiro quadro). `output_dimensions()` acompanha esse quadro, evitando tamanho incorreto quando o modo muda durante vblank. `dimensions()` continua informando o modo atual; `render_snapshot()` é útil para diagnóstico e fixtures estáticas. Todos os consumidores de imagem (CLI, desktop e exemplos) usam dimensões de saída. Linhas de 256 pontos são duplicadas em quadros que também contenham linhas de 512; não reduzir incorretamente uma divisão de modos largos.

Arquivos principais: `src/vdp.rs`, `src/vdp/sprites.rs`, consumidores de imagem e versão/ajuda. CPU, mappers, PSG/SCC e motor de comandos não foram alterados nesta correção. Refatoração de sprites manteve semântica anterior de cores/CC/IC; não afirmar conserto de todas as peculiaridades de sprites.

### Validação

- 41 testes unitários (40 lib + 1 CLI), com/sem frontend; fmt e Clippy sem warnings, build desktop release em `target/v041/release/msx-lab.exe`.
- Quatro regressões novas: preservar página/scroll/paleta/VRAM antes de uma divisão; sprites habilitados só em parte do quadro e dimensões estáveis no vblank; IRQ desabilitada não reaparece; comparador com wrap de scroll e borda inferior. O teste antigo de IRQ agora usa R19=0 para verificar o fim da primeira linha, em vez de disparar antes de desenhá-la.
- BIOS MSX1/MSX2: boot, teclado, PRINT, STICK/STRIG, SOUND e SCREEN 5–8 com LINE/PSET/PUT SPRITE passaram. MegaROMs próprias: todos os quatro mappers, reset e SCC passaram nos dois modelos. Cartuchos simples 16/32 KiB e ejeção/reset passaram com MSX2.
- Zanac Ex (Japan), ASCII16, SHA256 `F8BC932BA35EE175547C7741E558D43211236E5825B8378162E37F794B537E4E`: título e partida inspecionados. Tela embaralhada eliminada; placar, terreno e sprites aparecem.
- Xevious - Fardraut Saga (Japan), ASCII16, SHA256 `12231B41ED31A2AB653DF4612E792E0DA549E926A529453614CCA5367C5185AA`: título/seleção e partida inspecionados. Placar, terreno, inimigos e nave aparecem juntos após ambas as correções.
- Smoke tests iniciais de Nemesis, Parodius e Salamander em MSX1/MSX2 executados. Nemesis MSX1 e Parodius MSX2 inspecionados; SCC manteve picos anteriores. A captura isolada de Salamander MSX2 no quadro 2100 mostrava apenas o placar; a verificação estendida acima esclareceu essa transição entre vidas.
- `smoke_game` imprime modo/registradores em cada captura para diagnóstico. A imagem usa o estado por linha; registradores impressos são os finais, portanto não representam toda a tela. Roteiro fixo até 2100 quadros; não é partida completa nem teste de fidelidade sonora.
- Referência técnica consultada: [openMSX VDP.cc](https://github.com/openMSX/openMSX/blob/master/src/video/VDP.cc), sem importar código GPL. Confirma FH dependente de IE1 e reset ao desabilitar. Tentativa de comparação visual headless com openMSX 0.15 local e driver SDL dummy saiu com código 1, sem captura válida; não alegar comparação pixel a pixel com emulador de referência/hardware. Pacote e arquivos de diagnóstico ficam ignorados em `captures/reference-openmsx`, sem integrar a distribuição.
- Capturas ignoradas: `Zanac Ex (Japan)-Msx2-*-before.png`, `*-irq.png`, `Xevious - Fardraut Saga (Japan)-Msx2-*-before.png`, `*-irq.png`, e `*-v041.png`; PPMs também em captures. Nenhuma ROM de fabricante foi copiada ao projeto; os testes leem o diretório do usuário.

### Limites e próximo passo

A posição horizontal exata da IRQ, display/bordas e mudanças dentro de uma mesma linha ainda são aproximações. O raster usa 228 ciclos CPU/linha e origem simplificada; pulso FH sem IE1 é aproximado em 48 ciclos. Não apresentar isto como emulação ciclo a ciclo do V9938. Comandos VDP continuam imediatos; writeback de coordenadas, interlace, blink, máscaras de tabelas menos usuais e RTC continuam pendentes.

Teste humano da v0.4.1 com Zanac/Xevious aprovado; Salamander verificado no trecho inicial com continuação e controles, conforme registro acima. Priorizar novos bugs concretos e ampliar jogos/fases conforme autorização do usuário; disco/fita/expansões seguem futuros. Linux e controles físicos permanecem não verificados. Não sobrescrever versões abertas; builds em diretórios versionados. Não publicar este projeto sem instrução específica; o remoto anterior é do Retro BASIC.

## Histórico — v0.4.0 (31/10/2026)

O usuário confirmou testes manuais com BIOS MSX2 e ROMs simples e autorizou o próximo passo. Implementados mappers de MegaROM e SCC. Projeto continua local, separado de Retro BASIC; não publicar sem pedido específico. As seções históricas abaixo descrevem limitações antigas: esta seção prevalece.

### Implementação

- `src/cartridge.rs`: `Mapper::{Auto,Plain,Ascii8,Ascii16,Konami,KonamiScc}`. Loader exige AB no offset 0 e tamanho potência de 2, mínimo 16 KiB. Limites: plain 32 KiB, ASCII8 2 MiB, ASCII16 4 MiB, Konami 256 KiB, SCC 512 KiB. Sem SRAM/SCC+/layouts especiais. API antiga `new/from_file` usa Auto; novas `with_mapper/from_file_with_mapper` permitem override.
- Auto usa tamanho (até 32 KiB = plain) e ocorrências de LD (nn),A com endereços típicos. ASCII8: 6800/7800; ASCII16: 6000/7000 somente quando não há evidência específica dos outros; Konami: 8000/A000; SCC: 5000/9000/B000. Não é desassemblador nem banco de hashes. Empate/nenhuma evidência rejeita com instrução de override. Dados podem gerar falso positivo; documentar a heurística.
- ASCII8: quatro bancos inicialmente 0, registradores 6000–67FF/6800–6FFF/7000–77FF/7800–7FFF. ASCII16: dois bancos inicialmente 0, registradores 6000–67FF e 7000–77FF, ignorando lacunas. Ambos só leem ROM em 4000–BFFF e fazem wrap pelos bits presentes da ROM.
- Konami: quatro bancos 8 KiB iniciais 0/1/2/3, primeiro fixo; escritas 6000–7FFF/8000–9FFF/A000–BFFF. Decodificador de 5 bits: bancos ausentes em ROM menor que 256 KiB leem FF, não fazem wrap pelo tamanho. Espelhos: 4000–7FFF em 0000–3FFF, 8000–BFFF em C000–FFFF.
- Konami SCC: bancos iniciais 0/1/2/3, seleção 5000–57FF/7000–77FF/9000–97FF/B000–B7FF. Espelhos diferentes: 4000–7FFF em C000–FFFF; 8000–BFFF em 0000–3FFF. Valor com bits 0–5 = 3F no terceiro banco habilita SCC em 9800–9FFF, com aliases a cada 100h. Espelho baixo continua ROM. Desabilitar a janela não silencia o chip.
- `src/scc.rs`: cinco osciladores, quatro ondas assinadas de 32 bytes (canais 4/5 compartilham onda, com fases independentes), período 12 bits, volume 4 bits, habilitação. Registradores 80–8F repetidos em 90–9F, bloco A0–DF sem função no SCC original, E0–FF deformação. Períodos 0–8 congelam fase; saída de volume/onda é latched no avanço ou escrita de frequência. Deformação inclui frequência curta, reset de fase, proteção/rotação das ondas; ler registro de teste escreve FF via Cell para permitir efeitos de leitura na API imutável do Z80. Não implementar SCC+ por engano.
- Áudio: `Bus::advance_audio` avança PSG e SCC nos mesmos ciclos; `Bus::take_audio_samples` mistura e limita saída. Todos os frontends/exemplos agora consomem pelo Bus. Não consumir um chip diretamente durante emulação: buffers precisam ficar sincronizados. Reset reinicializa bancos e ambos os relógios/filas. Pico SCC é diagnóstico de síntese, não prova de fidelidade auditiva. Filtro, mix e aliasing aproximados; ruído analógico/barramento dos modos de teste não reproduzido.
- CLI `--mapper auto|plain|ascii8|ascii16|konami|konami-scc`, exige --cart se explícito não-auto. Exibe mapper resolvido. Menu Windows `Mapper (proximo cartucho)` seleciona override para próxima inserção; diálogo exibe seleção, título da janela exibe mapper ativo e PSG+SCC. Não altera cartucho atual até nova inserção/reset.

### Validação e artefatos

- Executável desktop de entrega: `target/v04/release/msx-lab.exe`. Usar diretório separado evita substituir versões antigas abertas. Não matar processo do usuário para compilar.
- 37 testes unitários (36 biblioteca + 1 CLI), com/sem frontend. Cobrem fronteiras e espelhos, bancos ausentes/wrap, detecção/override, gating por slot, reset e áudio SCC mesmo com janela desabilitada. Checks: fmt, Clippy todos os targets com warnings como erro, build release desktop.
- `examples/verify_mappers.rs`: gera quatro MegaROMs originais em memória, BIOS executa INIT Z80, seleciona slot/página, escreve registrador de banco, transfere marcador da ROM à RAM e verifica resultado. Repete após reset; SCC gera onda e desabilita janela antes de testar áudio. Passou com BIOS MSX1 e MSX2 locais.
- Regressão `verify_bios`: BASIC 1.0/2.1, PRINT, teclado, STICK/STRIG, SOUND e SCREEN 5–8 com LINE/PSET/PUT SPRITE passaram. `verify_cartridge` mantém testes de cartuchos simples.
- `smoke_game`: agora guarda capturas por nome/modelo/estágio (`title` quadro 900, `play` 1492, `later` 2100), envia Espaço, joystick A, Enter, direita+A e Espaço novamente. O roteiro não é certificação de gameplay. Capturas pretas intermediárias eram insuficientes: títulos/transições aguardavam teclado/tempo. Inspecionar série, não só uma imagem.
- ROMs extraídas dos ZIPs em `<acervo local antigo>\roms` somente para TEMP, com extração e execução na mesma invocação de shell (TEMP do sandbox é efêmero). Nenhuma ROM copiada ao projeto. Capturas locais ignoradas em `captures/`.

| Jogo (128 KiB cada) | Mapper | Evidência local / SHA-256 |
| --- | --- | --- |
| Gradius / Nemesis (J, sem a1) | Konami | Gameplay inspecionado MSX1/MSX2. `3210F8A0F2309DD4B9A89FC2B24D0F178CE4393A0A1F2854FBCE545C361261BC` |
| Maze of Galious (J) | Konami | Sala CASTLE e personagem inspecionados MSX1/MSX2. `420C42C18006EB5DBB25EFA5B83E340D740824C15A714929A945C0DB51F97280` |
| Parodius (J) | Konami SCC | Gameplay inspecionado MSX1/MSX2; pico SCC 0.181555 / 0.165040. `52FE4700C10F91167A5D2F0596772D1081E8D4D5B529C732B907C15B31170511` |
| Salamander (J) | Konami SCC | MSX1 exibiu abertura e inimigos na fase; MSX2 exibiu placar sem cenário no quadro 2100, validação manual pendente. Pico SCC 0.290238 / 0.294752. `EDBBBA820AC67D6A55B9DC5DA9309E45979936D5620C07D09793EFAF077E86B9` |

Nenhum jogo ASCII8/16 de fabricante foi testado: validação atual é unitária e com MegaROM original executada pela BIOS. Linux, controles USB físicos e fidelidade auditiva continuam pendentes. Não alegar compatibilidade total dos jogos pela existência de uma captura.

### Próximos passos

1. Teste humano da v0.4: títulos maiores, som SCC e menu de mapper; investigar apresentação de Salamander no MSX2 com sequência manual de início e capturas ao longo do tempo.
2. Melhorar timing/status/render por linha do VDP e compatibilidade observada nos jogos; comparar com hardware ou emulador de referência. Mantêm-se limites de CPU/VDP/RTC descritos no README.
3. Validar jogos ASCII reais, Linux e controles USB. Depois disco/fita para SAVE/LOAD, SRAM e outros mappers conforme prioridade do usuário.

Referências de comportamento, sem importar código GPL: [openMSX mappers](https://github.com/openMSX/openMSX/tree/master/src/memory), [SCC](https://github.com/openMSX/openMSX/blob/master/src/sound/SCC.cc). Implementação Rust própria. Consultar especialmente RomKonami + RomBlocks para bancos ausentes e SCC::readWave para clock de rotação nos modos de teste.

## Histórico — v0.3.0 (31/10/2026)

O usuário aprovou “Z80 + cartuchos simples + joystick” com “execute!” e “continue”. Implementado:

- iz80 removido; dependência z80 2.0.0 (MIT), com adaptador próprio src/cpu.rs. Z80_io exige port_in com &self; adaptador usa RefCell temporário para efeitos de leitura das portas sem unsafe próprio. Memory peek é imutável.
- O adaptador reconhece INT antes da próxima instrução. Na configuração MSX o barramento fornece FF: IM0/IM1 saltam 0038h (13 ciclos); IM2 usa I:FF e vetor de 16 bits (19 ciclos). Não usar cegamente assert_irq do upstream: ele cobra 11 ciclos extras além do opcode em IM0. O atraso EI precisa do estado inhibit_irq porque o upstream consulta IRQ no fim do passo, enquanto nosso adaptador consulta no início. Testes cobrem EI, DI, HALT, RETI, pilha/ciclos e wrap do vetor IM2.
- src/cartridge.rs: AB no início, 16/32 KiB, mapeamento 4000h–BFFFh no slot primário 1, espelhamento 16 KiB em 8000h. Rejeita tamanhos/layouts não implementados. CLI --cart exige --rom; menu exige BIOS carregada. Inserção/ejeção faz reset; reset mantém cartucho. Carregar outra BIOS/demo remove cartucho. Erros/cancelamento não trocam máquina.
- src/joystick.rs e Bus: 2 joysticks, 6 entradas ativas em zero, R15 bit6 seleciona porta; pinos de saída dos gatilhos são combinados com inputs. Setas + Z/X emulam porta 1; F10/--no-joystick-keys desativam. Teclas continuam na matriz normal. Direções opostas cancelam.
- src/gamepad.rs: Gilrs 0.11.2 opcional no feature desktop, duas portas, D-pad/analógico esquerdo com zona morta 0.35, botões South/East. Mantém porta de controle sobrevivente, limpa desconexão/foco/pausa. --no-gamepad e --list-gamepads. Nenhum controle físico conectado nesta sessão; enumeração inicializou sem erro, botões/hotplug reais não validados.
- examples/verify_cartridge.rs gera cartucho próprio em memória, testa INIT pela BIOS, leitura de joystick em código Z80, reset e ejeção nos dois modelos e tamanhos. verify_bios agora testa STICK(1)/STRIG(1) e mantém regressão de vídeo/PSG. smoke_game faz captura após estímulos de joystick para inspeção humana.

Validação: 28 testes unitários passaram com e sem frontend; Clippy sem warnings. Boots MSX BASIC 1.0/2.1, vídeo MSX2 e PSG permaneceram corretos após troca de CPU. Cartuchos próprios de 16/32 KiB passaram nos dois modelos. Build desktop: target/v03/release/msx-lab.exe; não sobrescrever executáveis anteriores abertos.

Jogos locais em <acervo local antigo>\roms: ZIPs foram abertos para extrair ROMs apenas no TEMP do processo, sem copiar ROMs ao projeto. TEMP do sandbox é efêmero por invocação: extrair e executar o teste na mesma chamada. Exerion 16 KiB (SHA256 74ED991E243B69C06A45DA28D1255AA3F07E96DE24F74EF55D0C669D7FC33408) iniciou título em MSX1 e entrou em partida após joystick 1 A; captura de gameplay inspecionada. The Castle 32 KiB (SHA256 B4678F81E6B9E03F59F1FEF8CD0488E3BB524143285364CE69EC02FFF1CCE828) chegou à apresentação em MSX2; partida completa não validada. Artefatos ignorados em captures/exerion-title.png, exerion16-play.png, castle-title.png, castle32-play.png. Não confundir esses smoke tests com compatibilidade plena.

Próximos passos: mappers ASCII8/16 e Konami/SCC, suporte a mais layouts ROM, testes USB físicos e Linux; depois disco/fita. Limitações de vídeo/timing/RTC da v0.2 continuam. ZIP não é aceito diretamente no loader: usuário extrai .ROM antes de carregar.

## Histórico — v0.2.0

Atualizado em 31/10/2026, versão 0.2.0. Projeto em `msx-lab/`, separado de `retro-basic/` (interpretador, este sim publicado no GitHub). Não há repositório próprio nem publicação remota do emulador. Evitar o Git do diretório pai, que pertence a outro trabalho.

## Objetivo e decisões

O usuário quer nostalgia com emulação real de Z80 + BIOS MSX, CLI Linux/Windows e menu nativo no Windows. Confirmou boot MSX1 na v0.1 e testes manuais (“testes ok”), autorizou sprites/PSG e acrescentou explicitamente: “soca emulação de MSX2 tb”. Autorizou procurar ROMs em `<acervo local antigo>\bios`.

Preservar MSX1 como padrão. MSX2 é configuração genérica de 128 KiB RAM mapper + 128 KiB VRAM; BIOS 32 KiB no slot 0, slot 3 expandido, SUB-ROM 16 KiB em 3-0, RAM em 3-3. FFFF lê o complemento do registro secundário quando slot primário 3 ocupa a página 3. Portas FC–FF selecionam bancos RAM.

Sem simulação de comandos BASIC no host: BIOS executa no iz80. Demo é código Z80 original, não prova compatibilidade de jogos. Manter limitações explícitas no README. Não copiar ROMs para o projeto.

## Arquitetura

- `src/lib.rs`: seleção Model, CPU e avanço de ciclos/periféricos; HALT continua avançando tempo.
- `src/bus.rs`: slots, RAM mapper, teclado/PPI, portas VDP/PSG e registros mínimos RTC.
- `src/vdp.rs`: TMS9918/V9938, registradores, paleta, VRAM física, render de texto/padrões/bitmap; SCREEN 7/8 transformam endereços lógicos em bancos intercalados.
- `src/vdp/commands.rs`: operações bitmap e transferências CPU com CE/TR. Blocos são imediatos; timing e efeitos finais sobre coordenadas incompletos.
- `src/vdp/sprites.rs`: modo 1/2, tamanho/ampliação, prioridades, CC/IC, colisões e overflow. Avaliação por quadro; coordenadas de colisão ausentes.
- `src/psg.rs`: tom, ruído LFSR, envelopes, saída mono 48 kHz. Avança por ciclos CPU, mantendo escritas PSG dentro do quadro. Buffer limitado a 1 segundo se não consumido.
- `src/audio.rs`: CPAL, buffer limitado, reamostragem simples, continuidade sem dispositivo; mudo/pausa descartam áudio. 2x acelera também o tom.
- `src/desktop.rs`: minifb, menu Windows BIOS+EXT atômico, F6/F7/F8/F9/F12; modos largos duplicam linhas na apresentação. Pause é STOP; Ctrl+Pause interrompe BASIC.
- `examples/verify_bios.rs`: validação com arquivos fornecidos em argumentos. Digita via matriz de teclado, captura PPM, verifica modos/pixels/ondas; não embute ROM nem modifica memória para saltar o boot.

## ROMs locais e evidências

Arquivos permanecem no diretório fornecido pelo usuário. SHA-256:

| Arquivo | Bytes | SHA-256 |
| --- | --- | --- |
| MSX.ROM | 32768 | 999564A371DD2FDF7FBE8D853E82A68D557C27B7D87417639B2FA17704B83F78 |
| MSX2.ROM | 32768 | 4BC4AE85CA5F28246CD3E7B7E017D298DDD375603657F84EF2C7954BC2D9B919 |
| MSX2EXT.ROM | 16384 | 6C6F421A10C428D960B7ECC990F99AF1C638147F747BDDCA7B0BF0E2AB738300 |

O par MSX2 chegou ao prompt MSX BASIC version 2.1, copyright 1986. PRINT 2+2 via teclado exibiu 4. WIDTH 80 ativou 512 pontos. Programas BASIC numerados passaram por SCREEN 5, 6, 7 e 8 com LINE preenchido, PSET e PUT SPRITE; pixels verificados e capturados. Ctrl+STOP interrompeu o loop entre os casos. SOUND produziu amostras não nulas e registradores compatíveis com o comando. PLAY foi executado, mas não há comparação de melodia/envelope com hardware.

Observação: comandos gráficos imediatos podem voltar ao modo de texto ao retornar ao prompt; usar programa com loop para capturar a tela gráfica. Não é defeito do VDP. O helper usa layout internacional destas ROMs.

Artefatos ignorados: `captures/msx2-boot.ppm`, `msx2-text80.ppm`, `msx2-screen5.ppm` até `msx2-screen8.ppm`, `msx1-boot.ppm`. Capturas não entram no Git.

Checks v0.2: 21 testes unitários (20 core + 1 CLI), com e sem frontend, além do exemplo com ROMs locais. Compilação/Clippy no Windows; conclusão dos checks/GUI registrada ao fim. Linux ainda não compilado. Clippy --fix precisou execução fora do sandbox porque Cargo utiliza socket local. Alguns builds incrementais avisaram sobre fallback de hard links para cópias, sem falha de testes.

Usar `--target-dir target/v02` para a entrega desktop: executáveis antigos em `target/release` ou `target/current/release` podem estar abertos pelo usuário. Não encerrar esses processos para recompilar. Compilar com features padrão antes de entregar, pois o mesmo diretório pode conter um build headless.

## Pendências prioritárias

1. iz80 0.5.1: IM0/IM2 ausentes, podem causar panic. Avaliar substituição ou completar com suíte CPU antes de cartuchos/jogos.
2. Loader de cartuchos/mappers; disco/fita e SAVE/LOAD futuros. FMPAC.ROM e DISK.ROM encontrados não foram carregados.
3. Timing fiel do V9938, comandos assíncronos, efeitos por linha, status/posição de colisões, blink/interlace/bordas, máscaras menos usuais de tabelas. RTC só armazena registradores, sem relógio real/persistência.
4. Comparação visual/sonora com openMSX ou hardware; teste PLAY/envelope e mais BIOS. Onda não nula não prova fidelidade auditiva.
5. Build e integração Linux; layouts regionais/joystick. MSX2+ e melhorias opcionais fora desta versão.

Não publicar nem criar remoto deste emulador sem instrução específica. O pedido anterior de GitHub foi atendido para Retro BASIC, não para MSX Lab.


## Conclusão da validação Windows

- cargo fmt --check e cargo clippy --all-targets -- -D warnings passaram (Clippy final com CARGO_INCREMENTAL=0 para evitar avisos do cache).
- cargo test e cargo test --no-default-features: 21 testes passaram em cada configuração.
- cargo build --release --target-dir target/v02 passou com frontend e CPAL.
- Integração MSX.ROM: MSX BASIC 1.0, 28815 bytes livres, PRINT 2+2 = 4 e SOUND com onda não nula; regressão aprovada.
- Integração MSX2: SCREEN 5–8, LINE/PSET/PUT SPRITE, WIDTH 80 e áudio passaram. Capturas de texto 80 e SCREEN 7 foram inspecionadas visualmente.
- Interface real: demo MSX1 exibiu sprite; CPAL abriu dispositivo/stream (título PSG). Menu Abrir MSX2 apresentou os dois diálogos, carregou os arquivos e chegou visualmente a MSX BASIC 2.1 / Ok. Nenhuma avaliação auditiva humana realizada.
- Executável entregue: target/v02/release/msx-lab.exe. Janela deixada aberta no BASIC MSX2 para o usuário. Screenshot local: captures/msx2-window.png.

## Fechamento v0.3

cargo fmt --check, cargo clippy --all-targets -- -D warnings e build release target/v03 concluídos sem erros. 28 testes passaram nas configurações desktop/headless. Os exemplos com BIOS executaram STICK/STRIG e os cartuchos originais em ambos os modelos; Exerion foi inspecionado em partida e The Castle na apresentação. O backend Gilrs retornou 'Nenhum controle conectado'. A janela v0.3 foi iniciada e o título confirmou versão, PSG e JOY teclas ON; a automação detectou interação do usuário, portanto não avançou em testes de menus/teclas nem fechou a janela. Não declarar teste físico USB nem teste interativo completo de inserção/ejeção pelo menu; o fluxo de core/CLI está validado. Nenhum remoto criado/publicado.
