# Retomada do MSX Lab

**Versão de referência 0.5.2.** O emulador executa BIOS e cartuchos de MSX1 e MSX2 em Rust. A entrega Windows de 03/11/2026 tem dois executáveis. `msx-lab.exe` abre a interface gráfica e `msx-lab-console.exe` também oferece saída no terminal. Ambos carregam o mesmo `msx-lab.ini`. Esta cópia no GitHub reúne os fontes e a memória técnica da entrega.

Para retomar em outra máquina, clone o repositório, execute a demo e rode a suíte com e sem frontend. A demo é gerada pelo projeto. Para iniciar o BASIC original ou um jogo, configure suas próprias ROMs. Os comandos estão no [roteiro de compilação](docs/07-COMPILACAO.md).

## Decisões que explicam a versão atual

| Versão | Decisão | Consequência para a manutenção |
| --- | --- | --- |
| 0.2 | Adotar uma configuração MSX2 com BIOS principal, SUB-ROM, RAM e VRAM de 128 KiB cada | Slots e bancos fazem parte do comportamento observado pela BIOS. |
| 0.3 | Usar o núcleo Z80 com um adaptador de interrupções MSX | Ao alterar a CPU, verificar atraso após EI, IM0/1/2 e avanço dos periféricos em HALT. |
| 0.4 | Implementar MegaROMs, seleção de mapper e áudio SCC | Manter a escolha manual do mapper para ROMs ambíguas e consumir PSG e SCC pelo barramento. |
| 0.4.1 | Capturar o vídeo por linha e corrigir interrupções horizontais | Zanac Ex e Xevious usam estados distintos do VDP durante o mesmo quadro. |
| 0.5.0 | Acrescentar o RAM Lab na tecla F11 | A busca usa endereços físicos estáveis mesmo quando o MSX2 troca o banco visível. |
| 0.5.1 | Salvar caminhos de BIOS por modelo | Cancelar uma seleção preserva o perfil válido. A BIOS principal e a EXT do MSX2 formam um par. |
| 0.5.2 | Separar os subsistemas Windows gráfico e console na compilação | O duplo clique abre o jogo. Scripts usam a variante console para receber saída e código de retorno. |

## O que já foi demonstrado

- **CPU e BIOS.** O histórico registra boot em MSX BASIC 1.0 e 2.1. Os testes com BIOS exercitaram teclado, impressão, joystick e som. No MSX2 também foram verificadas 80 colunas e rotinas gráficas em SCREEN 5–8.
- **Jogos.** O usuário confirmou a correção visual de Zanac Ex e Xevious. Em Salamander, um quadro escuro com o placar parecia uma falha de vídeo. Uma sequência mais longa mostrou a nave reaparecendo após a perda de vida. O roteiro alcançou Game Over, continuação com F5, deslocamento, tiros e geração de amostras SCC em 4.128 quadros.
- **Entrega Windows.** A validação da 0.5.2 registrou 47 testes com desktop e 46 sem frontend. O subsistema PE dos dois executáveis e a execução headless pela CLI foram conferidos. Os boots com BIOS salvas produziram a mesma imagem que os boots com caminhos explícitos nos dois modelos.

Em 07/11/2026, a preparação do repositório reproduziu no Windows a compilação dos executáveis gráfico e console a partir dos fontes reunidos aqui, com o lockfile da 0.5.2. Passaram 47 testes com frontend, 46 sem frontend, a formatação e o Clippy. A demo headless completou cinco quadros pela variante console.

## Verificações em aberto

O fluxo completo de cliques do RAM Lab ainda pede teste interativo. Um roteiro curto é iniciar uma busca antes de perder uma vida, aplicar **Diminuiu 1** após cada perda, editar um candidato e conferir a consequência no jogo. O teste automatizado já cobre a filtragem e a escrita do byte.

Também estão em aberto a compilação em Linux, um teste com controle USB físico e a comparação do áudio com hardware. O VDP tem aproximações de timing, especialmente durante comandos de bloco. Disco, fita, SRAM, SCC+ e save states são possibilidades futuras. A implementação de SAVE/LOAD da BIOS depende de um dispositivo de armazenamento emulado.

Ao fechar uma alteração, registre aqui a versão, o comportamento reproduzido, o que foi testado e a próxima verificação pendente. Para investigar regressões, os cenários, hashes de ROM e limites de cada validação estão no [histórico técnico](docs/CONTEXTO.md).
