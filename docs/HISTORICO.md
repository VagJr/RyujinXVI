# Histórico do RyujinXVI: todas as versões, o que mudou e o que a medição mostrou

Este é o diário do projeto, versão por versão, de 10/12 a 15/12/2026. Cada versão foi compilada e jogada no PC de referência (i5-13400F 6P+4E, RTX 3060 12 GB, 24 GB DDR4-2600, Windows 11, Resizable BAR) e comparada com a anterior **na mesma faixa de draws por quadro** (o jogo é limitado pela CPU: o número de desenhos da cena manda no fps). O que piorou foi desfeito e está anotado aqui também — é a parte mais útil para quem for continuar.

Os números de fps são do jogo (sem os quadros gerados pelo DLSS/FSR). As tabelas completas por sessão estão em [`BENCHMARKS.md`](BENCHMARKS.md).

---

## Fase 1 — VODKA 0.5.4 + mudanças (10 a 12/12)

O ponto de partida: o VODKA 0.5.4 oficial, compilado a partir do código, comparado com o próprio executável oficial. No PC de referência, o oficial ficou em **15-18 fps** nas cenas de 4.500-8.000 draws.

Mudanças que ficaram desde essa fase (todas com chave no `opcoes.ini`):

| Mudança | Por quê | Medição |
|---|---|---|
| **Segurar a distância de detalhe** (`segurar_lod`) | O jogo grava 1.0 na escala de LOD ao carregar o mundo, ignorando o que o jogador escolheu | Mesmo lugar: 6.300 → 3.900 draws e 18,5 → ~22 fps |
| **Instruções AMD do Xbox** (`instrucoes_amd`) | O jogo foi compilado para o Zen 2 e usa `extrq/insertq` (SSE4a), `monitorx/mwaitx` e laços de `clzero`, que a Intel não tem: cada execução era uma exceção | Reescritas uma vez no código do jogo |
| **Cache do driver na RAM** (`cache_driver = manter`) | O motor varria a memória do processo 5 vezes (5-12 s cada) para tirar o cache de shaders do driver | +3,7%, quadros lentos 61 → 56 ms |
| **Juntar cópias da heap** (`juntar_copias = perto`) | Cópias pequenas de descritores juntadas por cima de buracos | Menos cópias por quadro |
| **Threads de textura** (`threads_textura = 4`, versão 4.0) | Com 1 thread, a rajada de texturas ao mirar caía no envio do quadro: 60-90 ms de queda a cada zoom | Queda da mira some |
| **Folga do áudio** (`audio_folga_ms = 150`, 4.0) | O buffer de 60 ms esvaziava com quadros de 70-150 ms e o som picotava | Sem picote |

Lições: 8 tradutoras contra 6 foi medido várias vezes; com o núcleo de tradução (7.0 em diante) e o perfil "console" (9.1.1) 6 tradutoras, uma por núcleo P, passou a ser o melhor. O passe de views do heap em 4 threads novas a cada passe (`passe_heap`) piorou a ação e foi removido.

## Fase 2 — VODKA 0.7.0 + núcleo de envio (13/12)

O VODKA 0.7.0 trouxe a camada nova de listas "finas" (thin lists): o jogo grava as listas, tradutoras convertem em paralelo. O 0.7.0 oficial ficou em **14,8 fps** na faixa de 6.000-8.000 draws.

- **Núcleo de envio** (`nucleo_envio`): o jogo entrega as listas e segue a simulação; a espera pela tradução (14-30 ms nos picos), o preparo e o envio correm numa thread própria. A primeira versão travou 20 s no carregamento e fechou (0xC0000005) — ver 7.0 para a correção.
- **Posicionamento nosso** (`posicionamento_v070 = nosso`): o do VODKA deixou o 0.7.0 menos fluido e 1-2 fps abaixo nas cenas pesadas (16,5 contra 17,5 fps em 4-6 mil draws).
- **Heap e objetos direto na placa** (`heap_direto`, `objetos_diretos`): com Resizable BAR, descritores e buffers que mudam a cada quadro são escritos direto na memória de vídeo.

