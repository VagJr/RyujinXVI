# Arquitetura: como o RyujinXVI roda o jogo

## As peças

| Peça | Onde | O que faz |
|---|---|---|
| `vodka.exe` (núcleo) | `apps/larp` + `crates/*` | Carrega o executável do jogo (PE x86-64 do Xbox) na memória do PC, liga as importações do sistema do console a implementações próprias (HLE), e traduz o Direct3D 12 do console para o Direct3D 12 do PC |
| `RyujinXVI.exe` (launcher) | `launcher/` (Tauri: Rust + TypeScript) | Configura, prepara shaders, abre o núcleo com as variáveis certas, atualiza |
| Shaders de substituição | `shaders/replace` → `shader-replace/` | HLSL escrito à mão ou adaptado da tradução, compilado com o DXC |

Os crates principais:

- `larp-pe`, `larp-loader`: lê o PE do jogo, mapeia, reloca e corrige instruções que o processador do PC não tem (`console_insn.rs`: `clzero`, `extrq/insertq`, `mwaitx`...).
- `larp-hle`: o sistema do console (threads, memória, arquivos, entrada, áudio XMA/Opus) e o posicionamento das threads nos núcleos (`modules/placement.rs`).
- `larp-gpu`: a tradução gráfica. O coração do RyujinXVI está aqui.
- `larp-shader`, `larp-pipeline`: tradução dos shaders do console para DXIL do PC e o cache de pipelines.
- `larp-game`: o que é específico do título (configurações do F10, ganchos).

## O caminho de um quadro

```
thread do jogo ──grava──► lista "fina" (palavras de comando do console)
                              │ Execute
                              ▼
          ┌──────────── núcleo de envio (larp-submit-ahead) ────────────┐
          │ espera a tradução das listas deste envio (ajuda se preciso) │
          │ prepara: cópias de memória, descritores (heap direto),      │
          │ texturas novas e mips, objetos que mudaram (write-watch)     │
          └────────────────────────────┬─────────────────────────────────┘
tradutoras (larp-list-0..N) ◄──fila────┘           │
  cada draw: bind (heaps, assinatura, pipeline,     │
  tabelas de textura, constantes) + ExecuteIndirect │
  → lista D3D12 do PC → fechamento (larp-close ×4)  │
                                                    ▼
                            linha do driver (larp-driver)
                ExecuteCommandLists / Signal / Wait / Present, na ordem
                                                    ▼
                         placa → DLSS/FSR → geração de quadros → tela
```

- **Listas finas (`list/thin.rs`)**: o jogo grava "palavras" (comandos do console); a tradução acontece depois, em paralelo, nas tradutoras. Uma lista grande cujo tradutor ficou para trás é dividida em partes (`LARP_THIN_SPLIT`); o regulador divide mais cedo quando a cena enche.
- **Núcleo de envio (`submitahead.rs`)**: o jogo só entrega e segue simulando. A espera pela tradução, o preparo e o envio ficam aqui, em ordem.
- **Linha do driver (`driverline.rs`)**: todas as chamadas às filas da GPU vão para uma thread só, na ordem exata, enquanto o envio já prepara a próxima submissão. Pontos de espera: o início de cada present, mapear tiles, soltar uma fila.
- **Reescrita de tabelas globais**: na 1ª vez que um bloco de descritores é usado no quadro, a thread do jogo o reescreve. As traduções pendentes que poderiam ler aquele bloco precisam acabar antes. 7.8.4: no mesmo quadro, só as listas começadas antes; 9.1: por tabela, menos a 1ª do quadro (o "freio" que mantém o jogo e as tradutoras no mesmo passo).
- **Heap direto (`heapfeed.rs`)**: com Resizable BAR, os descritores são escritos direto na memória de vídeo; cópias que caem nos mesmos bytes ficam em ordem, as outras em paralelo.
- **Texturas (`texevents.rs`, `mips.rs`)**: texturas novas criadas fora da trava global; a rajada de mips da mira lida por ajudantes e enviada no envio seguinte se ainda não estiver pronta.
- **Relógio de quadros (`frame.rs`)**: mede cada quadro; o ritmo suave só segura o quadro abaixo de 92% da mediana (sem tirar fps), o firme segura no percentil 85.

## Threads e núcleos

| Thread | Quantas | Onde (perfil console, Intel híbrido) |
|---|---|---|
| Jogo (simulação, gravação das fases) | ~40, 5-8 gravando | núcleos P |
| Tradutoras `larp-list-N` | 1 por núcleo P (6 no i5-13400F) | núcleos P, acima do normal, giram 50 µs |
| Envio `larp-submit-ahead` | 1 | núcleos P, prioridade do quadro |
| Driver `larp-driver`, fechamento `larp-close` | 1 + 4 | núcleos P |
| Compilação de pipelines, leitura do disco | 4 + auto | núcleos E |
| Threads de fundo do driver (D3D Background Thread) | do driver | núcleos E (e a recompilação de fundo desligada) |

A auditoria de CPU (`cpuaudit.rs`) mede tudo isso a cada 10 s no log.

## Memória

- **mimalloc** é o alocador global; o modo leve (padrão) devolve memória ao sistema em 200 ms e compromete páginas sob demanda.
- **Memória reservada**: `SetProcessWorkingSetSizeEx` com mínimo rígido, limitado à metade da RAM.
- **Coleções do estado de lista** guardam capacidade entre resets (vetores até 1 MB; tabelas hash 256 KB — limpar uma hash grande zera a capacidade inteira).
- **Texturas de host sem zerar** (`D3D12_HEAP_FLAG_CREATE_NOT_ZEROED`): no console a memória nunca é zerada.

## O launcher

- `launcher/src`: a interface (TypeScript, Vite). A aba RyujinXVI é `src/ryujinxvi/`.
- `launcher/src-tauri/src`: o backend (Rust, Tauri 2). O módulo `ryujinxvi/` tem o `opcoes.ini` (esquema, leitura e escrita preservando comentários, tradução para variáveis), a detecção do PC, os perfis, o plano de energia, os presets do motor e a compilação.
- O atualizador (`updater.rs`) pergunta ao GitHub do projeto pela última versão, baixa `RyujinXVI-win64.zip`, confere o SHA-256 de `SHA256SUMS.txt`, confere que o núcleo e o launcher têm a mesma identidade de compilação (`VODKA-BUILD-ID`) e que o launcher declara a versão da tag, e só então troca os arquivos (com volta automática se algo falhar).
