# Retomar o Último Sinal

## Registro do congelamento

Data: 11/11/2026. Versão: 0.1.0. O usuário aprovou o protótipo e pediu para pausar o jogo, preservar a memória na pasta local e publicar código e documentação numa subpasta do GitHub. Nenhum desenvolvimento de funcionalidades está em andamento.

O ponto funcional é o commit local `741bca2aa55254648c3410a34bc4be233bbf9c2c`. O congelamento altera somente documentação. Nave, controles, tiros, bombas, costa, colisões, pontos, vidas, áudio PSG e telas de final permanecem inalterados.

## Onde estão os dados

- Pasta de trabalho independente: `C:\Users\pastrello\Documents\ChatGPT\Ultimo Sinal`.
- Emulador usado nos testes: pasta vizinha `Emulador MSX`, versão local 0.8.2.
- Cópia de preservação: [pastrello/msx-lab/jogos/ultimo-sinal](https://github.com/pastrello/msx-lab/tree/main/jogos/ultimo-sinal).
- A pasta local tem Git próprio. A subpasta no GitHub pertence ao histórico do repositório do emulador e contém uma cópia dos arquivos do jogo; não é submodule, nem um remoto configurado para fazer push direto do Git local do jogo.
- Ao retomar, escolher uma pasta de trabalho e transportar mudanças de forma explícita. Não usar `git push` do jogo para substituir a raiz do repositório MSX Lab.

Na consulta feita para este congelamento, o repositório GitHub estava **privado** e o emulador remoto na **0.5.2** (commit `c6b41372c187e18188197ac1f3ad89159fa14c0c`). A cópia do jogo não atualiza o emulador remoto para 0.8.2. O teste Rust depende da API da versão local 0.8.2; não presumir que rodará na 0.5.2 sem adaptação. A ROM em Assembly é independente dessa ferramenta de teste.

## Recuperar em outra máquina

1. Obter o repositório `pastrello/msx-lab` e copiar o conteúdo de `jogos/ultimo-sinal` para uma pasta independente chamada `Ultimo Sinal`. Não copiar o `.git` do emulador para dentro dela.
2. Para usar os scripts sem ajustes, deixar o MSX Lab em uma pasta vizinha chamada `Emulador MSX`. O launcher espera `Emulador MSX/msx-lab.exe`; `tools/verify/Cargo.toml` espera os fontes em `../../../Emulador MSX`, relativos ao manifesto.
3. Instalar SjASMPlus 1.24.0, conforme README.md. Os executáveis do compilador não são publicados. Para compilar o jogo, não são necessários Rust nem os fontes do emulador.
4. Na pasta do jogo, executar `./build.ps1` no Windows ou `sh build.sh` no Linux. Em seguida, abrir a ROM gerada em um emulador MSX com BIOS própria.
5. Para o launcher Windows com outro caminho de emulador, usar `./jogar.ps1 -Emulator 'CAMINHO/msx-lab.exe'`. Se ainda não houver BIOS configurada, informar `-Machine msx1 -Bios 'CAMINHO/MSX.ROM'`. O duplo clique em jogar.cmd usa a organização local original.
6. Para repetir a verificação automatizada, disponibilizar os fontes MSX Lab 0.8.2 compatíveis e seguir docs/TESTES.md. O Rust é opcional e serve somente ao verificador.

Também é possível montar a ROM diretamente dentro da subpasta clonada: os scripts de build usam caminhos relativos à própria pasta. Apenas o launcher e o verificador esperam a organização de pastas vizinhas descrita acima.

## O que foi preservado

Fontes, gráficos originais, scripts, licença MIT, manifesto/lockfile do verificador e documentos. BIOS, ROMs de jogos comerciais, ferramentas baixadas, configuração local, capturas e diretório build não entram nesta publicação. A ROM própria pode ser regenerada a partir dos fontes.

ROM esperada: 16.384 bytes, SHA-256 `A9487ECE6A62E84408D911E001413E4A64ED30D09FCDA562E7BDCF6DD0F7C1AF`.

O protótipo foi testado no Windows, com BIOS MSX1 e MSX2 no MSX Lab 0.8.2. Build sem erros/avisos, controles, rolagem, PSG, colisões, reinícios e missão completa verificados. Colisões/derrotas nos testes usam fixtures na RAM. Não houve novo teste de jogabilidade para este congelamento documental. Linux, openMSX e hardware real continuam pendentes.

## Ordem de leitura e próxima decisão

Ler CONTEXTO.md → docs/CONCEITO.md → docs/ARQUITETURA.md → docs/TESTES.md. Primeiro reproduzir o protótipo sem mudanças e verificar o hash; depois conversar com o usuário sobre retomar a primeira fase.

Próximo incremento proposto: ondas roteirizadas, tiros inimigos e chefe hangar. Depois mira de bomba, explosões, arte definitiva e música PSG. Ainda não implementados. Manter MSX1 padrão e respeitar quatro sprites por linha; não depender de hardware expandido do emulador.
