# Opções do núcleo (`opcoes.ini`)

Todas as opções que a aba **RyujinXVI → Opções do núcleo** mostra, com o valor padrão (o medido melhor no PC de referência), os valores aceitos e o que cada uma faz. A tabela de variáveis `LARP_*` está no fim. O arquivo fica na pasta do launcher (instalação portátil) e pode ser editado à mão: o launcher mantém os comentários. Opções marcadas com **perfil** são ajustadas pelo perfil de hardware (botão *Aplicar perfil deste PC*).

> Este arquivo é gerado a partir de `launcher/src-tauri/src/ryujinxvi/opcoes.rs` (a mesma tabela que a interface usa).

## Processador e threads

| Chave | Nome | Padrão | Aceita | O que faz |
|---|---|---|---|---|
| `perfil_cpu` | Perfil de CPU **perfil** | `console` | `console` (Console (jogo nos núcleos rápidos)), `normal` (Normal) | console: o jogo fica preso nos núcleos rápidos (P-cores, ou o CCD com mais cache nos Ryzen), uma tradutora por núcleo rápido e tradutoras que giram antes de dormir. normal: o Windows e o VODKA decidem, como na 9.1. |
| `tradutoras_console` | Tradutoras (perfil console) **perfil** | `6` | 1 a 16 threads | Quantas threads traduzem as listas de desenho do jogo no perfil console. O ideal medido é uma por núcleo rápido físico (6 no i5-13400F). |
| `giro_tradutoras_us` | Giro das tradutoras **perfil** | `50` | 0 a 200 µs | Quanto tempo a tradutora gira esperando a próxima lista antes de dormir. Pega a lista seguinte sem a demora de acordar. 0 = não gira (melhor em notebooks e CPUs de 4 núcleos). |
| `tradutores` | Tradutoras (perfil normal) *(avançada)* | `auto` | `auto` (Automático), 1 a 16 threads | Só no perfil normal: auto = o VODKA escolhe (metade das threads, 2 a 8). |
| `nucleos` | Núcleos do jogo *(avançada)* | `vodka` | `vodka` (VODKA (melhores núcleos)), `rapidos` (Só os rápidos), `todos` (Todos (Windows decide)), `console` (Um núcleo por núcleo do Xbox) | Onde ficam as threads do jogo no perfil normal. No perfil console o jogo sempre fica nos núcleos rápidos. |
| `posicionamento_v070` | Prioridades do port *(avançada)* | `nosso` | `nosso` (RyujinXVI), `vodka` (VODKA original) | RyujinXVI: as prioridades medidas do port (núcleos rápidos, envio no máximo). VODKA: deixa o motor original decidir (1 a 2 fps a menos nas cenas pesadas no PC de referência). |
| `nucleos_hibridos` | Núcleos híbridos **perfil** | `sim` | `sim` (Sim), `nao` (Não) | CPUs híbridas (Intel 12ª a 14ª geração, Core Ultra): tradutoras nos núcleos P acima do normal, compilação de pipelines e leitura do disco nos núcleos E. Em CPU sem núcleos E não faz nada. |
| `prioridade_quadro` | Prioridade do quadro **perfil** | `sim` | `sim` (Sim), `nao` (Não) | A thread que envia o quadro em prioridade máxima e as que gravam listas acima do normal. |
| `prioridade_tradutoras` | Prioridade das tradutoras *(avançada)* | `acima` | `acima` (Acima do normal), `demanda` (Sob demanda), `normal` (Normal) | acima = como na versão definitiva; demanda = sobem só quando o envio espera por elas (padrão do 0.7.3). |
| `prioridade_gravacao` | Prioridade da gravação *(avançada)* | `nao` | `sim` (Sim), `nao` (Não) | Sobe as threads do jogo enquanto gravam draws. Medido na 7.8.3: as tradutoras perderam CPU e as cenas médias caíram 2 fps. Fica não. |
| `threads_gravacao` | Threads de gravação **perfil** | `8` | 5 a 8 threads | Threads do jogo que gravam os draws (5 a 8). 8 em CPUs com 12 ou mais threads; menos em CPUs pequenas. |
| `workers_pipelines` | Compiladores de pipeline **perfil** | `4` | `auto` (Automático), 1 a 16 threads | Threads que compilam pipelines com o jogo rodando. Em CPUs híbridas, o número de núcleos E; nas outras, automático. |
| `streaming` | Leitura do disco *(avançada)* | `auto` | `auto` (Automático), 1 a 8 threads | Threads que leem os arquivos do jogo (DirectStorage). |
| `prioridade` | Prioridade do processo | `alta` | `alta` (Alta), `acima` (Acima do normal), `normal` (Normal) | Prioridade do jogo no Windows enquanto roda. |
| `energia` | Energia do processador **perfil** | `maxima` | `maxima` (Máxima durante o jogo), `windows` (Como está no Windows) | máxima: núcleos sem estacionar, frequência mínima 100% e turbo agressivo enquanto o jogo roda; tudo volta ao normal quando o jogo fecha. Em notebook, use na tomada. |
| `otimizacao_fundo_driver` | Recompilação de fundo do driver | `desligada` | `desligada` (Desligada), `ligada` (Ligada) | O driver de vídeo recompila shaders em segundo plano (D3D Background Thread, até 3-4 threads nos picos). Desligada libera a CPU. Precisa do Modo de Desenvolvedor do Windows ligado. |
| `driver_nos_nucleos_e` | Driver nos núcleos E **perfil** | `sim` | `sim` (Sim), `nao` (Não) | As threads de fundo do driver vão para os núcleos E (só CPUs híbridas). |
| `instrucoes_amd` | Instruções AMD do Xbox **perfil** | `sim` | `sim` (Sim), `nao` (Não) | O jogo foi compilado para o Zen 2 do Xbox e usa instruções que a Intel não tem (SSE4a extrq/insertq, monitorx/mwaitx, laços de clzero). sim = reescritas uma vez em vez de uma exceção a cada execução. Intel: sim. AMD Ryzen: não precisa (o processador já as tem). |

