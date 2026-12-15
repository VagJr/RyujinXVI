//! Frame pacing: the title sets a frame interval and waits for each frame
//! to begin. Ours is a clock started by the first interval set, ticking
//! once per interval; the token is the frame number. Each event kind
//! (origin, vblank, flip) happens once per tick, so two waits for the same
//! kind never end on the same tick: the title polls the origin
//! with "token on time-out" (starting its next frame at once) and is paced
//! by a blocking wait for the flip before each present.
//!
//! shortcut: event offsets are ignored (every event is at the tick); tie
//! the clock to presentation if a title paces by them.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

pub mod mip_limits;

/// What a wait returns when its time is up first.
const TIMEOUT: HRESULT = S_FALSE;
/// The frame-origin event: the one that starts frames and makes tokens.
const ORIGIN: u32 = 0;
/// Make the frame's token even if the wait times out (the title starts the
/// frame early).
const TOKEN_ON_TIMEOUT: u32 = 2;
const SIXTIETH: Duration = Duration::from_micros(16_667);
/// Final spin-wait margin before a frame-wait deadline (`1.5 ms`), absorbing
/// Windows `sleep()` timer overshoot (~0.5–1.5 ms) for smooth 30/40/60 FPS cap
/// frame pacing.
const SPIN_MARGIN: Duration = Duration::from_micros(1500);

/// Splits a wait duration into `(coarse_sleep, spin_tail)`: sleeps up to
/// [`SPIN_MARGIN`] before the deadline and spins the remaining tail.
fn sleep_spin_split(wait: Duration) -> (Duration, Duration) {
    if wait.is_zero() {
        return (Duration::ZERO, Duration::ZERO);
    }
    if wait > SPIN_MARGIN {
        (wait - SPIN_MARGIN, SPIN_MARGIN)
    } else {
        (Duration::ZERO, wait)
    }
}

/// Hybrid sleep + `SPIN_MARGIN` spin tail wait; returns immediately when
/// `wait` is zero.
fn sleep_then_spin(wait: Duration) {
    if wait.is_zero() {
        return;
    }
    let Some(deadline) = Instant::now().checked_add(wait) else {
        return;
    };
    let (coarse, _) = sleep_spin_split(wait);
    if !coarse.is_zero() {
        std::thread::sleep(coarse);
    }
    while Instant::now() < deadline {
        std::hint::spin_loop();
    }
}

struct Clock {
    start: Instant,
    interval: Duration,
    /// The tick number at `start` (ticks go on across interval changes).
    first: u64,
}

// Change the cap and restart the clock under the same lock. A concurrent
// SetFrameIntervalX must not restore an interval chosen before an F10 edit.
#[derive(Default)]
struct FrameClock {
    timer: Option<Clock>,
    configured_fps: Option<u32>,
    live: Option<(Duration, u64)>,
    mip_sample: Option<mip_limits::Sample>,
}

static CLOCK: Mutex<FrameClock> = Mutex::new(FrameClock {
    timer: None,
    configured_fps: None,
    live: None,
    mip_sample: None,
});
static FRAME: AtomicU64 = AtomicU64::new(0);

/// Remember the effective setting at boot without starting the title's clock.
pub fn configure_fps(fps: Option<u32>) {
    clock().configured_fps = fps;
}

/// Apply a live F10 cap immediately, including the title's commit window.
pub fn apply_live_fps(fps: Option<u32>) {
    clock().apply(fps, None, current());
}

/// Returning to the title's own value still needs the brief commit
/// protection, but must not leave a configured cap behind.
pub fn restore_title_fps(fps: Option<u32>) {
    clock().apply(None, fps, current());
}

// ---------------------------------------------------------------------------
// 7.3 RITMO ESTAVEL (`LARP_STEADY_PACE`: `auto`, um fps fixo como `30`, ou `0`).
//
// O fps subia e descia o tempo todo: um quadro leve (10 mil draws a menos ao virar a camera)
// comecava logo o seguinte, o pesado vinha depois, e a diferenca entre um quadro e o seguinte
// chegava a 28-54 ms no percentil 95 (log da 7.0). Com a geracao de quadros do DLSS ligada,
// essa variacao vira tremida. O ritmador mede quanto cada quadro do jogo levou (do comeco de
// um ao pedido do seguinte, antes de qualquer espera) e so deixa o quadro seguinte comecar
// depois do percentil 80 dos ultimos 60 quadros (+3%): os quadros leves esperam um pouco e
// todos saem no mesmo passo. O alvo sobe rapido quando a cena pesa (sem atrasar mais que ela)
// e desce devagar (meio segundo), para nao voltar ao sobe e desce. Nunca abaixo do intervalo
// que o jogo pediu e nunca acima de 1/15 s.

