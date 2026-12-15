//! The hardware profile: from what the PC is ([`super::hw`]) to the
//! `opcoes.ini` values that fit it, each with the reason.
//!
//! Every rule starts from the reference PC, where each value was measured
//! (i5-13400F, 6 P-cores with Hyper-Threading + 4 E-cores, 20 MB L3, RTX 3060
//! 12 GB, 24 GB DDR4, Resizable BAR; see docs/BENCHMARKS.md), and carries the
//! same reasoning to other processors: the game and its translators belong on
//! the fastest cores sharing one last-level cache, one translator per such
//! core, and spare logical processors (SMT siblings, E-cores) for the driver,
//! pipeline compiles and streaming. Values for other PCs are derived, not yet
//! measured; the page says so.

use serde::Serialize;

use super::hw::Pc;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recomendacao {
    pub chave: &'static str,
    pub valor: String,
    pub motivo: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Perfil {
    /// Short ASCII name for the in-game HUD, e.g. `intel-hib-6p4e`.
    pub id: String,
    /// The processor class, e.g. "Intel híbrido (núcleos P + E)".
    pub classe_cpu: String,
    pub classe_gpu: String,
    pub resumo: String,
    /// True for the class the values were measured on.
    pub medido: bool,
    pub console_sugerido: &'static str,
    pub upscaler_sugerido: &'static str,
    pub recomendacoes: Vec<Recomendacao>,
    pub avisos: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClasseCpu {
    IntelHibrido,
    Intel,
    AmdX3d,
    AmdDoisCcd,
    Amd,
    Outra,
}

fn classe(pc: &Pc) -> ClasseCpu {
    let c = &pc.cpu;
    let intel = c.fabricante.contains("Intel");
    let amd = c.fabricante.contains("AMD");
    let l3_diferentes = c.l3_kb.len() > 1 && c.l3_kb.iter().max() != c.l3_kb.iter().min();
    if intel && c.nucleos_eficientes > 0 {
        ClasseCpu::IntelHibrido
    } else if intel {
        ClasseCpu::Intel
    } else if amd && (c.sufixo.contains("X3D") || l3_diferentes) {
        ClasseCpu::AmdX3d
    } else if amd && c.l3_kb.len() > 1 {
        ClasseCpu::AmdDoisCcd
    } else if amd {
        ClasseCpu::Amd
    } else {
        ClasseCpu::Outra
    }
}

/// Fast physical cores under one last-level cache: where the game and its
/// translators run (the core's placement binds them there).
fn nucleos_do_jogo(pc: &Pc, cl: ClasseCpu) -> usize {
    let c = &pc.cpu;
    let fast = c.nucleos_rapidos.max(1);
    match cl {
        // Each CCD has its own L3: the placement keeps the game on one CCD.
        ClasseCpu::AmdX3d | ClasseCpu::AmdDoisCcd => (fast / c.l3_kb.len().max(1)).max(1),
        _ => fast,
    }
}

pub fn calcular(pc: &Pc) -> Perfil {
    let c = &pc.cpu;
    let g = &pc.gpu;
    let cl = classe(pc);
    let mut r: Vec<Recomendacao> = Vec::new();
    let mut avisos: Vec<String> = Vec::new();
    let mut rec = |chave: &'static str, valor: String, motivo: String| r.push(Recomendacao { chave, valor, motivo });
    let threads = c.threads.max(1);
    let jogo = nucleos_do_jogo(pc, cl);
    let sobra = threads.saturating_sub(jogo);
    let ram_gb = (pc.ram_mb + 512) / 1024;
    let vram_gb = (g.vram_mb + 512) / 1024;

    let classe_cpu = match cl {
        ClasseCpu::IntelHibrido => format!("Intel híbrido: {} núcleos P + {} núcleos E, {} threads", c.nucleos_rapidos, c.nucleos_eficientes, threads),
        ClasseCpu::Intel => format!("Intel: {} núcleos{}, {} threads", c.nucleos, if c.smt { " com Hyper-Threading" } else { " sem Hyper-Threading" }, threads),
        ClasseCpu::AmdX3d => format!("AMD Ryzen X3D: {} núcleos, {} CCD(s), 3D V-Cache", c.nucleos, c.l3_kb.len().max(1)),
        ClasseCpu::AmdDoisCcd => format!("AMD Ryzen com {} CCDs: {} núcleos, {} threads", c.l3_kb.len(), c.nucleos, threads),
        ClasseCpu::Amd => format!("AMD Ryzen: {} núcleos, {} threads", c.nucleos, threads),
        ClasseCpu::Outra => format!("{}: {} núcleos, {} threads", if c.fabricante.is_empty() { "Processador" } else { &c.fabricante }, c.nucleos, threads),
    };

    // ---------------------------------------------------------------- CPU
    if jogo >= 4 {
        rec("perfil_cpu", "console".into(), format!(
            "{jogo} núcleos rápidos sob o mesmo cache: o jogo e as tradutoras ficam neles, como os 7 núcleos iguais do Xbox."));
    } else {
        rec("perfil_cpu", "normal".into(), "Menos de 4 núcleos rápidos: prender o jogo neles faltaria CPU para as tradutoras; o Windows e o VODKA distribuem.".into());
    }
    let tradutoras = if c.smt || sobra >= 4 { jogo.clamp(3, 8) } else { jogo.saturating_sub(2).clamp(3, 6) };
    rec("tradutoras_console", tradutoras.to_string(), if c.smt || sobra >= 4 {
        format!("Uma tradutora por núcleo rápido ({jogo}), limitada a 8. No PC de referência, 6 tradutoras em 6 núcleos P mediram melhor que 8 nas cenas pesadas.")
    } else {
        format!("Sem SMT e sem núcleos sobrando, as tradutoras dividem os {jogo} núcleos com as threads do jogo: duas a menos.")
    });
    let giro = if c.notebook { 20 } else if threads <= 8 { 0 } else if sobra >= 6 { 50 } else { 20 };
    rec("giro_tradutoras_us", giro.to_string(), match giro {
        50 => format!("{sobra} processadores lógicos sobram além dos núcleos do jogo: girar 50 µs antes de dormir pega a próxima lista sem a demora de acordar (medido no PC de referência)."),
        20 => if c.notebook { "Notebook: giro curto para não gastar a margem térmica e de energia que mantém o turbo.".into() } else { "Poucos processadores sobrando: giro curto.".into() },
        _ => "8 threads ou menos: girar tiraria CPU do próprio jogo.".into(),
    });
    let gravacao = if threads >= 12 { 8 } else if threads >= 8 { 6 } else { 5 };
    rec("threads_gravacao", gravacao.to_string(), format!("{threads} threads no PC: {gravacao} threads do jogo gravando draws (8 mediu melhor em 16 threads; menos em CPUs menores para não disputar com as tradutoras)."));
    if c.nucleos_eficientes > 0 {
        let e = c.nucleos_eficientes.clamp(2, 8);
        rec("workers_pipelines", e.to_string(), format!("Um compilador de pipeline por núcleo E ({}): compilam sem tirar os núcleos P do jogo.", c.nucleos_eficientes));
        rec("nucleos_hibridos", "sim".into(), "CPU híbrida: tradutoras nos núcleos P, compilação e leitura do disco nos núcleos E.".into());
        rec("driver_nos_nucleos_e", if c.nucleos_eficientes >= 4 { "sim" } else { "nao" }.into(), if c.nucleos_eficientes >= 4 {
            "As threads de fundo do driver vão para os núcleos E e deixam os P para o jogo.".into()
        } else {
            "Poucos núcleos E: o driver fica onde o Windows quiser.".into()
        });
    } else {
        rec("workers_pipelines", "auto".into(), "Sem núcleos E: o VODKA escolhe quantos compiladores rodam com o jogo.".into());
        rec("nucleos_hibridos", "nao".into(), "Todos os núcleos são do mesmo tipo: a divisão P/E não se aplica.".into());
        rec("driver_nos_nucleos_e", "nao".into(), "Sem núcleos E.".into());
    }
    rec("prioridade_quadro", "sim".into(), "A thread que envia o quadro em prioridade máxima: vale para qualquer CPU.".into());
    if c.fabricante.contains("AMD") {
        rec("instrucoes_amd", "nao".into(), "Ryzen já executa as instruções Zen 2 do Xbox (SSE4a, clzero, mwaitx): nada a reescrever.".into());
    } else {
        rec("instrucoes_amd", "sim".into(), "Intel não tem as instruções AMD do Xbox (SSE4a extrq/insertq, mwaitx, clzero): reescritas uma vez em vez de uma exceção a cada execução.".into());
    }
    let fechar = if threads >= 12 { "sim" } else if threads >= 8 { "2" } else { "nao" };
    rec("fechar_em_paralelo", fechar.into(), match fechar {
        "sim" => "4 threads fecham as listas traduzidas (15-25 ms por quadro fora da thread de envio).".into(),
        "2" => "2 threads de fechamento: CPU de 8 threads.".into(),
        _ => "CPU pequena: fechar na thread de envio evita threads disputando os mesmos núcleos.".into(),
    });
    rec("threads_textura", if threads >= 12 { "4" } else { "2" }.into(), "Threads que preparam a rajada de texturas ao mirar, proporcional à CPU.".into());
    rec("ajudantes_textura", if threads >= 16 { "6" } else if threads >= 12 { "4" } else { "2" }.into(), "Ajudantes do dreno de texturas, proporcional à CPU.".into());
    rec("energia", if c.notebook { "windows" } else { "maxima" }.into(), if c.notebook {
        "Notebook: o plano de energia fica como está (na tomada pode usar máxima).".into()
    } else {
        "Desktop: núcleos sem estacionar e turbo agressivo durante o jogo; volta ao normal ao fechar.".into()
    });

    // ------------------------------------------------------------ MEMÓRIA
    let reserva = match ram_gb {
        0..=13 => 0,
        14..=19 => 4,
        20..=27 => 8,
        28..=40 => 10,
        _ => 12,
    };
    rec("memoria_reservada_gb", reserva.to_string(), if reserva == 0 {
        format!("{ram_gb} GB de RAM: reservar memória para o jogo apertaria o Windows.")
    } else {
        format!("{ram_gb} GB de RAM: {reserva} GB que o Windows não tira do jogo (8 GB em 24 GB no PC de referência).")
    });
    rec("cache_driver", if ram_gb >= 16 { "manter" } else { "vodka" }.into(), if ram_gb >= 16 {
        "RAM de sobra: o cache de shaders do driver fica na memória (medido +3,7%).".into()
    } else {
        "Pouca RAM: o motor tira o cache do driver da memória, como no VODKA.".into()
    });
    rec("vistas_guardadas", if vram_gb > 0 && vram_gb < 7 { "20" } else { "30" }.into(), if vram_gb > 0 && vram_gb < 7 {
        format!("{vram_gb} GB de vídeo: vistas guardadas por menos tempo para caber na memória da placa.")
    } else {
        "30 quadros levou o fps ao máximo de uma vez no PC de referência.".into()
    });

    // ---------------------------------------------------------------- GPU
    let fam = g.familia.as_str();
    let rebar_comum = matches!(fam, "rtx30" | "rtx40" | "rtx50" | "rx6000" | "rx7000" | "rx9000" | "arc");
    rec("heap_direto", "sim".into(), if rebar_comum {
        "Placa com Resizable BAR: descritores escritos direto na memória de vídeo.".into()
    } else {
        "Ligado: sem Resizable BAR o motor volta sozinho para a fila de cópia.".into()
    });
    rec("objetos_diretos", "sim".into(), "Buffers que mudam a cada quadro direto na memória de vídeo (com Resizable BAR).".into());

    let classe_gpu = match fam {
        "rtx50" | "rtx40" | "rtx30" | "rtx20" | "rtx" | "rtx-pro" => format!("NVIDIA RTX ({fam}), {vram_gb} GB"),
        "gtx16" | "gtx10" | "nvidia" => format!("NVIDIA GTX, {vram_gb} GB"),
        "rx9000" | "rx7000" | "rx6000" => format!("AMD Radeon RDNA ({fam}), {vram_gb} GB"),
        "rx5000" | "radeon" => format!("AMD Radeon, {vram_gb} GB"),
        "arc" => format!("Intel Arc, {vram_gb} GB"),
        "amd-apu" | "intel-igpu" => "Vídeo integrado".into(),
        _ => format!("{} {}", g.fabricante, g.nome),
    };
    let upscaler = if fam.starts_with("rtx") { "dlss" } else { "fsr" };
    let alto = vram_gb >= 16 && matches!(fam, "rtx40" | "rtx50" | "rx7000" | "rx9000") && jogo >= 8;
    let console = if alto { "series-x" } else { "series-s" };

    // -------------------------------------------------------------- AVISOS
    if !c.avx2 && !c.nome.is_empty() {
        avisos.push("O processador não tem AVX2 (x86-64-v3): o núcleo do RyujinXVI não roda nele.".into());
    }
    match fam {
        "gtx10" => avisos.push("GTX 10 (Pascal) não tem mesh shaders: objetos podem faltar. DLSS não existe nela; use FSR.".into()),
        "gtx16" => avisos.push("GTX 16 não tem DLSS nem ray tracing por hardware: use FSR e deixe o ray tracing desligado.".into()),
        "rtx20" => avisos.push("RTX 20 não tem Resizable BAR oficial: o heap direto volta para a fila de cópia sozinho.".into()),
        "rx9000" | "rx7000" | "rx6000" | "rx5000" | "radeon" => avisos.push("AMD Radeon é experimental no motor VODKA: comece com FSR e deixe os recursos NVIDIA desligados.".into()),
        "arc" => avisos.push("Intel Arc ainda não foi verificada no motor; Resizable BAR é obrigatório.".into()),
        "amd-apu" | "intel-igpu" => avisos.push("Vídeo integrado não tem o que o jogo exige: use uma placa dedicada.".into()),
        _ => {}
    }
    if vram_gb > 0 && vram_gb < 6 {
        avisos.push(format!("{vram_gb} GB de vídeo é pouco para o jogo: use o perfil Series S e texturas baixas."));
    }
    if ram_gb > 0 && ram_gb < 16 {
        avisos.push(format!("{ram_gb} GB de RAM: feche o navegador e outros programas antes de jogar."));
    }
    if pc.windows.modo_desenvolvedor == Some(false) {
        avisos.push("Modo de Desenvolvedor do Windows desligado: o driver não deixa desligar a recompilação de shaders em segundo plano. Ligue em Configurações > Sistema > Para desenvolvedores.".into());
    }
    if g.vendor_id == 0x10de && pc.windows.hags == Some(false) {
        avisos.push("Agendamento de GPU acelerado por hardware (HAGS) desligado: ligue em Configurações > Sistema > Tela > Gráficos.".into());
    }
    if c.notebook {
        avisos.push("Notebook: jogue na tomada e com o modo de desempenho do fabricante.".into());
    }
    if cl == ClasseCpu::AmdDoisCcd {
        avisos.push("Ryzen de dois CCDs: o posicionamento do motor mantém o jogo num CCD só (o cache L3 não é dividido entre eles).".into());
    }

    let medido = cl == ClasseCpu::IntelHibrido && c.nucleos_rapidos == 6 && c.nucleos_eficientes == 4 && fam == "rtx30";
    let id = match cl {
        ClasseCpu::IntelHibrido => format!("intel-{}p{}e", c.nucleos_rapidos, c.nucleos_eficientes),
        ClasseCpu::Intel => format!("intel-{}c", c.nucleos),
        ClasseCpu::AmdX3d => format!("amd-x3d-{}c", c.nucleos),
        ClasseCpu::AmdDoisCcd => format!("amd-2ccd-{}c", c.nucleos),
        ClasseCpu::Amd => format!("amd-{}c", c.nucleos),
        ClasseCpu::Outra => format!("cpu-{}t", threads),
    };
    let resumo = if medido {
        "Mesma classe do PC de referência: os valores foram medidos nesta combinação (Intel 6P+4E com RTX 30).".into()
    } else {
        "Valores derivados das medições do PC de referência para este tipo de processador e placa. Ainda sem benchmark nesta combinação: mande o seu log no Discord para entrar na tabela.".into()
    };
    Perfil {
        id,
        classe_cpu,
        classe_gpu,
        resumo,
        medido,
        console_sugerido: console,
        upscaler_sugerido: upscaler,
        recomendacoes: r,
        avisos,
    }
}

#[cfg(test)]
mod tests {
    use super::super::hw::{Cpu, Gpu, Pc};
    use super::*;

    fn pc(cpu: Cpu, gpu: Gpu, ram_gb: u64) -> Pc {
        Pc { cpu, gpu, ram_mb: ram_gb * 1024, ..Pc::default() }
    }

    fn v<'a>(p: &'a Perfil, k: &str) -> &'a str {
        &p.recomendacoes.iter().find(|r| r.chave == k).unwrap().valor
    }

    #[test]
    fn reference_pc_gets_the_measured_values() {
        let p = calcular(&pc(
            Cpu { fabricante: "GenuineIntel".into(), nome: "13th Gen Intel(R) Core(TM) i5-13400F".into(), nucleos: 10, threads: 16, nucleos_rapidos: 6, nucleos_eficientes: 4, smt: true, l3_kb: vec![20480], avx2: true, sufixo: "F".into(), geracao: 13, ..Cpu::default() },
            Gpu { nome: "NVIDIA GeForce RTX 3060".into(), vendor_id: 0x10de, vram_mb: 12288, familia: "rtx30".into(), ..Gpu::default() },
            24,
        ));
        assert!(p.medido);
        assert_eq!(p.id, "intel-6p4e");
        for (k, val) in [("perfil_cpu", "console"), ("tradutoras_console", "6"), ("giro_tradutoras_us", "50"), ("threads_gravacao", "8"), ("workers_pipelines", "4"), ("memoria_reservada_gb", "8"), ("instrucoes_amd", "sim"), ("fechar_em_paralelo", "sim"), ("vistas_guardadas", "30"), ("driver_nos_nucleos_e", "sim")] {
            assert_eq!(v(&p, k), val, "{k}");
        }
        for r in &p.recomendacoes {
            let o = super::super::opcoes::opcao(r.chave).unwrap();
            assert!(super::super::opcoes::valido(o, &r.valor), "{} = {}", r.chave, r.valor);
        }
    }

    #[test]
    fn ryzen_x3d_uses_one_ccd_and_runs_amd_instructions_natively() {
        let p = calcular(&pc(
            Cpu { fabricante: "AuthenticAMD".into(), nome: "AMD Ryzen 9 7950X3D 16-Core Processor".into(), nucleos: 16, threads: 32, nucleos_rapidos: 16, smt: true, l3_kb: vec![98304, 32768], avx2: true, sufixo: "X3D".into(), ..Cpu::default() },
            Gpu { vendor_id: 0x10de, vram_mb: 16384, familia: "rtx40".into(), ..Gpu::default() },
            32,
        ));
        assert_eq!(v(&p, "tradutoras_console"), "8");
        assert_eq!(v(&p, "instrucoes_amd"), "nao");
        assert_eq!(v(&p, "nucleos_hibridos"), "nao");
        assert_eq!(v(&p, "memoria_reservada_gb"), "10");
        assert!(p.id.starts_with("amd-x3d"));
    }

    #[test]
    fn small_cpu_turns_spinning_and_console_binding_off() {
        let p = calcular(&pc(
            Cpu { fabricante: "GenuineIntel".into(), nucleos: 4, threads: 4, nucleos_rapidos: 4, avx2: true, ..Cpu::default() },
            Gpu { vendor_id: 0x1002, vram_mb: 8192, familia: "rx6000".into(), ..Gpu::default() },
            16,
        ));
        assert_eq!(v(&p, "giro_tradutoras_us"), "0");
        assert_eq!(v(&p, "fechar_em_paralelo"), "nao");
        assert_eq!(v(&p, "threads_gravacao"), "5");
        assert_eq!(p.upscaler_sugerido, "fsr");
        for r in &p.recomendacoes {
            let o = super::super::opcoes::opcao(r.chave).unwrap();
            assert!(super::super::opcoes::valido(o, &r.valor), "{} = {}", r.chave, r.valor);
        }
    }
}
