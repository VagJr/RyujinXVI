//! What the PC is: the processor (maker, model, the letters after the model
//! number, its kinds of cores, threads and caches), the video card, the
//! memory and the Windows settings the port depends on. Read once per
//! request; nothing here changes the PC.

use serde::Serialize;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cpu {
    /// "GenuineIntel", "AuthenticAMD" or what CPUID says.
    pub fabricante: String,
    /// The brand string, e.g. "13th Gen Intel(R) Core(TM) i5-13400F".
    pub nome: String,
    pub familia: u32,
    pub modelo: u32,
    pub nucleos: usize,
    pub threads: usize,
    /// Cores of the fastest efficiency class (all of them on a uniform CPU).
    pub nucleos_rapidos: usize,
    /// Cores of slower classes (Intel E-cores).
    pub nucleos_eficientes: usize,
    /// Fast cores with two hardware threads.
    pub smt: bool,
    pub l2_kb_por_nucleo_rapido: u64,
    /// Each third-level cache's size in KB (one per CCD on Ryzen).
    pub l3_kb: Vec<u64>,
    pub avx2: bool,
    pub avx512: bool,
    /// The model's suffix letters, upper case ("F", "KF", "X3D", "H", "U"...).
    pub sufixo: String,
    /// Intel generation (12, 13, 14) or Ryzen series (5000, 7000, 9000); 0 unknown.
    pub geracao: u32,
    /// Core Ultra (Meteor Lake, Lunar Lake, Arrow Lake).
    pub core_ultra: bool,
    pub notebook: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub nome: String,
    pub fabricante: String,
    pub vendor_id: u32,
    pub vram_mb: u64,
    pub driver: Option<String>,
    /// RTX/RX/Arc family as the profile rules read it.
    pub familia: String,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Windows {
    pub versao: String,
    pub modo_desenvolvedor: Option<bool>,
    /// Hardware-accelerated GPU scheduling.
    pub hags: Option<bool>,
    pub modo_jogo: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pc {
    pub cpu: Cpu,
    pub gpu: Gpu,
    pub ram_mb: u64,
    pub ram_livre_mb: u64,
    pub windows: Windows,
}

pub fn detectar() -> Pc {
    let hardware = crate::hardware::detect();
    let gpu = gpu_de(&hardware);
    let mut cpu = cpu();
    if cpu.threads == 0 {
        cpu.threads = hardware.logical_cores;
        cpu.nucleos = cpu.nucleos.max(hardware.logical_cores / 2).max(1);
        cpu.nucleos_rapidos = cpu.nucleos_rapidos.max(cpu.nucleos);
    }
    let (ram_mb, ram_livre_mb) = memoria();
    Pc { cpu, gpu, ram_mb, ram_livre_mb, windows: windows(hardware.os.clone()) }
}

fn gpu_de(h: &crate::hardware::Hardware) -> Gpu {
    let nome = h.gpu.clone().unwrap_or_default();
    let vendor_id = h.vendor_id.unwrap_or(0);
    let fabricante = match vendor_id {
        0x10de => "NVIDIA",
        0x1002 | 0x1022 => "AMD",
        0x8086 => "Intel",
        _ => "desconhecido",
    }
    .to_owned();
    Gpu {
        familia: familia_gpu(vendor_id, &nome),
        nome,
        fabricante,
        vendor_id,
        vram_mb: h.vram_bytes.map(|b| b as u64 >> 20).unwrap_or(0),
        driver: h.driver.clone(),
    }
}

/// "rtx50", "rtx40", "rtx30", "rtx20", "gtx16", "gtx10", "rx9000", "rx7000",
/// "rx6000", "rx5000", "arc", "intel-igpu", "amd-apu" or "outra".
pub fn familia_gpu(vendor: u32, nome: &str) -> String {
    let n = nome.to_ascii_uppercase();
    let num_depois = |marca: &str| -> Option<u32> {
        let i = n.find(marca)? + marca.len();
        let digits: String = n[i..].trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
        digits.parse().ok()
    };
    match vendor {
        0x10de => {
            if let Some(m) = num_depois("RTX") {
                match m {
                    5000..=5999 => "rtx50",
                    4000..=4999 => "rtx40",
                    3000..=3999 => "rtx30",
                    2000..=2999 => "rtx20",
                    _ if n.contains("RTX A") || n.contains("RTX PRO") => "rtx-pro",
                    _ => "rtx",
                }
                .into()
            } else if let Some(m) = num_depois("GTX") {
                if (1600..1700).contains(&m) { "gtx16".into() } else { "gtx10".into() }
            } else {
                "nvidia".into()
            }
        }
        0x1002 => {
            if let Some(m) = num_depois("RX") {
                match m {
                    9000..=9999 => "rx9000",
                    7000..=7999 => "rx7000",
                    6000..=6999 => "rx6000",
                    5000..=5999 => "rx5000",
                    _ => "radeon",
                }
                .into()
            } else if n.contains("RADEON") && (n.contains("GRAPHICS") || n.contains("VEGA")) {
                "amd-apu".into()
            } else {
                "radeon".into()
            }
        }
        0x8086 => if n.contains("ARC") { "arc".into() } else { "intel-igpu".into() },
        _ => "outra".into(),
    }
}

/// The letters after the model number and the generation, from the brand string.
pub fn modelo_de(nome: &str) -> (String, u32, bool, bool) {
    let n = nome.replace("(R)", "").replace("(TM)", "");
    let up = n.to_ascii_uppercase();
    let ultra = up.contains("CORE ULTRA") || up.contains("CORE(TM) ULTRA");
    // The token with the model number: "i5-13400F", "7800X3D", "Ultra 7 265K", "5600G".
    let tokens: Vec<&str> = up.split([' ', '-']).filter(|t| !t.is_empty()).collect();
    let mut sufixo = String::new();
    let mut geracao = 0;
    for t in &tokens {
        let digits: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.len() >= 3 {
            let rest: String = t[digits.len()..].chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            let value: u32 = digits.parse().unwrap_or(0);
            if up.contains("INTEL") && !ultra && digits.len() >= 4 {
                // i5-13400 → 13, i7-9700 → 9, i5-12400 → 12.
                geracao = value / 1000;
            } else if up.contains("RYZEN") {
                geracao = value / 1000 * 1000;
            } else if ultra {
                geracao = value / 100;
            }
            sufixo = rest;
            // The model is the first such token ("7840HS w/ Radeon 780M": not the GPU's).
            break;
        }
    }
    let notebook = matches!(sufixo.as_str(), "H" | "HX" | "HS" | "U" | "P" | "V" | "HK" | "HQ" | "G7" | "G4" | "G1")
        || sufixo.ends_with('U')
        || (ultra && (sufixo.ends_with('H') || sufixo.ends_with('U') || sufixo.ends_with('V')));
    (sufixo, geracao, ultra, notebook)
}

#[cfg(target_arch = "x86_64")]
#[allow(unused_unsafe)]
fn cpuid(leaf: u32, sub: u32) -> [u32; 4] {
    // SAFETY: CPUID is available on every x86-64 processor (a safe function in newer Rust).
    let r = unsafe { std::arch::x86_64::__cpuid_count(leaf, sub) };
    [r.eax, r.ebx, r.ecx, r.edx]
}

#[cfg(target_arch = "x86_64")]
fn identidade() -> (String, String, u32, u32, bool, bool) {
    let r0 = cpuid(0, 0);
    let fabricante: String = [r0[1], r0[3], r0[2]]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .map(char::from)
        .collect();
    let mut nome = String::new();
    if cpuid(0x8000_0000, 0)[0] >= 0x8000_0004 {
        let bytes: Vec<u8> = (0x8000_0002u32..=0x8000_0004)
            .flat_map(|l| cpuid(l, 0))
            .flat_map(|w| w.to_le_bytes())
            .collect();
        nome = String::from_utf8_lossy(&bytes).trim_matches(char::from(0)).trim().to_owned();
    }
    let r1 = cpuid(1, 0);
    let base_family = (r1[0] >> 8) & 0xf;
    let familia = if base_family == 0xf { base_family + ((r1[0] >> 20) & 0xff) } else { base_family };
    let modelo = ((r1[0] >> 4) & 0xf) | (((r1[0] >> 16) & 0xf) << 4);
    let r7 = if r0[0] >= 7 { cpuid(7, 0) } else { [0; 4] };
    let avx2 = r7[1] & (1 << 5) != 0;
    let avx512 = r7[1] & (1 << 16) != 0;
    (fabricante, nome, familia, modelo, avx2, avx512)
}

#[cfg(not(target_arch = "x86_64"))]
fn identidade() -> (String, String, u32, u32, bool, bool) {
    (String::new(), String::new(), 0, 0, false, false)
}

fn cpu() -> Cpu {
    let (fabricante, nome, familia, modelo, avx2, avx512) = identidade();
    let (sufixo, geracao, core_ultra, notebook) = modelo_de(&nome);
    let mut cpu = Cpu { fabricante, nome, familia, modelo, avx2, avx512, sufixo, geracao, core_ultra, notebook, ..Cpu::default() };
    topologia(&mut cpu);
    cpu
}

/// Cores, their efficiency classes, SMT and caches from
/// `GetLogicalProcessorInformationEx` (the same record the core's thread
/// placement reads: a core's flags at 8, class at 9, mask at 32; a cache's
/// level at 8, size at 12, mask at 40).
#[cfg(windows)]
fn topologia(cpu: &mut Cpu) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLogicalProcessorInformationEx(relation: i32, buffer: *mut u8, length: *mut u32) -> i32;
    }
    const ALL: i32 = 0xffff;
    let mut len = 0u32;
    // SAFETY: a null buffer asks for the length.
    unsafe { GetLogicalProcessorInformationEx(ALL, std::ptr::null_mut(), &mut len) };
    if len == 0 {
        return;
    }
    let mut buf = vec![0u8; len as usize];
    // SAFETY: `buf` holds `len` bytes.
    if unsafe { GetLogicalProcessorInformationEx(ALL, buf.as_mut_ptr(), &mut len) } == 0 {
        return;
    }
    let u32_at = |b: &[u8], o: usize| b.get(o..o + 4).map(|s| u32::from_le_bytes(s.try_into().unwrap())).unwrap_or(0);
    let u64_at = |b: &[u8], o: usize| b.get(o..o + 8).map(|s| u64::from_le_bytes(s.try_into().unwrap())).unwrap_or(0);
    // (class, smt, mask) per core; (level, size, mask) per cache.
    let mut cores: Vec<(u8, bool, u64)> = Vec::new();
    let mut caches: Vec<(u8, u64, u64)> = Vec::new();
    let mut at = 0usize;
    while at + 8 <= buf.len() {
        let rel = u32_at(&buf, at);
        let size = u32_at(&buf, at + 4) as usize;
        if size == 0 || at + size > buf.len() {
            break;
        }
        let e = &buf[at..at + size];
        match rel {
            0 if e.len() >= 40 => cores.push((e[9], e[8] & 1 != 0, u64_at(e, 32))),
            2 if e.len() >= 48 => caches.push((e[8], u64::from(u32_at(e, 12)) / 1024, u64_at(e, 40))),
            _ => {}
        }
        at += size;
    }
    if cores.is_empty() {
        return;
    }
    let top = cores.iter().map(|c| c.0).max().unwrap_or(0);
    let fast: Vec<_> = cores.iter().filter(|c| c.0 == top).collect();
    cpu.nucleos = cores.len();
    cpu.threads = cores.iter().map(|c| c.2.count_ones() as usize).sum();
    cpu.nucleos_rapidos = fast.len();
    cpu.nucleos_eficientes = cores.len() - fast.len();
    cpu.smt = fast.iter().any(|c| c.1);
    let fast_mask = fast.iter().fold(0u64, |m, c| m | c.2);
    let mut l2: Vec<u64> = caches.iter().filter(|c| c.0 == 2 && c.2 & fast_mask != 0).map(|c| c.1).collect();
    l2.sort_unstable();
    cpu.l2_kb_por_nucleo_rapido = l2.last().copied().unwrap_or(0);
    let mut l3: Vec<(u64, u64)> = caches.iter().filter(|c| c.0 == 3).map(|c| (c.2, c.1)).collect();
    l3.sort_unstable();
    l3.dedup();
    cpu.l3_kb = l3.into_iter().map(|c| c.1).collect();
}

