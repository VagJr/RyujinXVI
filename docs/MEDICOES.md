# Medições: o que o log e o Tracy mostram e como medir

Todo o RyujinXVI foi guiado por medição. Este guia explica as linhas de medição do log, as duas capturas do Tracy que guiaram a 10.x e como você mesmo faz uma.

## As linhas do log

O log do jogo (aba **Logs**, ou a pasta de logs) recebe, a cada 5 ou 10 s:

| Linha | O que mede | Como ler |
|---|---|---|
| `larp_gpu::host: N fps, M ms/frame (... ms preparing ...), D draws/frame` | FPS do jogo, tempo de quadro, preparo do envio e desenhos por quadro | A base dos benchmarks: compare FPS na mesma faixa de draws |
| `9.3 ritmo estavel: ... quadro mediano, p95, p99, desvio, quedas brutas` + `alvo_fps`, `espera_media_ms` | A estabilidade da janela de 10 s e quanto o ritmo segurou | p95/p99 baixos e próximos da mediana = liso. `espera_media_ms` é o que o ritmo segurou por quadro |
| `9.2 auditoria de CPU (10 s)` | Processadores lógicos ocupados, por classe (tradutoras, gravação do jogo, envio, driver, outras) e as threads mais ocupadas | Perto de 16 de 16 = CPU cheia. Tradutoras perto de 100% = falta tradutora; com folga e o jogo esperando = o limite é outro |
| `10.1.2 bind por partes` | Custo médio do bind de cada draw: antes dos estágios (heaps, assinatura, pipeline, contexto) e os estágios (tabelas de textura; constantes, views de raiz, buffers do heap) | 10.1.2: 9,7-13,4 µs por draw, tabelas 3,5-4,8 µs |
| `10.1.2 reset de lista` | Resets de lista no host: limpar e reabrir no driver e limpar o estado de tradução | 10.1.2: ~22 µs por reset no driver, 2 µs no estado |
| `9.3.1 esperas de quadro do jogo` | Como os quadros do jogo começam (sinal ok ou tempo esgotado, vblank, flip) | Mostrou que o ritmo nunca rodava antes da 9.3.1 |
| `RyujinXVI x.y.z (nucleo ..., motor VODKA 0.7.3) | perfil de hardware: ...` | A versão e o perfil que o launcher passou | Confirme que o perfil é o do seu PC |
| `nucleo: uma submissao espera traducao ha 2 s` | Algo prendeu a tradução | Mande o log inteiro |

## As capturas do Tracy (9.4 e 10.0)

O Tracy mede o tempo de cada zona marcada no código, em cada thread. O RyujinXVI marca: tradução (inline, partes, giro, sono), esperas do núcleo (reescrita, tabela, fim do envio), ritmo (espera e plots), bind por draw, heap direto e texturas (zonas finas com `LARP_TRACY_FINE=1`) e a auditoria.

Captura 1 (5.123 quadros) e captura 2 (3.829 quadros), por quadro, somando todas as threads:

| Zona | Por quadro | Detalhe |
|---|---|---|
| bind de cada draw | ~111 ms | ~7.541 binds × 14,7 µs |
| `ExecuteIndirect` (próprio) | ~40 ms | ~5.000 por quadro: a maior parte dos desenhos do jogo |
| reset de lista (nas tradutoras) | ~44,6 ms | 216 × 206 µs; a parte do driver só 35 µs no Tracy |
| passe das views de buffer do heap | ~32 ms | 3.017 × 10,7 µs |
| tradutoras dormindo | ~61 ms | há tradutora livre: o limite é a espera, não o número delas |
| espera pela placa (CardWait) | ~33 ms | threads de entrega |
| thread do jogo: tradução inline | ~9 ms | |
| thread do jogo: espera do fim do envio | ~10 ms | |
| thread do jogo: espera da reescrita | ~4,4 ms | |
| ritmo firme segurando (9.3.1) | 33-38 ms | ele baixava o fps → ritmo suave na 10.0 |

Com as zonas finas o Tracy deixa tudo mais lento (o bind sobe de ~11 µs no log para 14,7 µs na captura): compare proporções, não valores absolutos.

## Como fazer uma captura do Tracy

1. Compile o núcleo com o Tracy: `ferramentas\compilar-tracy.cmd` (vai para a pasta `RyujinXVI-tracy`, ao lado do código).
2. Baixe o **Tracy 0.14.1** (a versão do cliente compilado no núcleo; outra versão não conecta) da página oficial: https://github.com/wolfpld/tracy/releases/tag/v0.14.1 e abra o `tracy-profiler.exe`.
3. Para as zonas finas, defina `LARP_TRACY_FINE=1` no ambiente antes de abrir o launcher da pasta Tracy. Para a amostragem de funções (aba *Sampling*), abra o launcher como administrador.
4. Abra o jogo pelo `RyujinXVI.exe` de `RyujinXVI-tracy`, clique em **Connect** no Tracy, jogue 2-3 minutos numa cena pesada e salve a captura.
5. Exporte com o `tracy-csvexport` (totais e próprios) e mande os CSV com o log.

## Como comparar duas versões

1. Jogue o mesmo roteiro (mesma hora do jogo, mesma rua, mesmos ajustes do F10) 10-15 minutos com cada uma.
2. Rode `ferramentas\analisar-log.ps1` nos dois logs.
3. Compare **só nas faixas com 5 amostras ou mais**. Diferença menor que 1 fps é ruído entre sessões.
4. Olhe a estabilidade (p95, p99, quedas) junto: uma versão com o mesmo FPS e menos quedas é melhor.
