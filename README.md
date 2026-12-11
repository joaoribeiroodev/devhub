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
- **Catálogo de ferramentas** (seção "Catálogo — instalar novas ferramentas"):
  uma lista curada de linguagens, bancos de dados e ferramentas comuns pra
  quem desenvolve (Node, Python, Go, Rust, Java, Git, Docker, VS Code,
  Postman, PostgreSQL, MongoDB, MySQL, etc.), cada uma com status (instalado ou não)
  e botão de instalar/remover com um clique — tudo via
  [winget](https://learn.microsoft.com/windows/package-manager/winget), o
  gerenciador de pacotes que já vem com o Windows 10/11. É carregado sob
  demanda (botão "carregar catálogo"), porque checar cada item chama o
  winget uma vez por item e isso leva um tempo.

### Sobre o catálogo (winget) — o que foi e o que não foi validado ao vivo

Diferente do resto do app, essa parte **não pôde ser testada rodando o
winget de verdade** — o ambiente usado pra construir isso é Linux e não tem
como executar `winget`. O que foi feito pra reduzir o risco:

- Os IDs de pacote de cada item do catálogo foram conferidos contra a
  documentação/registro público do winget antes de entrar na lista (um ID
  errado faria o botão "instalar" não fazer nada).
- A lógica de leitura do status instalado/versão (`winget list --id <id> -e`)
  usa o código de saída do comando (0 = encontrado) em vez de tentar
  reconhecer o texto "não encontrado", porque esse texto é traduzido pelo
  Windows (no seu caso, em português) e quebraria silenciosamente. A versão é
  lida pela posição da coluna logo depois do próprio ID na tabela de saída —
  testado com tabelas sintéticas (inclusive uma com cabeçalho em português),
  mas a tabela real do seu `winget list` nunca foi vista por mim.
- Instalar/remover chama o winget de forma sequencial (um item por vez) —
  não arrisquei paralelizar porque não dava pra confirmar se múltiplas
  instâncias do winget rodando ao mesmo tempo são seguras em toda versão.

Ou seja: a mecânica deveria funcionar, mas essa é a parte que mais vale a
pena você conferir com atenção na primeira vez que usar — principalmente se
algum item aparecer com status errado ou a instalação falhar com uma
mensagem estranha, me avisa com a mensagem exata que aparecer no Histórico.

### v0.3.1 — correção: ficava abrindo janelas de terminal

Todo comando que o app roda por baixo dos panos (scan, instalar, trocar
versão, winget etc.) é um processo filho disparado pelo Rust. No Windows,
por padrão, cada um desses processos abre sua própria janelinha de console
— o app não tinha dito pro Windows pra não fazer isso, daí a enxurrada de
abas/janelas de terminal brotando a cada ação. Corrigido adicionando a flag
`CREATE_NO_WINDOW` (documentada pela própria Microsoft pra esse exato caso:
processo filho invisível disparado por um app gráfico) em todo lugar que o
app roda um comando. Validado compilando de verdade para o alvo Windows
(cross-compile com mingw-w64) pra garantir que a chamada da API do Windows
está correta — mas, assim como o restante que depende do Windows em si, o
comportamento visual (nenhuma janela aparecendo) só pôde ser confirmado por
quem testar no Windows de verdade.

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
