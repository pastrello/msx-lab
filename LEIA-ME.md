# MSX Lab 0.5.2

Abra `msx-lab.exe`: somente a janela do emulador, sem console. Na primeira execução, selecione sua BIOS no menu Maquina. As próximas execuções usam o último modelo salvo.

- **Maquina → Usar BIOS salva MSX1/MSX2** troca de modelo sem pedir arquivos.
- **Maquina → Inserir cartucho ROM** abre o jogo.
- **Configurar / abrir BIOS** permite substituir os caminhos salvos.
- **F11** abre o editor/buscador de RAM; **F6** pausa/retoma.

Mantenha `msx-lab.ini` junto do executável. Ele guarda os caminhos locais das BIOS. Se mover as ROMs, configure-as novamente no menu. Ao atualizar o executável, preserve esse arquivo.

Para terminal/scripts e mensagens de diagnóstico, use `msx-lab-console.exe`, por exemplo: `msx-lab-console.exe --machine msx2 --cart "caminho\JOGO.rom"`. Ambos usam o mesmo `msx-lab.ini`. `--demo` abre a demonstração original; `--config CAMINHO` usa outro arquivo de configuração.

Para compilar e retomar o desenvolvimento, leia o [README](README.md) e o [contexto atual](CONTEXTO.md).
