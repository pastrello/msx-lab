# Continuidade do MSX Lab

Leia README.md, CONTEXTO.md e docs/01-ARQUITETURA.md antes de alterar o projeto. O histórico detalhado fica em docs/CONTEXTO.md. Este é um emulador MSX1/MSX2 experimental separado do Retro BASIC; não misturar fontes nem histórico dos projetos.

- Responder ao usuário em português e com concisão.
- CLI é obrigatória; menu Windows complementa a CLI. Preservar build sem frontend via --no-default-features.
- Linux e Windows são alvos; declarar validação apenas onde foi efetivamente executada.
- Separar CPU/barramento/VDP do frontend. Não substituir comportamento de hardware por interpretações de comandos BASIC.
- Não incluir ROMs de fabricantes ou jogos no Git. Demo própria é o teste inicial, não evidência de compatibilidade geral.
- Manter o núcleo fiel como prioridade. Filtros, áudio aprimorado e hardware expandido são opções futuras, desativadas por padrão.
- Preferir melhorias pequenas verificáveis. Rodar cargo fmt --check, cargo test, cargo clippy --all-targets -- -D warnings, cargo test --no-default-features e cargo build --release após alterações relevantes.
- CPU atual: z80 2.0.0 + src/cpu.rs. O adaptador trata INT entre instruções e atraso EI; não remover isso sem testes. A versão anterior usava iz80, removido na v0.3.
- Cartuchos atuais: simples, ASCII8/16, Konami e Konami SCC no slot 1. Auto é heurística, com override CLI/menu; sem SRAM/SCC+. Preservar testes de bancos/espelhos e gating por slot. Consumir áudio via Bus::take_audio_samples, não diretamente do PSG, para manter SCC sincronizado.
- VDP v0.4.1 captura cada linha e retorna o último quadro completo. Consumidores devem usar render() + output_dimensions(); render_snapshot/dimensions são estado instantâneo. Preservar regressões de split e IE1/FH (não latchear IRQ enquanto desabilitada).
- Manter CONTEXTO.md com a versão entregue, testes executados e pendências. Registrar a justificativa e as reproduções detalhadas em docs/CONTEXTO.md. Preservar msx-lab.ini nas atualizações e manter binários em uso intactos. Não publicar em repositório remoto sem instrução do usuário para este projeto.
