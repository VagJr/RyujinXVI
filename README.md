<p align="center"><img src="docs/img/ryujinxvi-banner.png" alt="RyujinXVI" width="100%"></p>

<p align="center">
  <a href="https://discord.gg/z4JXVuchn3"><img alt="Discord" src="https://img.shields.io/badge/Discord-comunidade%20RyujinXVI-2fd6a3?style=for-the-badge"></a>
  <a href="https://github.com/SEU_USUARIO/RyujinXVI/releases/latest"><img alt="Versão" src="https://img.shields.io/github/v/release/SEU_USUARIO/RyujinXVI?style=for-the-badge&color=f0b941&label=vers%C3%A3o"></a>
  <a href="LICENSE"><img alt="Licença GPL-3.0" src="https://img.shields.io/badge/licen%C3%A7a-GPL--3.0-334f4b?style=for-the-badge"></a>
</p>

# RyujinXVI

**RyujinXVI** é um port de compatibilidade que roda no Windows, a partir da **sua própria cópia**, o título de Xbox Series de ID `7952987A`. Ele é construído sobre o motor **VODKA 0.7.3** (fork do `larp`, a camada de compatibilidade Xbox Series → Direct3D 12) e soma a ele:

- um **núcleo de tradução e envio** reescrito e medido versão a versão (de 7.0 a 10.1.2): o jogo entrega as listas de desenho e segue simulando, enquanto tradução, preparo e envio correm em threads próprias;
- um **launcher próprio**, com atualização automática pelo GitHub, volta para versões anteriores, todas as configurações do jogo e do núcleo, preparação de shaders e compilação com PGO;
- **perfis por hardware**: o launcher identifica o processador (fabricante, modelo, letras do modelo, núcleos rápidos e eficientes, caches), a placa de vídeo, a memória e o Windows, e ajusta threads, memória e GPU para aquele PC;
- uma **identidade própria**: tema Ryujin no launcher, no menu F10 e no painel F9 dentro do jogo.

Este repositório também é um **projeto de referência**: cada mudança veio de uma medição (log do jogo, auditoria de CPU por thread ou captura do Tracy), e tudo o que deu certo, deu errado ou foi desfeito está documentado em [`docs/HISTORICO.md`](docs/HISTORICO.md).

> [!IMPORTANT]
> **Nenhum arquivo do jogo vem com o RyujinXVI.** O repositório e os pacotes não contêm código, recursos, saves, caches ou chaves do jogo, nem binários de SDK proprietários (DLSS, FSR, Agility SDK são baixados pelo launcher dos sites dos fabricantes, com SHA-256 conferido). Use uma cópia que você possui. O projeto não tem relação com a desenvolvedora nem com a distribuidora do jogo, nem com a Microsoft, a NVIDIA, a AMD ou a Intel, nem com o emulador Ryujinx. Pedidos de arquivos do jogo são fechados.

---

## Sumário

