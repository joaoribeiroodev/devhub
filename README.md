# DevHub

App desktop (Tauri + React) que escaneia sua máquina e mostra, numa interface
gráfica só, quais linguagens/versões estão instaladas (via `asdf`, `nvm`,
`pyenv`, `rustup`, `volta`, ou sem gerenciador nenhum) e quais pacotes/tools
globais existem (`npm -g`, `pipx`/`pip`, `cargo install`). Dá pra instalar,
trocar a versão padrão e remover — tudo clicando, sem repetir comando em cada
máquina.

## O que já faz

- Detecta automaticamente: `asdf`, `nvm`, `pyenv`, `rustup`, `volta`, `goenv`
  (Go) e `sdkman` (Java, Kotlin, Gradle, Maven, Scala).
- Para linguagens sem nenhum gerenciador (ex: Go instalado direto pelo
  pacote do sistema), mostra como "sem gerenciador" — só leitura.
- Lista pacotes globais de npm, pipx/pip e cargo, com botão de remover.
- Instalar nova versão, tornar uma versão o padrão global, remover versão —
  tudo chamando o CLI real por trás (não reinventa os gerenciadores).
- **Troca de versão por projeto**: preenchendo uma pasta no topo da seção
  "Linguagens e versões", aparece a opção "usar só aqui" em cada versão —
  fixa a versão só naquele projeto (via `asdf local`, `pyenv local`,
  `rustup override`, `volta pin`, `goenv local` ou um `.nvmrc`, conforme o
  gerenciador), sem tocar no padrão global da máquina.

Cada detector foi validado rodando o gerenciador de verdade (instalando uma
versão real e conferindo o parsing contra a saída real do comando), não só
contra a documentação — exceto o `sdkman`, cujo instalador não pôde ser
executado no ambiente usado para construir isso; nesse caso a leitura foi
validada contra a estrutura de diretórios real e documentada do SDKMAN
(`~/.sdkman/candidates/<nome>/<versão>/` + symlink `current`), e vale a pena
conferir com atenção na primeira vez que usar.

### v0.2.1 — correção: nada aparecia no Windows

A v0.2.0 foi construída e testada no sandbox Linux usado pra gerar o build,
mas a checagem "esse programa existe no PATH?" usada por todo detector
(inclusive a leitura de sistema sem gerenciador, tipo Node/Python/Go
instalados direto) chamava o comando `which`, que não existe por padrão no
Windows — então **todo** detector dava "não encontrado", mesmo com
ferramentas de verdade instaladas, e a tela ficava vazia. Corrigido pra usar
`where` no Windows. De brinde, o `nvm` ganhou suporte nativo ao
[nvm-windows](https://github.com/coreybutler/nvm-windows) (que é um `.exe`
de verdade, com comandos próprios — bem diferente do `nvm` do Unix, que é
função de shell), e a detecção de Python no sistema agora tenta `python`
além de `python3` (o instalador oficial do Windows só registra `python`).

## v3 — ideias pra depois

- Pin local de versão também pro `sdkman` (via `.sdkmanrc`).
- Templates de ambiente ("novo projeto Next.js + Postgres").
- Export/import de um "perfil de ambiente" pra replicar num PC novo.
- Seletor de pasta nativo (hoje a pasta do projeto é colada como texto).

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
  detectors/             um módulo por gerenciador (asdf, nvm, pyenv, rustup,
                         volta, goenv, sdkman) + fallback.rs para binários
                         sem gerenciador nenhum
  packages.rs            pacotes globais (npm/pipx/pip/cargo)
  commands.rs            comandos expostos ao frontend (scan/install/switch/remove)
  model.rs                tipos compartilhados (serializados pro frontend)
```
