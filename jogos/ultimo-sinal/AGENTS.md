# Continuidade do Último Sinal

Leia README.md, CONTEXTO.md, docs/CONCEITO.md e docs/ARQUITETURA.md antes de alterar.

**Estado: pausado pelo usuário em 11/11/2026 na versão 0.1.0.** Consultar também docs/RETOMADA.md. Não iniciar melhorias até o usuário pedir a retomada. A publicação de código e documentação em jogos/ultimo-sinal no repositório pastrello/msx-lab foi autorizada nesta data.

- Responder em português, com concisão.
- Este é o jogo Último Sinal, separado do MSX Lab e do Retro BASIC. Não misturar fontes, histórico ou versões.
- Preservar compatibilidade com MSX1 padrão. Não exigir filtros, sprites expandidos ou patches do emulador.
- O primeiro protótipo usa SjASMPlus + Assembly Z80. O Rust de tools/verify é somente teste.
- Não incluir BIOS, jogos comerciais ou imagens extraídas deles. Registrar licença e origem de novos assets.
- Manter build.ps1 e build.sh; Linux é alvo, não afirmar validação sem executá-la.
- Recompilar a ROM e repetir os testes apropriados em docs/TESTES.md após alterar lógica.
- Atualizar CONTEXTO.md com versão, validação real e pendências; manter o conceito aprovado.
- Não publicar em remoto sem pedido do usuário. Não sobrescrever arquivos/configuração do MSX Lab.
- Preferir incrementos pequenos: o próximo é uma primeira fase com ondas e chefe, não uma campanha inteira.