struct Pacer {
    last: Option<Instant>,
    work_us: std::collections::VecDeque<u32>,
    target_us: f64,
    slept_us: u64,
    frames: u64,
    over: u64,
    report: Option<Instant>,
    /// 9.3: intervalos reais entre comecos de quadro na janela (us), para a medicao.
    seen_us: Vec<u32>,
}

static PACER: Mutex<Pacer> = Mutex::new(Pacer {
    last: None,
    work_us: std::collections::VecDeque::new(),
    target_us: 0.0,
    slept_us: 0,
    frames: 0,
    over: 0,
    report: None,
    seen_us: Vec::new(),
});

/// `None`: desligado; `Some(0)`: automatico; `Some(us)`: intervalo fixo.
fn pace_mode() -> Option<u64> {
    static MODE: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| {
        let raw = std::env::var("LARP_STEADY_PACE").unwrap_or_default();
        let mode = match raw.trim() {
            "" | "0" | "off" | "nao" => None,
            "firme" | "auto85" => Some(0),
            // 10.0: o padrao "auto" virou o modo suave (so corta o pico de um quadro rapido demais).
            "auto" | "sim" | "1" | "suave" => Some(1),
            n => n.parse::<u64>().ok().filter(|f| (10..=120).contains(f)).map(|f| 1_000_000 / f),
        };
        if let Some(m) = mode {
            tracing::info!(
                fixo_us = m,
                "ritmo estavel: cada quadro comeca no passo que a cena aguenta (LARP_STEADY_PACE; 0 = automatico)"
            );
        }
        mode
    })
}

fn env_u64(name: &str, default: u64, lo: u64, hi: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(default).clamp(lo, hi)
}
/// 9.3: quadros na janela do passo automatico (`LARP_STEADY_WINDOW`, padrao 90 = ~3 s).
fn pace_window() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| env_u64("LARP_STEADY_WINDOW", 90, 20, 600) as usize)
}
/// 9.3: percentil dos quadros recentes que o passo acompanha (`LARP_STEADY_PCT`, padrao 85).
fn pace_percentile() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| env_u64("LARP_STEADY_PCT", 85, 50, 99) as usize)
}
/// 9.3: fps maximo do passo automatico (`LARP_STEADY_MAX_FPS`, 0 = o do jogo).
fn pace_ceiling_us() -> f64 {
    static N: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *N.get_or_init(|| match env_u64("LARP_STEADY_MAX_FPS", 0, 0, 240) {
        0 => 0.0,
        f => 1e6 / f as f64,
    })
}
/// 9.3: fps minimo do passo automatico (`LARP_STEADY_MIN_FPS`, padrao 15): abaixo disso nao espera.
fn pace_floor_us() -> f64 {
    static N: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *N.get_or_init(|| 1e6 / env_u64("LARP_STEADY_MIN_FPS", 15, 5, 120) as f64)
}

/// 10.0: no modo suave, a fracao da mediana abaixo da qual um quadro e segurado (`LARP_STEADY_FLOOR_PCT`, 92).
fn suave_floor() -> f64 {
    static N: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *N.get_or_init(|| env_u64("LARP_STEADY_FLOOR_PCT", 92, 50, 100) as f64 / 100.0)
}

