# Créditos

O RyujinXVI é um port derivado. Quase todo o código é dos projetos abaixo; o RyujinXVI acrescenta
um conjunto pequeno de mudanças (listadas no README, seção "O que o port muda no código") e as
ferramentas de medição e configuração da pasta `ryujinxvi/`.

- **larp** — a camada de compatibilidade de Xbox Series para Windows que tudo isto usa
  (LarpCity e contribuidores). GPL-3.0.
- **VODKA** (por **skuza**, https://github.com/skuza-oss/vodka) — o fork do larp do qual este port
  parte, exatamente na release **v0.5.4** (commit `901ec6c`). Launcher, desempenho, VRAM,
  shaders de substituição, MFG-Unlocker integrado e tudo o que está em `docs/VODKA-README.md`.
  GPL-3.0.
- **up5 / ReVIctory** (`detail.rs`) e o fork *extreme* — a ideia de segurar a escala de LOD que o
  jogo volta para 1.0 no carregamento (LOD hold). GPL-3.0.
- **Gellhorn** — a ideia de reescrever no lugar as instruções AMD (SSE4a, mwaitx, laços de clzero)
  em vez de emulá-las a cada exceção.
- **VI-Ultrawide** (outcome), **Tracy** (Bartosz Taudul), **iced-x86**, **windows-rs**, **SDL3** e
  as demais dependências — veja `third-party/`, `crates/*/CREDITS.txt` e `Cargo.lock`.
- NVIDIA DLSS / Streamline, AMD FidelityFX e o Microsoft Agility SDK **não** são distribuídos aqui:
  o script do VODKA (`scripts/get-runtimes.ps1`) os baixa das fontes oficiais, com hashes conferidos.

Este projeto não tem relação com o desenvolvedor nem com a distribuidora do jogo, nem com o
Ryujinx (emulador de Nintendo Switch). Nenhum arquivo, código ou recurso do jogo está aqui:
você precisa da sua própria cópia.