1. [O que tem nesta versão](#o-que-tem-nesta-versão)
2. [Requisitos](#requisitos)
3. [Instalação em 5 minutos](#instalação-em-5-minutos)
4. [O launcher, aba por aba](#o-launcher-aba-por-aba)
5. [Perfis por hardware](#perfis-por-hardware)
6. [Desempenho medido](#desempenho-medido)
7. [Como o port funciona](#como-o-port-funciona)
8. [Correções que acabaram com os problemas de tradução](#correções-que-acabaram-com-os-problemas-de-tradução)
9. [O processo: como cada versão foi feita](#o-processo-como-cada-versão-foi-feita)
10. [Tutoriais](#tutoriais)
11. [Compilar, PGO e publicar](#compilar-pgo-e-publicar)
12. [Problemas comuns](#problemas-comuns)
13. [Créditos e licença](#créditos-e-licença)
14. [In English](#in-english)

---

## O que tem nesta versão

**RyujinXVI 1.0.0** = motor VODKA 0.7.3 + núcleo RyujinXVI 10.1.2 + launcher RyujinXVI.

| Parte | O que faz |
|---|---|
| **Núcleo de envio e de tradução** | O jogo não espera mais as tradutoras: a espera, o preparo e o envio de cada quadro rodam em ordem numa thread própria (`larp-submit-ahead`), e as chamadas ao driver numa segunda (`larp-driver`). |
| **Fechamento em paralelo** | O `Close()` das listas traduzidas em 4 threads (eram 15-25 ms por quadro na thread de envio). |
| **Objetos só se mudaram** | Buffers que o jogo deixa abertos só sobem para a placa se o jogo escreveu neles (write-watch do Windows): 8-10 ms por quadro a menos. |
| **Reescrita por tabela** | A reescrita de uma tabela global de descritores espera só as listas que ligaram aquela tabela (a 1ª do quadro ainda espera todas: o "freio" que mantém o ritmo). |
| **Heap em paralelo** | As threads do jogo copiam descritores para a placa ao mesmo tempo; só esperam entre si as cópias que caem nos mesmos bytes (39 → 15 ms de espera por quadro). |
| **Texturas da mira** | Mips sem espera (a textura nova entra no envio seguinte) e dreno com 6 ajudantes: acabou a queda de ~5 fps por 2 s ao mirar. |
| **Perfil de CPU "console"** | O jogo nos núcleos rápidos sob o mesmo cache, uma tradutora por núcleo rápido, tradutoras que giram 50 µs antes de dormir, driver e compilação nos núcleos E. |
| **Driver sem recompilação de fundo** | `SetBackgroundProcessingMode` desliga a recompilação de shaders em segundo plano do driver (até 3-4 threads nos picos). Precisa do Modo de Desenvolvedor do Windows. |
| **Ritmo suave** | O relógio de quadros só segura o quadro rápido demais (abaixo de 92% da mediana): tira a gangorra sem tirar fps. |
| **Memória reservada** | Um mínimo rígido de RAM do processo que o Windows não tira (sem falta de página no meio do quadro). |
| **Instruções AMD do Xbox** | Em Intel, `extrq/insertq`, `mwaitx` e laços de `clzero` (Zen 2) são reescritos uma vez em vez de uma exceção a cada execução. |
| **Launcher RyujinXVI** | Diagnóstico do PC, perfis, todas as opções, presets do motor, shaders, PGO, atualização automática e downgrade. |
| **Overlay com a marca** | Tema Ryujin no F9 e no F10, linha "RyujinXVI versão perfil" no F9. |

O que cada versão mudou e mediu: [`docs/HISTORICO.md`](docs/HISTORICO.md). Todas as opções: [`docs/OPCOES.md`](docs/OPCOES.md).

## Requisitos

| | Mínimo | Testado (PC de referência) |
|---|---|---|
| Sistema | Windows 10 ou 11 x64 | Windows 11 |
| Processador | x86-64 com **AVX2** (x86-64-v3), 6 núcleos | Intel Core i5-13400F (6 P + 4 E, 16 threads, 20 MB L3) |
| Placa de vídeo | Direct3D 12 com enhanced barriers, Shader Model 6.6, Resource Binding Tier 3, waves de 32, mesh shaders | NVIDIA GeForce RTX 3060 12 GB, Resizable BAR |
| Memória | 16 GB | 24 GB DDR4-2600 |
| Disco | SSD (o jogo e o cache de shaders) | SSD NVMe |
| O jogo | A sua cópia do título Xbox Series `7952987A` (`game_scarlett_master.exe`, versão 1.0.2.1) | |

NVIDIA RTX é a configuração testada do motor VODKA. AMD Radeon RDNA 2 ou mais nova é experimental (comece com FSR). Intel Arc e vídeo integrado ainda não foram verificados. O launcher avisa o que vale para o seu PC.

## Instalação em 5 minutos

1. **Baixe** `RyujinXVI-win64.zip` e `SHA256SUMS.txt` da [última versão](https://github.com/SEU_USUARIO/RyujinXVI/releases/latest). Confira o hash no PowerShell: `Get-FileHash -Algorithm SHA256 .\RyujinXVI-win64.zip` deve dar o número do `SHA256SUMS.txt`.
2. **Extraia** numa pasta própria e gravável, fora da pasta do jogo (ex.: `C:\RyujinXVI`). A instalação é portátil: configurações, opções e logs ficam nessa pasta.
3. **Abra o `RyujinXVI.exe`**. Na primeira abertura escolha a **pasta do jogo** ou o próprio **`game_scarlett_master.exe`** (aba **RyujinXVI → Jogo → Escolher o executável do jogo**, ou **Configurações → Pastas**).
4. Em **Sistema → Runtimes**, instale os recomendados para a sua placa (Agility SDK do Direct3D 12, DLSS/Streamline na NVIDIA, FSR, SDL3). O launcher baixa dos fabricantes e confere o SHA-256.
5. Na aba **RyujinXVI**, clique em **Aplicar perfil deste PC** e depois em **Preparar e jogar**. A primeira preparação demora (tradução de todos os shaders e compilação das pipelines); as próximas aberturas usam o cache.

Seus saves e o `settings.ini` do jogo (tudo o que você muda no F10) ficam em `%LOCALAPPDATA%\RyujinXVI\dados` e **nunca são apagados ou reescritos** por atualizações.

## O launcher, aba por aba

| Aba | O que tem |
|---|---|
| **Jogar** | Iniciar o jogo, preparação de shaders, resolução, upscaler (DLSS/FSR/XeSS), geração de quadros, perfil Series S/X, ajustes rápidos de imagem. |
| **RyujinXVI** | A parte do port: pasta do jogo e do executável, diagnóstico do PC e o perfil dele, shaders e pipelines, presets do motor do jogo, **todas as opções do núcleo** (`opcoes.ini`), política de atualização e versões anteriores, compilação do código com PGO. |
| **Configurações** | **Todas as configurações do menu F10**, antes de abrir o jogo: imagem, upscaling, qualidade, efeitos, controles (teclado, mouse, DualSense), jogo e pastas, avançadas e experimentais. Mudou aqui ou no F10, fica salvo para as próximas aberturas. |
| **Saves** | Importar, copiar e restaurar saves, com cópia de segurança automática. |
| **Mods** | Mods nativos do motor (ligar e desligar). |
| **Sistema** | Verificações do PC (driver, HAGS, arquivo de paginação, shaders estranhos) e os runtimes. |
| **Logs** | O log ao vivo, diagnóstico de travamento e relatório de erro. |

Dentro do jogo: **F10** abre o menu de configurações (com a marca RyujinXVI), **F9** o painel de desempenho (fps, 1% low, GPU, CPU, RAM, VRAM, pipelines e a linha *RyujinXVI versão perfil*).

### Atualizações e versões anteriores

A aba **RyujinXVI → Atualizações** tem três modos:

- **Automática** (padrão): ao abrir, se houver uma versão nova no GitHub do projeto, o launcher baixa, confere o SHA-256, instala e reinicia.
- **Perguntar**: mostra o aviso e espera você clicar em *Atualizar*.
- **Ficar nesta versão**: nunca atualiza sozinho.

**Versões anteriores** lista as versões publicadas: escolha uma, confirme, e o launcher instala aquela versão (núcleo e launcher juntos, conferidos pela mesma identidade de compilação). Voltar para uma versão anterior liga "Ficar nesta versão" para ela não ser trocada na próxima abertura. Saves, configurações e cache de shaders ficam.

## Perfis por hardware

O diagnóstico lê o processador pelo CPUID e pela topologia do Windows (`GetLogicalProcessorInformationEx`: núcleos, classe de eficiência, SMT, caches L2/L3 por núcleo e por CCD), a placa pelo DXGI, a memória e as chaves do Windows (Modo de Desenvolvedor, HAGS, Modo de Jogo). Daí sai um perfil com um nome curto (aparece no F9) e os valores do `opcoes.ini` para aquele PC, cada um com o motivo. O código é [`launcher/src-tauri/src/ryujinxvi/perfil.rs`](launcher/src-tauri/src/ryujinxvi/perfil.rs); a explicação completa está em [`docs/PERFIS-HARDWARE.md`](docs/PERFIS-HARDWARE.md).

| Classe | Exemplo | Onde o jogo roda | Tradutoras | Giro | Especial |
|---|---|---|---|---|---|
| Intel híbrido | i5-13400F, i7-12700K, Core Ultra | núcleos P | 1 por núcleo P (máx. 8) | 50 µs | compilação de pipelines e driver nos núcleos E |
| Intel sem núcleos E | i7-9700K, i5-10400 | todos os núcleos | 1 por núcleo; sem SMT, 2 a menos | 20-50 µs | — |
| AMD Ryzen X3D | 7800X3D, 7950X3D | o CCD com 3D V-Cache | 1 por núcleo do CCD | 50 µs | instruções Zen nativas (sem reescrita) |
| AMD Ryzen 2 CCDs | 5900X, 7950X | um CCD (o L3 não se divide) | 1 por núcleo do CCD | 50 µs | instruções Zen nativas |
| AMD Ryzen 1 CCD | 5600X, 7600 | todos | 1 por núcleo | 50 µs | instruções Zen nativas |
| CPU pequena (≤ 8 threads) | i3, Ryzen 3 | Windows decide | 3 | 0 | fechamento na thread de envio |
| Notebook (H, HX, HS, U) | i7-12700H, Ryzen 7 7840HS | como a classe | como a classe | 20 µs | energia do Windows (use na tomada) |

Letras do modelo: **K/KF/X** (desbloqueados, clock alto: giro maior), **F** (sem vídeo integrado: nada muda), **H/HX/HS/U/P** (notebook: limite de energia), **G** (Ryzen com vídeo integrado, L3 menor), **X3D** (V-Cache: o jogo no CCD com mais cache).

Memória: 16 GB → 4 GB reservados, 24 GB → 8, 32 GB → 10, 48 GB ou mais → 12. Placa: NVIDIA RTX → DLSS; GTX, Radeon e Arc → FSR; menos de 7 GB de vídeo → vistas guardadas por menos tempo.

> **Medido x derivado.** Os valores foram medidos no PC de referência (Intel 6P+4E com RTX 30). Para as outras classes eles são derivados das mesmas medições, sem benchmark naquela combinação ainda: o launcher mostra "perfil derivado". Mande seu log no [Discord](https://discord.gg/z4JXVuchn3) para entrar na tabela de [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md).

## Desempenho medido

PC de referência (i5-13400F, RTX 3060 12 GB, 24 GB), perfil Series S, DLSS. O jogo é **limitado pela CPU**: o que manda no fps é quantos desenhos (draws) a cena tem, não a resolução nem o upscaler (trocar DLSS, resolução ou nitidez mudou 1-3 fps na mesma cena). Por isso a comparação é por **faixa de draws por quadro**. FPS do jogo (sem os quadros gerados; com geração 2x a tela mostra o dobro).

| Versão | 1.500–3.000 draws | 3.000–4.500 | 4.500–6.000 | 6.000–8.000 |
|---|---|---|---|---|
| VODKA 0.5.4 oficial (10-11/12) | — | 21,4 | 17,3 | 16,6 |
| VODKA 0.7.0 oficial (13/12) | — | — | — | 14,8 |
| 0.7.0 + primeiras mudanças (13/12) | — | — | 16,2 | 14,3 |
| Definitiva 2 (13/12) | — | — | 24,3 | 18,0 |
| 7.1 — núcleo de tradução + fechar em paralelo | — | 26,5 | 22,0 | 20,1 |
| 7.6 — objetos só se mudaram | 25,9 | 25,2 | 23,5 | 20,6 |
| 7.9 — base 0.7.3, texturas fora da trava | — | 24,6 | 23,0 | 23,7 |
| 9.2 — driver sem recompilação de fundo | 31,2 | 24,7 | 22,2 | 22,1 |
| **10.1.2 = RyujinXVI 1.0.0** | **33,7** | **26,4** | **22,3** | — |

"—" = menos de 5 amostras de 5 s naquela faixa (a sessão quase não passou por ela).

Nas cenas pesadas (4.500 a 8.000 draws) o VODKA oficial ficou em 15-18 fps e o RyujinXVI em 21-24 neste PC (cerca de +30%). As sessões tiveram cenas, horários do jogo e ajustes diferentes; a tabela completa, com o número de amostras de cada célula, a estabilidade (p95/p99) e como repetir as medições está em [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md).

Onde o tempo vai, pela captura do Tracy da versão 10.0 (por quadro, 6 tradutoras): bind de cada draw ~111 ms de CPU somados (≈7.500 draws × 14,7 µs), `ExecuteIndirect` ~40 ms, reset de lista ~45 ms, passe de views do heap ~32 ms; as threads do próprio jogo (gravação das fases de luz, sombras e pós-efeitos) dominam a thread principal. No log da 10.1.2, o bind por draw em jogo ficou em 9,7–13,4 µs (tabelas de textura 3,5–4,8 µs) e a limpeza do estado por reset em 2 µs. Detalhes em [`docs/MEDICOES.md`](docs/MEDICOES.md).

## Como o port funciona

```
 jogo (código x86-64 do Xbox, rodando direto no PC)
   │  grava listas de comandos D3D12 do console (threads de gravação, 5-8)
   ▼
 núcleo de tradução (larp-list-0..N, "tradutoras")
   │  cada draw: bind (heaps, assinatura, pipeline, tabelas de textura, constantes) → lista D3D12 do PC
   ▼
 núcleo de envio (larp-submit-ahead)          ← o jogo já está simulando o próximo quadro
   │  espera a tradução, prepara cópias, descritores, texturas, objetos
   ▼
 linha do driver (larp-driver) + fechamento (larp-close ×4)
   │  ExecuteCommandLists, Signal, Wait, Present, na ordem exata
   ▼
 placa de vídeo  →  DLSS/FSR, geração de quadros  →  tela
```

O relógio de quadros (`frame.rs`) mede cada quadro e só segura o rápido demais (ritmo suave). A auditoria de CPU (`cpuaudit.rs`) mede, a cada 10 s, o uso de cada thread por classe (tradutoras, gravação, envio, driver) e move as threads de fundo do driver para os núcleos E. A explicação completa, com os arquivos de cada parte, está em [`docs/ARQUITETURA.md`](docs/ARQUITETURA.md).

## Correções que acabaram com os problemas de tradução

| Problema | Causa encontrada | Correção | Versão |
|---|---|---|---|
| Travou 20 s no carregamento e fechou (0xC0000005) com o núcleo de envio | A lista traduzida voltava para a reserva e era reaberta antes de ser enviada; e uma trava circular com a reescrita das tabelas globais | As gravações ficam vivas até o envio; antes de reescrever, a thread do jogo termina ou ajuda as traduções pendentes | 7.0 |
| Bordas de textura "esticando" em movimento | O heap de descritores escrito no lugar enquanto quadros anteriores ainda rodavam na placa | Heap direto desligado na 5.1; voltou na base 0.7.3, que ordena as escritas no mesmo lugar, e o heap em paralelo mantém essa ordem | 5.1, 7.8.3, 9.1 |
| Texturas falhando por um instante | O envio esperava até 20 ms a reescrita e traduzia listas lendo tabelas já reescritas | Espera volta a 300 µs e cai no caminho síncrono | 7.8.4 |
| Carros quadrados e sem definição | `vehicle_lod_bias` e `vehicle_max_texture_quality` entravam antes do mundo carregar | Voltam ao padrão do jogo uma vez; o F10 manda depois | 7.9.1 |
| Queda de ~5 fps por 2 s ao mirar | A rajada de texturas da mira lida uma por uma e criada na hora no envio (10-81 ms) | Mips sem espera + dreno com 6 ajudantes | 7.1, 7.7 |
| Som picotando em quadros lentos | Buffer de áudio de 60 ms esvaziava com quadros de 70-150 ms | Folga de 150 ms | 4.0 |
| Tradutoras paradas atrás de uma textura nova | Cada textura nova era criada com uma trava global presa | Criação fora da trava; só espera quem procura a mesma textura | 7.9 |
| Fps subindo devagar até o topo | O driver recompilava shaders em segundo plano por minutos | Recompilação de fundo desligada (Modo de Desenvolvedor) e threads do driver nos núcleos E | 9.1.2, 9.2 |
| O "freio" do ritmo baixava o fps | O ritmo firme segurava 33-38 ms por quadro (visto no Tracy) | Ritmo suave: só segura o quadro rápido demais | 10.0 |
| Exceção a cada instrução AMD do Xbox em Intel | `extrq/insertq`, `mwaitx`, `clzero` não existem na Intel | Reescritas uma vez no código do jogo | fase 0.5.4 |
| Distância de detalhe voltando a 1.0 | O jogo grava 1.0 na escala de LOD ao carregar o mundo | O port devolve o valor escolhido (6.300 → 3.900 draws e 18,5 → 22 fps no mesmo lugar) | fase 0.5.4 |

## O processo: como cada versão foi feita

O RyujinXVI foi feito num ciclo curto e repetido, documentado inteiro em [`docs/HISTORICO.md`](docs/HISTORICO.md):

1. **Jogar e medir.** Cada sessão grava o log do jogo com linhas de medição próprias do port: fps por faixa de draws, esperas de cada etapa do envio, auditoria de CPU por thread, ritmo dos quadros (p95, p99, desvio), custo do bind por draw, reset de lista.
2. **Ler o log e achar quem segura o quadro.** Quando o log não bastou, uma captura do **Tracy** (zonas em cada etapa, com amostragem) mostrou onde estava cada milissegundo.
3. **Mudar uma coisa, com chave para desligar.** Toda mudança nova veio com uma opção no `opcoes.ini` para voltar ao comportamento anterior sem recompilar, e um `rollback` do executável.
4. **Comparar com a sessão anterior na mesma faixa de draws** e manter só o que mediu melhor. O que piorou foi desfeito e anotado (9.0, 10.1).
5. **PGO** na versão final: o compilador reorganiza o código pelo que o jogo realmente executa.

Fases: **0.5.4 + mudanças** (10-12/12) → **0.7.0 + núcleo de envio** (13/12) → **definitivas 2 a 6.5** (13/12) → **7.0 a 7.9: núcleo de tradução, envio em dois estágios, base 0.7.3** (14/12) → **9.0 a 9.3: CPU, driver e ritmo** (14-15/12) → **9.4 e 10.x: Tracy e ataque aos pontos medidos** (15/12) → **RyujinXVI 1.0.0**.

## Tutoriais

Passo a passo completo em [`docs/TUTORIAIS.md`](docs/TUTORIAIS.md):

- Instalar e jogar pela primeira vez
- Escolher a pasta ou o executável do jogo
- Aplicar o perfil do seu PC e entender cada opção
- Preparar shaders e pipelines (e quando refazer)
- Ligar o Modo de Desenvolvedor e o HAGS
- Usar o F9 e o F10; presets do motor do jogo
- Atualizar, ficar numa versão e voltar para uma anterior
- Medir: ler o log, fazer uma captura do Tracy, mandar um benchmark
- Compilar do código, PGO e publicar uma versão

## Compilar, PGO e publicar

Guia completo em [`docs/COMPILAR.md`](docs/COMPILAR.md). Resumo:

```bat
ferramentas\preparar-ambiente.cmd     :: confere Rust, compilador C++, DXC, Node.js e Git (não baixa instaladores)
ferramentas\compilar.cmd              :: núcleo + launcher na pasta RyujinXVI ao lado do código (x86-64-v3)
ferramentas\compilar-pgo.cmd          :: versão de treino → você joga 10-15 min → versão final com PGO
ferramentas\compilar-tracy.cmd        :: núcleo com Tracy 0.14.1 para medir
PUBLICAR-NO-GITHUB.cmd                :: push do código, zip da versão, SHA256SUMS e release no GitHub
```

A aba **RyujinXVI → Compilar do código-fonte (PGO)** do launcher roda esses mesmos scripts.

## Problemas comuns

| Sintoma | O que fazer |
|---|---|
| "Falta a pasta shader-replace" | Extraia o zip inteiro numa pasta só (não só os .exe). |
| O jogo não abre: Direct3D 12 / enhanced barriers | Atualize o driver de vídeo e instale o Agility SDK em **Sistema → Runtimes**. |
| Travadas na primeira vez em cada lugar | Normal até o cache aquecer. Rode **Preparar agora** (modo Completo) depois de trocar o driver ou atualizar. |
| FPS demora para subir no começo | Ligue o Modo de Desenvolvedor do Windows (a recompilação de fundo do driver só pode ser desligada com ele). |
| Textura com ruído por um instante | `texturas_sem_zerar = nao` no `opcoes.ini`. |
| Textura errada ou piscando | `heap_paralelo = nao`; se continuar, `heap_direto = nao`. |
| Travou ao carregar | `nucleo_traducao = nao`; se continuar, `nucleo_envio = nao` (volta ao envio na thread do jogo). Mande o log. |
| Fps pior depois de mexer em muita coisa | **RyujinXVI → Opções do núcleo → Padrão + perfil deste PC**. |
| O launcher não acha atualização | A versão precisa ter sido publicada com `PUBLICAR-NO-GITHUB.cmd` (o endereço do repositório vai gravado nela). |

Ajuda rápida: [Discord do RyujinXVI](https://discord.gg/z4JXVuchn3). Bugs: [issues](https://github.com/SEU_USUARIO/RyujinXVI/issues) com o formulário (pede o log e o perfil).

## Créditos e licença

- **VODKA** (por skuza e contribuidores, GPL-3.0): o motor sobre o qual o RyujinXVI é feito — [github.com/skuza-oss/vodka](https://github.com/skuza-oss/vodka). O README original está em [`docs/VODKA-UPSTREAM-README.md`](docs/VODKA-UPSTREAM-README.md) e o histórico do VODKA na parte de baixo do [`CHANGELOG.md`](CHANGELOG.md).
- **larp / LarpCity**: a camada de compatibilidade da qual o VODKA é fork.
- Bibliotecas de terceiros: ver `third-party/`, `licenses/` e os `Cargo.toml`.
- **RyujinXVI**: núcleo 7.0–10.1.2, launcher, perfis por hardware, ferramentas e documentação.

Licença: **GPL-3.0-or-later** ([`LICENSE`](LICENSE)), a mesma do VODKA. Quem distribuir uma versão modificada precisa publicar o código dela.

---

## In English

**RyujinXVI** is a Windows compatibility port that runs the Xbox Series title `7952987A` from **your own copy**. It is built on the **VODKA 0.7.3** engine (a fork of the `larp` Xbox Series → Direct3D 12 layer) and adds a rewritten, measured submission and translation core (versions 7.0–10.1.2), its own launcher (automatic updates from GitHub with rollback, every in-game and core setting, shader preparation, PGO builds), and **hardware profiles** that detect the CPU (vendor, model letters, fast/efficient cores, caches, CCDs), GPU, memory and Windows settings and tune threads, memory and GPU options per PC. No game files are included; the project is not affiliated with the game's developer or publisher, Microsoft, NVIDIA, AMD, Intel or the Ryujinx emulator.

**Install:** download `RyujinXVI-win64.zip` from the latest release, check its SHA-256 against `SHA256SUMS.txt`, extract it to its own folder, run `RyujinXVI.exe`, choose the game folder or `game_scarlett_master.exe`, install the recommended runtimes under **System**, then on the **RyujinXVI** tab click **Apply this PC's profile** and **Prepare and play**.

**Performance** (reference PC: i5-13400F, RTX 3060 12 GB, 24 GB RAM; CPU-bound, compared by draw calls per frame): in heavy scenes (4,500–8,000 draws) official VODKA ran at 15–18 fps and RyujinXVI at 21–24 fps (about +30%); light scenes (1,500–3,000 draws) reach ~34 fps before frame generation. See [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md).

**Build:** `ferramentas\compilar.cmd`, `ferramentas\compilar-pgo.cmd`, and `PUBLICAR-NO-GITHUB.cmd` to push and publish a release. The launcher UI follows the Windows language; the RyujinXVI tab is in Portuguese or English. Community: [Discord](https://discord.gg/z4JXVuchn3).