fn pace(entered: Instant) {
    let Some(mode) = pace_mode() else {
        return;
    };
    let asked_us = clock_interval().as_micros() as f64;
    let sleep = {
        let mut p = PACER.lock().unwrap_or_else(|e| e.into_inner());
        let Some(last) = p.last else {
            p.last = Some(Instant::now());
            return;
        };
        let work = entered.saturating_duration_since(last).as_micros().min(1_000_000) as u32;
        larp_tracy::plot!("9.4 quadro do jogo (ms)", f64::from(work) / 1000.0);
        p.work_us.push_back(work);
        // 9.3: janela de ~3 s (90 quadros) em vez de 2: um pico isolado nao mexe no passo.
        if p.work_us.len() > pace_window() {
            p.work_us.pop_front();
        }
        let suave = mode == 1;
        let want = if suave {
            // 10.0 SUAVE: nao segura a cena no quadro lento (o modo firme segurava 38 ms por quadro na
            // medicao do Tracy). So impede um quadro de sair muito mais rapido que a mediana recente
            // (92%): corta o pico que sobe e depois cai, sem baixar a media.
            let mut sorted: Vec<u32> = p.work_us.iter().copied().collect();
            sorted.sort_unstable();
            sorted.get(sorted.len() / 2).copied().unwrap_or(work) as f64 * suave_floor()
        } else if mode != 0 {
            mode as f64
        } else {
            let mut sorted: Vec<u32> = p.work_us.iter().copied().collect();
            sorted.sort_unstable();
            let pct = sorted.get(sorted.len() * pace_percentile() / 100).copied().unwrap_or(work) as f64;
            pct * 1.03
        };
        let want = want.max(asked_us.max(pace_ceiling_us())).min(pace_floor_us().max(asked_us));
        // 9.3: sobe rapido (meio caminho por quadro) quando a cena pesa, desce bem devagar
        // (~2 s) e so quando o passo novo e 5% mais rapido: sem gangorra entre dois passos.
        p.target_us = if p.target_us <= 0.0 || suave {
            want
        } else if want > p.target_us {
            p.target_us + (want - p.target_us) * 0.5
        } else if want < p.target_us * 0.95 {
            p.target_us + (want - p.target_us) * 0.015
        } else {
            p.target_us
        };
        p.seen_us.push(work.max(1));
        p.frames += 1;
        if f64::from(work) > p.target_us * 1.1 {
            p.over += 1;
        }
        let due = last + Duration::from_micros(p.target_us as u64);
        let now = Instant::now();
        let sleep = due.saturating_duration_since(now);
        p.slept_us += sleep.as_micros() as u64;
        let report_due = p.report.is_none_or(|at| now.duration_since(at) >= Duration::from_secs(10));
        if report_due {
            if p.report.is_some() && p.frames > 0 {
                let alvo = format!("{:.1}", 1e6 / p.target_us.max(1.0));
                let espera = format!("{:.2}", p.slept_us as f64 / 1000.0 / p.frames as f64);
                let mut v = std::mem::take(&mut p.seen_us);
                v.sort_unstable();
                let n = v.len().max(1);
                let mean = v.iter().map(|&x| f64::from(x)).sum::<f64>() / n as f64;
                let sd = (v.iter().map(|&x| (f64::from(x) - mean).powi(2)).sum::<f64>() / n as f64).sqrt();
                let q = |f: usize| v.get(v.len() * f / 100).copied().unwrap_or(0) as f64 / 1000.0;
                let brutas = v.iter().filter(|&&x| f64::from(x) > mean * 1.5).count();
                tracing::info!(
                    alvo_fps = alvo.as_str(),
                    quadros = p.frames,
                    acima_do_alvo = p.over,
                    espera_media_ms = espera.as_str(),
                    "9.3 ritmo estavel: passo dos ultimos 10 s; quadro mediano {:.1} ms, p95 {:.1}, p99 {:.1}, desvio {:.1} ms, \
                     quedas brutas (quadro 50% acima da media) {brutas}",
                    q(50),
                    q(95),
                    q(99),
                    sd / 1000.0
                );
            }
            p.frames = 0;
            p.over = 0;
            p.slept_us = 0;
            p.report = Some(now);
        }
        sleep
    };
    larp_tracy::plot!("9.4 ritmo: espera do nucleo (us)", sleep.as_micros() as u64);
    if !sleep.is_zero() {
        let _z = larp_tracy::zone!("9.4 frame: nucleo de ritmo segurando o quadro");
        sleep_then_spin(sleep);
    }
    PACER.lock().unwrap_or_else(|e| e.into_inner()).last = Some(Instant::now());
}

impl FrameClock {
    fn apply(&mut self, configured: Option<u32>, title: Option<u32>, frame: u64) {
        self.configured_fps = configured;
        let Some(fps) = configured.or(title).filter(|&f| f > 0) else {
            self.live = None;
            return;
        };
        let us = (1_000_000u64 + u64::from(fps) / 2) / u64::from(fps);
        let interval = Duration::from_micros(us);
        // The title reads the previous value just before committing the
        // changed settings block. Absorb stale requests for four frames (#219).
        self.live = Some((interval, frame.saturating_add(4)));
        self.restart(interval);
        tracing::info!(fps, ?interval, "frame interval: applied live frame_rate setting");
    }

