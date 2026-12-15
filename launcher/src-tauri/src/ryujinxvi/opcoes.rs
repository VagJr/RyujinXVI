//! `opcoes.ini`: the RyujinXVI core options (everything the old `vodka.ps1`
//! launcher script read), their schema for the launcher page, reading and
//! writing the file without losing the player's comments, and the `LARP_*`
//! variables each value becomes when the game starts.
//!
//! The translation to variables is a line-by-line port of the measured
//! `vodka.ps1` (versions 7.0 to 10.1.2, path `v070`): the same keys, the same
//! defaults and the same order, so a later rule overrides an earlier one
//! exactly as it did in the script.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::Serialize;

pub type Valores = BTreeMap<String, String>;

/// One choice of an option: the value written to the file and its labels.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Escolha {
    pub valor: &'static str,
    pub rotulo: &'static str,
    pub rotulo_en: &'static str,
}

const fn e(valor: &'static str, rotulo: &'static str, rotulo_en: &'static str) -> Escolha {
    Escolha { valor, rotulo, rotulo_en }
}

const SIM_NAO: &[Escolha] = &[e("sim", "Sim", "Yes"), e("nao", "Não", "No")];

/// One option of `opcoes.ini`.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opcao {
    pub chave: &'static str,
    pub grupo: &'static str,
    pub rotulo: &'static str,
    pub rotulo_en: &'static str,
    pub ajuda: &'static str,
    pub ajuda_en: &'static str,
    /// The value measured best on the reference PC (i5-13400F + RTX 3060).
    pub padrao: &'static str,
    pub escolhas: &'static [Escolha],
    /// Whole numbers accepted besides the choices: (min, max).
    pub numero: Option<(i64, i64)>,
    pub unidade: &'static str,
    /// The hardware profile sets this one for each PC.
    pub hardware: bool,
    pub avancada: bool,
}

/// The option groups, in page order: (id, title, title in English).
pub const GRUPOS: &[(&str, &str, &str)] = &[
    ("cpu", "Processador e threads", "Processor and threads"),
    ("traducao", "Tradução e envio dos quadros", "Translation and frame submission"),
    ("memoria", "Memória, texturas e áudio", "Memory, textures and audio"),
    ("ritmo", "Ritmo dos quadros (estabilidade)", "Frame pacing (stability)"),
    ("medicao", "Medições e diagnóstico", "Measurements and diagnostics"),
];

macro_rules! opcao {
    ($chave:literal, $grupo:literal, $rotulo:literal, $rotulo_en:literal, $padrao:literal,
     $escolhas:expr, $numero:expr, $unidade:literal, $hardware:literal, $avancada:literal,
     $ajuda:literal, $ajuda_en:literal) => {
        Opcao {
            chave: $chave, grupo: $grupo, rotulo: $rotulo, rotulo_en: $rotulo_en, padrao: $padrao,
            escolhas: $escolhas, numero: $numero, unidade: $unidade, hardware: $hardware,
            avancada: $avancada, ajuda: $ajuda, ajuda_en: $ajuda_en,
        }
    };
}

