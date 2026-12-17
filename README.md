# Pixeladão

**Launcher para Windows x64 com foco em placas AMD.** O Pixeladão reúne instalação, preparação de shaders e configurações do jogo em uma interface própria.

O Pixeladão se inspira no [Sherex AMD](https://github.com/lyrio4148-code/Sherex-AMD) e utiliza seu motor, baseado na VODKA 0.7.0. A interface, a identidade visual e os ajustes do launcher foram adaptados para o Pixeladão. Os créditos e avisos de licença dos projetos de origem acompanham a distribuição.

> O jogo não está incluído. Use uma instalação própria e compatível.

## O que o launcher oferece

- **Perfis gráficos** Máximo, Ultra, Alto, Médio, Baixo e Mínimo, com orientação por capacidade da placa.
- **Configurações rápidas** para o perfil de console e o modo de controle, além das opções detalhadas.
- **Preparação de shaders e pipelines** antes de iniciar o jogo, com acompanhamento do progresso.
- **Personalização visual** de paletas, transparência da janela e cor do ícone. A cor do ícone é independente do tema.
- **Informações e créditos** dentro da aba Info.
- **Configurações locais** aplicadas ao iniciar o jogo.

As atualizações próprias do launcher não são instaladas automaticamente. O launcher também não envia logs a terceiros automaticamente.

## Histórico de versões

As melhorias de cada versão aparecem separadas, com a versão mais recente primeiro. As versões anteriores permanecem listadas abaixo.

### 0.1.1 — RT, VRAM, texturas e preparação

- **Ray Tracing:** cache por dispositivo de até 256 consultas repetidas de dimensionamento de TLAS. No perfil AMD, preferência por travessia rápida do TLAS. Não altera a quantidade de raios nem promove BLAS.
- **VRAM:** margem preventiva maior em relação ao orçamento DXGI e liberação ampliada quando o uso ultrapassa o orçamento; perto do limite, a limpeza permanece conservadora.
- **Texturas e DirectStorage:** leituras de arquivo entram na contabilização do staging. O limite base sobe de 6 para 8 workers entre 17 e 24 GB de RAM, respeitando os ajustes do launcher. Foram adicionadas métricas opcionais de cache e tempos de CPU.
- **CPU e geometria:** o build de release deixa de fazer a análise diagnóstica de sobreposição de geometria e evita consultar pipelines em topologias que não usam retângulos.
- **Preparação de shaders:** até 6 workers no perfil AMD em computadores com pelo menos 28 GB de RAM e 12 processadores lógicos.
- **Saves e launcher:** busca de saves limitada aos formatos reconhecidos pelo jogo; indicador atualizado para 0.1.1; histórico da aba Info separado por versão.

Não há benchmark controlado que comprove aumento de FPS nesta versão. O desempenho de Ray Tracing continua dependendo das opções do jogo e do hardware.

### 0.1.0 — versão inicial do Pixeladão

- Primeira versão pública do launcher Pixeladão para Windows x64 e placas AMD, com identidade visual própria e preparação para iniciar o jogo.
- Perfis gráficos, configurações rápidas, preparação de shaders e pipelines e opções de personalização visual.
- Aba Info com créditos e informações do projeto.
- Distribuída como pacote portátil, com motor, shaders, runtimes e licenças. Esta versão continua disponível na [página da release 0.1.0](https://github.com/L3ma0/PIXELADAO---AMD/releases/tag/v0.1.0).

## Origem e licenças

Créditos ao projeto [Sherex AMD](https://github.com/lyrio4148-code/Sherex-AMD), que inspirou o Pixeladão e cujo motor é utilizado nesta distribuição, e aos projetos VODKA e LARP que formam a base do motor. O código está sob **GPL-3.0-or-later**. Avisos de copyright, licenças e demais créditos dos projetos de origem são preservados. Consulte [`LICENSE`](LICENSE), [`COLABORADORES.md`](COLABORADORES.md), [`README-VODKA.md`](README-VODKA.md) e `third-party/`.

O nome e a identidade visual Pixeladão não reivindicam autoria do código herdado.