    fn restart(&mut self, interval: Duration) {
        // A new interval starts from now, after the last tick handed out.
        let first = LAST.iter().map(|t| t.load(Ordering::Relaxed)).max().unwrap_or(0);
        self.timer = Some(Clock { start: Instant::now(), interval, first });
    }

    fn effective_interval_us(&self, asked_us: u32, frame: u64) -> Duration {
        if let Some((interval, until)) = self.live && frame <= until {
            return interval;
        }
        // Adapted from @Anon0ne's #1073. Series S can request 60 Hz for a
        // configured 40 FPS at boot and on later display commits (#1023).
        match asked_us {
            16_667 if self.configured_fps == Some(40) => Duration::from_micros(25_000),
            0 => SIXTIETH,
            us => Duration::from_micros(u64::from(us)),
        }
    }
}

fn clock() -> std::sync::MutexGuard<'static, FrameClock> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Device method: a frame every `length` microseconds. The period is how
/// many intervals a frame may take to reach the display (pipeline depth),
/// not part of the rate.
pub(crate) extern "system" fn set_interval(
    _: This,
    _output: This,
    length: u32,
    _period: u32,
    _flags: u32,
) -> HRESULT {
    let interval = {
        let mut clock = clock();
        let interval = clock.effective_interval_us(length, current());
        clock.restart(interval);
        interval
    };
    tracing::info!(?interval, asked_us = length, "frame interval: asked by the title");
    S_OK
}

/// The clock's interval now (a sixtieth before the title set one).
fn clock_interval() -> Duration {
    clock().timer.as_ref().map_or(SIXTIETH, |c| c.interval)
}

// The title can request 16,667 us even with a higher frame_rate override.
// Measure host headroom without changing its settings or simulation step.
// Only full waits are synthetic. Polls keep their original timeout and
// TOKEN_ON_TIMEOUT behavior, and a successful wait still consumes one tick.
#[cfg(feature = "replay")]
fn diagnostic_wait(unpaced: bool, blocking: bool, wait: Duration) -> Duration {
    if unpaced && blocking { Duration::ZERO } else { wait }
}

#[cfg(feature = "replay")]
fn unpaced() -> bool {
    static ACTIVE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ACTIVE.get_or_init(|| {
        let active = std::env::var("LARP_REPLAY_UNPACED").as_deref() == Ok("1");
        if active {
            tracing::warn!("CPU diagnostic: bypassing blocking frame-event waits, title simulation unchanged");
        }
        active
    })
}

/// Device method: events are scheduled at every tick.
pub(crate) extern "system" fn schedule(
    _: This,
    _kind: u32,
    _offset: u32,
    _list: *const u8,
    _flags: u32,
) -> HRESULT {
    S_OK
}

/// 9.3.1: esperas de evento de quadro por tipo (origem, vblank, flip, outros) x (ok, tempo esgotado).
static WAIT_SEEN: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];

/// 9.3.1: a linha das esperas de quadro e do nucleo de ritmo (desde a ultima).
pub(crate) fn wait_report() -> Option<String> {
    let v: Vec<u64> = WAIT_SEEN.iter().map(|a| a.swap(0, Ordering::Relaxed)).collect();
    (v.iter().sum::<u64>() > 0).then(|| {
        format!(
            "9.3.1 esperas de quadro do jogo: origem {} ok / {} tempo esgotado, vblank {}/{}, flip {}/{}, outras {}/{}; nucleo de ritmo {}",
            v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7],
            if pace_mode().is_some() { "ligado" } else { "desligado" }
        )
    })
}

/// Frames begun so far (frame waits that ended).
pub fn current() -> u64 {
    FRAME.load(Ordering::Relaxed)
}

/// Per event kind (origin, vblank, flip and later kinds): the last tick a
/// wait for it ended on.
static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn last(kind: u32) -> &'static AtomicU64 {
    &LAST[(kind as usize).min(LAST.len() - 1)]
}