pub const OPCOES: &[Opcao] = &[
    // ------------------------------------------------------------------ CPU
    opcao!("perfil_cpu", "cpu", "Perfil de CPU", "CPU profile", "console",
        &[e("console", "Console (jogo nos núcleos rápidos)", "Console (game on fast cores)"), e("normal", "Normal", "Normal")], None, "", true, false,
        "console: o jogo fica preso nos núcleos rápidos (P-cores, ou o CCD com mais cache nos Ryzen), uma tradutora por núcleo rápido e tradutoras que giram antes de dormir. normal: o Windows e o VODKA decidem, como na 9.1.",
        "console: the game is bound to the fast cores (P-cores, or the larger-cache CCD on Ryzen), one translator per fast core, translators spin before sleeping. normal: Windows and VODKA decide."),
    opcao!("tradutoras_console", "cpu", "Tradutoras (perfil console)", "Translators (console profile)", "6",
        &[], Some((1, 16)), "threads", true, false,
        "Quantas threads traduzem as listas de desenho do jogo no perfil console. O ideal medido é uma por núcleo rápido físico (6 no i5-13400F).",
        "How many threads translate the game's draw lists in the console profile. Best measured: one per physical fast core."),
    opcao!("giro_tradutoras_us", "cpu", "Giro das tradutoras", "Translator spin", "50",
        &[], Some((0, 200)), "µs", true, false,
        "Quanto tempo a tradutora gira esperando a próxima lista antes de dormir. Pega a lista seguinte sem a demora de acordar. 0 = não gira (melhor em notebooks e CPUs de 4 núcleos).",
        "How long a translator spins for the next list before sleeping. 0 = no spin (better on laptops and 4-core CPUs)."),
    opcao!("tradutores", "cpu", "Tradutoras (perfil normal)", "Translators (normal profile)", "auto",
        &[e("auto", "Automático", "Automatic")], Some((1, 16)), "threads", false, true,
        "Só no perfil normal: auto = o VODKA escolhe (metade das threads, 2 a 8).",
        "Normal profile only: auto = VODKA picks (half the threads, 2 to 8)."),
    opcao!("nucleos", "cpu", "Núcleos do jogo", "Game cores", "vodka",
        &[e("vodka", "VODKA (melhores núcleos)", "VODKA (best cores)"), e("rapidos", "Só os rápidos", "Fast only"), e("todos", "Todos (Windows decide)", "All (Windows decides)"), e("console", "Um núcleo por núcleo do Xbox", "One core per Xbox core")], None, "", false, true,
        "Onde ficam as threads do jogo no perfil normal. No perfil console o jogo sempre fica nos núcleos rápidos.",
        "Where the game's threads run in the normal profile. The console profile always uses the fast cores."),
    opcao!("posicionamento_v070", "cpu", "Prioridades do port", "Port priorities", "nosso",
        &[e("nosso", "RyujinXVI", "RyujinXVI"), e("vodka", "VODKA original", "Original VODKA")], None, "", false, true,
        "RyujinXVI: as prioridades medidas do port (núcleos rápidos, envio no máximo). VODKA: deixa o motor original decidir (1 a 2 fps a menos nas cenas pesadas no PC de referência).",
        "RyujinXVI: the port's measured priorities. VODKA: let the original engine decide."),
    opcao!("nucleos_hibridos", "cpu", "Núcleos híbridos", "Hybrid cores", "sim",
        SIM_NAO, None, "", true, false,
        "CPUs híbridas (Intel 12ª a 14ª geração, Core Ultra): tradutoras nos núcleos P acima do normal, compilação de pipelines e leitura do disco nos núcleos E. Em CPU sem núcleos E não faz nada.",
        "Hybrid CPUs: translators on P-cores above normal, pipeline compiles and streaming on E-cores. No effect without E-cores."),
    opcao!("prioridade_quadro", "cpu", "Prioridade do quadro", "Frame priority", "sim",
        SIM_NAO, None, "", true, false,
        "A thread que envia o quadro em prioridade máxima e as que gravam listas acima do normal.",
        "The frame submit thread at highest priority and the list recorders above normal."),
    opcao!("prioridade_tradutoras", "cpu", "Prioridade das tradutoras", "Translator priority", "acima",
        &[e("acima", "Acima do normal", "Above normal"), e("demanda", "Sob demanda", "On demand"), e("normal", "Normal", "Normal")], None, "", false, true,
        "acima = como na versão definitiva; demanda = sobem só quando o envio espera por elas (padrão do 0.7.3).",
        "above = the definitive version; on demand = raised only when submission waits (0.7.3 default)."),
    opcao!("prioridade_gravacao", "cpu", "Prioridade da gravação", "Recording priority", "nao",
        SIM_NAO, None, "", false, true,
        "Sobe as threads do jogo enquanto gravam draws. Medido na 7.8.3: as tradutoras perderam CPU e as cenas médias caíram 2 fps. Fica não.",
        "Raises the game's threads while recording. Measured worse in 7.8.3."),
    opcao!("threads_gravacao", "cpu", "Threads de gravação", "Recording threads", "8",
        &[], Some((5, 8)), "threads", true, false,
        "Threads do jogo que gravam os draws (5 a 8). 8 em CPUs com 12 ou mais threads; menos em CPUs pequenas.",
        "Game threads that record draws (5 to 8)."),
    opcao!("workers_pipelines", "cpu", "Compiladores de pipeline", "Pipeline compilers", "4",
        &[e("auto", "Automático", "Automatic")], Some((1, 16)), "threads", true, false,
        "Threads que compilam pipelines com o jogo rodando. Em CPUs híbridas, o número de núcleos E; nas outras, automático.",
        "Threads compiling pipelines in game. Hybrid CPUs: the E-core count; others: automatic."),
    opcao!("streaming", "cpu", "Leitura do disco", "Disk streaming", "auto",
        &[e("auto", "Automático", "Automatic")], Some((1, 8)), "threads", false, true,
        "Threads que leem os arquivos do jogo (DirectStorage).",
        "Threads reading the game's files (DirectStorage)."),
    opcao!("prioridade", "cpu", "Prioridade do processo", "Process priority", "alta",
        &[e("alta", "Alta", "High"), e("acima", "Acima do normal", "Above normal"), e("normal", "Normal", "Normal")], None, "", false, false,
        "Prioridade do jogo no Windows enquanto roda.",
        "The game's Windows priority."),
    opcao!("energia", "cpu", "Energia do processador", "CPU power", "maxima",
        &[e("maxima", "Máxima durante o jogo", "Maximum while playing"), e("windows", "Como está no Windows", "As set in Windows")], None, "", true, false,
        "máxima: núcleos sem estacionar, frequência mínima 100% e turbo agressivo enquanto o jogo roda; tudo volta ao normal quando o jogo fecha. Em notebook, use na tomada.",
        "maximum: no core parking, 100% minimum state and aggressive boost while playing; restored on exit."),
    opcao!("otimizacao_fundo_driver", "cpu", "Recompilação de fundo do driver", "Driver background recompiles", "desligada",
        &[e("desligada", "Desligada", "Off"), e("ligada", "Ligada", "On")], None, "", false, false,
        "O driver de vídeo recompila shaders em segundo plano (D3D Background Thread, até 3-4 threads nos picos). Desligada libera a CPU. Precisa do Modo de Desenvolvedor do Windows ligado.",
        "The video driver recompiles shaders in the background. Off frees the CPU. Needs Windows Developer Mode."),
    opcao!("driver_nos_nucleos_e", "cpu", "Driver nos núcleos E", "Driver on E-cores", "sim",
        SIM_NAO, None, "", true, false,
        "As threads de fundo do driver vão para os núcleos E (só CPUs híbridas).",
        "Driver background threads go to E-cores (hybrid CPUs only)."),
    opcao!("instrucoes_amd", "cpu", "Instruções AMD do Xbox", "Xbox AMD instructions", "sim",
        SIM_NAO, None, "", true, false,
        "O jogo foi compilado para o Zen 2 do Xbox e usa instruções que a Intel não tem (SSE4a extrq/insertq, monitorx/mwaitx, laços de clzero). sim = reescritas uma vez em vez de uma exceção a cada execução. Intel: sim. AMD Ryzen: não precisa (o processador já as tem).",
        "The game uses Zen 2 instructions Intel lacks. yes = rewritten once instead of trapping each time. Intel: yes; AMD Ryzen: not needed."),
    // ------------------------------------------------------------- TRADUÇÃO
    opcao!("nucleo_envio", "traducao", "Núcleo de envio", "Submit core", "sim",
        SIM_NAO, None, "", false, false,
        "O jogo entrega as listas e segue a simulação; tradução, preparo e envio correm em ordem numa thread própria. Não = envio na thread do jogo.",
        "The game hands off lists and keeps simulating; translation, prep and submit run on their own thread."),
    opcao!("nucleo_traducao", "traducao", "Núcleo de tradução", "Translation core", "sim",
        SIM_NAO, None, "", false, false,
        "A espera pela tradução (10-22 ms nos quadros pesados) sai da thread do jogo para a thread de envio.",
        "Waiting for translation moves from the game thread to the submit thread."),
    opcao!("envio_em_dois_estagios", "traducao", "Envio em dois estágios", "Two-stage submit", "sim",
        SIM_NAO, None, "", false, false,
        "As chamadas ao driver (ExecuteCommandLists, Signal, Present) vão para uma thread própria, na mesma ordem, enquanto a próxima submissão já é preparada.",
        "Driver calls go to their own thread, in order, while the next submission is prepared."),
    opcao!("apresentar_adiantado", "traducao", "Present adiantado", "Present ahead", "sim",
        SIM_NAO, None, "", false, false,
        "O present vai para a fila da thread de envio e o jogo já simula o quadro seguinte.",
        "Present goes to the submit queue and the game simulates the next frame."),
    opcao!("prioridade_envio", "traducao", "Listas do envio primeiro", "Submit lists first", "sim",
        SIM_NAO, None, "", false, true,
        "Quando o envio espera as tradutoras, as listas desse envio passam na frente das do próximo quadro.",
        "When submit waits, its lists jump ahead of the next frame's."),
    opcao!("maiores_primeiro", "traducao", "Maiores primeiro", "Largest first", "sim",
        SIM_NAO, None, "", false, true,
        "As listas maiores começam primeiro (encurta a cauda do quadro).",
        "Larger lists start first (shorter frame tail)."),
    opcao!("dividir_listas", "traducao", "Dividir listas grandes", "Split large lists", "10",
        &[], Some((0, 32)), "pedaços", false, true,
        "Atraso (em pedaços) a partir do qual uma lista grande é dividida em partes traduzidas ao mesmo tempo. 0 = não divide.",
        "Lag (in chunks) after which a large list is split into parallel parts. 0 = off."),
    opcao!("dividir_minimo", "traducao", "Tamanho mínimo da parte", "Minimum part size", "16",
        &[], Some((4, 64)), "pedaços", false, true,
        "Cada parte é uma lista a mais para fechar e entregar; partes maiores refazem menos tabelas.",
        "Each part is one more list; larger parts rebuild fewer tables."),
    opcao!("dividir_ocupados", "traducao", "Não dividir com todas ocupadas", "No split when busy", "2",
        &[], Some((0, 16)), "", false, true,
        "Só divide quando uma tradutora pode pegar a parte nova. 2 foi o melhor medido.",
        "Split only when a translator is free. 2 measured best."),
    opcao!("troca_tradutor", "traducao", "Troca de gravação", "Translator quantum", "4",
        &[], Some((0, 16)), "pedaços", false, true,
        "A cada quantos pedaços uma tradutora pode trocar para a gravação que o envio espera.",
        "Chunks between a translator's switches to the awaited recording."),
    opcao!("regulador", "traducao", "Regulador de tradução", "Translation regulator", "sim",
        SIM_NAO, None, "", false, true,
        "Divide as listas mais cedo quando a cena enche.",
        "Splits lists earlier as the scene fills."),
    opcao!("fechar_em_paralelo", "traducao", "Fechar listas em paralelo", "Parallel list close", "sim",
        &[e("sim", "Sim (4 threads)", "Yes (4 threads)"), e("nao", "Não", "No")], Some((1, 8)), "threads", true, false,
        "O Close() das listas traduzidas vai para threads de fechamento (15-25 ms por quadro tirados da thread de envio).",
        "Closing translated lists moves to close threads."),
    opcao!("deferir_listas", "traducao", "Listas deferidas", "Deferred lists", "auto",
        &[e("auto", "Automático", "Automatic"), e("1", "Sempre", "Always"), e("0", "Nunca", "Never")], None, "", false, true,
        "Com o núcleo de envio ligado é sempre 1.",
        "Always 1 with the submit core on."),
    opcao!("reescrita_por_quadro", "traducao", "Reescrita por quadro", "Per-frame rewrite", "sim",
        SIM_NAO, None, "", false, true,
        "A reescrita de uma tabela global no mesmo quadro espera só as listas começadas antes dela.",
        "A global table rewrite waits only for lists started before it in the frame."),
    opcao!("reescrita_por_tabela", "traducao", "Reescrita por tabela", "Per-table rewrite", "quadro",
        &[e("quadro", "1ª do quadro espera tudo", "First per frame waits all"), e("sim", "Sempre por tabela", "Always per table"), e("nao", "Não", "No")], None, "", false, true,
        "9.1: a 1ª reescrita de cada quadro espera tudo (o freio de um quadro fica) e as outras só as listas que ligaram aquela tabela.",
        "9.1: the first rewrite per frame waits for all; the rest only for lists bound to that table."),
    opcao!("prioridade_reescrita", "traducao", "Prioridade da reescrita", "Rewrite priority", "nao",
        SIM_NAO, None, "", false, true,
        "As listas que a reescrita espera passam na frente na fila das tradutoras.",
        "Lists a rewrite waits for jump the translator queue."),
    opcao!("espera_reescrita_us", "traducao", "Espera da reescrita", "Rewrite wait", "vodka",
        &[e("vodka", "300 µs (padrão)", "300 µs (default)")], Some((0, 5000)), "µs", false, true,
        "Quanto um envio espera a reescrita de uma tabela antes do caminho síncrono. Não aumente.",
        "How long a submit waits for a table rewrite. Do not raise."),
    opcao!("heap_paralelo", "traducao", "Heap em paralelo", "Parallel heap", "sim",
        SIM_NAO, None, "", false, false,
        "As threads do jogo copiam descritores para a placa ao mesmo tempo; só esperam entre si as cópias que caem nos mesmos bytes (39 → 15 ms de espera por quadro).",
        "Game threads copy descriptors concurrently; only overlapping copies wait."),
    opcao!("varredura_fatias", "traducao", "Varredura em fatias", "Sweep slices", "4",
        &[], Some((0, 16)), "fatias", false, true,
        "Varredura das vistas guardadas em fatias, a cada 4 quadros. 0 = a do 0.7.3.",
        "Cached-view sweep in slices. 0 = the 0.7.3 sweep."),
    opcao!("heap_direto", "traducao", "Heap direto na placa", "Direct GPU heap", "sim",
        SIM_NAO, None, "", true, false,
        "Heap de descritores escrito direto na memória da placa (precisa de Resizable BAR; sem ele o motor volta sozinho para a fila de cópia).",
        "Descriptor heap written straight into VRAM (needs Resizable BAR)."),
    opcao!("objetos_diretos", "traducao", "Objetos direto na placa", "Direct objects", "sim",
        SIM_NAO, None, "", true, false,
        "Os buffers que o jogo reescreve a cada quadro (carros, pessoas) vão direto para a memória da placa, sem cópia (Resizable BAR).",
        "Per-frame buffers go straight to VRAM without a copy (Resizable BAR)."),
    opcao!("objetos_so_se_mudaram", "traducao", "Objetos só se mudaram", "Objects only if changed", "sim",
        SIM_NAO, None, "", false, false,
        "Buffers abertos só sobem no envio se o jogo escreveu neles (write-watch). Tirou 8-10 ms por quadro.",
        "Open buffers upload only if the game wrote to them (write-watch)."),
    opcao!("juntar_copias", "traducao", "Juntar cópias da heap", "Merge heap copies", "perto",
        &[e("perto", "Perto (4096 B)", "Near (4096 B)"), e("longe", "Longe (8192 B)", "Far (8192 B)"), e("vodka", "VODKA (2048 B)", "VODKA (2048 B)")], None, "", false, true,
        "Cópias pequenas da heap juntadas por cima de buracos: menos cópias por quadro.",
        "Small heap copies merged over gaps."),
    opcao!("heap_scatter", "traducao", "Heap por compute shader", "Heap scatter", "nao",
        SIM_NAO, None, "", false, true,
        "Experimental do VODKA. Não mostrou ganho.",
        "VODKA experiment. No gain measured."),
    opcao!("envio_peso", "traducao", "Peso do envio em grupos", "Grouped submit weight", "vodka",
        &[e("vodka", "Automático", "Automatic")], Some((1, 100000)), "", false, true,
        "Envio do quadro em grupos enquanto o resto é preparado.",
        "Submit in groups while the rest is prepared."),
    opcao!("envio_partes", "traducao", "Partes do envio", "Submit parts", "vodka",
        &[e("vodka", "Automático", "Automatic"), e("2", "2", "2"), e("3", "3", "3")], None, "", false, true,
        "Em quantas partes o envio é dividido.",
        "How many parts the submit is split into."),
    opcao!("nomes_pipelines", "traducao", "Nomes das pipelines", "Pipeline names", "nao",
        SIM_NAO, None, "", false, true,
        "Anotar o nome de cada pipeline por lista (só serve para relatório de erro). Não = trabalho a menos.",
        "Record pipeline names per list (only for crash reports)."),
    // -------------------------------------------------------------- MEMÓRIA
    opcao!("memoria_reservada_gb", "memoria", "Memória reservada", "Reserved memory", "8",
        &[], Some((0, 64)), "GB", true, false,
        "O Windows não tira páginas do jogo abaixo disso, mesmo com navegador aberto: sem falta de página no meio do quadro. Limitado a metade da RAM e ao livre menos 2 GB. 0 = não reserva.",
        "Windows keeps at least this much of the game resident. Capped at half the RAM. 0 = off."),
    opcao!("modo_memoria", "memoria", "Alocador de memória", "Memory allocator", "leve",
        &[e("leve", "Leve (10.0/10.1.2)", "Light (10.0/10.1.2)"), e("ram", "Segura RAM (10.1)", "Hold RAM (10.1)")], None, "", false, true,
        "leve = o alocador que mediu melhor. ram = o da 10.1 (segura memória livre 10 s e compromete páginas de uma vez): mediu 2-3 fps a menos.",
        "light = measured best. ram = the 10.1 allocator, measured 2-3 fps lower."),
    opcao!("texturas_sem_zerar", "memoria", "Texturas sem zerar", "Textures not zeroed", "sim",
        SIM_NAO, None, "", false, false,
        "Texturas de host criadas sem zerar a memória (como no console). Se aparecer textura com ruído por um instante: não.",
        "Host textures created without zeroing memory (as on console)."),
    opcao!("vistas_guardadas", "memoria", "Vistas guardadas", "Kept views", "30",
        &[], Some((4, 240)), "quadros", true, false,
        "Quadros que uma vista de textura/buffer fica guardada sem uso. 30 levou o fps ao máximo de uma vez; se aparecer textura sumindo, baixe para 15.",
        "Frames an unused texture/buffer view is kept. 30 measured best."),
    opcao!("cache_texturas", "memoria", "Cache de texturas por thread", "Per-thread texture cache", "sim",
        SIM_NAO, None, "", false, false,
        "Tira uma trava global que as tradutoras disputavam a cada vista de textura.",
        "Removes a global lock translators fought over."),
    opcao!("threads_textura", "memoria", "Threads de textura", "Texture threads", "4",
        &[], Some((1, 8)), "threads", true, false,
        "Threads que leem e preparam texturas novas (a rajada ao mirar). 4 = medido melhor.",
        "Threads preparing new textures (the aim burst)."),
    opcao!("ajudantes_textura", "memoria", "Ajudantes do dreno de texturas", "Texture drain helpers", "6",
        &[], Some((0, 12)), "threads", true, false,
        "Ao mirar, a leitura das texturas pendentes é dividida entre ajudantes (tirou a queda de ~5 fps por 2 s).",
        "Aim-time pending texture reads split among helpers."),
    opcao!("mips_sem_espera", "memoria", "Mips sem espera", "Mips without waiting", "sim",
        SIM_NAO, None, "", false, false,
        "Ao mirar, o que ainda está sendo criado vai no envio seguinte (a textura anterior aparece por 1-2 quadros) em vez de parar o quadro 10-81 ms.",
        "While aiming, textures still being made go in the next submit."),
    opcao!("bias_texturas", "memoria", "Nitidez das texturas com upscaler", "Texture sharpness with upscaler", "auto",
        &[e("auto", "Automático", "Automatic"), e("forte", "Forte (NVIDIA)", "Strong (NVIDIA)"), e("nao", "Não", "No")], None, "", false, false,
        "Bias de mip com DLSS/FSR: texturas na nitidez da resolução da tela. forte pode cintilar em grades.",
        "Mip bias with DLSS/FSR: textures as sharp as the output resolution."),
    opcao!("segurar_lod", "memoria", "Segurar a distância de detalhe", "Hold LOD", "sim",
        SIM_NAO, None, "", false, false,
        "O jogo volta a escala de detalhe para 1.0 ao carregar o mundo; o port devolve o valor escolhido. Medido: 6300 → 3900 draws e 18,5 → 22 fps no mesmo lugar.",
        "The game resets LOD to 1.0 on load; the port restores your choice."),
    opcao!("cache_driver", "memoria", "Cache de shaders do driver", "Driver shader cache", "manter",
        &[e("manter", "Manter na RAM", "Keep in RAM"), e("vodka", "Como no VODKA", "As in VODKA")], None, "", true, false,
        "manter = não varre a memória do processo para tirar o cache do driver (5 varreduras de 5-12 s). Medido +3,7%.",
        "keep = do not trim the driver cache (5 scans of 5-12 s). Measured +3.7%."),
    opcao!("audio_folga_ms", "memoria", "Folga do áudio", "Audio buffer", "150",
        &[], Some((0, 500)), "ms", false, false,
        "Com quadros de 70-150 ms o som esvaziava e picotava. 150 = padrão; 250 se ainda picotar; 0 = original (60).",
        "Audio headroom so slow frames do not crackle."),
    // ---------------------------------------------------------------- RITMO
    opcao!("ritmo_estavel", "ritmo", "Ritmo estável", "Steady pacing", "auto",
        &[e("auto", "Suave (recomendado)", "Smooth (recommended)"), e("firme", "Firme (percentil)", "Firm (percentile)"), e("nao", "Desligado", "Off")], Some((10, 240)), "fps", false, false,
        "suave: só segura o quadro rápido demais (abaixo de 92% da mediana), sem tirar fps. firme: o passo do percentil (mais estável, menos fps). Um número = passo fixo nesse fps.",
        "smooth: only holds frames that are too fast. firm: percentile step. A number = fixed fps step."),
    opcao!("ritmo_piso_pct", "ritmo", "Piso do modo suave", "Smooth floor", "92",
        &[], Some((50, 100)), "%", false, true,
        "No modo suave, a fração da mediana abaixo da qual um quadro é segurado.",
        "In smooth mode, the median fraction below which a frame is held."),
    opcao!("ritmo_janela", "ritmo", "Janela", "Window", "90",
        &[], Some((10, 600)), "quadros", false, true,
        "Quadros considerados (90 ≈ 3 s).",
        "Frames considered (90 ≈ 3 s)."),
    opcao!("ritmo_percentil", "ritmo", "Percentil (firme)", "Percentile (firm)", "85",
        &[], Some((50, 99)), "%", false, true,
        "Mais alto = mais estável e um pouco menos fps.",
        "Higher = steadier, slightly fewer fps."),
    opcao!("ritmo_fps_max", "ritmo", "Teto do passo", "Step ceiling", "0",
        &[], Some((0, 240)), "fps", false, true,
        "0 = o do jogo.",
        "0 = the game's."),
    opcao!("ritmo_fps_min", "ritmo", "Piso do passo", "Step floor", "15",
        &[], Some((0, 120)), "fps", false, true,
        "Abaixo dele o núcleo não segura.",
        "Below it the core does not hold frames."),
    // -------------------------------------------------------------- MEDIÇÃO
    opcao!("rastrear_envio", "medicao", "Rastrear envios lentos", "Trace slow submits", "60",
        &[], Some((0, 1000)), "ms", false, false,
        "Envios acima de N ms vão para o log com o tempo de cada parte. 0 = desliga.",
        "Submits above N ms are logged with each part's time. 0 = off."),
    opcao!("medir", "medicao", "Tempos da placa", "GPU timings", "nao",
        SIM_NAO, None, "", false, false,
        "Timestamps por pipeline no log. Só para capturas curtas de diagnóstico.",
        "Per-pipeline timestamps in the log. Short captures only."),
    opcao!("medir_excecoes", "medicao", "Contar instruções AMD", "Count AMD instructions", "nao",
        SIM_NAO, None, "", false, true,
        "Conta as instruções AMD que caem em exceção (log a cada 10 s).",
        "Counts trapped AMD instructions (log every 10 s)."),
    opcao!("rt_rapido", "medicao", "Ray tracing rápido nos objetos", "Fast RT on objects", "nao",
        SIM_NAO, None, "", false, true,
        "Estruturas de ray tracing montadas para traçar rápido também nos objetos (experimental).",
        "Fast-trace RT structures on objects too (experimental)."),
];