## Tradução e envio dos quadros

| Chave | Nome | Padrão | Aceita | O que faz |
|---|---|---|---|---|
| `nucleo_envio` | Núcleo de envio | `sim` | `sim` (Sim), `nao` (Não) | O jogo entrega as listas e segue a simulação; tradução, preparo e envio correm em ordem numa thread própria. Não = envio na thread do jogo. |
| `nucleo_traducao` | Núcleo de tradução | `sim` | `sim` (Sim), `nao` (Não) | A espera pela tradução (10-22 ms nos quadros pesados) sai da thread do jogo para a thread de envio. |
| `envio_em_dois_estagios` | Envio em dois estágios | `sim` | `sim` (Sim), `nao` (Não) | As chamadas ao driver (ExecuteCommandLists, Signal, Present) vão para uma thread própria, na mesma ordem, enquanto a próxima submissão já é preparada. |
| `apresentar_adiantado` | Present adiantado | `sim` | `sim` (Sim), `nao` (Não) | O present vai para a fila da thread de envio e o jogo já simula o quadro seguinte. |
| `prioridade_envio` | Listas do envio primeiro *(avançada)* | `sim` | `sim` (Sim), `nao` (Não) | Quando o envio espera as tradutoras, as listas desse envio passam na frente das do próximo quadro. |
| `maiores_primeiro` | Maiores primeiro *(avançada)* | `sim` | `sim` (Sim), `nao` (Não) | As listas maiores começam primeiro (encurta a cauda do quadro). |
| `dividir_listas` | Dividir listas grandes *(avançada)* | `10` | 0 a 32 pedaços | Atraso (em pedaços) a partir do qual uma lista grande é dividida em partes traduzidas ao mesmo tempo. 0 = não divide. |
| `dividir_minimo` | Tamanho mínimo da parte *(avançada)* | `16` | 4 a 64 pedaços | Cada parte é uma lista a mais para fechar e entregar; partes maiores refazem menos tabelas. |
| `dividir_ocupados` | Não dividir com todas ocupadas *(avançada)* | `2` | 0 a 16 | Só divide quando uma tradutora pode pegar a parte nova. 2 foi o melhor medido. |
| `troca_tradutor` | Troca de gravação *(avançada)* | `4` | 0 a 16 pedaços | A cada quantos pedaços uma tradutora pode trocar para a gravação que o envio espera. |
| `regulador` | Regulador de tradução *(avançada)* | `sim` | `sim` (Sim), `nao` (Não) | Divide as listas mais cedo quando a cena enche. |
| `fechar_em_paralelo` | Fechar listas em paralelo **perfil** | `sim` | `sim` (Sim (4 threads)), `nao` (Não), 1 a 8 threads | O Close() das listas traduzidas vai para threads de fechamento (15-25 ms por quadro tirados da thread de envio). |
| `deferir_listas` | Listas deferidas *(avançada)* | `auto` | `auto` (Automático), `1` (Sempre), `0` (Nunca) | Com o núcleo de envio ligado é sempre 1. |
| `reescrita_por_quadro` | Reescrita por quadro *(avançada)* | `sim` | `sim` (Sim), `nao` (Não) | A reescrita de uma tabela global no mesmo quadro espera só as listas começadas antes dela. |
| `reescrita_por_tabela` | Reescrita por tabela *(avançada)* | `quadro` | `quadro` (1ª do quadro espera tudo), `sim` (Sempre por tabela), `nao` (Não) | 9.1: a 1ª reescrita de cada quadro espera tudo (o freio de um quadro fica) e as outras só as listas que ligaram aquela tabela. |
| `prioridade_reescrita` | Prioridade da reescrita *(avançada)* | `nao` | `sim` (Sim), `nao` (Não) | As listas que a reescrita espera passam na frente na fila das tradutoras. |
| `espera_reescrita_us` | Espera da reescrita *(avançada)* | `vodka` | `vodka` (300 µs (padrão)), 0 a 5000 µs | Quanto um envio espera a reescrita de uma tabela antes do caminho síncrono. Não aumente. |
| `heap_paralelo` | Heap em paralelo | `sim` | `sim` (Sim), `nao` (Não) | As threads do jogo copiam descritores para a placa ao mesmo tempo; só esperam entre si as cópias que caem nos mesmos bytes (39 → 15 ms de espera por quadro). |
| `varredura_fatias` | Varredura em fatias *(avançada)* | `4` | 0 a 16 fatias | Varredura das vistas guardadas em fatias, a cada 4 quadros. 0 = a do 0.7.3. |
| `heap_direto` | Heap direto na placa **perfil** | `sim` | `sim` (Sim), `nao` (Não) | Heap de descritores escrito direto na memória da placa (precisa de Resizable BAR; sem ele o motor volta sozinho para a fila de cópia). |
| `objetos_diretos` | Objetos direto na placa **perfil** | `sim` | `sim` (Sim), `nao` (Não) | Os buffers que o jogo reescreve a cada quadro (carros, pessoas) vão direto para a memória da placa, sem cópia (Resizable BAR). |
| `objetos_so_se_mudaram` | Objetos só se mudaram | `sim` | `sim` (Sim), `nao` (Não) | Buffers abertos só sobem no envio se o jogo escreveu neles (write-watch). Tirou 8-10 ms por quadro. |
| `juntar_copias` | Juntar cópias da heap *(avançada)* | `perto` | `perto` (Perto (4096 B)), `longe` (Longe (8192 B)), `vodka` (VODKA (2048 B)) | Cópias pequenas da heap juntadas por cima de buracos: menos cópias por quadro. |
| `heap_scatter` | Heap por compute shader *(avançada)* | `nao` | `sim` (Sim), `nao` (Não) | Experimental do VODKA. Não mostrou ganho. |
| `envio_peso` | Peso do envio em grupos *(avançada)* | `vodka` | `vodka` (Automático), 1 a 100000 | Envio do quadro em grupos enquanto o resto é preparado. |
| `envio_partes` | Partes do envio *(avançada)* | `vodka` | `vodka` (Automático), `2` (2), `3` (3) | Em quantas partes o envio é dividido. |
| `nomes_pipelines` | Nomes das pipelines *(avançada)* | `nao` | `sim` (Sim), `nao` (Não) | Anotar o nome de cada pipeline por lista (só serve para relatório de erro). Não = trabalho a menos. |