/// The next tick after now and after the last one a wait for `kind` ended
/// on (an event happens once per tick: a wait woken a little early must not
/// let the next one end on the same tick), and how long until it.
fn next_tick(kind: u32) -> (u64, Duration) {
    let mut clock = clock();
    let c = clock.timer.get_or_insert_with(|| Clock {
        start: Instant::now(),
        interval: SIXTIETH,
        first: 0,
    });
    let elapsed = c.start.elapsed().as_nanos();
    let interval = c.interval.as_nanos().max(1);
    let tick =
        (c.first + (elapsed / interval + 1) as u64).max(last(kind).load(Ordering::Relaxed) + 1);
    let at = u128::from(tick - c.first) * interval;
    (
        tick,
        Duration::from_nanos(at.saturating_sub(elapsed) as u64),
    )
}

/// Device method: blocks until the next tick (or the time-out); an origin
/// wait then hands out the new frame's token. Other events keep the token
/// the title passes. Ticks are absolute (start plus whole intervals), so
/// lateness never accumulates.
pub(crate) extern "system" fn wait(
    _: This,
    kind: u32,
    timeout_ms: u32,
    _list: *const u8,
    flags: u32,
    token: *mut u64,
) -> HRESULT {
    larp_tracy::title_thread_name("title: waits for frame events");
    let _zones = crate::submitzones::enter(crate::submitzones::Place::FrameWait);
    let origin = kind == ORIGIN;
    // 7.3 ritmo estavel: o trabalho do quadro anterior, medido antes de qualquer espera.
    let entered = Instant::now();
    let (mut tick, mut wait) = next_tick(kind);
    let limit = Duration::from_millis(u64::from(timeout_ms));
    // A poll: its time is up before the clock's next tick can come.
    let poll = limit < clock_interval();
    let _timed = crate::framewaits::call(if poll {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    // A blocking wait for an event that has happened since the last wait
    // for it ended (a frame took longer than a tick) ends at once, on the
    // tick that passed: sleeping on to the next one cost 17 ms of every
    // 730 ms frame (one run: "2.0 frame waits sleeping 16.8 ms"). Polls (a
    // time-out shorter than a tick) answer as before.
    if limit >= wait
        && tick > last(kind).load(Ordering::Relaxed) + 1
    {
        tick -= 1;
        wait = Duration::ZERO;
    }
    #[cfg(feature = "replay")]
    let wait = diagnostic_wait(unpaced(), !poll, wait);
    let wait_us = wait.min(limit).as_micros() as u64;
    crate::framewaits::slept(wait_us);
    crate::host::note_hitch_us(crate::host::HITCH_FRAME_WAIT, wait_us);
    let hr = if wait > limit {
        sleep_then_spin(limit);
        TIMEOUT
    } else {
        sleep_then_spin(wait);
        last(kind).fetch_max(tick, Ordering::Relaxed);
        S_OK
    };
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait.min(limit).as_micros() as u64);
    }
    // 7.3 ritmo estavel (`LARP_STEADY_PACE`): o quadro seguinte so comeca no ritmo que a cena
    // aguenta (percentil 80 dos ultimos quadros), em vez de disparar quando um quadro leve sobra.
    {
        let k = (kind as usize).min(3);
        WAIT_SEEN[k * 2 + usize::from(hr != S_OK)].fetch_add(1, Ordering::Relaxed);
    }
    // 9.3.1: tambem quando o quadro comeca por tempo esgotado (o jogo atrasado em relacao ao limite
    // de 60 dele, o caso de sempre aqui). Ate a 9.3 o ritmo so rodava em espera completa: no log
    // da 9.3 ele nunca rodou uma vez.
    if origin && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0) {
        pace(entered);
    }
    // A frame begun on a time-out takes no tick: its flip still does.
    if origin && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0) {
        // Tokens count frames (consecutive), not ticks.
        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        // The title's frame as it begins one: the origin event's new token.
        larp_tracy::frame_mark_named!("title frame (origin event)");
        crate::host::tick();
        crate::cardmem::pressure_tick(frame);
        mip_limits::frame();
        crate::stall::start();
        crate::reflex::submit_begin();
        if !token.is_null() {
            // SAFETY: checked non-null; the title passes its token.
            unsafe { token.write(frame) };
        }
    }
    #[cfg(feature = "diagnostics")]
    tracing::trace!(
        kind,
        timeout_ms,
        flags,
        hr,
        tick,
        wait_us = wait.as_micros() as u64,
        frame = current(),
        "frame wait: returned"
    );
    hr
}

