# RyujinXVI 1.0

Primeira versão do port do **VODKA 0.5.4** (fork do larp). Licença GPL-3.0. Créditos em `CREDITS.md`.

**O que vem no `RyujinXVI-1.0-win64.zip`:**
- a pasta `ryujinxvi\` com o `app\ryujinxvi.exe` compilado para x86-64-v3, ou seja, qualquer CPU
  com AVX2, o mesmo requisito do VODKA;
- os scripts e o `opcoes.ini`;
- `README.md`, `CREDITS.md` e `LICENSE`.

**Você também precisa:**
- do `vodka-win64.zip` do VODKA 0.5.4 (runtimes, shaders de substituição e `vodka.exe` oficial para
  comparar), colocado dentro de `ryujinxvi\`;
- da sua própria cópia do jogo.

**Destaques**, medidos num i5-13400F + RTX 3060 e comparados na mesma quantidade de draws por quadro:
- **LOD hold:** segura a distância de detalhe que o jogo desfaz no carregamento. No mesmo lugar,
  6.300 → 3.900 draws e 18,5 → ~22 fps.
- **Instruções AMD do Xbox reescritas no lugar**, para CPUs Intel.
- **Núcleos híbridos** (P/E) e prioridade da thread de envio do quadro.
- Chaves do VODKA ajustadas (`cache_driver = manter`, `workers_pipelines`, `juntar_copias`): +3,7%,
  quadros lentos de 61 para 56 ms, e 25,8 fps base nas cenas calmas (picos de 27,7).

Benchmarks, profiles do Tracy, o caminho completo e as pistas para continuar estão no README.
