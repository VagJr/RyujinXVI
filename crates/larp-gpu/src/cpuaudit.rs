//! 9.1.1: auditoria de CPU por thread.
//!
//! A cada ~10 s: quanto processador cada thread do processo usou (tempo de
//! usuario + kernel, `GetThreadTimes`), somado por classe (tradutoras, gravacao
//! do jogo, envio, threads do emulador, threads do jogo) e as mais ocupadas pelo
//! nome. 100% = um processador logico inteiro durante a janela. Responde de onde
//! vem o tempo de um quadro preso na CPU, que as linhas de espera nao explicam.
//! `LARP_CPU_AUDIT=0` desliga.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

/// O que uma thread faz, quando ela mesma disse ([`mark`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Class {
    /// `larp-list-*`: traduzem as listas.
    Translator,
    /// Thread do jogo que grava listas.
    Recorder,
    /// Thread do jogo que envia as listas.
    Submitter,
    /// Thread do emulador no caminho do quadro.
    Frame,
}

static MARKED: Mutex<Option<HashMap<u32, Class>>> = Mutex::new(None);

fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_CPU_AUDIT").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "nao")))
}

/// A thread que chama diz o que faz (a primeira classe dita fica, menos
/// gravacao, que vira envio se a mesma thread envia).
pub fn mark(class: Class) {
    if !on() {
        return;
    }
    #[cfg(windows)]
    {
        // SAFETY: no arguments.
        let tid = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
        let mut m = MARKED.lock().unwrap_or_else(|e| e.into_inner());
        let map = m.get_or_insert_with(HashMap::new);
        match map.get(&tid) {
            Some(Class::Recorder) if class == Class::Submitter => {
                map.insert(tid, class);
            }
            Some(_) => {}
            None => {
                map.insert(tid, class);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = class;
}

struct Window {
    at: Instant,
    /// Por thread: tempo de CPU (100 ns) na ultima leitura.
    cpu: HashMap<u32, u64>,
}

static LAST: Mutex<Option<Window>> = Mutex::new(None);

/// A linha da auditoria, se ja passaram ~10 s desde a ultima.
pub(crate) fn report() -> Option<String> {
    if !on() {
        return None;
    }
    #[cfg(windows)]
    {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if last.as_ref().is_some_and(|w| w.at.elapsed().as_secs_f64() < 9.5) {
            return None;
        }
        let now = Instant::now();
        let threads = read_threads();
        let line = last.as_ref().map(|w| line(w, &threads, now.duration_since(w.at).as_secs_f64()));
        *last = Some(Window { at: now, cpu: threads.iter().map(|t| (t.tid, t.cpu)).collect() });
        line
    }
    #[cfg(not(windows))]
    None
}

struct Thread {
    tid: u32,
    cpu: u64,
    name: String,
}

#[cfg(windows)]
fn read_threads() -> Vec<Thread> {
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE, LocalFree};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcessId, GetThreadDescription, GetThreadTimes, OpenThread, THREAD_QUERY_LIMITED_INFORMATION,
    };
    let mut out = Vec::new();
    // SAFETY: plain calls; every handle opened here is closed here.
    unsafe {
        let pid = GetCurrentProcessId();
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap.is_null() || snap == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut e: THREADENTRY32 = std::mem::zeroed();
        e.dwSize = size_of::<THREADENTRY32>() as u32;
        let mut ok = Thread32First(snap, &mut e) != 0;
        while ok {
            if e.th32OwnerProcessID == pid {
                let h = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, e.th32ThreadID);
                if !h.is_null() {
                    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
                    let (mut c, mut x, mut k, mut u) = (zero, zero, zero, zero);
                    if GetThreadTimes(h, &mut c, &mut x, &mut k, &mut u) != 0 {
                        let t = |f: FILETIME| u64::from(f.dwHighDateTime) << 32 | u64::from(f.dwLowDateTime);
                        let mut name = String::new();
                        let mut p: windows_sys::core::PWSTR = std::ptr::null_mut();
                        if GetThreadDescription(h, &mut p) >= 0 && !p.is_null() {
                            let mut n = 0;
                            while *p.add(n) != 0 && n < 128 {
                                n += 1;
                            }
                            name = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
                            LocalFree(p.cast());
                        }
                        out.push(Thread { tid: e.th32ThreadID, cpu: t(k) + t(u), name });
                    }
                    CloseHandle(h);
                }
            }
            ok = Thread32Next(snap, &mut e) != 0;
        }
        CloseHandle(snap);
    }
    out
}

fn line(prev: &Window, threads: &[Thread], secs: f64) -> String {
    let marked = MARKED.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default();
    // Por classe: (soma em %, threads, a mais ocupada em %).
    let mut sums: [(f64, usize, f64); 6] = [(0.0, 0, 0.0); 6];
    let mut top: Vec<(f64, String)> = Vec::new();
    for t in threads {
        let before = prev.cpu.get(&t.tid).copied().unwrap_or(0);
        let pct = t.cpu.saturating_sub(before) as f64 / (secs * 1e7) * 100.0;
        if pct < 0.05 {
            continue;
        }
        let class = marked.get(&t.tid).copied();
        let i = match class {
            Some(Class::Translator) => 0,
            _ if t.name.starts_with("larp-list") => 0,
            Some(Class::Recorder) => 1,
            Some(Class::Submitter) => 2,
            _ if t.name.starts_with("larp-submit") || t.name.starts_with("larp-driver") => 3,
            Some(Class::Frame) => 3,
            _ if t.name.starts_with("larp") || t.name.starts_with("vodka") => 4,
            _ => 5,
        };
        let s = &mut sums[i];
        s.0 += pct;
        s.1 += 1;
        s.2 = s.2.max(pct);
        let label = if t.name.is_empty() {
            format!("{}#{}", ["tradutora", "gravacao", "envio-jogo", "quadro", "emulador", "jogo"][i], t.tid)
        } else {
            t.name.clone()
        };
        top.push((pct, label));
    }
    top.sort_by(|a, b| b.0.total_cmp(&a.0));
    let total: f64 = sums.iter().map(|s| s.0).sum();
    let names = ["tradutoras", "gravacao do jogo", "envio do jogo", "envio/quadro do emulador", "outras do emulador", "outras do jogo"];
    let classes = sums
        .iter()
        .zip(names)
        .filter(|(s, _)| s.1 > 0)
        .map(|(s, n)| format!("{n} {:.2} ({} threads, a mais ocupada {:.0}%)", s.0 / 100.0, s.1, s.2))
        .collect::<Vec<_>>()
        .join("; ");
    let busiest = top.iter().take(10).map(|(p, n)| format!("{n} {p:.0}%")).collect::<Vec<_>>().join(", ");
    format!(
        "9.1.1 auditoria de CPU ({secs:.0} s): processadores logicos ocupados em media {:.2} de {}; {classes}. Mais ocupadas: {busiest}",
        total / 100.0,
        std::thread::available_parallelism().map_or(0, |n| n.get())
    )
}
