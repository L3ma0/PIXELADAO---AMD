# Pixeladão

**Launcher para Windows x64 com foco em placas AMD.** O Pixeladão reúne instalação, preparação de shaders e configurações do jogo em uma interface própria.

| Versão | Sistema | Licença |
|---|---|---|
| 0.1.1 | Windows x64 · AMD | GPL-3.0-or-later |

O código do motor vem do [Sherex AMD 2.1.28](https://github.com/lyrio4148-code/Sherex-AMD), baseado na VODKA 0.7.0. O Pixeladão adapta o launcher e mantém os créditos e avisos de licença dos projetos de origem.

> O jogo não está incluído. Use uma instalação própria e compatível.

## Baixar e instalar

Baixe o **[Pixeladão 0.1.1 — Windows x64 (AMD)](https://github.com/L3ma0/PIXELADAO---AMD/releases/tag/v0.1.1)** na página de Releases.

1. Extraia o ZIP inteiro para uma pasta.
2. Abra `pixeladao-launcher.exe` dentro da pasta extraída.
3. No primeiro uso, selecione a pasta do jogo quando o launcher solicitar.
4. Escolha as configurações e use **Preparar shaders** antes de jogar.

Mantenha o executável junto das pastas incluídas no ZIP, em especial `shader-replace-amd-wide`, `D3D12` e `fsr`. Não mova apenas o `.exe` para outra pasta: o launcher e o motor dependem desses arquivos ao lado deles.

O arquivo `SHA256SUMS.txt`, também disponível na release, permite conferir a integridade do ZIP.

## O que o launcher oferece

- **Perfis gráficos** Máximo, Ultra, Alto, Médio, Baixo e Mínimo, com orientação por capacidade da placa.
- **Configurações rápidas** para o perfil de console e o modo de controle, além das opções detalhadas.
- **Preparação de shaders e pipelines** antes de iniciar o jogo, com acompanhamento do progresso.
- **Personalização visual** de paletas, transparência da janela e cor do ícone. A cor do ícone é independente do tema.
- **Informações e créditos** dentro da aba Info.
- **Configurações locais** aplicadas ao iniciar o jogo.

As atualizações próprias do launcher não são instaladas automaticamente. O launcher também não envia logs a terceiros automaticamente.

## Origem e licenças

O código está sob **GPL-3.0-or-later**. O Pixeladão é uma adaptação: os avisos de copyright, licenças e créditos dos projetos de origem são preservados. Consulte [`LICENSE`](LICENSE), [`COLABORADORES.md`](COLABORADORES.md), [`README-VODKA.md`](README-VODKA.md) e `third-party/`.

O nome e a identidade visual Pixeladão não reivindicam autoria do código herdado.
