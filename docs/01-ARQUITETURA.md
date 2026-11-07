# Arquitetura do MSX Lab

O Z80 executa as instruções da BIOS, do BASIC e dos cartuchos. A biblioteca Rust fornece a máquina emulada. O binário escolhe a configuração e conduz essa mesma máquina em uma janela ou em modo headless.

```mermaid
flowchart TD
    CLI["main.rs · argumentos e perfil de BIOS"] --> Headless["Execução headless"]
    CLI --> Desktop["desktop.rs · menus, teclado e controles"]
    Headless --> Machine["Emulator::frame"]
    Desktop --> Machine
    Machine --> CPU["cpu.rs · Z80 e interrupções"]
    CPU <-->|"memória e portas"| Bus["bus.rs · slots e periféricos"]
    Bus --> Memory["BIOS, SUB-ROM e RAM física"]
    Bus --> Cart["cartridge.rs · ROM, mapper e SCC"]
    Bus --> VDP["vdp.rs · VRAM, linhas e sprites"]
    Bus --> PSG["psg.rs · áudio e leitura de joystick"]
    VDP -->|"IRQ"| Machine
    Bus -->|"amostras PSG + SCC"| Audio["audio.rs · saída desktop"]
    Desktop --> Lab["ram_window.rs · RAM Lab"]
    Lab -->|"acesso físico entre quadros"| Bus
```

## Um quadro de emulação

Em `src/lib.rs`, `Emulator::frame` calcula o próximo limite de ciclos. Antes de cada instrução, entrega à CPU o estado da interrupção do VDP. A CPU lê e escreve pelo barramento. Os ciclos consumidos avançam o vídeo e os dois geradores de som, inclusive quando a CPU entra em HALT. Isso permite que uma interrupção de linha acorde a CPU durante o quadro.

O adaptador em `src/cpu.rs` implementa o reconhecimento da interrupção entre instruções. O valor FF no barramento leva IM0 a RST 38h. IM2 usa a tabela de vetores. O atraso após EI protege a instrução seguinte.

## Memória e cartuchos

| Recurso | MSX1 | MSX2 |
| --- | --- | --- |
| BIOS no slot primário 0 | 32 KiB | 32 KiB mais SUB-ROM de 16 KiB no subslot 3-0 |
| RAM principal | 64 KiB no slot 3 | 128 KiB no subslot 3-3, em oito segmentos de 16 KiB |
| Vídeo | TMS9918 com 16 KiB de VRAM | V9938 com 128 KiB de VRAM |
| Cartucho | Slot primário 1 | Slot primário 1 |

O Z80 vê quatro páginas de 16 KiB. No MSX2, as portas FC–FF selecionam o segmento de RAM de cada página. FFFFh pode representar o registrador de subslot. A leitura de um endereço da CPU depende dos slots e bancos ativos.

Em `src/cartridge.rs`, os mappers suportados são simples, ASCII8, ASCII16, Konami e Konami SCC. A detecção automática usa o tamanho e os padrões de escrita encontrados na ROM. A CLI e o menu permitem seleção manual. A inserção ou ejeção de um cartucho válido reinicia CPU e periféricos.

## Imagem e som

O VDP captura cada linha com os registradores, paleta e VRAM vigentes naquele instante. Jogos podem mudar a página de vídeo entre o placar e o cenário. Para exibir ou salvar a imagem, consuma `render()` e `output_dimensions()` juntos. `render_snapshot()` e `dimensions()` servem ao diagnóstico instantâneo. As operações bitmap ficam em `src/vdp/commands.rs` e a avaliação dos sprites em `src/vdp/sprites.rs`.

O PSG gera tom, ruído e envelope. Cartuchos compatíveis acrescentam os cinco canais do SCC. `Bus::advance_audio` avança os dois pelos mesmos ciclos e `Bus::take_audio_samples` entrega a mistura a 48 kHz. A interface usa CPAL para a saída. Nos testes headless, a síntese continua disponível para verificar amostras.

## Ferramentas e configuração

- `src/ram_search.rs` guarda uma captura da RAM física e os offsets candidatos. Cada filtro compara valores, refina a lista e atualiza a base. A janela em `src/ram_window.rs` lê ou grava bytes entre quadros. Fechar a janela preserva a busca. Uma troca de máquina ou um reset invalida a captura.
- `src/settings.rs` guarda no INI o último modelo, a BIOS de MSX1 e o par de MSX2. Os perfis são gravados após carregamento válido. `--config` escolhe outro arquivo e `--demo` inicia a demo da execução atual.
- `src/desktop.rs` usa minifb para vídeo e menus, `src/gamepad.rs` usa Gilrs e a matriz de teclado chega ao barramento. Na ausência do frontend, CPU, memória, vídeo, síntese e busca de RAM continuam disponíveis na biblioteca.
