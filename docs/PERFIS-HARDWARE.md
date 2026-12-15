# Perfis por hardware

O launcher monta, para cada PC, os valores do `opcoes.ini` que combinam com aquele processador, placa de vídeo e memória. Este documento explica o que é detectado, as regras e o porquê de cada uma. O código: [`launcher/src-tauri/src/ryujinxvi/hw.rs`](../launcher/src-tauri/src/ryujinxvi/hw.rs) (detecção) e [`perfil.rs`](../launcher/src-tauri/src/ryujinxvi/perfil.rs) (regras, com testes para o PC de referência, um Ryzen X3D e uma CPU pequena).

## O que é detectado

| Item | Como | Para quê |
|---|---|---|
| Fabricante e nome do processador | CPUID (folhas 0 e 0x80000002-4) | Intel x AMD; letras do modelo |
| Família, modelo, AVX2, AVX-512 | CPUID 1 e 7 | AVX2 é obrigatório (o núcleo é x86-64-v3) |
| Núcleos, threads, SMT | `GetLogicalProcessorInformationEx` (núcleos) | Quantas tradutoras, quanto giro |
| Classe de eficiência de cada núcleo | o mesmo registro (byte da classe) | Intel híbrido: núcleos P (classe mais alta) e E |
| Caches L2 por núcleo e L3 por grupo | o mesmo (registros de cache e máscaras) | Ryzen com 2 CCDs (dois L3) e X3D (um L3 maior) |
| Letras do modelo, geração, notebook | o nome do processador (ex.: `i5-13400F` → `F`, 13ª; `7840HS` → `HS`, notebook) | Notebook: energia e giro |
| Placa, fabricante (PCI), VRAM, driver | DXGI (adaptador de alto desempenho) | Família (RTX 30, RX 7000, Arc...), DLSS x FSR, avisos |
| RAM total e livre | `GlobalMemoryStatusEx` | Memória reservada, cache do driver |
| Modo de Desenvolvedor, HAGS, Modo de Jogo | Registro do Windows | Avisos (o driver só desliga a recompilação de fundo com o Modo de Desenvolvedor) |

O motor VODKA já coloca as threads do jogo nos "melhores núcleos" sozinho (`larp-hle/src/modules/placement.rs`): os da classe mais rápida e, entre eles, os que ficam sob o maior L3 — isso cobre os núcleos P da Intel, o CCD com V-Cache dos X3D e um CCD só nos Ryzen de dois CCDs. O perfil decide **quantas** threads, **quanto giro**, **onde fica o fundo** e **quanta memória**.

## As regras

**Núcleos do jogo** = núcleos rápidos sob o mesmo L3 (Intel híbrido: os P; Ryzen de 2 CCDs ou X3D: os de um CCD).