## Memória, texturas e áudio

| Chave | Nome | Padrão | Aceita | O que faz |
|---|---|---|---|---|
| `memoria_reservada_gb` | Memória reservada **perfil** | `8` | 0 a 64 GB | O Windows não tira páginas do jogo abaixo disso, mesmo com navegador aberto: sem falta de página no meio do quadro. Limitado a metade da RAM e ao livre menos 2 GB. 0 = não reserva. |
| `modo_memoria` | Alocador de memória *(avançada)* | `leve` | `leve` (Leve (10.0/10.1.2)), `ram` (Segura RAM (10.1)) | leve = o alocador que mediu melhor. ram = o da 10.1 (segura memória livre 10 s e compromete páginas de uma vez): mediu 2-3 fps a menos. |
| `texturas_sem_zerar` | Texturas sem zerar | `sim` | `sim` (Sim), `nao` (Não) | Texturas de host criadas sem zerar a memória (como no console). Se aparecer textura com ruído por um instante: não. |
| `vistas_guardadas` | Vistas guardadas **perfil** | `30` | 4 a 240 quadros | Quadros que uma vista de textura/buffer fica guardada sem uso. 30 levou o fps ao máximo de uma vez; se aparecer textura sumindo, baixe para 15. |
| `cache_texturas` | Cache de texturas por thread | `sim` | `sim` (Sim), `nao` (Não) | Tira uma trava global que as tradutoras disputavam a cada vista de textura. |
| `threads_textura` | Threads de textura **perfil** | `4` | 1 a 8 threads | Threads que leem e preparam texturas novas (a rajada ao mirar). 4 = medido melhor. |
| `ajudantes_textura` | Ajudantes do dreno de texturas **perfil** | `6` | 0 a 12 threads | Ao mirar, a leitura das texturas pendentes é dividida entre ajudantes (tirou a queda de ~5 fps por 2 s). |
| `mips_sem_espera` | Mips sem espera | `sim` | `sim` (Sim), `nao` (Não) | Ao mirar, o que ainda está sendo criado vai no envio seguinte (a textura anterior aparece por 1-2 quadros) em vez de parar o quadro 10-81 ms. |
| `bias_texturas` | Nitidez das texturas com upscaler | `auto` | `auto` (Automático), `forte` (Forte (NVIDIA)), `nao` (Não) | Bias de mip com DLSS/FSR: texturas na nitidez da resolução da tela. forte pode cintilar em grades. |
| `segurar_lod` | Segurar a distância de detalhe | `sim` | `sim` (Sim), `nao` (Não) | O jogo volta a escala de detalhe para 1.0 ao carregar o mundo; o port devolve o valor escolhido. Medido: 6300 → 3900 draws e 18,5 → 22 fps no mesmo lugar. |
| `cache_driver` | Cache de shaders do driver **perfil** | `manter` | `manter` (Manter na RAM), `vodka` (Como no VODKA) | manter = não varre a memória do processo para tirar o cache do driver (5 varreduras de 5-12 s). Medido +3,7%. |
| `audio_folga_ms` | Folga do áudio | `150` | 0 a 500 ms | Com quadros de 70-150 ms o som esvaziava e picotava. 150 = padrão; 250 se ainda picotar; 0 = original (60). |