pub fn opcao(chave: &str) -> Option<&'static Opcao> {
    OPCOES.iter().find(|o| o.chave == chave)
}

pub fn padroes() -> Valores {
    OPCOES.iter().map(|o| (o.chave.to_owned(), o.padrao.to_owned())).collect()
}

/// Whether `valor` is acceptable for `o`.
pub fn valido(o: &Opcao, valor: &str) -> bool {
    let v = valor.trim();
    o.escolhas.iter().any(|c| c.valor == v)
        || o.numero.is_some_and(|(min, max)| v.parse::<i64>().is_ok_and(|n| (min..=max).contains(&n)))
}

fn linha(line: &str) -> Option<(&str, &str)> {
    let t = line.trim();
    if t.starts_with([';', '#', '[']) {
        return None;
    }
    let (k, v) = t.split_once('=')?;
    let k = k.trim();
    (!k.is_empty() && k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'))
        .then(|| (k, v.split(';').next().unwrap_or("").trim()))
}

/// The file's values over the defaults. Unknown keys and invalid values are ignored.
pub fn ler(arquivo: &Path) -> Valores {
    let mut valores = padroes();
    if let Ok(texto) = fs::read_to_string(arquivo) {
        for (k, v) in texto.trim_start_matches('\u{feff}').lines().filter_map(linha) {
            if let Some(o) = opcao(k)
                && valido(o, v)
            {
                valores.insert(k.to_owned(), v.to_owned());
            }
        }
    }
    valores
}

/// A new file: every option with its help as a comment, by group.
pub fn modelo(valores: &Valores) -> String {
    let mut out = String::from(
        "; ==============================================================================\n\
         ;  RyujinXVI - opcoes.ini (opcoes do nucleo)\n\
         ;  Editado pelo launcher (aba RyujinXVI). Pode editar a mao: chave = valor.\n\
         ;  Linhas com ; sao comentarios e sao mantidas. docs/OPCOES.md explica cada uma.\n\
         ; ==============================================================================\n",
    );
    for (grupo, titulo, _) in GRUPOS {
        out.push_str(&format!("\n; ---------------------------------------------------------------- {titulo}\n"));
        for o in OPCOES.iter().filter(|o| o.grupo == *grupo) {
            out.push_str(&format!("; {}: {}\n", o.rotulo, o.ajuda));
            let v = valores.get(o.chave).map(String::as_str).unwrap_or(o.padrao);
            out.push_str(&format!("{} = {}\n", o.chave, v));
        }
    }
    out
}

/// Writes `valores` into the file, changing only the lines of the keys that
/// differ and keeping comments, order and unknown keys. Keys not yet in the
/// file are added at its end. A missing file gets the full commented model.
pub fn salvar(arquivo: &Path, valores: &Valores) -> Result<Valores> {
    let mut limpos = padroes();
    for (k, v) in valores {
        if let Some(o) = opcao(k)
            && valido(o, v)
        {
            limpos.insert(k.clone(), v.trim().to_owned());
        }
    }
    let texto = match fs::read_to_string(arquivo) {
        Ok(atual) => {
            let mut vistos = std::collections::BTreeSet::new();
            let mut linhas: Vec<String> = Vec::new();
            for l in atual.trim_start_matches('\u{feff}').lines() {
                if let Some((k, _)) = linha(l)
                    && let Some(v) = limpos.get(k)
                {
                    vistos.insert(k.to_owned());
                    linhas.push(format!("{k} = {v}"));
                } else {
                    linhas.push(l.to_owned());
                }
            }
            let faltam: Vec<_> = OPCOES.iter().filter(|o| !vistos.contains(o.chave)).collect();
            if !faltam.is_empty() {
                linhas.push(String::new());
                linhas.push("; ---------------------------------------------------------------- adicionadas pelo launcher RyujinXVI".into());
                for o in faltam {
                    linhas.push(format!("; {}: {}", o.rotulo, o.ajuda));
                    linhas.push(format!("{} = {}", o.chave, limpos[o.chave]));
                }
            }
            linhas.join("\r\n") + "\r\n"
        }
        Err(_) => modelo(&limpos).replace('\n', "\r\n"),
    };
    if let Some(pasta) = arquivo.parent() {
        fs::create_dir_all(pasta).with_context(|| format!("Criando {}", pasta.display()))?;
    }
    let temp = arquivo.with_extension("ini.novo");
    fs::write(&temp, texto.as_bytes()).with_context(|| format!("Gravando {}", temp.display()))?;
    fs::rename(&temp, arquivo).with_context(|| format!("Gravando {}", arquivo.display()))?;
    Ok(limpos)
}

pub fn caminho(base: &Path) -> PathBuf {
    base.join("opcoes.ini")
}

/// What the game gets: `Some` sets a variable, `None` removes it.
pub type Ambiente = BTreeMap<&'static str, Option<String>>;

fn num(v: &str) -> Option<i64> {
    v.trim().parse::<i64>().ok()
}

/// Every variable the port may set; cleared before each launch so a value
/// from the launcher's own environment never leaks into the game.
pub const VARIAVEIS: &[&str] = &[
    "LARP_CORES", "LARP_DSTORAGE_WORKERS", "LARP_CARD_TIMES", "LARP_CLZERO_STATS", "LARP_THIN_THREADS",
    "LARP_DEFER_LISTS", "LARP_MIP_BIAS_RATIO", "LARP_CLOSE_PARALLEL", "LARP_CLOSE_POOL",
    "LARP_MIPS_NO_WAIT", "LARP_STRIPED_SWEEP", "LARP_THIN_PRIORITY", "LARP_TEXTURE_AT_CACHE",
    "LARP_RECORD_PRIORITY", "LARP_THIN_SPLIT_BUSY", "LARP_THIN_QUANTUM", "LARP_SWEEP_SLICES",
    "LARP_HEAP_DIRECT_PARALLEL", "LARP_CORE_FRAME_SETTLE", "LARP_CORE_SETTLE_PRIORITY",
    "LARP_CORE_REWRITE_WAIT_US", "LARP_TABLE_SETTLE", "LARP_RESERVE_MEMORY_GB", "LARP_TEX_DRAIN_HELPERS",
    "LARP_OBJECT_SKIP_CLEAN", "LARP_DRIVER_LINE", "LARP_STEADY_PACE", "LARP_STEADY_WINDOW",
    "LARP_STEADY_PCT", "LARP_STEADY_MAX_FPS", "LARP_STEADY_MIN_FPS", "LARP_STEADY_FLOOR_PCT",
    "LARP_SUBMIT_AHEAD", "LARP_SUBMIT_AHEAD_THIN", "LARP_THIN_REGULATOR", "LARP_VIEW_IDLE_FRAMES",
    "LARP_PRESENT_AHEAD", "LARP_TEX_THREADS", "LARP_AUDIO_BUFFER_MS", "LARP_XMA_HOLD_MS",
    "LARP_THIN_SPLIT", "LARP_THIN_SPLIT_MIN", "LARP_THIN_TRACE_MS", "LARP_HEAP_GAP", "LARP_RT_FAST_TRACE",
    "LARP_LOD_HOLD", "LARP_SSE4A_PATCH", "LARP_MWAITX_PATCH", "LARP_CLZERO_PATCH", "LARP_CLZERO_PTR_LOOP",
    "LARP_OPT_HYBRID", "LARP_OPT_FRAME_PRIO", "LARP_OPT_PIPELINE_NAMES", "LARP_SEND_AS_PREPARED_MIN_WEIGHT",
    "LARP_SEND_AS_PREPARED_PARTS", "LARP_HEAP_SCATTER", "LARP_DRIVER_CACHE_TRIM", "LARP_THIN_EARLY_PRIORITY",
    "LARP_THIN_LARGEST_FIRST", "LARP_IN_WORLD_PIPELINE_WORKERS", "LARP_HEAP_DIRECT", "LARP_OBJECT_DIRECT",
    "LARP_THIN_SPIN_US", "LARP_DRIVER_BACKGROUND", "LARP_DRIVER_ON_E", "LARP_TEXTURE_NOT_ZEROED", "LARP_MEM_MODE",
];

/// The variables for these values, in `vodka.ps1`'s order (later rules win).
/// `LARP_MIP_BIAS` and `LARP_SUBRENDER_WORKERS` are returned too: they are
/// also launcher settings, and the port's value replaces the launcher's.
pub fn ambiente(o: &Valores) -> Ambiente {
    let g = |k: &str| o.get(k).map(|v| v.trim().to_owned()).unwrap_or_else(|| opcao(k).map(|x| x.padrao.to_owned()).unwrap_or_default());
    let sim = |k: &str| g(k) == "sim";
    let nao = |k: &str| g(k) == "nao";
    let mut a = Ambiente::new();
    let put = |a: &mut Ambiente, k: &'static str, v: Option<String>| {
        a.insert(k, v);
    };
    let s = |v: &str| Some(v.to_owned());
    for k in VARIAVEIS {
        put(&mut a, k, None);
    }
    // Núcleos (vodka.ps1: $cores).
    let cores = match g("nucleos").as_str() {
        "rapidos" => s("fast"),
        "todos" => s("free"),
        "console" => s("title"),
        _ => None,
    };
    put(&mut a, "LARP_CORES", cores);
    if g("streaming") != "auto" && num(&g("streaming")).is_some() {
        put(&mut a, "LARP_DSTORAGE_WORKERS", s(&g("streaming")));
    }
    if sim("medir") {
        put(&mut a, "LARP_CARD_TIMES", s("1"));
    }
    if sim("medir_excecoes") {
        put(&mut a, "LARP_CLZERO_STATS", s("1"));
    }
    if num(&g("tradutores")).is_some_and(|n| (1..=99).contains(&n)) {
        put(&mut a, "LARP_THIN_THREADS", s(&g("tradutores")));
    }
    let defer = g("deferir_listas");
    if matches!(defer.as_str(), "0" | "1" | "auto") {
        put(&mut a, "LARP_DEFER_LISTS", Some(defer));
    }
    // 7.0: bias de mip com upscaler.
    let bt = g("bias_texturas");
    if bt != "nao" {
        let bias = if bt == "forte" { "auto".to_owned() } else if bt.replace(',', ".").parse::<f64>().is_ok() { bt.replace(',', ".") } else { "auto-soft".to_owned() };
        a.insert("LARP_MIP_BIAS", Some(bias));
        a.insert("LARP_MIP_BIAS_RATIO", s("0.667"));
    }
    // 7.1/7.2: fechamento em paralelo e mips sem espera.
    put(&mut a, "LARP_CLOSE_PARALLEL", s("0"));
    let fp = g("fechar_em_paralelo");
    put(&mut a, "LARP_CLOSE_POOL", s(if fp == "nao" { "0" } else if num(&fp).is_some_and(|n| (1..=8).contains(&n)) { &fp } else { "4" }));
    put(&mut a, "LARP_MIPS_NO_WAIT", s(if nao("mips_sem_espera") { "0" } else { "1" }));
    put(&mut a, "LARP_STRIPED_SWEEP", s("1"));
    // 7.8.2 a 9.1.
    let tg = g("threads_gravacao");
    a.insert("LARP_SUBRENDER_WORKERS", s(if num(&tg).is_some_and(|n| (5..=8).contains(&n)) { &tg } else { "8" }));
    put(&mut a, "LARP_THIN_PRIORITY", s(match g("prioridade_tradutoras").as_str() { "demanda" => "demand", "normal" => "normal", _ => "above" }));
    if !nao("cache_texturas") {
        put(&mut a, "LARP_TEXTURE_AT_CACHE", s("1"));
    }
    if sim("prioridade_gravacao") {
        put(&mut a, "LARP_RECORD_PRIORITY", s("1"));
    }
    let n_or = |k: &str, d: &str| -> Option<String> { let v = g(k); Some(if num(&v).is_some_and(|n| n >= 0) { v } else { d.to_owned() }) };
    put(&mut a, "LARP_THIN_SPLIT_BUSY", n_or("dividir_ocupados", "2"));
    put(&mut a, "LARP_THIN_QUANTUM", n_or("troca_tradutor", "4"));
    put(&mut a, "LARP_SWEEP_SLICES", n_or("varredura_fatias", "4"));
    if sim("heap_paralelo") {
        put(&mut a, "LARP_HEAP_DIRECT_PARALLEL", s("1"));
    }
    if nao("reescrita_por_quadro") {
        put(&mut a, "LARP_CORE_FRAME_SETTLE", s("0"));
    }
    if sim("prioridade_reescrita") {
        put(&mut a, "LARP_CORE_SETTLE_PRIORITY", s("1"));
    }
    if num(&g("espera_reescrita_us")).is_some_and(|n| n >= 0) {
        put(&mut a, "LARP_CORE_REWRITE_WAIT_US", s(&g("espera_reescrita_us")));
    }
    put(&mut a, "LARP_TABLE_SETTLE", s(match g("reescrita_por_tabela").as_str() { "nao" => "0", "sim" => "1", _ => "quadro" }));
    if num(&g("memoria_reservada_gb")).is_some_and(|n| n > 0) {
        put(&mut a, "LARP_RESERVE_MEMORY_GB", s(&g("memoria_reservada_gb")));
    }
    // 7.7, 7.6, 7.4.
    put(&mut a, "LARP_TEX_DRAIN_HELPERS", n_or("ajudantes_textura", "6"));
    put(&mut a, "LARP_OBJECT_SKIP_CLEAN", s(if nao("objetos_so_se_mudaram") { "0" } else { "1" }));
    put(&mut a, "LARP_DRIVER_LINE", s(if nao("envio_em_dois_estagios") || nao("nucleo_envio") { "0" } else { "1" }));
    // 7.3 / 9.3 / 10.0: ritmo estável.
    let re = g("ritmo_estavel");
    put(&mut a, "LARP_STEADY_PACE", Some(match re.as_str() {
        "nao" => "0".to_owned(),
        "firme" | "suave" | "auto" => re.clone(),
        v if num(v).is_some() => v.to_owned(),
        _ => "auto".to_owned(),
    }));
    for (k, var) in [("ritmo_janela", "LARP_STEADY_WINDOW"), ("ritmo_percentil", "LARP_STEADY_PCT"), ("ritmo_fps_max", "LARP_STEADY_MAX_FPS"), ("ritmo_fps_min", "LARP_STEADY_MIN_FPS"), ("ritmo_piso_pct", "LARP_STEADY_FLOOR_PCT")] {
        if num(&g(k)).is_some_and(|n| n >= 0) {
            put(&mut a, var, s(&g(k)));
        }
    }
    // 7.0: núcleo de tradução.
    put(&mut a, "LARP_SUBMIT_AHEAD_THIN", s(if sim("nucleo_traducao") && !nao("nucleo_envio") { "1" } else { "0" }));
    // 6.2 / 6.0 / 4.0.
    if nao("regulador") {
        put(&mut a, "LARP_THIN_REGULATOR", s("0"));
    }
    if num(&g("vistas_guardadas")).is_some_and(|n| n > 0) {
        put(&mut a, "LARP_VIEW_IDLE_FRAMES", s(&g("vistas_guardadas")));
    }
    if !nao("apresentar_adiantado") && !nao("nucleo_envio") {
        put(&mut a, "LARP_PRESENT_AHEAD", s("1"));
    }
    let tt = g("threads_textura");
    put(&mut a, "LARP_TEX_THREADS", s(if num(&tt).is_some_and(|n| (1..=8).contains(&n)) { &tt } else { "4" }));
    let ab = num(&g("audio_folga_ms")).filter(|n| *n >= 0).unwrap_or(150);
    if ab != 0 {
        put(&mut a, "LARP_AUDIO_BUFFER_MS", Some(ab.to_string()));
        put(&mut a, "LARP_XMA_HOLD_MS", Some(ab.min(500).to_string()));
    }
    // Listas divididas e rastreio.
    let dv = num(&g("dividir_listas")).filter(|n| *n >= 0).unwrap_or(6);
    if dv != 0 {
        put(&mut a, "LARP_THIN_SPLIT", Some(dv.to_string()));
    }
    if num(&g("dividir_minimo")).is_some_and(|n| n > 0) {
        put(&mut a, "LARP_THIN_SPLIT_MIN", s(&g("dividir_minimo")));
    }
    if num(&g("rastrear_envio")).is_some_and(|n| n > 0) {
        put(&mut a, "LARP_THIN_TRACE_MS", s(&g("rastrear_envio")));
    }
    // Chaves do próprio VODKA.
    match g("juntar_copias").as_str() {
        "perto" => put(&mut a, "LARP_HEAP_GAP", s("4096")),
        "longe" => put(&mut a, "LARP_HEAP_GAP", s("8192")),
        _ => {}
    }
    if sim("rt_rapido") {
        put(&mut a, "LARP_RT_FAST_TRACE", s("all"));
    }
    put(&mut a, "LARP_LOD_HOLD", s(if sim("segurar_lod") { "1" } else { "0" }));
    if sim("instrucoes_amd") {
        for k in ["LARP_SSE4A_PATCH", "LARP_MWAITX_PATCH", "LARP_CLZERO_PATCH", "LARP_CLZERO_PTR_LOOP"] {
            put(&mut a, k, s("1"));
        }
    }
    if sim("nucleos_hibridos") {
        put(&mut a, "LARP_OPT_HYBRID", s("1"));
    }
    if sim("prioridade_quadro") {
        put(&mut a, "LARP_OPT_FRAME_PRIO", s("1"));
    }
    if nao("nomes_pipelines") {
        put(&mut a, "LARP_OPT_PIPELINE_NAMES", s("0"));
    }
    if num(&g("envio_peso")).is_some_and(|n| n > 0) {
        put(&mut a, "LARP_SEND_AS_PREPARED_MIN_WEIGHT", s(&g("envio_peso")));
    }
    if matches!(g("envio_partes").as_str(), "2" | "3") {
        put(&mut a, "LARP_SEND_AS_PREPARED_PARTS", s(&g("envio_partes")));
    }
    if sim("heap_scatter") {
        put(&mut a, "LARP_HEAP_SCATTER", s("1"));
    }
    if g("cache_driver") == "manter" {
        put(&mut a, "LARP_DRIVER_CACHE_TRIM", s("0"));
    }
    if sim("prioridade_envio") {
        put(&mut a, "LARP_THIN_EARLY_PRIORITY", s("1"));
    }
    if sim("maiores_primeiro") {
        put(&mut a, "LARP_THIN_LARGEST_FIRST", s("1"));
    }
    if num(&g("workers_pipelines")).is_some_and(|n| (1..=99).contains(&n)) {
        put(&mut a, "LARP_IN_WORLD_PIPELINE_WORKERS", s(&g("workers_pipelines")));
    }
    // Perfil 0.7.0 (13/12): posicionamento, núcleo de envio e heap direto.
    if g("posicionamento_v070") != "nosso" {
        for k in ["LARP_CORES", "LARP_OPT_HYBRID", "LARP_OPT_FRAME_PRIO", "LARP_DSTORAGE_WORKERS", "LARP_IN_WORLD_PIPELINE_WORKERS"] {
            put(&mut a, k, None);
        }
    }
    if !nao("nucleo_envio") {
        put(&mut a, "LARP_DEFER_LISTS", s("1"));
        put(&mut a, "LARP_SUBMIT_AHEAD", s("1"));
        put(&mut a, "LARP_SUBMIT_AHEAD_THIN", s(if sim("nucleo_traducao") { "1" } else { "0" }));
    }
    if !nao("heap_direto") {
        put(&mut a, "LARP_HEAP_DIRECT", s("1"));
    }
    if sim("objetos_diretos") {
        put(&mut a, "LARP_OBJECT_DIRECT", s("1"));
    }
    // 9.1.1: perfil de CPU.
    if g("perfil_cpu") != "normal" {
        put(&mut a, "LARP_CORES", s("fast"));
        let tc = g("tradutoras_console");
        put(&mut a, "LARP_THIN_THREADS", s(if num(&tc).is_some_and(|n| (1..=99).contains(&n)) { &tc } else { "6" }));
        let sp = g("giro_tradutoras_us");
        put(&mut a, "LARP_THIN_SPIN_US", s(if num(&sp).is_some_and(|n| n >= 0) { &sp } else { "50" }));
    } else {
        put(&mut a, "LARP_THIN_SPIN_US", None);
    }
    // 9.1.2 / 9.2 / 10.1.2.
    if g("otimizacao_fundo_driver") == "ligada" {
        put(&mut a, "LARP_DRIVER_BACKGROUND", s("1"));
    }
    if nao("driver_nos_nucleos_e") {
        put(&mut a, "LARP_DRIVER_ON_E", s("0"));
    }
    if nao("texturas_sem_zerar") {
        put(&mut a, "LARP_TEXTURE_NOT_ZEROED", s("0"));
    }
    if g("modo_memoria") == "ram" {
        put(&mut a, "LARP_MEM_MODE", s("ram"));
    }
    a
}