## Definitivas 1 a 6.5 (13/12)

| Versão | Mudança | Resultado |
|---|---|---|
| 1 e 2 | Núcleo de envio só com o envio adiantado do próprio 0.7.0 (sem o código que travou); objetos diretos; listas divididas (`dividir_listas`): uma lista grande cujo tradutor ficou para trás segue em partes traduzidas ao mesmo tempo | 4.500-6.000 draws: 16,2 → **24,3 fps** (98 amostras) |
| 4.1 / 5.0 | Tamanho mínimo das partes (`dividir_minimo`): cada parte nova refazia todas as tabelas de textura (4,4 de 7,7 µs por draw) | 12 → 32 não baixou o custo; ficou 12, depois 16 |
| 5.1 | **Heap direto desligado**: escrever o heap no lugar com quadros anteriores ainda na placa trocava texturas em movimento ("bordas esticando") | Corrigido; o heap direto voltou na base 0.7.3 (7.8), que ordena essas escritas |
| 6.0 | **Present adiantado** (`apresentar_adiantado`): o present vai para a fila da thread de envio e o jogo já simula o próximo quadro | 1.500-3.000 draws: 28 fps |
| 6.1-6.3 | **Regulador de tradução** (`regulador`): divide as listas mais cedo quando a cena enche | Travadinhas da 6.2 sumiram na 6.3 |
| 6.2-6.4 | **Vistas guardadas** (`vistas_guardadas`): 4 quadros (0,16 s) faziam cada carro que saía da câmera refazer tudo ao voltar | 30 quadros levou o fps ao máximo de uma vez |
| 6.4 | Imagem fixa pelo `opcoes.ini` (o menu vinha trocando DLSS e nitidez entre sessões) | Substituído na 7.9 pelo F10 salvando tudo |
| 6.5 | Primeiro perfil do motor do jogo (página Untested do F10) | Virou os presets do launcher |

## 7.0 a 7.9 — núcleo de tradução, envio em dois estágios, base 0.7.3 (14/12)

