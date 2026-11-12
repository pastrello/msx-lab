# Último Sinal

**Projeto pausado a pedido do usuário em 11/11/2026, na versão 0.1.0.** O protótipo foi aprovado pelo usuário. Para retomar, comece por [CONTEXTO.md](CONTEXTO.md) e pelo [roteiro de retomada](docs/RETOMADA.md). Nenhuma nova funcionalidade deve ser iniciada até novo pedido.

Cópia de preservação no GitHub: [pastrello/msx-lab → jogos/ultimo-sinal](https://github.com/pastrello/msx-lab/tree/main/jogos/ultimo-sinal). A pasta local continua independente; veja no roteiro como recuperar a organização esperada pelos scripts.

Protótipo 0.1.0 de um jogo de tiro vertical de ficção científica para MSX. Projeto independente do MSX Lab, com uma ROM própria de 16 KiB.

Uma colônia de terraformação deixou de responder. Sobrevoe a costa e siga o último sinal do transmissor, entre máquinas humanas e estruturas alienígenas.

## Jogar no Windows

Abra `jogar.cmd` com dois cliques. Ele procura o MSX Lab na pasta vizinha `Emulador MSX` e usa as BIOS já configuradas. O launcher copia essa configuração para `build/msx-lab.ini` na primeira execução; as preferências do emulador principal são preservadas.

Ou abra `build/ultimo-sinal.rom` pelo menu de cartucho do emulador.

| Ação | Teclado | Joystick 1 / Xbox no MSX Lab |
|---|---|---|
| Mover | Setas | Direcional / analógico |
| Iniciar / tiro aéreo | Espaço ou Z | Botão A |
| Bomba contra alvo terrestre | X | Botão B |
| Pausa / menu do emulador | Esc | Menu/Start |

Na ROM há três vidas, tiro contínuo enquanto A fica pressionado, bombas, inimigos aéreos, alvos terrestres vermelhos, pontuação e reinício após derrota/vitória. Sobreviva a 1.800 atualizações para localizar o sinal. O protótipo usa rolagem em passos de 8 pixels; ainda não há chefe nem música. Os inimigos causam dano por contato.

## Compilar

Usa **Assembly Z80 + SjASMPlus 1.24.0**. Rust é utilizado apenas pelo verificador opcional; o jogo não depende de Rust nem de extensões do MSX Lab.

Windows:
```powershell
.\build.ps1
# Alternativa para compilador em outro local:
.\build.ps1 -Assembler 'C:\ferramentas\sjasmplus.exe'
```

Linux (SjASMPlus no PATH):
```sh
sh build.sh
msx-lab --rom /caminho/MSX.ROM --cart build/ultimo-sinal.rom
```

O build escreve a ROM e os símbolos em `build/`. O compilador Windows já está instalado localmente em `tools/sjasmplus/`; não faz parte do código versionado. Para outra máquina, obtenha-o na [distribuição oficial](https://github.com/z00m128/sjasmplus/releases/tag/v1.24.0), extraia em `tools/sjasmplus/` ou defina `SJASMPLUS`. Não há downloads automáticos ao compilar.

## Organização

```text
Ultimo Sinal/
  src/main.asm          inicialização, controles e lógica
  assets/graphics.asm   fonte, tiles, sprites e mapa originais
  docs/CONCEITO.md      cenário e direção do jogo
  docs/ARQUITETURA.md   hardware, mapa de memória e fluxo
  docs/TESTES.md        como repetir a verificação
  tools/verify/         verificador opcional com o núcleo do MSX Lab
  tools/sjasmplus/      ferramenta local, ignorada pelo Git
  build/                ROM, símbolos e capturas, ignorados pelo Git
  CONTEXTO.md            ponto de retomada
  AGENTS.md             orientações para futuras sessões
```

Alvo: MSX1, Z80, SCREEN 2 (256×192, 16 cores), sprites de 16×16 e PSG. Compatibilidade com MSX2 via BIOS. Sem mapper, disco, SCC ou recursos exclusivos do emulador. Validação inicial em Windows usando o núcleo MSX Lab; hardware real, openMSX e Linux ainda não foram testados.

Fontes e gráficos originais sob licença MIT. Nenhuma BIOS ou ROM de terceiros é incluída. Referências e limites estão em [docs/CONCEITO.md](docs/CONCEITO.md).