## Ritmo dos quadros (estabilidade)

| Chave | Nome | Padrão | Aceita | O que faz |
|---|---|---|---|---|
| `ritmo_estavel` | Ritmo estável | `auto` | `auto` (Suave (recomendado)), `firme` (Firme (percentil)), `nao` (Desligado), 10 a 240 fps | suave: só segura o quadro rápido demais (abaixo de 92% da mediana), sem tirar fps. firme: o passo do percentil (mais estável, menos fps). Um número = passo fixo nesse fps. |
| `ritmo_piso_pct` | Piso do modo suave *(avançada)* | `92` | 50 a 100 % | No modo suave, a fração da mediana abaixo da qual um quadro é segurado. |
| `ritmo_janela` | Janela *(avançada)* | `90` | 10 a 600 quadros | Quadros considerados (90 ≈ 3 s). |
| `ritmo_percentil` | Percentil (firme) *(avançada)* | `85` | 50 a 99 % | Mais alto = mais estável e um pouco menos fps. |
| `ritmo_fps_max` | Teto do passo *(avançada)* | `0` | 0 a 240 fps | 0 = o do jogo. |
| `ritmo_fps_min` | Piso do passo *(avançada)* | `15` | 0 a 120 fps | Abaixo dele o núcleo não segura. |