| Versão | Mudança | O que a medição mostrou |
|---|---|---|
| **7.0** | **Núcleo de tradução** (`nucleo_traducao`): a espera pela tradução sai da thread do jogo (10-22 ms nos quadros pesados). Reescrito sem as duas falhas da versão que travou: (a) a lista traduzida voltava para a reserva e era reaberta antes de ser enviada — agora as gravações ficam vivas até o envio; (b) trava circular com a reescrita das tabelas globais — antes de reescrever, a thread do jogo termina ou ajuda as traduções pendentes. **Bias de textura com DLSS** (`bias_texturas`): o jogo criava os samplers antes do DLSS rodar, sem bias (textura borrada). | O jogo passou a esperar as tradutoras só 1-3% do tempo. Quem limita é a thread de envio: prelúdio + fechamento 15-25 ms, cópias de buffers 12-15 ms, ExecuteCommandLists 10-12 ms |
| **7.1** | **Fechar em paralelo** (`fechar_em_paralelo`). **Mips sem espera** (`mips_sem_espera`): na mira, o envio parava criando texturas (10-81 ms); agora o que ainda está sendo criado vai no envio seguinte | 3.000-4.500: 26,5; 4.500-6.000: 22,0; 6.000-8.000: 20,1 |
| 7.2 | O fechamento na tradutora fez cada prelúdio virar uma lista extra (~200 por quadro): o ganho sumiu no ExecuteCommandLists. **4 threads de fechamento** | Prelúdio 12,6-18,9 → 7-11 ms por quadro |
| 7.3 | **Ritmo estável** (`ritmo_estavel`), primeira versão (percentil 80 de 60 quadros) | Não chegou a entrar (ver 9.3.1) |
| **7.4** | **Envio em dois estágios** (`envio_em_dois_estagios`): a thread de envio só prepara; uma thread nova (`larp-driver`) entrega ao driver todas as chamadas de fila, na ordem exata | ExecuteCommandLists sai do caminho (11-13 ms por quadro) |
| 7.5 | Primeira **PGO**; ritmo desligado; Reflex fixo | Contadores atômicos deixaram o anotador lento e o perfil ruim: voltaram os comuns |
| **7.6** | **Objetos só se mudaram** (`objetos_so_se_mudaram`): `used_objects` custava 8-10 ms por quadro mesmo com 1 mil draws; agora o envio consulta o write-watch do Windows. Envio que cai numa reescrita espera até 300 µs em vez de ir ao caminho síncrono | 4.500-6.000: 20,3 → 23,6; envios síncronos ~300 → ~90-120 a cada 10 s |
| 7.7 | **Dreno com ajudantes** (`ajudantes_textura = 6`): a rajada da mira era lida uma por uma pela thread de envio (18-51 ms num quadro) | Acabou a queda de ~5 fps por 2 s ao mirar |
| **7.8** | **Base VODKA 0.7.3** (tag v0.7.3, `8ae22b0`) + todas as nossas mudanças por merge de 3 vias: 17 conflitos resolvidos a mão em 7 arquivos; +3.529/−225 linhas | — |
| 7.8.1-7.8.2 | O 0.7.3 trocou partes que eram melhores no nosso: a espera do núcleo pela tradução dormia 5 ms; a varredura das vistas passava por 1/4 das páginas a cada quadro (1-1,5 ms); troca de gravação a cada pedaço. Voltaram as nossas. Cache de busca de texturas por thread ligado (`cache_texturas`) | Janelas com quadro > 100 ms: 33% → 9%; bind 9-11 µs |
| 7.8.3 | Reescrita com prioridade e espera de até 20 ms; heap em paralelo; prioridade da gravação | **Texturas falhando** e cenas médias −2 fps: desfeito na 7.8.4 |
| 7.8.4 | Espera da reescrita de volta a 300 µs; reescrita por quadro (`reescrita_por_quadro`): no mesmo quadro espera só as listas começadas antes | Texturas certas |
| **7.9** | **Texturas fora da trava global** (só espera quem procura a mesma textura); heap em paralelo; o launcher para de mexer no `settings.ini`: **tudo o que se muda no F10 fica salvo** | Sessão com PGO logo antes (7.8.4): 4.500-6.000 24,7, a melhor até então. Sessão da 7.9: 4.500-6.000 23,0; 6.000-8.000 **23,7** |
| 7.9.1 | Carros "quadrados": `vehicle_lod_bias` e `vehicle_max_texture_quality` entravam antes do mundo carregar. Voltaram ao padrão do jogo uma vez | Carros com detalhe |

## 9.0 a 9.4 — CPU, driver e ritmo (14 e 15/12)