/// `prioridade` as a Windows priority class creation flag.
pub fn classe_prioridade(o: &Valores) -> u32 {
    match o.get("prioridade").map(String::as_str) {
        Some("normal") => 0x0000_0020,
        Some("acima") => 0x0000_8000,
        _ => 0x0000_0080,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for o in OPCOES {
            assert!(seen.insert(o.chave), "{}", o.chave);
            assert!(valido(o, o.padrao), "{} = {}", o.chave, o.padrao);
            assert!(GRUPOS.iter().any(|g| g.0 == o.grupo), "{}", o.chave);
        }
    }

    #[test]
    fn reference_profile_matches_the_measured_script() {
        let a = ambiente(&padroes());
        let v = |k: &str| a.get(k).cloned().flatten();
        assert_eq!(v("LARP_CORES").as_deref(), Some("fast"));
        assert_eq!(v("LARP_THIN_THREADS").as_deref(), Some("6"));
        assert_eq!(v("LARP_THIN_SPIN_US").as_deref(), Some("50"));
        assert_eq!(v("LARP_SUBMIT_AHEAD").as_deref(), Some("1"));
        assert_eq!(v("LARP_SUBMIT_AHEAD_THIN").as_deref(), Some("1"));
        assert_eq!(v("LARP_CLOSE_POOL").as_deref(), Some("4"));
        assert_eq!(v("LARP_TABLE_SETTLE").as_deref(), Some("quadro"));
        assert_eq!(v("LARP_RESERVE_MEMORY_GB").as_deref(), Some("8"));
        assert_eq!(v("LARP_STEADY_PACE").as_deref(), Some("auto"));
        assert_eq!(v("LARP_HEAP_GAP").as_deref(), Some("4096"));
        assert_eq!(v("LARP_SUBRENDER_WORKERS").as_deref(), Some("8"));
        assert_eq!(v("LARP_MEM_MODE"), None);
        assert_eq!(v("LARP_DRIVER_BACKGROUND"), None);
    }

    #[test]
    fn saving_keeps_comments_and_unknown_keys() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("opcoes.ini");
        fs::write(&file, "; meu comentario\nperfil_cpu = normal\nchave_antiga = 1\n").unwrap();
        let mut v = ler(&file);
        assert_eq!(v["perfil_cpu"], "normal");
        v.insert("giro_tradutoras_us".into(), "20".into());
        v.insert("tradutoras_console".into(), "999".into());
        salvar(&file, &v).unwrap();
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.contains("; meu comentario"));
        assert!(text.contains("chave_antiga = 1"));
        assert!(text.contains("giro_tradutoras_us = 20"));
        assert!(text.contains("tradutoras_console = 6"));
        assert_eq!(ler(&file)["giro_tradutoras_us"], "20");
    }
}