/// Device method: no statistics are kept, so none are returned.
pub(crate) extern "system" fn statistics(
    _: This,
    _token: u64,
    _kinds: u32,
    count: *mut u32,
    _out: *mut u8,
) -> HRESULT {
    if !count.is_null() {
        // SAFETY: checked non-null.
        unsafe { count.write(0) };
    }
    S_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "replay")]
    #[test]
    fn unpaced_probe_leaves_poll_timeouts_and_normal_waits_alone() {
        for wait in [Duration::ZERO, Duration::from_nanos(100), SIXTIETH, Duration::from_secs(2)] {
            assert_eq!(diagnostic_wait(false, false, wait), wait);
            assert_eq!(diagnostic_wait(false, true, wait), wait);
            assert_eq!(diagnostic_wait(true, false, wait), wait);
            assert_eq!(diagnostic_wait(true, true, wait), Duration::ZERO);
        }
    }

    #[test]
    fn sleep_spin_split_keeps_zero_overhead_and_caps_spin_tail_at_1500us() {
        assert_eq!(sleep_spin_split(Duration::ZERO), (Duration::ZERO, Duration::ZERO));
        assert_eq!(
            sleep_spin_split(Duration::from_micros(500)),
            (Duration::ZERO, Duration::from_micros(500))
        );
        assert_eq!(
            sleep_spin_split(Duration::from_micros(1500)),
            (Duration::ZERO, Duration::from_micros(1500))
        );
        assert_eq!(
            sleep_spin_split(Duration::from_micros(1501)),
            (Duration::from_micros(1), Duration::from_micros(1500))
        );
        assert_eq!(
            sleep_spin_split(SIXTIETH),
            (Duration::from_micros(16_667 - 1500), Duration::from_micros(1500))
        );

        let t0 = Instant::now();
        sleep_then_spin(Duration::ZERO);
        assert!(t0.elapsed() < Duration::from_millis(5));

        sleep_then_spin(Duration::MAX);
    }

    #[test]
    fn live_fps_override_absorbs_stale_title_set_interval_during_commit() {
        let mut clock = FrameClock::default();
        clock.apply(Some(60), None, 100);
        assert_eq!(clock.effective_interval_us(33_333, 100), SIXTIETH);
        clock.apply(Some(30), None, 100);
        assert_eq!(clock.effective_interval_us(16_667, 104), Duration::from_micros(33_333));
        assert_eq!(clock.effective_interval_us(25_000, 105), Duration::from_millis(25));
    }

    #[test]
    fn configured_40_corrects_only_the_reported_interval_at_boot_and_later() {
        let clock = FrameClock { configured_fps: Some(40), ..Default::default() };
        assert!(clock.timer.is_none());
        assert_eq!(clock.effective_interval_us(16_667, 0), Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(0, 1), SIXTIETH);
        for us in [8_333, 16_666, 20_000, 25_000, 33_333, 50_000] {
            assert_eq!(clock.effective_interval_us(us, 100), Duration::from_micros(u64::from(us)));
        }
        assert_eq!(clock.effective_interval_us(16_667, 200), Duration::from_millis(25));
        for configured_fps in [None, Some(0), Some(20), Some(30), Some(45), Some(60)] {
            let clock = FrameClock { configured_fps, ..Default::default() };
            assert_eq!(clock.effective_interval_us(16_667, 0), SIXTIETH);
        }
    }

    #[test]
    fn live_40_survives_display_commits_until_changed_or_cleared() {
        let mut clock = FrameClock::default();
        clock.apply(Some(40), None, 100);
        assert_eq!(clock.timer.as_ref().unwrap().interval, Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(33_333, 104), Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(33_333, 105), Duration::from_micros(33_333));
        assert_eq!(clock.effective_interval_us(16_667, 200), Duration::from_millis(25));
        clock.apply(Some(60), None, 201);
        assert_eq!(clock.effective_interval_us(25_000, 201), SIXTIETH);
        assert_eq!(clock.effective_interval_us(16_667, 300), SIXTIETH);
        clock.apply(Some(40), None, 301);
        clock.apply(None, None, 302);
        assert_eq!(clock.effective_interval_us(16_667, 302), SIXTIETH);
        clock.apply(Some(40), None, 303);
        clock.apply(None, Some(40), 304);
        assert_eq!(clock.effective_interval_us(16_667, 304), Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(16_667, 309), SIXTIETH);
    }
}
