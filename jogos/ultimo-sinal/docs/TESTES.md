# Verificação reproduzível

## Montagem

Na raiz do jogo, executar `./build.ps1` (Windows) ou `sh build.sh` (Linux). Resultado esperado: zero erros/avisos, ROM de 16.384 bytes com cabeçalho AB e símbolos em build/symbols.txt.

## Integração com o MSX Lab

Pré-requisitos: Rust/Cargo e checkout do MSX Lab como pasta vizinha chamada `Emulador MSX`. O path em tools/verify/Cargo.toml aponta para essa pasta. O verificador desabilita o frontend; a compilação da ROM não requer Rust.

Não copiar BIOS para o Git. Passe os caminhos de suas próprias ROMs:

```powershell
cargo run --release --manifest-path tools/verify/Cargo.toml -- build/ultimo-sinal.rom "CAMINHO/MSX.ROM" build/msx1
cargo run --release --manifest-path tools/verify/Cargo.toml -- build/ultimo-sinal.rom "CAMINHO/MSX2.ROM" build/msx2 "CAMINHO/MSX2EXT.ROM"
cargo fmt --manifest-path tools/verify/Cargo.toml --check
cargo clippy --manifest-path tools/verify/Cargo.toml -- -D warnings
```

Verifica:
- Boot do cartucho pela BIOS, marcador em C000, SCREEN 2 e título.
- Início por A, movimento por joystick e teclado, clamp na borda esquerda.
- Rolagem do terreno, produção de amostras PSG, bomba por botão B.
- Colisão de tiro com inimigo e bomba com alvo terrestre, com pontuação.
- Quatro ciclos de derrota/reinício e restauração das três vidas.
- Partida completa com movimento normal até a tela de vitória, seguida de reinício.

Os cenários de colisão/derrota usam posições controladas por escrita na RAM. Não representam uma partida inteiramente jogada pelo verificador. A checagem de áudio detecta amostras não nulas, não avalia qualidade auditiva.

Capturas: build/msx1-title.ppm, build/msx1-game.ppm, build/msx1-end.ppm, equivalentes MSX2. As PNGs incluídas na entrega foram convertidas desses quadros para inspeção visual.

## Resultado da 0.1.0 (2026-11-11)

MSX1 e MSX2 passaram no Windows com o núcleo MSX Lab 0.8.2. Montagem sem avisos; formatação e Clippy do verificador passaram. Capturas inspecionadas. Linux/openMSX/MSX real não testados. Isso não comprova compatibilidade geral do emulador.

## Teste manual sugerido

Abrir jogar.cmd, iniciar com A/Espaço, mover, segurar A para atirar e usar B/X alinhado aos alvos vermelhos no chão. Conferir derrota, reinício e conclusão. Esc/Menu abre a pausa do MSX Lab, não faz parte da ROM. A ROM não oferece pausa própria nesta versão.