#[cfg(not(windows))]
fn topologia(cpu: &mut Cpu) {
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    cpu.threads = n;
    cpu.nucleos = n;
    cpu.nucleos_rapidos = n;
}

#[cfg(windows)]
fn memoria() -> (u64, u64) {
    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page: u64,
        avail_page: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended: u64,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    }
    let mut m = MemoryStatusEx { length: std::mem::size_of::<MemoryStatusEx>() as u32, load: 0, total_phys: 0, avail_phys: 0, total_page: 0, avail_page: 0, total_virtual: 0, avail_virtual: 0, avail_extended: 0 };
    // SAFETY: `m` is a sized MEMORYSTATUSEX.
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return (0, 0);
    }
    (m.total_phys >> 20, m.avail_phys >> 20)
}

#[cfg(not(windows))]
fn memoria() -> (u64, u64) {
    (0, 0)
}

#[cfg(windows)]
fn dword(maquina: bool, chave: &str, valor: &str) -> Option<u32> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::HSTRING;
    let mut data = 0u32;
    let mut size = 4u32;
    let (k, v) = (HSTRING::from(chave), HSTRING::from(valor));
    // SAFETY: one DWORD is asked for and one is supplied.
    let status = unsafe {
        RegGetValueW(
            if maquina { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER },
            &k,
            &v,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut data).cast()),
            Some(&mut size),
        )
    };
    (status.is_ok() && size == 4).then_some(data)
}

