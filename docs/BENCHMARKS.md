# Benchmarks do RyujinXVI

## Como ler

- **PC de referência:** Intel Core i5-13400F (6 núcleos P com Hyper-Threading + 4 núcleos E, 16 threads, 20 MB L3), NVIDIA GeForce RTX 3060 12 GB, 24 GB DDR4-2600, Windows 11, Resizable BAR ligado. Perfil Series S. DLSS (o modo variou entre sessões).
- **O jogo é limitado pela CPU.** No mesmo lugar, trocar resolução (1080p/1440p), modo do DLSS, nitidez, Reflex ou FSR mudou de 1 a 3 fps. O que manda é quantos desenhos (draws) a cena tem por quadro: 2-3 mil = 30-34 fps, 5-6 mil = 21-24. Por isso cada sessão é dividida em **faixas de draws por quadro**.
- **A fonte:** a linha do motor que sai a cada 5 s no log do jogo (`larp_gpu::host: N fps, M ms/frame (...), D draws/frame`). Cada amostra é uma janela de 5 s; amostras com menos de 300 draws (menus, carregamento) ficam de fora. Entre parênteses, quantas amostras caíram na faixa — com menos de 5 a célula é ruído.
- **FPS do jogo**, sem os quadros gerados. Com geração de quadros 2x a tela mostra o dobro.
- **Sessões diferentes têm cenas diferentes** (dia/noite, cidade/estrada, ação), e o jogador mudou ajustes do F10 entre elas (multidão e trânsito 10-25%, distância de desenho 30-40%). A comparação justa é na mesma faixa de draws e com muitas amostras.

## Resumo

| Versão | 1.500–3.000 draws | 3.000–4.500 | 4.500–6.000 | 6.000–8.000 |
|---|---|---|---|---|
| VODKA 0.5.4 oficial (2 sessões) | — | 21,4 | 17,3 | 16,6 |
| VODKA 0.7.0 oficial | — | — | — | 14,8 |
| 0.5.4 + mudanças, fase 1 (77 min) | 23,3 | 21,3 | 19,7 | 18,7 |
| Definitiva 2 | — | — | 24,3 | 18,0 |
| 7.1 | — | 26,5 | 22,0 | 20,1 |
| 7.6 | 25,9 | 25,2 | 23,5 | 20,6 |
| 7.9 | — | 24,6 | 23,0 | 23,7 |
| 9.2 | 31,2 | 24,7 | 22,2 | 22,1 |
| **10.1.2 (RyujinXVI 1.0.0)** | **33,7** | **26,4** | **22,3** | — |

Cenas pesadas (4.500-8.000 draws): **15-18 fps no VODKA oficial, 21-24 fps no RyujinXVI** (≈ +30%) neste PC.

## Todas as sessões