| Opção | Regra | Por quê (medido no PC de referência) |
|---|---|---|
| `perfil_cpu` | `console` com 4+ núcleos do jogo; senão `normal` | No console o jogo tem 7 núcleos iguais. Preso nos P, nada dele cai num núcleo E (~3,3 GHz contra ~4,1) |
| `tradutoras_console` | 1 por núcleo do jogo, de 3 a 8; sem SMT e sem núcleos sobrando, 2 a menos (mín. 3) | 6 tradutoras em 6 P mediram melhor que 8 nas cenas pesadas; sem SMT elas disputariam o núcleo com as threads do jogo |
| `giro_tradutoras_us` | 50 µs se sobram 6+ processadores lógicos; 20 em notebook ou com pouca sobra; 0 com 8 threads ou menos | Girar pega a próxima lista sem a demora de acordar, mas gasta o processador que gira |
| `threads_gravacao` | 8 com 12+ threads; 6 com 8+; senão 5 | 8 mediu melhor em 16 threads (o 0.7.3 usava 6) |
| `workers_pipelines` | Intel híbrido: 1 por núcleo E (2 a 8); senão automático | Compilam sem tirar os P do jogo |
| `nucleos_hibridos`, `driver_nos_nucleos_e` | sim só em CPUs com núcleos E (o driver só com 4+ E) | Driver e fundo nos E, P livres |
| `instrucoes_amd` | Intel: sim. AMD: não | O jogo usa instruções Zen 2 (SSE4a, `clzero`, `mwaitx`); o Ryzen executa direto |
| `fechar_em_paralelo` | 4 threads com 12+ threads; 2 com 8+; senão não | O fechamento tirou 15-25 ms por quadro da thread de envio, mas com pouca CPU vira disputa |
| `threads_textura`, `ajudantes_textura` | 4/6 com 16 threads; 4/4 com 12; 2/2 abaixo | Proporcional à CPU |
| `energia` | Desktop: máxima. Notebook: a do Windows | Em notebook o limite de energia e de temperatura manda |
| `memoria_reservada_gb` | <14 GB: 0; 16: 4; 24: 8; 32: 10; 48+: 12 | 8 GB em 24 GB no PC de referência; nunca mais que metade da RAM (o núcleo também limita) |
| `cache_driver` | manter com 16+ GB | +3,7% medido; com pouca RAM o motor tira o cache |
| `vistas_guardadas` | 20 com menos de 7 GB de vídeo; senão 30 | 30 levou o fps ao máximo de uma vez |
| `heap_direto`, `objetos_diretos` | sim (sem Resizable BAR o motor volta sozinho para a fila de cópia) | Menos cópias por quadro |

**Sugestões (não automáticas):** console Series X só com 16+ GB de vídeo, placa RTX 40/50 ou RX 7000/9000 e 8+ núcleos do jogo; senão Series S. Upscaler: DLSS em RTX, FSR nas outras.

## Letras do modelo

| Letras | Significado | Efeito no perfil |
|---|---|---|
| K, KF, KS, X | Desbloqueado / clock alto | Nada extra (o giro já é 50 µs no desktop) |
| F | Sem vídeo integrado | Nenhum: o port usa a placa dedicada |
| H, HX, HS, HK, U, P, V | Notebook | Energia do Windows, giro 20 µs, aviso para jogar na tomada |
| G (Ryzen) | Com vídeo integrado, L3 menor | O vídeo integrado não roda o jogo: use a dedicada |
| X3D | 3D V-Cache | Jogo no CCD com mais cache; tradutoras = núcleos desse CCD |
| Core Ultra | Meteor/Lunar/Arrow Lake | Tratado como Intel híbrido. Arrow Lake não tem Hyper-Threading: as tradutoras dividem os núcleos P com o jogo (ainda sem medição nessa família) |

## Placas de vídeo

| Família | Situação no motor | Avisos |
|---|---|---|
| NVIDIA RTX 30/40/50 | Testada (RTX 3060 é o PC de referência; RTX 3070 é o do VODKA) | Ligue o HAGS |
| NVIDIA RTX 20 | Funciona | Sem Resizable BAR oficial: heap direto volta para a cópia |
| NVIDIA GTX 16 | Sem DLSS e sem RT por hardware | Use FSR |
| NVIDIA GTX 10 | Sem mesh shaders | Objetos podem faltar |
| AMD RX 6000/7000/9000 | Experimental | Comece com FSR; recursos NVIDIA desligados |
| Intel Arc | Não verificada | Resizable BAR obrigatório |
| Vídeo integrado | Não suportado | — |

## Medido x derivado

Só a combinação **Intel 6P+4E com RTX 30** foi medida — a aba RyujinXVI mostra "perfil medido". As outras são **derivadas**: as mesmas regras levadas a outra topologia, sem benchmark ainda. Para entrar na tabela, siga "Como medir o seu PC" em [`BENCHMARKS.md`](BENCHMARKS.md) e mande no [Discord](https://discord.gg/z4JXVuchn3).
