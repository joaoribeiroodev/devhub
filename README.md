# DevHub

App desktop (Tauri + React) que escaneia sua máquina e mostra, numa interface
gráfica só, quais linguagens/versões estão instaladas (via `asdf`, `nvm`,
`pyenv`, `rustup`, `volta`, ou sem gerenciador nenhum) e quais pacotes/tools
globais existem (`npm -g`, `pipx`/`pip`, `cargo install`). Dá pra instalar,
trocar a versão padrão e remover — tudo clicando, sem repetir comando em cada
máquina.

## v1 — o que já faz

- Detecta automaticamente: asdf, nvm, pyenv, rustup, volta.
- Para linguagens sem nenhum gerenciador (ex: Go instalado direto pelo
  pacote do sistema), mostra como "sem gerenciador" — só leitura.
- Lista pacotes globais de npm, pipx/pip e cargo, com botão de remover.
- Instalar nova versão, tornar uma versão o padrão global, remover versão —
  tudo chamando o CLI real por trás (não reinventa os gerenciadores).

## v2 — ideias pra depois

- Suporte a `sdkman` (Java/Kotlin/etc) e `goenv`/`g` pra Go.
- Troca de versão por pasta de projeto (hoje só mexe no padrão global).
- Templates de ambiente ("novo projeto Next.js + Postgres").
- Export/import de um "perfil de ambiente" pra replicar num PC novo.

## Rodando no seu PC

Pré-requisitos (uma vez só):

- **Node.js** 18+ e **Rust** (via [rustup](https://rustup.rs)) instalados.
- **Linux**: `webkit2gtk`, `gtk3` e companhia — veja a lista completa em
  https://tauri.app/start/prerequisites/ (no Ubuntu/Debian:
  `libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libsoup-3.0-dev`).
- **Windows**: "Desktop development with C++" do Visual Studio Build Tools
  + WebView2 (já vem no Windows 10/11 atualizado).

Depois:

```bash
npm install
npm run tauri dev     # abre o app em modo desenvolvimento
```

Para gerar o instalador final (.msi no Windows, .deb/.AppImage no Linux):

```bash
npm run tauri build
```

O executável/instalador fica em `src-tauri/target/release/` (e em
`bundle/` dentro dele, para o instalador).

## Estrutura do projeto

```
src/                     frontend React (dashboard, chamadas ao backend)
src-tauri/src/
  detectors/             um módulo por gerenciador (asdf, nvm, pyenv, rustup, volta)
                         + fallback.rs para binários sem gerenciador nenhum
  packages.rs            pacotes globais (npm/pipx/pip/cargo)
  commands.rs            comandos expostos ao frontend (scan/install/switch/remove)
  model.rs                tipos compartilhados (serializados pro frontend)
```
