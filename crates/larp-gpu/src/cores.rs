//! Hybrid processors (Intel 12th generation on: performance cores and
//! efficient cores): which of the layer's threads run where.
//!
//! Why: the frame waits for the translating threads (`crate::list::thin`):
//! the title's submission stands until its lists are translated, and a
//! large list is translated by one thread from start to end. On an i5-13400F
//! an efficient core runs that thread at about half the speed of a
//! performance core, and Windows, left alone (`LARP_CORES=free`), puts
//! some of the eight translators there for whole frames. Meanwhile the
//! threads nothing waits for this frame (pipeline compiles in the world,
//! storage decompression) take performance cores.
//!
//! So the translators ask for the performance cores and run a step above
//! normal; pipeline workers in the world and the storage workers ask for the
//! efficient cores. This is a preference (CPU sets), not a binding: when a
//! class of cores is all busy Windows still runs a thread elsewhere, and the
//! title's own threads are left as `LARP_CORES` says.
//!
//! `LARP_OPT_HYBRID=0` turns it off. On a processor whose cores are alike
//! nothing changes.

use std::sync::OnceLock;

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemCpuSetInformation(info: *mut u8, length: u32, returned: *mut u32, process: isize, flags: u32) -> i32;
    fn SetThreadSelectedCpuSets(thread: isize, ids: *const u32, count: u32) -> i32;
    fn GetCurrentThread() -> isize;
    fn SetThreadPriority(thread: isize, priority: i32) -> i32;
}

/// Which cores a thread asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    /// The performance cores: work the frame waits for.
    Fast,
    /// The efficient cores: work nothing waits for this frame.
    Efficient,
    /// Any core (the preference cleared).
    Any,
}

/// The CPU set ids of the performance and of the efficient cores; `None`
/// where the cores are alike, the information is missing or it is off.
struct Sets {
    fast: Vec<u32>,
    efficient: Vec<u32>,
}

fn sets() -> Option<&'static Sets> {
    static SETS: OnceLock<Option<Sets>> = OnceLock::new();
    SETS.get_or_init(|| {
        if !std::env::var("LARP_OPT_HYBRID").is_ok_and(|v| v.trim() == "1") {
            return None;
        }
        let sets = read()?;
        tracing::info!(
            fast = sets.fast.len(),
            efficient = sets.efficient.len(),
            "hybrid cores: translators on the performance cores, pipeline and storage workers on the efficient \
             ones (LARP_OPT_HYBRID)"
        );
        Some(sets)
    })
    .as_ref()
}

#[cfg(windows)]
fn read() -> Option<Sets> {
    let mut len = 0u32;
    // SAFETY: asks the size only.
    unsafe { GetSystemCpuSetInformation(std::ptr::null_mut(), 0, &mut len, 0, 0) };
    if len == 0 {
        return None;
    }
    let mut buf = vec![0u8; len as usize];
    // SAFETY: a buffer of the size asked for.
    if unsafe { GetSystemCpuSetInformation(buf.as_mut_ptr(), len, &mut len, 0, 0) } == 0 {
        return None;
    }
    // SYSTEM_CPU_SET_INFORMATION: Size at 0, Type at 4 (0: a CPU set), Id
    // at 8, Group at 12, EfficiencyClass at 18 (higher: faster).
    let mut entries: Vec<(u32, u16, u8)> = Vec::new();
    let mut at = 0usize;
    while at + 24 <= len as usize {
        let size = u32::from_le_bytes(buf[at..at + 4].try_into().ok()?) as usize;
        if size < 24 {
            break;
        }
        let kind = u32::from_le_bytes(buf[at + 4..at + 8].try_into().ok()?);
        if kind == 0 {
            let id = u32::from_le_bytes(buf[at + 8..at + 12].try_into().ok()?);
            let group = u16::from_le_bytes(buf[at + 12..at + 14].try_into().ok()?);
            entries.push((id, group, buf[at + 18]));
        }
        at += size;
    }
    if entries.iter().any(|e| e.1 != 0) {
        return None;
    }
    let best = entries.iter().map(|e| e.2).max()?;
    let worst = entries.iter().map(|e| e.2).min()?;
    if best == worst {
        return None;
    }
    let fast: Vec<u32> = entries.iter().filter(|e| e.2 == best).map(|e| e.0).collect();
    let efficient: Vec<u32> = entries.iter().filter(|e| e.2 != best).map(|e| e.0).collect();
    Some(Sets { fast, efficient })
}

