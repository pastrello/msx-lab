# Compilação e verificação da entrega

Use um toolchain Rust com suporte à edição 2024. Execute os comandos na pasta que contém `Cargo.toml`. O arquivo `Cargo.lock` fixa as dependências usadas nesta versão. A demo inicial permite verificar a instalação antes de configurar BIOS externas.

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --no-default-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo run --locked --no-default-features -- --demo --headless --frames 5
```

## Gerar os dois executáveis Windows

```powershell
cargo build --locked --release --target-dir target/gui
cargo build --locked --release --features console --target-dir target/console
```

O primeiro gera `target/gui/release/msx-lab.exe` para duplo clique. O segundo gera `target/console/release/msx-lab.exe`. Na pasta de entrega, use o nome `msx-lab-console.exe` para a segunda variante. Feche os binários que for substituir e conserve o `msx-lab.ini` existente.

## Reproduzir um problema

1. Registre a versão, o modelo da máquina, o mapper e o momento da falha. Para jogos, anote a identificação da ROM e os passos desde o boot.
2. Use `examples/verify_bios.rs` para o boot e rotinas de BIOS, `verify_cartridge.rs` para cartuchos simples e `verify_mappers.rs` para MegaROMs. Os dois últimos geram os cartuchos de teste em memória.
3. Para problemas visuais, `examples/smoke_game.rs` aceita `--extra-frames N` e grava capturas a intervalos de 60 quadros adicionais. `verify_salamander.rs` reproduz o roteiro de continuação com F5 no MSX2. Compare vários quadros, especialmente nas transições entre vidas.

```sh
cargo run --release --locked --no-default-features --example verify_bios -- caminho/MSX2.ROM caminho/MSX2EXT.ROM
cargo run --release --locked --no-default-features --example verify_salamander -- caminho/MSX2.ROM caminho/Salamander.ROM caminho/MSX2EXT.ROM
```

As capturas ficam em `captures/`. No Windows, execute `scripts/convert.ps1` na raiz do projeto para converter PPM em PNG. BIOS, cartuchos comerciais e caminhos da instalação ficam na máquina de quem faz a verificação. O histórico identifica o modelo e as ROMs usados nas verificações anteriores.
