# Compilar o RyujinXVI, PGO e publicar uma versão

## O que precisa

| Programa | Para quê | Onde |
|---|---|---|
| Rust (rustup) | Núcleo e launcher. A versão fica fixa em `rust-toolchain.toml`; o rustup instala sozinho | https://rustup.rs |
| Build Tools do Visual Studio, carga "Desenvolvimento para desktop com C++" | Linker e as bibliotecas C (mimalloc, libdeflate, opus) | visualstudio.microsoft.com |
| DXC (Windows SDK) — **opcional** | Compilar os shaders de substituição. Sem ele: `-ShadersDe` com a pasta `shader-replace` do release oficial do VODKA 0.7.3 | Windows SDK |
| Node.js LTS — **opcional** | Só para mudar a interface do launcher. Sem ele o build usa `launcher/dist-pronto` | https://nodejs.org (depois `corepack enable`) |
| Git | Clonar e publicar | https://git-scm.com |
| GitHub CLI — **opcional** | Criar a versão no GitHub sozinho | https://cli.github.com |

`ferramentas\preparar-ambiente.cmd` confere tudo isso e instala o `llvm-tools` do Rust (para o PGO). Ele não baixa instaladores.

## Compilar

```bat
git clone https://github.com/SEU_USUARIO/RyujinXVI.git C:\RyujinXVI-fonte
cd C:\RyujinXVI-fonte
ferramentas\preparar-ambiente.cmd
ferramentas\compilar.cmd
```

O resultado vai para a pasta `RyujinXVI` **ao lado** da pasta do código (ex.: código em `C:\RyujinXVI-fonte` → programa em `C:\RyujinXVI`): launcher, núcleo, shaders e licenças. Fica fora do código de propósito: o núcleo e o launcher recusam dados e cache dentro de uma árvore de código-fonte. Abra o `RyujinXVI.exe` de lá. As opções:

| Comando | Resultado |
|---|---|
| `ferramentas\compilar.cmd` | x86-64-v3 (qualquer CPU com AVX2), LTO completo: a versão de publicar |
| `ferramentas\compilar.cmd -Nativo` | Com as instruções do **seu** processador: um pouco mais rápido só no seu PC. Nunca publique |
| `ferramentas\compilar.cmd -ShadersDe C:\caminho\shader-replace` | Sem o DXC, com os shaders prontos |
| `ferramentas\compilar-tracy.cmd` | Núcleo com o Tracy 0.14.1 na pasta `RyujinXVI-tracy` |
| `powershell -File ferramentas\compilar.ps1 -Modo launcher` | Só o launcher |

A primeira compilação leva de 15 a 40 minutos (LTO completo e uma unidade de geração de código). As próximas reaproveitam as dependências.

## PGO (otimização guiada por perfil)

O PGO compila o núcleo duas vezes: a primeira anota o que o jogo realmente executa enquanto você joga; a segunda reorganiza o código por essas anotações (o caminho quente junto, as chamadas mais comuns em linha). No projeto o PGO entrou na 7.5.

```bat
ferramentas\compilar-pgo.cmd
```

1. Compila a versão de **treino** na pasta `RyujinXVI-pgo-treino` e abre o launcher dela.
2. Você joga **10 a 15 minutos**: rua de dia, dirigir rápido, tiroteio, mirar. Feche o jogo **pelo menu** (as anotações são gravadas a cada 60 s e ao fechar).
3. Volte à janela e aperte Enter: as anotações (`saida\pgo-dados`) são juntadas com o `llvm-profdata` e a versão final vai para a pasta `RyujinXVI`.

Lições do projeto: contadores atômicos deixaram o anotador lento demais e o perfil errado (7.5); `--sparse` guarda só as funções que rodaram. Refaça o treino quando o código do núcleo mudar bastante.

A aba **RyujinXVI → Compilar do código-fonte (PGO)** do launcher roda esses scripts numa janela própria.

## Publicar no GitHub (e os launchers se atualizam sozinhos)

1. Crie um repositório **vazio** no GitHub (github.com/new, sem README).
2. Rode `PUBLICAR-NO-GITHUB.cmd` na raiz. Na primeira vez ele pergunta o endereço do repositório e grava em `repositorio.txt`.
3. O script:
   - troca `SEU_USUARIO/RyujinXVI` pelo seu repositório no README e nos documentos;
   - faz o commit e o push do ramo `main` (o Git abre o login do GitHub no navegador na primeira vez);
   - compila a versão (com PGO se houver anotações em `saida\pgo-dados`) com o endereço do repositório gravado no launcher;
   - monta `RyujinXVI-win64.zip` + `SHA256SUMS.txt`, cria a tag `vX.Y.Z`;
   - cria a versão no GitHub pelo `gh`, ou abre a página da versão para você arrastar os dois arquivos.
4. `PUBLICAR-NO-GITHUB.cmd -SoCodigo` publica só o código.

**Nova versão:** suba o número em `launcher/src-tauri/Cargo.toml`, `launcher/src-tauri/tauri.conf.json` e `launcher/package.json` (os três iguais, ex.: `1.0.1`), escreva a seção `## 1.0.1` no topo do `CHANGELOG.md` e rode `PUBLICAR-NO-GITHUB.cmd`. Os launchers com atualização automática instalam na próxima abertura; quem escolheu "Ficar nesta versão" não é afetado.

Por que o atualizador confia na versão: o zip vem do GitHub do projeto (os hosts são conferidos), o SHA-256 bate com o `SHA256SUMS.txt` da mesma versão, o `vodka.exe` e o `RyujinXVI.exe` têm a mesma identidade de compilação (`VODKA-BUILD-ID:<commit>-<data>`) e o launcher declara a versão da tag. Se algo falhar no meio, os arquivos anteriores voltam.

## Mudar a interface do launcher

```bat
cd launcher
corepack pnpm install
corepack pnpm dev          :: desenvolvimento
corepack pnpm test         :: 156 testes (navegação, traduções, atualizador, saves...)
..\ferramentas\atualizar-ui-pronta.cmd   :: refaz launcher\dist-pronto para quem compila sem Node.js
```

Textos novos da aba RyujinXVI usam `rx(pt, en)` (`src/ryujinxvi/rx.ts`). Textos do resto do launcher passam pelos catálogos de `src/locales` (12 idiomas; o teste de localização exige todos).