#[cfg(not(windows))]
fn read() -> Option<Sets> {
    None
}

/// 9.1.2: os ids de CPU set dos nucleos E (vazio se os nucleos sao iguais ou o hibrido esta desligado).
pub fn efficient_ids() -> &'static [u32] {
    sets().map_or(&[], |s| s.efficient.as_slice())
}

/// The calling thread asks for the cores of `class`; with `above`, a step
/// above normal priority too. Nothing where the cores are alike.
pub fn prefer(class: Class, above: bool) {
    let Some(sets) = sets() else { return };
    #[cfg(windows)]
    {
        let ids: &[u32] = match class {
            Class::Fast => &sets.fast,
            Class::Efficient => &sets.efficient,
            Class::Any => &[],
        };
        // SAFETY: the calling thread's pseudo-handle and a list of the
        // system's own CPU set ids (an empty list clears the preference).
        unsafe {
            let thread = GetCurrentThread();
            SetThreadSelectedCpuSets(thread, ids.as_ptr(), ids.len() as u32);
            if above {
                // THREAD_PRIORITY_ABOVE_NORMAL
                SetThreadPriority(thread, 1);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (sets, class, above);
}

/// Whether the threads on the frame's path are raised (`LARP_OPT_FRAME_PRIO`,
/// on unless 0): the title's submitting thread to highest, the title's
/// recording threads and the layer's frame threads a step above normal, all
/// on the performance cores. Only on a hybrid processor ([`sets`]).
fn frame_prio() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = sets().is_some() && std::env::var("LARP_OPT_FRAME_PRIO").is_ok_and(|v| v.trim() == "1");
        if on {
            tracing::info!(
                "frame path: the title's submitting thread at highest, its recording threads and the layer's frame \
                 threads above normal, on the performance cores (LARP_OPT_FRAME_PRIO)"
            );
        }
        on
    })
}

thread_local! {
    /// The level this thread was raised to (0: not yet).
    static RAISED: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

/// Raises the calling thread to `level` (1: above normal, 2: highest) on the
/// performance cores, once per thread and level; a later higher level wins.
fn raise(level: i32) {
    if RAISED.get() >= level || !frame_prio() {
        return;
    }
    RAISED.set(level);
    let Some(sets) = sets() else { return };
    #[cfg(windows)]
    // SAFETY: the calling thread's pseudo-handle and the system's CPU set ids.
    unsafe {
        let thread = GetCurrentThread();
        SetThreadSelectedCpuSets(thread, sets.fast.as_ptr(), sets.fast.len() as u32);
        SetThreadPriority(thread, level);
    }
    #[cfg(not(windows))]
    let _ = sets;
}

thread_local! {
    /// 9.1.1: esta thread ja se marcou na auditoria de CPU.
    static AUDITED: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

fn audit(class: crate::cpuaudit::Class, bit: u8) {
    if AUDITED.get() & bit == 0 {
        AUDITED.set(AUDITED.get() | bit);
        crate::cpuaudit::mark(class);
    }
}

/// The title's thread that submits its lists: the frame waits for it.
pub fn title_submitter() {
    audit(crate::cpuaudit::Class::Submitter, 1);
    raise(2);
}

/// A title thread that records lists (begins one).
pub fn title_recorder() {
    audit(crate::cpuaudit::Class::Recorder, 2);
    raise(1);
}

/// One of the layer's frame threads (relay, lander, refresh workers, ...).
pub fn frame_thread() {
    audit(crate::cpuaudit::Class::Frame, 4);
    raise(1);
}