## Medições e diagnóstico

| Chave | Nome | Padrão | Aceita | O que faz |
|---|---|---|---|---|
| `rastrear_envio` | Rastrear envios lentos | `60` | 0 a 1000 ms | Envios acima de N ms vão para o log com o tempo de cada parte. 0 = desliga. |
| `medir` | Tempos da placa | `nao` | `sim` (Sim), `nao` (Não) | Timestamps por pipeline no log. Só para capturas curtas de diagnóstico. |
| `medir_excecoes` | Contar instruções AMD *(avançada)* | `nao` | `sim` (Sim), `nao` (Não) | Conta as instruções AMD que caem em exceção (log a cada 10 s). |
| `rt_rapido` | Ray tracing rápido nos objetos *(avançada)* | `nao` | `sim` (Sim), `nao` (Não) | Estruturas de ray tracing montadas para traçar rápido também nos objetos (experimental). |

## Variáveis que cada opção vira

O launcher limpa todas estas variáveis antes de abrir o jogo e põe só as que o `opcoes.ini` pede (a tradução é o porte linha a linha do antigo `vodka.ps1`, em `ambiente()` de `opcoes.rs`; uma regra posterior vence a anterior, como no script).

| Opção | Variável | Observação |
|---|---|---|
| `perfil_cpu = console` | `LARP_CORES=fast`, `LARP_THIN_THREADS=<tradutoras_console>`, `LARP_THIN_SPIN_US=<giro_tradutoras_us>` | vence `nucleos` e `tradutores` |
| `nucleos` | `LARP_CORES` (`rapidos`=fast, `todos`=free, `console`=title) | só no perfil normal |
| `tradutores` | `LARP_THIN_THREADS` | só no perfil normal |
| `posicionamento_v070 = vodka` | tira `LARP_CORES`, `LARP_OPT_HYBRID`, `LARP_OPT_FRAME_PRIO`, `LARP_DSTORAGE_WORKERS`, `LARP_IN_WORLD_PIPELINE_WORKERS` | |
| `nucleos_hibridos` / `prioridade_quadro` | `LARP_OPT_HYBRID` / `LARP_OPT_FRAME_PRIO` | |
| `prioridade_tradutoras` | `LARP_THIN_PRIORITY` (above / demand / normal) | |
| `prioridade_gravacao` | `LARP_RECORD_PRIORITY=1` | |
| `threads_gravacao` | `LARP_SUBRENDER_WORKERS` | substitui o valor das Configurações do launcher |
| `workers_pipelines` | `LARP_IN_WORLD_PIPELINE_WORKERS` | |
| `streaming` | `LARP_DSTORAGE_WORKERS` | |
| `otimizacao_fundo_driver = ligada` | `LARP_DRIVER_BACKGROUND=1` | |
| `driver_nos_nucleos_e = nao` | `LARP_DRIVER_ON_E=0` | |
| `instrucoes_amd` | `LARP_SSE4A_PATCH`, `LARP_MWAITX_PATCH`, `LARP_CLZERO_PATCH`, `LARP_CLZERO_PTR_LOOP` | |
| `nucleo_envio` | `LARP_DEFER_LISTS=1`, `LARP_SUBMIT_AHEAD=1` | |
| `nucleo_traducao` | `LARP_SUBMIT_AHEAD_THIN` | só com o núcleo de envio |
| `envio_em_dois_estagios` | `LARP_DRIVER_LINE` | |
| `apresentar_adiantado` | `LARP_PRESENT_AHEAD=1` | só com o núcleo de envio |
| `prioridade_envio` / `maiores_primeiro` | `LARP_THIN_EARLY_PRIORITY` / `LARP_THIN_LARGEST_FIRST` | |
| `dividir_listas` / `dividir_minimo` / `dividir_ocupados` / `troca_tradutor` | `LARP_THIN_SPLIT` / `LARP_THIN_SPLIT_MIN` / `LARP_THIN_SPLIT_BUSY` / `LARP_THIN_QUANTUM` | |
| `regulador = nao` | `LARP_THIN_REGULATOR=0` | |
| `fechar_em_paralelo` | `LARP_CLOSE_POOL` (sim = 4), `LARP_CLOSE_PARALLEL=0` | |
| `deferir_listas` | `LARP_DEFER_LISTS` | |
| `reescrita_por_quadro = nao` / `reescrita_por_tabela` / `prioridade_reescrita` / `espera_reescrita_us` | `LARP_CORE_FRAME_SETTLE=0` / `LARP_TABLE_SETTLE` / `LARP_CORE_SETTLE_PRIORITY` / `LARP_CORE_REWRITE_WAIT_US` | |
| `heap_paralelo` / `heap_direto` / `objetos_diretos` | `LARP_HEAP_DIRECT_PARALLEL` / `LARP_HEAP_DIRECT` / `LARP_OBJECT_DIRECT` | |
| `varredura_fatias` | `LARP_SWEEP_SLICES`, `LARP_STRIPED_SWEEP=1` | |
| `objetos_so_se_mudaram` | `LARP_OBJECT_SKIP_CLEAN` | |
| `juntar_copias` | `LARP_HEAP_GAP` (perto 4096, longe 8192) | |
| `heap_scatter` / `envio_peso` / `envio_partes` / `nomes_pipelines = nao` | `LARP_HEAP_SCATTER` / `LARP_SEND_AS_PREPARED_MIN_WEIGHT` / `LARP_SEND_AS_PREPARED_PARTS` / `LARP_OPT_PIPELINE_NAMES=0` | |
| `memoria_reservada_gb` | `LARP_RESERVE_MEMORY_GB` | |
| `modo_memoria = ram` | `LARP_MEM_MODE=ram` | |
| `texturas_sem_zerar = nao` | `LARP_TEXTURE_NOT_ZEROED=0` | |
| `vistas_guardadas` / `cache_texturas` | `LARP_VIEW_IDLE_FRAMES` / `LARP_TEXTURE_AT_CACHE` | |
| `threads_textura` / `ajudantes_textura` / `mips_sem_espera` | `LARP_TEX_THREADS` / `LARP_TEX_DRAIN_HELPERS` / `LARP_MIPS_NO_WAIT` | |
| `bias_texturas` | `LARP_MIP_BIAS` (auto-soft / auto / número), `LARP_MIP_BIAS_RATIO=0.667` | substitui o valor das Configurações do launcher |
| `segurar_lod` / `cache_driver = manter` | `LARP_LOD_HOLD` / `LARP_DRIVER_CACHE_TRIM=0` | |
| `audio_folga_ms` | `LARP_AUDIO_BUFFER_MS`, `LARP_XMA_HOLD_MS` (máx. 500) | |
| `ritmo_estavel` / `ritmo_piso_pct` / `ritmo_janela` / `ritmo_percentil` / `ritmo_fps_max` / `ritmo_fps_min` | `LARP_STEADY_PACE` / `LARP_STEADY_FLOOR_PCT` / `LARP_STEADY_WINDOW` / `LARP_STEADY_PCT` / `LARP_STEADY_MAX_FPS` / `LARP_STEADY_MIN_FPS` | |
| `rastrear_envio` / `medir` / `medir_excecoes` / `rt_rapido` | `LARP_THIN_TRACE_MS` / `LARP_CARD_TIMES` / `LARP_CLZERO_STATS` / `LARP_RT_FAST_TRACE=all` | |
| `prioridade` | classe de prioridade do processo (alta, acima do normal, normal) | não é variável |
| `energia = maxima` | plano de energia durante o jogo (PROCTHROTTLEMIN 100, CPMINCORES 100, PERFBOOSTMODE 2), restaurado ao fechar | não é variável |

O launcher também passa `RXVI_VERSION`, `RXVI_PERFIL` e `RXVI_PERFIL_TEXTO` (versão e perfil de hardware para o F9 e o log).
