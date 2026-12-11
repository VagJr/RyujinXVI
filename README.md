# RyujinXVI 1.0

**RyujinXVI** é um port do [VODKA](https://github.com/skuza-oss/vodka) v0.5.4, que por sua vez é um
fork do `larp`, a camada de compatibilidade que roda um título de Xbox Series nativamente no
Windows. O port parte do código **puro** do VODKA 0.5.4 e acrescenta só mudanças que foram
**medidas uma a uma** num PC com processador como gargalo. Cada uma tem uma chave liga/desliga no
`opcoes.ini`.

> *English summary:* RyujinXVI is a GPL-3.0 port of VODKA v0.5.4 (a fork of larp). It keeps VODKA's
> code intact and adds a few switchable, individually benchmarked changes for CPU-bound PCs: an LOD
> hold, in-place rewrites of AMD-only console instructions, hybrid-core placement, and tuned upstream
> switches. Everything below is in Portuguese. It includes the benchmarks, Tracy profiles, a full
> `opcoes.ini` guide and the paths that did and did not work.

**Nenhum arquivo, código ou recurso do jogo está neste repositório.** Você precisa da sua própria
cópia. Créditos completos em [`CREDITS.md`](CREDITS.md). O README original do VODKA está em
[`docs/VODKA-README.md`](docs/VODKA-README.md).

---

## Índice

1. [Resultados em uma tabela](#1-resultados-em-uma-tabela)
2. [Instalação](#2-instalação)
3. [Como usar](#3-como-usar)
4. [Todas as opções do `opcoes.ini`](#4-todas-as-opções-do-opcoesini)
5. [Qual configuração usar no seu PC](#5-qual-configuração-usar-no-seu-pc)
6. [O que o port muda no código](#6-o-que-o-port-muda-no-código)
7. [Benchmarks detalhados](#7-benchmarks-detalhados)
8. [O que o Tracy mostrou](#8-o-que-o-tracy-mostrou)
9. [O caminho: o que deu certo e o que não deu](#9-o-caminho-o-que-deu-certo-e-o-que-não-deu)
10. [Pistas para quem continuar](#10-pistas-para-quem-continuar)
11. [Como medir do jeito certo](#11-como-medir-do-jeito-certo)
12. [Estrutura do repositório e licença](#12-estrutura-do-repositório-e-licença)

---

## 1. Resultados em uma tabela

**PC de teste:**
- Intel Core i5-13400F (6 núcleos P + 4 núcleos E, 16 threads) numa placa H610.
- RTX 3060 12 GB.
- 24 GB DDR4: 16 + 8 GB a 2600 MT/s, em modo Flex.
- Windows 11.
- Jogo como Series S, saída 1920x1080 com DLSS.

Os números são **fps base**, ou seja, sem geração de quadros, e sempre comparados **na mesma
quantidade de draws por quadro** (seção 11 explica por quê).

| Partida | Draws/quadro (mediana) | fps base (mediana) | Tradução (ms/quadro) |
|---|---|---|---|
| VODKA 0.5.4 oficial, preset leve, LOD desfeito pelo jogo | ~7.600 | 14,8 | 30,5 |
| VODKA 0.5.4 oficial, mesmo preset, LOD reaplicado no F10 | ~4.600 | 18,9 | 22,8 |
| **RyujinXVI 1.0** (LOD hold + instruções AMD + núcleos híbridos + chaves do 3B) | ~4.200 | **22,7** | **19,7** |

Na mesma faixa de draws (3–4 mil, cenas calmas da cidade):

| Versão | fps base | Quadro lento típico (pior 5%) |
|---|---|---|
| VODKA 0.5.4 oficial | 21,5 | 64 ms |
| RyujinXVI degrau 2 | 22,4 | 64 ms |
| **RyujinXVI 1.0** | **25,8** (picos de 27,7) | **56 ms** |

Com a geração de quadros DLSS 2x, o fps na tela fica perto do dobro desses valores.

**Ressalva honesta:** tudo foi medido em um único PC. Para outros processadores, a seção 5 traz
recomendações com o raciocínio por trás, não medições.

---

## 2. Instalação

### Opção A: release pronto (recomendado)

1. Baixe **`RyujinXVI-1.0-win64.zip`** na página de [Releases](../../releases) e extraia numa pasta.
   Ela contém a pasta `ryujinxvi\` com `app\ryujinxvi.exe` já compilado para qualquer CPU com AVX2,
   ou seja, x86-64-v3, o mesmo requisito do VODKA.
2. Baixe o **`vodka-win64.zip` do VODKA 0.5.4**
   (https://github.com/skuza-oss/vodka/releases/tag/v0.5.4) e coloque-o **dentro da pasta
   `ryujinxvi\`**, sem extrair. É de lá que vêm os runtimes, os shaders de substituição e o
   `vodka.exe` oficial usado para comparar. O script confere o SHA-256 publicado
   (`390db9da…4381`).
3. Abra o `ryujinxvi\opcoes.ini` e preencha `pasta_do_jogo =` com a pasta que tem o
   `game_scarlett_master.exe`. Dica: copie o arquivo para `opcoes-deste-pc.ini` e edite a cópia. Se ela
   existir, vale no lugar do `opcoes.ini` e não é substituída quando você atualizar o RyujinXVI.
4. Opcional: rode `otimizar-windows.cmd` uma vez. Ele pede administrador e faz quatro coisas:
   - desliga o power throttling;
   - escolhe a GPU de alto desempenho;
   - cria o perfil NVIDIA;
   - liga o Modo de Jogo.
5. Rode **`jogar.cmd`**.

Na primeira abertura, o script:
- extrai o VODKA oficial para `vodka-oficial\`;
- baixa os runtimes pelo próprio script do VODKA: Agility SDK, DLSS, Streamline, MFG-Unlocker,
  FSR e SDL3, todos com hashes conferidos;
- monta o cache de pipelines. Isso leva alguns minutos na primeira vez.

### Opção B: compilar

**Requisitos:**
- [Rust](https://rustup.rs). O `rust-toolchain.toml` pede o 1.98.1, que é baixado sozinho.
- Git.
- ~10 GB livres.

```bat
git clone https://github.com/<seu-usuario>/RyujinXVI.git
cd RyujinXVI\ryujinxvi
rem coloque aqui o vodka-win64.zip do VODKA 0.5.4
compilar.cmd                 & rem x86-64-v3, roda em qualquer CPU com AVX2 (é o do release)
compilar-para-este-pc.cmd    & rem -Ctarget-cpu=native: alguns % a mais, só roda no seu processador
compilar-tracy.cmd           & rem cópia com o profiler Tracy em app-tracy\
```

A compilação usa o perfil `fast`: LTO completo e 1 codegen unit. Leva de 15 a 40 minutos. Os
shaders de substituição vêm prontos do zip oficial, então não precisa do DXC.

---

## 3. Como usar

| Arquivo | O que faz |
|---|---|
| `jogar.cmd` | Joga com o **RyujinXVI** (`app\ryujinxvi.exe`) |
| `jogar-vodka-oficial.cmd` | Joga com o **VODKA 0.5.4 oficial**, para comparar. Usa os mesmos gráficos e o mesmo cache. |
| `jogar-tracy.cmd` | Joga com a cópia com Tracy. Abra o `tracy-profiler.exe` 0.14.1 e clique em Connect. |
| `comparar-logs.cmd` | Compara as últimas partidas faixa por faixa de draws e dá um **VEREDITO** |
| `diagnostico-cpu.cmd` | Rode com o jogo aberto. Mede o clock real de cada núcleo, a RAM (pentes, canal, velocidade), a VBS/HVCI e as threads do jogo que estão no limite. |
| `exportar-tracy.cmd` | Transforma a captura `.tracy` mais nova de Downloads em dois CSV em `logs\` |
| `otimizar-windows.cmd` | Ajustes do Windows, uma vez como administrador |

- **No jogo:** `F9` mostra o HUD de desempenho do VODKA e `F10` abre o menu de gráficos. O que você
  muda no F10 é gravado no `settings.ini` e vale nas próximas aberturas, tanto no port quanto no
  oficial.
- **Logs:** cada abertura grava `logs\ryujinxvi.log` ou `logs\oficial.log`. A partida anterior vai
  para `logs\historico\`, que é de onde o `comparar-logs.cmd` lê.

---

## 4. Todas as opções do `opcoes.ini`

As opções do grupo "Melhorias do port" só existem no `ryujinxvi.exe`. As outras são chaves do próprio
VODKA e valem também no `vodka.exe` oficial. A coluna "Variável" é o que o script passa para o
emulador, caso você queira usar sem o script.

### 4.1 Pastas

| Opção | Padrão | O que faz |
|---|---|---|
| `pasta_do_jogo` | (vazio) | **Obrigatória.** A pasta com o `game_scarlett_master.exe`. |
| `pasta_dados` | `%LOCALAPPDATA%\RyujinXVI\dados` | Saves e o `settings.ini` do jogo (`LARP_DATA_DIR`). O oficial usa `<pasta_dados>-oficial`. **Não pode ficar dentro do repositório clonado**: o emulador recusa dados dentro de uma pasta de código-fonte e fecha com "refusing to use ... inside the larp source tree". |
| `pasta_cache` | `%LOCALAPPDATA%\RyujinXVI\cache` | Cache de shaders e pipelines (`LARP_CACHE_DIR`). É o mesmo para port e oficial, para não compilar tudo duas vezes. Mesma regra: fora do repositório. |

### 4.2 Jogo

| Opção | Padrão | Valores | O que faz |
|---|---|---|---|
| `console` | `s` | `s`, `x` | O console que o jogo acredita ser. **s = Series S**: o jogo carrega o perfil do S, com texturas, distância e efeitos mais simples, e o "title" do menu é o do S. **x = Series X**: o visual do X, bem mais pesado no processador. Veja a seção 9.6. |
| `frame_rate` | `jogo` | `jogo` ou número | `LARP_FRAME_RATE`. `jogo` usa o valor do menu. Um número força e trava a opção no menu. |
| `resolucao` | `jogo` | `jogo` ou `LxA` | `LARP_RESOLUTION`. Quase não muda o fps quando o gargalo é o processador. |
| `dlss_modelo` | `k` | letra ou `jogo` | `LARP_DLSS_PRESET`, o preset do modelo DLSS. |
| `graficos` | `manual` | `manual`, `leve`, `console` | Preset copiado para o `settings.ini` **a cada abertura**. `manual` usa o que você mudou no F10. `leve` é o preset das partidas de 22–27 fps (sombras, água e reflexos baixos, LOD 0,25). `console` deixa a página Untested no original e distância, multidão e trânsito em 100%. |

### 4.3 Melhorias do port (só `ryujinxvi.exe`)

| Opção | Padrão | Variável | O que faz | Medido |
|---|---|---|---|---|
| `segurar_lod` | `sim` | `LARP_LOD_HOLD=1` | O jogo grava 1.0 na escala de LOD (e na distância feita dela, no corte de objetos pequenos e no viés de LOD de veículos) **durante o carregamento do mundo**, por cima do que você escolheu. O port devolve o valor do último *apply* de configurações duas vezes por segundo. Isso também segura o LOD que sai da "Draw distance scale". | No oficial, reaplicar o LOD no F10 levou de 6.300 para 3.900 draws e de 18,5 para 21–24 fps no mesmo lugar. **É a maior melhoria do port.** |
| `instrucoes_amd` | `sim` | `LARP_SSE4A_PATCH`, `LARP_MWAITX_PATCH`, `LARP_CLZERO_PATCH`, `LARP_CLZERO_PTR_LOOP` = 1 | O jogo foi compilado para o Zen 2 do Xbox e usa `extrq`/`insertq` (SSE4a), `monitorx`/`mwaitx` e laços de `clzero`, que **CPUs Intel não têm**. O VODKA emula cada execução numa exceção. O port reescreve o código no lugar, na primeira exceção, e as seguintes não acontecem mais. | 10 pontos reescritos por sessão. Depois disso, menos de 65 mil exceções na partida inteira. É só trabalho a menos. |
| `nomes_pipelines` | `nao` | `LARP_OPT_PIPELINE_NAMES=0` | Deixa de anotar o nome de cada pipeline usado por lista. Essa anotação custa uma trava e um contador compartilhado, e só serve para relatório de erro. | Trabalho a menos, sem efeito visível isolado. |
| `nucleos_hibridos` | `nao` | `LARP_OPT_HYBRID=1` | Em CPUs com núcleos P e E, usa o *CPU set* do Windows: as threads de tradução vão para os núcleos P, acima do normal, e a compilação de pipelines e o streaming de arquivos vão para os núcleos E. Lê a `EfficiencyClass` de cada núcleo e não faz nada numa CPU de núcleos iguais. | Tradução 1–3 ms mais leve por quadro, fps empatado. Útil junto com `workers_pipelines`. |
| `prioridade_quadro` | `nao` | `LARP_OPT_FRAME_PRIO=1` | A thread do jogo que envia as listas vai para prioridade *highest*, e as que gravam listas e as do emulador que fazem o quadro vão para *above normal*, nos núcleos P. Precisa de `nucleos_hibridos`. | Empate. Junto com o anterior. |

### 4.4 Processador

| Opção | Padrão | Variável | O que faz |
|---|---|---|---|
| `nucleos` | `todos` | `LARP_CORES` | `todos` = `free`: nada é preso e o Windows decide. `vodka` = `fast`, o padrão do VODKA: as threads do jogo ficam presas nos núcleos mais rápidos (de maior cache L3 ou classe P). `console` = `title`: um núcleo do PC para cada núcleo do Xbox. Medido no i5-13400F: `vodka` contra `todos` deu **fps empatado** e tradução 20% mais leve. |
| `tradutores` | `auto` | `LARP_THIN_THREADS` | Threads que traduzem as listas de desenho do Xbox. O VODKA usa metade das threads lógicas, de 2 a 8. |
| `workers_pipelines` | `auto` | `LARP_IN_WORLD_PIPELINE_WORKERS` | Threads que compilam pipelines com o jogo rodando. O VODKA usa `threads/6`, entre 1 e 3 (2 em 12–16 threads). **Em CPUs híbridas, use o número de núcleos E** (4 no 13400F). |
| `streaming` | `auto` | `LARP_DSTORAGE_WORKERS` | Threads que leem e descomprimem os arquivos do jogo (DirectStorage emulado). |
| `prioridade` | `alta` | (classe do processo) | `normal`, `acima` ou `alta`. |
| `energia` | `windows` | (powercfg) | `maxima` deixa os núcleos sem estacionar e no clock mínimo de 100% durante o jogo, e restaura ao fechar. **Em placas com limite de energia travado (H610, B660 de entrada) isso pode tirar turbo dos núcleos que trabalham.** Não foi medido isoladamente. |

### 4.5 Envio do quadro e memória

| Opção | Padrão | Variável | O que faz | Medido |
|---|---|---|---|---|
| `cache_driver` | `manter` | `LARP_DRIVER_CACHE_TRIM=0` | O VODKA procura o cache de shaders da NVIDIA (`DXCache`, um mapeamento de 4 GB) e o tira da RAM do processo, 5 vezes a cada 60 s. Cada procura varre o espaço de endereços inteiro (5 a 12 s por varredura). `manter` desliga isso. | **+3,7%** (junto com `workers_pipelines = 4`), quadro lento típico de 61 para **56 ms**. Num PC com pouca RAM (16 GB ou menos), `vodka` pode ser melhor. |
| `juntar_copias` | `perto` | `LARP_HEAP_GAP` | As cópias pequenas da heap de descritores para a placa são juntadas por cima de buracos de até N bytes: `vodka` = 2048, `perto` = 4096, `longe` = 8192. Menos cópias no envio. | Junto com `heap_scatter`: empate geral, tradução ~2 ms mais leve nas cenas calmas. |
| `heap_scatter` | `nao` | `LARP_HEAP_SCATTER=1` | Experimental do VODKA: um compute shader faz as cópias da heap em vez de centenas de `CopyBufferRegion`. | Não provou ganho e é experimental, por isso fica desligado. |
| `envio_peso`, `envio_partes` | `vodka` | `LARP_SEND_AS_PREPARED_MIN_WEIGHT`, `_PARTS` | O VODKA divide um envio grande em 2–3 grupos para a placa começar antes. Padrão: peso 512 e 2 partes em até 12 threads, 256 e 3 acima disso. | O log mostra ~10 ms ganhos por quadro com o padrão, no 13400F. |
| `rt_rapido` | `nao` | `LARP_RT_FAST_TRACE=all` | Estruturas de ray tracing montadas para traçar rápido também nos objetos, não só no topo. | Não medido. |

### 4.6 Medições

| Opção | Variável | O que faz |
|---|---|---|
| `medir` | `LARP_CARD_TIMES=1` | Tempos da placa de vídeo no log |
| `medir_excecoes` | `LARP_CLZERO_STATS=1` | Conta as instruções AMD emuladas, com um relatório a cada 10 s |

---

## 5. Qual configuração usar no seu PC

O jogo emulado é **limitado pelo processador**: o tempo de quadro vem da tradução das listas de
desenho, do envio em fila única e da lógica do próprio jogo. A placa de vídeo quase não pesa, e
resolução e upscaler mudam pouco o fps. Por isso as recomendações são por processador.

| Processador | Recomendação | Por quê |
|---|---|---|
| **Intel híbrido** (12ª–14ª geração, Core Ultra: P + E) | `nucleos_hibridos = sim`, `prioridade_quadro = sim`, `workers_pipelines = <nº de núcleos E>`, `instrucoes_amd = sim`, `cache_driver = manter` | É o caso medido. Os núcleos E fazem a compilação e o streaming, e os P ficam livres para o quadro. |
| **Intel sem núcleos E** (10ª/11ª geração, ou 12ª/13ª sem E) | `instrucoes_amd = sim`, `cache_driver = manter`, `nucleos = vodka`, `workers_pipelines = auto` | Sem E não há onde pôr a compilação. As instruções AMD continuam faltando nesses Intel. |
| **AMD Ryzen 3000/5000/7000/9000** (Zen 2 em diante) | `instrucoes_amd` tanto faz (o processador já tem SSE4a/mwaitx/clzero), `cache_driver = manter`, `nucleos = vodka` | Zen 2 é a arquitetura do próprio Xbox. Os **X3D** (cache L3 grande) costumam ir muito bem: o padrão `vodka` prende o jogo no CCD de maior cache. |
| **6 núcleos / 12 threads** | `tradutores = auto` (o VODKA já usa 6) e `workers_pipelines = 1` ou `2` | O VODKA mediu num 6C/12T que 10 tradutores perdem 5% para 6. Menos workers deixam mais folga para o quadro. |
| **8 núcleos ou mais** | padrão (`auto`) | Há folga para tudo. |
| **16 GB de RAM ou menos** | `cache_driver = vodka` | Tirar o cache do driver da RAM ajuda quando a memória é pouca. |

| Setup | Para ganhar fps | Para ganhar visual |
|---|---|---|
| Qualquer um | `console = s`, `segurar_lod = sim`, distância (F10 → Draw distance scale) 20–60%, multidão/trânsito 10–25% | `console = x`, distância 100%, Untested no original |
| RTX 20/30 | DLSS qualidade + geração de quadros DLSS 2x (o MFG-Unlocker do VODKA habilita) | — |
| RTX 40/50 | geração de quadros DLSS nativa (2x–4x) | — |

**Hardware:**
- **RAM em dual channel de verdade** (dois pentes iguais, 3200 MT/s ou mais) ajuda num jogo limitado
  por latência. 16 + 8 GB fica em modo Flex, parte em single channel.
- **Integridade da memória (HVCI)** desligada ajuda, segundo a própria Microsoft. A VBS e o
  hipervisor pesam menos.
- **Placas H610** costumam travar o limite de energia. Confira no HWiNFO se o "PL1" é atingido
  durante o jogo antes de mexer na BIOS. No i5-13400F de teste **não era**: os núcleos ficaram no
  turbo máximo de fábrica (4,1 GHz P, 3,3 GHz E).

---

## 6. O que o port muda no código

O código é o do VODKA v0.5.4 (tag `v0.5.4`, commit `901ec6c`) mais os commits do RyujinXVI. Com todas
as chaves do port desligadas, o comportamento é o do VODKA 0.5.4.

| Arquivo | Mudança |
|---|---|
| `Cargo.toml` | Perfil `fast` (herda `release`): `lto = "fat"`, `codegen-units = 1`, `debug = false` |
| `apps/larp/Cargo.toml`, `src/main.rs`, `build.rs` | O binário passa a se chamar `ryujinxvi.exe`, com o build id `RYUJINXVI-BUILD-ID`. `VODKA_BUILD_ID` continua aceito. |
| `crates/larp-game/src/hooks.rs` | Tabela `LodHold` para a build do título: os 3 pontos onde o *apply* de configurações copia o LOD, o corte de objetos pequenos e o viés de veículos para os globais, mais a distância em metros. Tem um teste que confere os bytes. |
| `apps/larp/src/hooks.rs` | `lod_hold()`: confere os bytes da tabela. No *apply*, guarda os valores pedidos. Uma thread devolve os 4 globais duas vezes por segundo. |
| `crates/larp-loader/src/console_insn.rs`, `crash.rs` | Reescrita no lugar de `extrq`/`insertq` com imediatos, `monitorx`/`mwaitx` e laços de `clzero` (inclusive o laço por ponteiro). Cada uma tem a sua chave, e nenhuma muda o caminho do VODKA quando desligada. |
| `crates/larp-gpu/src/cores.rs` (novo) e chamadas em `list/thin.rs`, `pipeline/make.rs`, `queue.rs`, `host.rs`, `larp-hle/.../dstorage.rs` | CPU sets por `EfficiencyClass` (núcleos P/E) e as prioridades da thread de envio e das que gravam listas. |
| `crates/larp-gpu/src/draw.rs` | Nomes de pipeline opcionais (`LARP_OPT_PIPELINE_NAMES`), mais zonas finas do Tracy dentro do *bind*, das tabelas e da chamada `SetPipelineState`. |
| `crates/larp-gpu/src/host.rs` | Zonas finas do Tracy nas chamadas ao driver (reset de allocator, execute e signal) |

O branch **`experimental/passe-heap`** tem o degrau 4, ainda não medido: `LARP_OPT_HEAP_PASS=N` divide
entre N threads o passe das views de buffer da heap (seção 10).

---

## 7. Benchmarks detalhados

Todos os dados brutos estão em [`docs/benchmarks/`](docs/benchmarks):

- `amostras-5s.csv`: 393 amostras de 5 s de 8 partidas, com hora, fps base, ms do quadro, ms da
  tradução e draws por quadro;
- `comparacao-final.txt`: a saída do `comparar-logs.cmd` no fim dos testes;
- `diagnostico-cpu.txt`: clocks, RAM e VBS do PC de teste;
- `tracy/`: dois profiles exportados (seção 8).

### 7.1 Cada degrau, com veredito

O veredito é a média ponderada da diferença de fps **nas mesmas faixas de draws**. A partir de 3% é
ganho; abaixo de −3% é perda; no meio é empate.

| Degrau | O que mudou | Veredito | Detalhes |
|---|---|---|---|
| 0 | VODKA 0.5.4 oficial | base | Partida "boa": ~3.000 draws, 23 fps, com picos de 26,8. Partida "ruim", mesma configuração: ~7.600 draws, 14,8 fps. **A diferença era o LOD**, desfeito pelo jogo no carregamento. |
| 1 | Código puro + **LOD hold** + LTO completo | **ganhou** | Com os mesmos gráficos, contra o oficial: 6–7 mil draws de 18,5 para 21,2 fps; 7–8 mil de 17,2 para 21,4 fps (+15 a 25% nas cenas pesadas). |
| 2A/2B | Instruções AMD + nomes de pipeline | ganho não isolado | 10 pontos reescritos. Não houve partida base com o mesmo preset para comparar. |
| 2C | Núcleos híbridos + prioridade do quadro | empate (−1,1%) | Tradução 1–3 ms mais leve. Ficou ligado. |
| 3A | `juntar_copias = perto` + `heap_scatter = sim` | empate (−3,2%, puxado por uma faixa) | 2–4 mil draws: +1,5%. 4–5 mil: −12%. Quadro lento 64 → 61 ms. O `heap_scatter` voltou para desligado. |
| 3B | `workers_pipelines = 4` + `cache_driver = manter` | **ganhou (+3,7%)** | 3–4 mil draws: 22,7 → **25,8 fps**. Trecho calmo em 25,5–27,7 fps. Quadro lento 61 → **56 ms**. A tradução ficou igual (~19–20 ms): o ganho veio do resto do quadro. As travadas de pipeline não mudaram (2,5/min). |
| Núcleos | `nucleos = vodka` contra `todos` (no oficial) | empate | Tradução 30 → 24 ms, fps igual na mesma faixa de draws |

### 7.2 Tempo de quadro na mesma faixa de draws (fps base; entre parênteses, amostras de 5 s)

| Partida | 2–3 mil | 3–4 mil | 4–5 mil | 5–6 mil | 6–7 mil |
|---|---|---|---|---|---|
| Mod antigo 0.5.4 (PGO da 0.5.3) | 17,9 (10) | 18,3 (12) | 17,8 (24) | 16,8 (22) | 15,7 (11) |
| Oficial, preset leve (partida "boa") | 23,4 (10) | 22,9 (18) | — | 20,3 (3) | — |
| Oficial, teste do LOD | — | 21,5 (8) | 22,6 (3) | 18,4 (3) | 18,5 (7) |
| Port degrau 2 (captura Tracy) | 21,9 (6) | 21,4 (17) | 19,9 (11) | 19,0 (15) | 20,4 (3) |
| Port 3A | 24,3 (15) | 22,8 (14) | 19,8 (18) | 19,4 (9) | 21,1 (3) |
| **Port 3B = RyujinXVI 1.0** | 23,6 (2) | **25,8 (25)** | 20,3 (15) | 18,1 (9) | 18,3 (6) |

As partidas do port usaram o preset do jogador: Untested no original, DLSS qualidade, distância
20%, multidão e trânsito 10%. As do oficial usaram o preset leve, que é mais barato. Por isso a
comparação justa é dentro de cada linha e na mesma faixa de draws.

### 7.3 O PC de teste por dentro (`diagnostico-cpu.txt`)

- **Clock com o jogo rodando:** 6 núcleos P a ~4,1 GHz e 4 núcleos E a ~3,3 GHz, o turbo máximo de
  fábrica com todos os núcleos ocupados. **A placa não cortava energia.**
- **Uso:** as 16 threads perto de 100%. O emulador usava o equivalente a 15 threads, com 145 threads
  ao todo. Uma delas, a principal do jogo, estava em 92% de um núcleo. O "folgado" do Gerenciador
  de Tarefas engana.
- **RAM:** Kingston 16 GB 2666 C16 + Corsair 8 GB 2666 C16, rodando a 2600 MT/s em modo Flex.
- **VBS:** rodando, mas com a Integridade da memória (HVCI) desligada.

---

## 8. O que o Tracy mostrou

Os CSV exportados (`tracy-csvexport` do Tracy 0.14.1) estão em `docs/benchmarks/tracy/`. Os números
abaixo são **ms por quadro somados entre as threads**, da captura de 11/12 com 1.095 quadros, parte
calma e parte no caos.

### 8.1 O teto das cenas calmas: o envio em fila única

A chamada `ExecuteCommandLists` do jogo (8 por quadro) passa **~40 ms por quadro** dentro do envio
do emulador. Isso acontece numa thread só, e **40 ms são um teto de 25 fps**: é exatamente o máximo
que se via nas cenas leves antes do 3B.

| Etapa do envio (`submitzones.rs`) | ms/quadro |
|---|---|
| `small_send`: cópias pequenas e heap de descritores | **15,3** |
| `preludes`: preparação de cada lista (212 por quadro, 40 µs cada) | 8,8 |
| `texture_send` | 6,4 |
| `execute and signal` (driver) | 4,0 |
| `make_waiting`, `sweep`, `card_before`, `steps`, `pieces_send`, `after` | ~5 |

Chamadas ao driver dentro do envio: 205 por quadro, 64 µs cada, ~13 ms.

### 8.2 Tradução (em paralelo, nas threads de tradução)

| Zona | ms/quadro | Por quadro | Custo unitário |
|---|---|---|---|
| `draw: heap buffer views pass` | **35,6** | 1.680 chamadas | Uma thread revisa ~5 mil slots e as outras esperam a mesma trava |
| `stand: an entry built` (entradas de tabela) | 17,3 | 44.800 | 0,39 µs |
| `views: mirror a title slot` | 13,0 | 5.184 | 2,5 µs |
| `set pipeline: the driver's call` | 12,9 | 1.804 | **7,1 µs** (driver NVIDIA) |
| `views: the title creates a view` | 8,9 | 11.750 | 0,76 µs |
| `list: ExecuteIndirect` | 7,2 | 2.792 | 2,6 µs |

### 8.3 As fases que o próprio jogo grava (threads de gravação do jogo)

As mais caras: fase 78 (14 ms), iluminação (11,6), cena e água (11,1), superfície da água (8,7),
fim dos draws (7,0), pré-passe de profundidade (6,4), mapa de reflexos (5,7) e sombras em cascata
(~4–5 cada). É por isso que água, reflexos e sombras em baixo ajudam tanto.

### 8.4 As quedas no caos são travadas de pipeline

No log: 249 linhas `pipeline: stall on draw/dispatch` em ~6 minutos, de 50 a 300 ms cada (e
episódios de ~3,2 s com ~30 pipelines na fila). Todas são do tipo `graphics_no_depth`. O VODKA
**espera** por esses pipelines de propósito: descartar o draw quebrava efeitos persistentes, como
cabelo e caches de céu e luz. A cada mudança de gráficos aparecem pipelines novos.

### 8.5 Comparação com a captura do VODKA 0.5.0 (10/12)

- `SetPipelineState`: 7,6 µs → 7,1 µs.
- Entradas de tabela: 52,5 mil → 44,8 mil por quadro.
- *Host calls*: 216 → 205 por quadro.
- **O `heap buffer views pass` subiu de ~5 ms para 35,6 ms por quadro** entre a captura da 0.5.0 e a
  da 0.5.4, e virou o maior custo da tradução.

---

## 9. O caminho: o que deu certo e o que não deu

Foram dias de testes antes deste port. O que ensinou alguma coisa:

1. **Comparar fps médio engana.** O mesmo trajeto pode ter 3 mil ou 9 mil draws por quadro, conforme
   o lugar e o estado do LOD. Daí nasceu o `comparar-logs.cmd`, que compara faixa por faixa de draws.
2. **"O oficial rodou melhor que o mod" era comparação injusta.** O oficial e o mod liam
   `settings.ini` diferentes (um em baixo, outro em qualidade nativa), e o `jogar.cmd` antigo não
   passava o MFG-Unlocker. Sem ele, o VODKA desligava a geração de quadros e mexia no DLSS sozinho.
   Hoje os dois usam o mesmo arquivo, e o script passa o unlocker como o launcher faz.
3. **PGO com perfil de outra versão regride.** Um `-Cprofile-use` com o perfil da 0.5.3 numa base
   0.5.4 deixa as funções que mudaram sem contagem, e o compilador as trata como frias. O port não
   usa PGO. Se voltar, tem que ser com um perfil gravado na mesma versão.
4. **Mudanças antigas aplicadas em versões novas regrediam.** Daí a regra deste port: partir do
   código puro e fazer cada mudança com chave, medida sozinha.
5. **Acelerar a tradução nem sempre vira fps.** Núcleos P, núcleos híbridos e `heap_scatter` deixaram a
   tradução mais leve sem mudar o fps. O que moveu o fps foi o que tirava trabalho do caminho do
   quadro: o LOD (menos draws) e, muito provavelmente, o `cache_driver` (sem as varreduras de memória;
   ele foi medido junto com `workers_pipelines`, e as travadas de pipeline não mudaram).
6. **"Ritmo estável" (tração) troca fps médio por constância.** Foi um governador de ritmo de quadro
   testado em versões antigas. Saiu do port porque baixa a média por desenho.
7. **Lossless Scaling** (geração de quadros externa) foi testado e não agradou: a geração de quadros
   DLSS integrada ficou melhor.
8. **Página Untested em "ultra" fica errada.** Os valores acima do console não são testados pelo
   VODKA e quebram o visual. "Title", o original, é o seguro.
9. **Series S contra Series X.** As versões antigas abriam o jogo como Series S para ganhar fps, e
   por isso o "title" do menu era o do S. Para o visual do Series X: `console = x`, distância 100%.
   O preço é bem mais processador.
10. **Hardware:** a RAM em Flex (16 + 8) e a VBS pesam pouco mas somam. O limite de energia da H610
    **não** era o problema. Tirar um pente de 8 GB deixaria tudo em single channel, ou seja, pior.

---

## 10. Pistas para quem continuar

Em ordem de potencial, pelo que o Tracy e os logs mostram:

1. **O passe das views de buffer da heap** (35 ms/quadro somados). Uma thread revisa ~5 mil slots por
   quadro enquanto as outras que gravam listas esperam a mesma trava. O branch
   `experimental/passe-heap` divide os slots entre N threads (`LARP_OPT_HEAP_PASS`), com o mesmo
   trabalho por slot e o resultado aplicado na ordem. **Falta medir.**
2. **O envio em fila única (~40 ms/quadro, teto de 25 fps).** Mover parte das *preludes*
   (212 por quadro) para as threads de tradução, quando cada lista fecha, tiraria trabalho da fila.
   O `small_send` (15 ms) é o maior pedaço.
3. **Travadas de pipeline no caos** (2,5 por minuto, de 50 ms a 3,2 s). Descobrir por que alguns
   pipelines `graphics_no_depth` não entram na lista que é montada no carregamento. A lista cresce
   só ~7 por sessão, mas as travadas se repetem. Gravar essas variantes para a abertura seguinte
   acabaria com elas.
4. **`SetPipelineState` a 7 µs** (1.800 por quadro, dentro do driver). Ordenar ou reduzir as trocas
   onde a ordem dos draws permite.
5. **Perfil Series X.** Medir quanto custa por fase e ver se o LOD hold com distância média dá o
   visual do X a um custo aceitável.
6. **PGO com perfil próprio da mesma versão** (a infraestrutura existiu nos mods antigos).

---

## 11. Como medir do jeito certo

1. **Um degrau por vez.** Mude uma linha do `opcoes.ini`, ou duas que só tiram trabalho.
2. **O mesmo trajeto**, de 5 minutos, com um trecho de caos.
3. **Não mexa no menu durante a partida.** O comparador avisa quando houve mudança.
4. **Feche pelo menu** e rode o `comparar-logs.cmd`.
5. Leia o **VEREDITO**: ≥ +3% é ganho, ≤ −3% é perda, no meio é empate. Leia também as
   **travadas por minuto** e o **quadro lento típico (95%)**.
6. Para saber *por quê*: use o `jogar-tracy.cmd` e grave 30 s calmo e 30 s no caos com o
   `tracy-profiler` 0.14.1. Depois rode o `exportar-tracy.cmd` e compare com os CSV de
   `docs/benchmarks/tracy/`.

O log do emulador escreve a cada 5 s uma linha `host: X fps, Y ms/frame (Z ms preparing ...), N
draws/frame`. Todo o comparador se baseia nela.

---

## 12. Estrutura do repositório e licença

```
RyujinXVI/
├─ apps/, crates/, launcher/, shaders/, scripts/, third-party/   código do VODKA 0.5.4 + mudanças do port
├─ ryujinxvi/                    o kit: scripts, opcoes.ini, presets
│  ├─ bin/                       ryujinxvi.ps1, compilar.ps1, comparar-logs.ps1, diagnostico-cpu.ps1, otimizar-windows.ps1
│  ├─ config/                    graficos-leve.ini, graficos-console.ini
│  └─ *.cmd                      atalhos (seção 3)
├─ docs/
│  ├─ benchmarks/                amostras, comparações, diagnóstico, profiles do Tracy
│  └─ VODKA-README.md            o README original do VODKA
├─ CREDITS.md
└─ LICENSE                       GPL-3.0 (a do larp e do VODKA)
```

Licença: **GPL-3.0**, a mesma do larp e do VODKA. Quem distribuir o binário precisa oferecer o código
correspondente, que é este repositório.