| Versão | Mudança | O que a medição mostrou |
|---|---|---|
| 9.0 | **Reescrita por tabela** sempre: cada lista guarda as tabelas que ligou; **memória reservada** (`memoria_reservada_gb`) | As esperas da reescrita foram a zero, mas o jogo passou a correr na frente das tradutoras: mais quedas acima de 100 ms e bind 8,8 → 12,9 µs. **Desfeito em parte** |
| 9.1 | Reescrita por tabela só no mesmo quadro (`reescrita_por_tabela = quadro`): a 1ª de cada quadro espera tudo (o "freio" volta) | Ritmo de volta ao da 7.9 |
| **9.1.1** | **Auditoria de CPU por thread** (`cpuaudit.rs`, Toolhelp32 + GetThreadTimes); **perfil de CPU console**: jogo nos 6 núcleos P, 6 tradutoras que giram 50 µs antes de dormir | A CPU estava cheia: 10-13 de 16 processadores lógicos em jogo |
| 9.1.2 | **Recompilação de fundo do driver desligada** (`SetBackgroundProcessingMode`); threads "D3D Background Thread" para os núcleos E | A chamada voltou `ok=false`: o Windows só deixa com o Modo de Desenvolvedor ligado |
| **9.2** | Aviso do Modo de Desenvolvedor; threads do driver nos núcleos E pela máscara do próprio Windows; **texturas de host sem zerar** (`texturas_sem_zerar`); vistas guardadas de volta a 30 | Driver desligado em todas as sessões; 1.500-3.000: 31,2; 4.500-6.000: 22,2 (75 amostras) |
| 9.3 | **Núcleo de ritmo** (janela de 3 s, percentil 85, histerese, piso e teto) e medição de estabilidade por janela | "Sem mudança" no jogo… |
| 9.3.1 | …porque o ritmo **nunca rodava**: os quadros do jogo começam por tempo esgotado, e o ritmo só olhava os outros. Corrigido | O ritmo firme passou a segurar quadros |
| 9.4 | **Zonas do Tracy** em toda a tradução, envio, ritmo e auditoria (`LARP_TRACY_FINE=1` para as finas) | Primeira captura: ver [`MEDICOES.md`](MEDICOES.md) |

## 10.0 a 10.1.2 — atacar o que o Tracy mostrou (15/12)

A captura do Tracy da 9.4 mostrou, por quadro: bind de cada draw ~111 ms de CPU somados (≈7.500 × 14,7 µs), `ExecuteIndirect` ~40 ms, reset de lista ~45 ms (216 × 206 µs), passe de views do heap ~32 ms, tradutoras **dormindo** 61 ms (há tradutora livre: o limite é a espera, não o número delas) e o **ritmo firme segurando 33-38 ms por quadro — ele baixava o fps**.

| Versão | Mudança | O que a medição mostrou |
|---|---|---|
| **10.0** | **Ritmo suave** por padrão: só segura o quadro rápido demais (abaixo de 92% da mediana); o firme continua como opção. Reset de lista medido; cópias da lista resetada liberadas numa thread própria | O ritmo passou a segurar 2,9 ms por quadro (era 33-38) |
| 10.1 | Coleções do estado de lista guardam até 4 MB entre resets; caixas de tabela 64 KB; alocador segura memória livre 10 s | **Pior**: 3.000-4.500 24,0 (era 27,4); 4.500-6.000 22,1 (era 24,2). Limpar uma tabela hash grande zera a capacidade inteira, 216 vezes por quadro |
| **10.1.2** | Alocador de volta ao da 10.0 (`modo_memoria = leve`); só vetores guardam 1 MB; tabelas hash 256 KB; caixas de tabela 16 KB. **Bind medido por partes** e **limpeza do estado por reset** no log normal | 1.500-3.000: **33,7**; 3.000-4.500: **26,4**; 4.500-6.000: 22,3. Bind 9,7-13,4 µs por draw (tabelas 3,5-4,8 µs); estado limpo em 2 µs por reset (a suspeita de 170 µs caiu: o custo é o driver, ~22 µs por reset) |

**RyujinXVI 1.0.0** = a 10.1.2 + o launcher RyujinXVI + perfis por hardware + a marca nova.

## O que fica para depois (medido, não resolvido)

- **Bind por draw** (9,7-13,4 µs): as tabelas de textura são ~35% dele; o resto é estado (heaps, assinatura, pipeline) e constantes.
- **Reset de lista no driver** (~22 µs × milhares por 10 s): é o próprio `Reset` do D3D12; dá para reduzir reaproveitando alocadores por thread.
- **As threads do próprio jogo** (gravação das fases de luz, sombra em cascatas, pós-efeitos) chegam a 40-44% de um núcleo cada: é trabalho do jogo, rodando direto no processador.
- **Dia x noite**: de dia a sombra do sol (cascatas) enche a cena de draws (4-9 mil contra 2,7-3,5 mil à noite). Os presets do motor (sombras leves) atacam isso na origem.
