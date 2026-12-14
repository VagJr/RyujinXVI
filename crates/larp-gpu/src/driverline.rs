//! 7.4 Envio em dois estagios (`LARP_DRIVER_LINE=1`): a linha do driver.
//!
//! Ate a 7.3 a thread de envio (`larp-submit-ahead`) fazia tudo de uma submissao em serie: o
//! preparo na CPU (preludios, copias de buffers, descritores, slots de textura) e depois as
//! chamadas a fila do driver (`ExecuteCommandLists`, `Signal`, `Wait`, `Present`). No log da 7.0 a
//! 7.2 so o `ExecuteCommandLists` custava 11 a 13 ms por quadro, parado na thread de envio.
//!
//! Aqui toda chamada da thread de envio a uma fila D3D12 entra, na ordem em que foi feita, numa
//! fila de uma thread so (`larp-driver`), que as executa nessa mesma ordem. A thread de envio
//! segue preparando a submissao seguinte enquanto o driver recebe a atual. A ordem entre as filas
//! e a mesma de antes, porque todas as chamadas passam pela mesma linha.
//!
//! Pontos de sincronia (`drain`): antes de um present (o indice do back buffer, o `ResizeBuffers` e
//! as marcas do Reflex/Streamline dependem do present anterior ja feito), antes de mapeamentos de
//! tiles e antes de soltar uma fila. Uma espera da CPU por uma cerca (`SetEventOnCompletion`)
//! nunca trava: a linha nao depende de ninguem para andar.
//!
//! Chamadas feitas pela propria linha (um `present` que executa listas) correm na hora: a ordem e a
//! dela.

use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Instant;

type Job = Box<dyn FnOnce() + 'static>;

/// As chamadas guardadas so mexem com objetos D3D12/DXGI, que podem ser usados de qualquer thread.
struct SendJob(Job);
// SAFETY: objetos D3D12/DXGI sao free-threaded; cada job roda uma vez, numa thread so.
unsafe impl Send for SendJob {}

static JOBS: Mutex<VecDeque<(SendJob, Instant)>> = Mutex::new(VecDeque::new());
static READY: Condvar = Condvar::new();
static IDLE_LOCK: Mutex<()> = Mutex::new(());
static IDLE: Condvar = Condvar::new();
static PENDING: AtomicUsize = AtomicUsize::new(0);
static MOST_PENDING: AtomicUsize = AtomicUsize::new(0);

static RAN: AtomicU64 = AtomicU64::new(0);
static BUSY_US: AtomicU64 = AtomicU64::new(0);
static DELAY_US: AtomicU64 = AtomicU64::new(0);
static DRAINS: AtomicU64 = AtomicU64::new(0);
static DRAIN_US: AtomicU64 = AtomicU64::new(0);

/// O frame do Reflex do present em andamento, para a marca de fim ir junto com o `Present`.
static REFLEX: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static ON_LINE: Cell<bool> = const { Cell::new(false) };
}

/// Se a linha do driver esta ligada (`LARP_DRIVER_LINE=1`, com `LARP_SUBMIT_AHEAD`).
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let asked = matches!(
            std::env::var("LARP_DRIVER_LINE").ok().as_deref().map(str::trim),
            Some("1" | "on" | "sim")
        );
        if !asked {
            return false;
        }
        let started = std::thread::Builder::new().name("larp-driver".into()).spawn(line).is_ok();
        if started {
            tracing::info!(
                "envio em dois estagios: ExecuteCommandLists, Signal, Wait e Present na thread larp-driver, \
                 na ordem; a thread de envio prepara a submissao seguinte enquanto isso (LARP_DRIVER_LINE)"
            );
        }
        started
    })
}

/// Esta chamada deve ir para a linha (ligada, e nao estamos nela).
pub(crate) fn defer() -> bool {
    on() && !ON_LINE.get()
}

/// Uma chamada a uma fila do driver: na linha (na ordem) ou na hora.
pub(crate) fn run(call: impl FnOnce() + 'static) {
    if defer() {
        push(Box::new(call));
    } else {
        call();
    }
}

fn push(call: Job) {
    let pending = PENDING.fetch_add(1, Ordering::AcqRel) + 1;
    MOST_PENDING.fetch_max(pending, Ordering::Relaxed);
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).push_back((SendJob(call), Instant::now()));
    READY.notify_one();
}

fn line() {
    ON_LINE.set(true);
    crate::host::frame_thread();
    // SAFETY: GetCurrentThread devolve um pseudo-handle valido para esta thread.
    unsafe {
        use windows::Win32::System::Threading::*;
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    }
    loop {
        let (job, at) = {
            let mut jobs = JOBS.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if let Some(next) = jobs.pop_front() {
                    break next;
                }
                jobs = READY.wait(jobs).unwrap_or_else(|e| e.into_inner());
            }
        };
        let started = Instant::now();
        DELAY_US.fetch_add(started.duration_since(at).as_micros() as u64, Ordering::Relaxed);
        (job.0)();
        BUSY_US.fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
        RAN.fetch_add(1, Ordering::Relaxed);
        if PENDING.fetch_sub(1, Ordering::AcqRel) == 1 {
            let _held = IDLE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            IDLE.notify_all();
        }
    }
}

/// Espera a linha esvaziar (tudo o que foi pedido antes chegou ao driver). Na propria linha, ou
/// desligada, nao faz nada.
pub(crate) fn drain() {
    if !on() || ON_LINE.get() || PENDING.load(Ordering::Acquire) == 0 {
        return;
    }
    let started = Instant::now();
    let mut held = IDLE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    while PENDING.load(Ordering::Acquire) != 0 {
        held = IDLE
            .wait_timeout(held, std::time::Duration::from_millis(2))
            .unwrap_or_else(|e| e.into_inner())
            .0;
    }
    drop(held);
    DRAINS.fetch_add(1, Ordering::Relaxed);
    DRAIN_US.fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
}

/// O present guarda aqui o frame do Reflex dele; o `Present` na linha leva a marca de fim.
pub(crate) fn set_reflex(frame: u64) {
    REFLEX.store(frame, Ordering::Relaxed);
}

/// O frame do Reflex guardado (0: nenhum), tirado de la.
pub(crate) fn take_reflex() -> u64 {
    REFLEX.swap(0, Ordering::Relaxed)
}

/// Linha do relatorio (desde a ultima).
pub(crate) fn report() -> Option<String> {
    if !on() {
        return None;
    }
    let ran = RAN.swap(0, Ordering::Relaxed);
    let busy = BUSY_US.swap(0, Ordering::Relaxed);
    let delay = DELAY_US.swap(0, Ordering::Relaxed);
    let drains = DRAINS.swap(0, Ordering::Relaxed);
    let drain_us = DRAIN_US.swap(0, Ordering::Relaxed);
    let most = MOST_PENDING.swap(0, Ordering::Relaxed);
    (ran > 0).then(|| {
        format!(
            "envio em dois estagios: {ran} chamadas ao driver na larp-driver ({:.1} ms ocupada, atraso medio {:.2} ms, \
             no maximo {most} na fila); a thread de envio esperou a linha {drains} vezes, {:.1} ms",
            busy as f64 / 1000.0,
            delay as f64 / 1000.0 / ran as f64,
            drain_us as f64 / 1000.0
        )
    })
}
