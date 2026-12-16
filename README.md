# Pixeladão

Launcher independente em desenvolvimento, baseado no código-fonte completo do Sherex AMD 2.1.28. A fonte foi obtida diretamente da tag oficial `2.1.28`; não foi necessário decompilar os executáveis distribuídos.

O projeto inclui o launcher Tauri (`launcher/`), o motor Rust (`apps/larp` e `crates/`) e os shaders de substituição (`shaders/`). Os arquivos do jogo não estão incluídos.

## Construção no Windows

Requisitos: Rust 1.98.1 para `x86_64-pc-windows-msvc`, ferramentas de compilação C/C++ do Visual Studio, Node.js e pnpm.

```powershell
cargo build --release --locked -p larp
pnpm --dir launcher install --frozen-lockfile
pnpm --dir launcher build
Push-Location launcher/src-tauri
cargo build --release --locked
Pop-Location
```

O executável do launcher é gerado em `launcher/src-tauri/target/release/pixeladao-launcher.exe`. O empacotador em `tools/pixeladao-maintenance/package.ps1` também precisa dos runtimes Direct3D 12, FidelityFX e respectivas licenças em uma pasta fornecida por `-Runtimes`.

## Identidade e comportamento

- Nome do produto: Pixeladão.
- As atualizações próprias do launcher não são verificadas nem instaladas automaticamente.
- Os logs não são enviados automaticamente a terceiros.
- A preparação de shaders e pipelines usa o motor incluído e ocorre antes de iniciar o jogo.

## Origem e licença

O código-base está sob GPL-3.0-or-later. Pixeladão é uma adaptação e mantém os avisos e créditos originais; consulte `LICENSE`, `COLABORADORES.md` e `third-party/`. A marca Pixeladão não reivindica autoria do código herdado.