#[cfg(windows)]
fn windows(versao: String) -> Windows {
    Windows {
        versao,
        modo_desenvolvedor: Some(dword(true, r"SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock", "AllowDevelopmentWithoutDevLicense") == Some(1)),
        hags: dword(true, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode").map(|v| v == 2),
        modo_jogo: Some(dword(false, r"Software\Microsoft\GameBar", "AutoGameModeEnabled") != Some(0)),
    }
}

#[cfg(not(windows))]
fn windows(versao: String) -> Windows {
    Windows { versao, ..Windows::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_letters_and_generation() {
        let (s, g, u, nb) = modelo_de("13th Gen Intel(R) Core(TM) i5-13400F");
        assert_eq!((s.as_str(), g, u, nb), ("F", 13, false, false));
        let (s, g, _, nb) = modelo_de("12th Gen Intel(R) Core(TM) i7-12700H");
        assert_eq!((s.as_str(), g, nb), ("H", 12, true));
        let (s, g, _, _) = modelo_de("AMD Ryzen 7 7800X3D 8-Core Processor");
        assert_eq!((s.as_str(), g), ("X3D", 7000));
        let (s, g, _, _) = modelo_de("AMD Ryzen 5 5600G with Radeon Graphics");
        assert_eq!((s.as_str(), g), ("G", 5000));
        let (s, _, u, _) = modelo_de("Intel(R) Core(TM) Ultra 7 265K");
        assert_eq!((s.as_str(), u), ("K", true));
        let (s, g, _, nb) = modelo_de("Intel(R) Core(TM) i7-9700K CPU @ 3.60GHz");
        assert_eq!((s.as_str(), g, nb), ("K", 9, false));
        let (s, _, _, nb) = modelo_de("AMD Ryzen 7 7840HS w/ Radeon 780M Graphics");
        assert_eq!((s.as_str(), nb), ("HS", true));
    }

    #[test]
    fn gpu_families() {
        assert_eq!(familia_gpu(0x10de, "NVIDIA GeForce RTX 3060"), "rtx30");
        assert_eq!(familia_gpu(0x10de, "NVIDIA GeForce RTX 4070 Ti SUPER"), "rtx40");
        assert_eq!(familia_gpu(0x10de, "NVIDIA GeForce GTX 1660 SUPER"), "gtx16");
        assert_eq!(familia_gpu(0x1002, "AMD Radeon RX 7800 XT"), "rx7000");
        assert_eq!(familia_gpu(0x1002, "AMD Radeon(TM) Graphics"), "amd-apu");
        assert_eq!(familia_gpu(0x8086, "Intel(R) Arc(TM) B580 Graphics"), "arc");
    }
}