| Versão | Sessão (início) | Minutos | Draws médios | FPS médio | 300–1.500 | 1.500–3.000 | 3.000–4.500 | 4.500–6.000 | 6.000–8.000 | 8.000+ |
|---|---|---|---|---|---|---|---|---|---|---|
| VODKA 0.5.4 oficial | 10/12 23:37 | 2,2 | 7413 | 15,5 | 20,3 (1) | — | — | 16,5 (2) | 15,8 (15) | 14,1 (8) |
| VODKA 0.5.4 oficial | 11/12 00:02 | 1,8 | 5020 | 19,8 | — | — | 21,4 (11) | 17,8 (3) | 18,2 (8) | — |
| 0.5.4 + mudanças (fase 1) | 11/12 04:23 | 77,4 | 4278 | 21,3 | 41,4 (30) | 23,3 (153) | 21,3 (306) | 19,7 (301) | 18,7 (131) | 12,5 (8) |
| 0.5.4 + mudanças (fase 1) | 12/12 02:51 | 10,3 | 4646 | 19,6 | 48,7 (1) | 22,0 (14) | 21,1 (40) | 18,2 (54) | 16,6 (13) | 13,1 (2) |
| 0.5.4 + mudanças (fase 1) | 12/12 16:41 | 6,3 | 6424 | 15,1 | — | 18,7 (3) | 17,9 (1) | 15,9 (16) | 14,7 (51) | 13,9 (5) |
| VODKA 0.7.0 oficial | 13/12 16:06 | 1,6 | 7345 | 14,6 | 16,4 (1) | — | — | — | 14,8 (13) | 13,6 (5) |
| v070 inicial (0.7.0 + nossas) | 13/12 16:50 | 3,5 | 5457 | 16,1 | 18,5 (1) | 20,0 (1) | 19,2 (2) | 16,2 (28) | 14,3 (10) | — |
| definitiva 1 | 13/12 17:23 | 3,1 | 4951 | 17,1 | — | 22,3 (5) | 19,4 (6) | 16,0 (20) | 14,3 (6) | — |
| definitiva 1 | 13/12 18:24 | 5,2 | 5000 | 19,2 | 27,8 (1) | — | 21,5 (14) | 18,5 (44) | 16,8 (3) | — |
| 2 | 13/12 19:21 | 5,0 | 5330 | 19,1 | 18,4 (2) | 25,5 (1) | 24,2 (15) | 18,6 (17) | 16,2 (24) | 13,8 (1) |
| 2 | 13/12 19:44 | 10,9 | 5690 | 22,8 | 17,2 (2) | — | 24,0 (3) | 24,3 (98) | 18,0 (25) | 17,8 (3) |
| 5.2 | 13/12 21:48 | 5,5 | 4839 | 20,1 | 38,1 (1) | 23,9 (5) | 21,5 (17) | 19,5 (29) | 16,9 (13) | 18,6 (1) |
| 6.0 | 13/12 22:40 | 4,5 | 3618 | 24,4 | 31,8 (6) | 28,0 (11) | 23,7 (22) | 20,1 (14) | 19,7 (1) | — |
| 7.1 | 14/12 01:23 | 4,8 | 5432 | 22,7 | — | 29,1 (3) | 26,5 (14) | 22,0 (21) | 20,1 (17) | 17,9 (3) |
| 7.2 | 14/12 01:43 | 1,8 | 4023 | 23,8 | — | 26,4 (5) | 25,9 (12) | 15,9 (4) | — | 17,8 (1) |
| 7.5 | 14/12 02:43 | 5,7 | 5633 | 15,3 | — | 31,0 (4) | 18,6 (6) | 14,8 (30) | 12,9 (27) | 11,6 (1) |
| 7.5 | 14/12 03:38 | 2,0 | 5870 | 22,3 | — | — | 25,4 (1) | 24,5 (13) | 19,2 (8) | 18,6 (2) |
| 7.5 | 14/12 03:41 | 2,4 | 5474 | 22,0 | 34,1 (3) | — | 24,1 (2) | 18,9 (11) | 21,4 (13) | — |
| 7.6 | 14/12 04:26 | 8,8 | 3973 | 24,7 | 34,6 (5) | 25,9 (31) | 25,2 (30) | 23,5 (26) | 20,6 (10) | 14,6 (3) |
| 7.8.4 | 14/12 19:07 | 11,8 | 4917 | 20,7 | 35,0 (1) | 27,4 (12) | 23,5 (32) | 19,2 (78) | 17,4 (18) | 17,0 (1) |
| 7.9 | 14/12 20:46 | 5,0 | 5360 | 23,5 | 34,5 (1) | 13,8 (1) | 24,6 (10) | 23,0 (28) | 23,7 (19) | 21,2 (1) |
| 9.1.1 | 14/12 22:42 | 14,4 | 4703 | 22,0 | 31,0 (6) | 25,0 (5) | 23,3 (52) | 21,3 (94) | 18,0 (16) | — |
| 9.1.2 | 14/12 23:15 | 8,8 | 5294 | 22,1 | 32,9 (2) | 31,3 (4) | 26,6 (35) | 21,1 (29) | 17,5 (24) | 14,7 (11) |
| 9.2 | 15/12 00:30 | 10,8 | 5050 | 23,2 | 36,2 (1) | 31,2 (8) | 24,7 (20) | 22,2 (75) | 22,1 (25) | — |
| 9.3 | 15/12 01:06 | 6,0 | 4886 | 22,9 | — | 28,2 (13) | 23,6 (4) | 22,1 (43) | 19,6 (12) | — |
| 10.1.2 | 15/12 04:15 | 7,7 | 2688 | 30,5 | 37,0 (6) | 33,7 (52) | 26,4 (19) | 22,3 (15) | — | — |

Observações:
- A sessão da 7.5 das 02:43 foi a do primeiro PGO, com contadores atômicos que deixaram o perfil ruim (refeito na mesma noite); as duas seguintes já são a 7.5 corrigida.
- A 10.1 (03:15) não está na tabela: o log dela foi substituído. Pelo resumo da análise feita na hora: 2-3 mil 30,7; 3-4,5 mil 24,0; 4,5-6 mil 22,1; 6-8 mil 20,7 — pior que a sessão anterior, e foi desfeita na 10.1.2.

## Estabilidade (10.1.2)

Do log da 10.1.2, as linhas `9.3 ritmo estavel` (janelas de 10 s em jogo): quadro p95 ≈ 33,6 ms e p99 ≈ 35,9 ms nas últimas 30 janelas; o ritmo suave segurou em média ~2 ms por quadro nessas janelas — perto de zero em jogo pesado, mais só quando a cena estava leve (o Tracy da 10.0 mostrou 2,9 ms; o ritmo firme da 9.3.1 segurava 33-38 ms).

Auditoria de CPU em cena (10 s): 6,9-8,5 de 16 processadores lógicos ocupados; as 6 tradutoras a 40-44% cada; as threads do jogo mais ocupadas a 38-44%; a thread de envio do emulador a ~33%; nenhuma thread do driver nos núcleos P.

## Como medir o seu PC e mandar para a tabela

1. Aplique o perfil do seu PC (aba **RyujinXVI**) e jogue 10-15 minutos: rua de dia, dirigir, tiroteio e mira.
2. Feche o jogo pelo menu. O log da sessão fica na pasta de logs do launcher (aba **Logs → Abrir pasta de logs**).
3. Rode o analisador: `powershell -ExecutionPolicy Bypass -File ferramentas\analisar-log.ps1 <arquivo do log>` (ou `python ferramentas\analisar-log.py <log>`).
4. Mande no [Discord](https://discord.gg/z4JXVuchn3) o resultado + o perfil (a etiqueta da aba RyujinXVI, ex.: `intel-6p4e`) + processador, placa, RAM e resolução.
