# Último Sinal — conceito

Nome de trabalho: **Último Sinal**. Gênero: tiro vertical de ficção científica, câmera de cima. Projeto pessoal para voltar a criar jogos, com a experiência de quem programou um jogo há mais de 30 anos.

## Premissa

Uma colônia remota de terraformação parou de transmitir. A nave do jogador investiga o último sinal recebido. Da costa à infraestrutura orbital, aparecem sinais de que a automação da colônia foi assimilada por estruturas alienígenas. A narrativa deve surgir no próprio cenário: estradas interrompidas, fábricas reconfiguradas, antenas e máquinas vivas.

## Referências de linguagem visual e jogo

- **Xevious:** contraste entre terreno e combate aéreo; atacar alvos no chão exige uma arma própria. [Arcade Archives](https://www.arcadearchives.com/en/title/aca-175/).
- **Zanac:** ritmo de ondas, padrões variados e evolução de armamento. [EGGCONSOLE / Nintendo](https://www.nintendo.com/us/store/products/eggconsole-zanac-msx-switch/).
- **Zaxxon:** instalações industriais, estruturas volumétricas e leitura de altura. Vamos aproveitar o tema arquitetônico, mantendo câmera superior vertical; não reproduzir sua perspectiva isométrica. [SEGA](https://www.sega.jp/history/arcade/product/9448/).

Essas referências orientam decisões; personagens, mapas, música e sprites serão próprios.

## Percurso planejado

1. **Costa da colônia:** oceano azul, vegetação, plataformas metálicas, drones de patrulha. Chefe planejado: hangar automatizado.
2. **Complexo industrial:** tubulações, centrais de energia, máquinas de terraformação e defesa.
3. **Elevador orbital:** estruturas estreitas, antenas, plataformas e crescente presença alienígena.
4. **Núcleo alienígena:** arquitetura orgânica e mecânica, fonte do último sinal.

A paleta deve comunicar a progressão: costa azul/verde, indústria cinza/laranja, órbita azul-escuro/ciano, núcleo violeta/vermelho. Nave e projéteis precisam permanecer legíveis.

## Primeiro recorte jogável (0.1.0)

Uma ROM curta para provar nave, movimento, tiro aéreo, bomba, colisões, vidas, pontuação e terreno rolando. Arte geométrica original provisória. Um inimigo aéreo por vez e alvos fixos no chão. Fim por tempo e tela de reinício, sem chefe ou progressão de armas ainda.

O bombardeio atual é um projétil que avança à frente da nave; a mira de impacto inspirada em Xevious é uma evolução futura, não está pronta.

## Próximos incrementos

1. Ondas roteirizadas e tiros inimigos com limites explícitos de sprites por linha.
2. Mira de bomba, explosões e feedback de dano.
3. Primeiro chefe: hangar que lança drones e expõe um núcleo.
4. Arte definitiva da costa e da nave; música PSG e efeitos separados.
5. Segunda arma e curva de dificuldade. Só depois ampliar a campanha.

## Assets

Todos os bytes em assets/graphics.asm são originais deste projeto e estão sob MIT. Não foram copiados dos jogos citados.

Possível referência futura: [Kenney Pixel Shmup](https://kenney.nl/assets/pixel-shmup), CC0. Nenhum arquivo desse pacote foi incorporado nesta versão. Ao incorporar outros assets, registrar autor, URL, licença e adaptações; acesso público não implica licença livre.
