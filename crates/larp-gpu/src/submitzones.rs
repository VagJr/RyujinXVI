//! The submit path's zones in the profiler (builds that are its client,
//! `larp_tracy::ON`; nothing otherwise): the title's queue calls and
//! present, the frame event wait, the layer's places around a submission
//! ([`enter`]), the stages of a submission one after another inside it
//! ([`submission`], [`to`]), and the waits and host calls inside those
//! ([`within`], [`host`]).
//!
//! A place entered is a zone until its guard goes; a stage is a zone from
//! its [`to`] until the next one or the end of the place it is in. A place
//! entered inside a stage is a zone inside the stage's, its own stages end
//! with it, and the stage goes on after it: zones end in the order they
//! began.
//! A reader of the trace finds the frames by "the title's present".

use std::cell::RefCell;
use larp_tracy::Zone;

/// A place or stage that has a zone.
#[derive(Clone, Copy)]
#[repr(u8)]
pub(crate) enum Place {
    // `Host::submit`, stage by stage.
    /// Waiting for the submission lock.
    Lock,
    /// `plan_card_order`.
    Plan,
    /// `late_blocked` and the settle or wait it asks for.
    Blocked,
    /// The sweep, with the settle made for it.
    Sweep,
    /// `make_waiting`, `shadow::preparing`.
    Begin,
    /// The one write-watch asking, its rechecks and the settles they ask for.
    AskOnce,
    /// `run_deferred` of each list (with its planned fills' wait).
    Steps,
    /// `prelude` of each list.
    Preludes,
    /// `Batch::flush`.
    Flush,
    /// `ask_once_end`, `take_snapshots`, the settle for card results.
    Snapshots,
    PiecesSend,
    TextureSend,
    SmallSend,
    CardBefore,
    /// The host's `ExecuteCommandLists` of the lists, its `Signal`, the
    /// card clock's signal.
    Execute,
    /// After the send: the ranges the flight declares, until the return.
    After,
    /// A submission that is waited for: from its execute to the return.
    Sync,
    // Outside `Host::submit`.
    /// The title's `ExecuteCommandLists`, outside what is below.
    Queue,
    /// `execute_late` around its submission: joining the line of flights.
    Join,
    /// `execute_late` after the join: the settle or wait it asks for
    /// (fewer than 256 lists in the air; bottom-of-pipe writes).
    Most,
    /// `land`: landed flights' lists reset and kept.
    Land,
    /// `queue::release_held`, outside the submissions it makes.
    Release,
    /// The title's present, outside the above.
    Present,
    /// The title's queue `Signal`.
    Signal,
    /// The title's queue `Wait`.
    Wait,
    /// The frame event wait (`frame::wait`, sleeping to the tick).
    FrameWait,
    /// `heap_send` depois dos envios pequenos.
    HeapSend,
    /// Mapeamentos de tiles (`sparse::send`, `poolheap::send`) antes do card_before.
    Tiles,
    /// Dentro do texture_send: as copias dos mips (`mips_send`).
    TexMips,
    /// Dentro do texture_send: as texturas dos eventos (`texture_drain`).
    TexDrain,
    /// Dentro do texture_send: os slots refeitos (`mirror_now`) e os liberados.
    TexSlots,
    /// Depois de `make_waiting`/`slotfree`: a ordem entre filas do comeco da submissao.
    BeginOrder,
    /// `object_send`: uploads em texturas do titulo nos seus eventos.
    ObjectSend,
    /// `shadow::preparing`.
    ShadowPrep,
    /// Dentro dos preludes: a lista auxiliar gravada e fechada antes de uma lista do titulo.
    PreludeFlush,
    /// 7.1: o Close() nativo de uma lista traduzida, feito na thread de envio (lista estacionada).
    TitleClose,
    /// 7.1: dentro do small_send, as copias de buffers do jogo (gravar + enviar na fila de copia).
    SmallCopies,
    /// 7.5: depois do texture_send, os objetos usados pelas listas (fechamentos e envios deles).
    UsedObjects,
}

/// A wait or host call inside a place ([`within`]).
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    /// Waiting for flights to land, or for the card.
    Landings,
    /// Waiting for the submission lock outside a submission.
    Lock,
    /// A host call of the layer's own: list resets and closes,
    /// `ExecuteCommandLists`, `UpdateTileMappings`, signals.
    Host,
}

thread_local! {
    /// The zone of the stage this thread is in.
    static STAGE: RefCell<Option<Zone>> = const { RefCell::new(None) };
    /// Sem o Tracy: a etapa da submissao em que esta thread esta e desde quando.
    static TIMED: std::cell::Cell<Option<(u8, std::time::Instant)>> = const { std::cell::Cell::new(None) };
}

/// Microssegundos por etapa da submissao: para o quadro lento (zerado a
/// cada apresentacao) e para o resumo periodico.
const STAGES: usize = Place::UsedObjects as usize + 1;
static STAGE_FRAME_US: [std::sync::atomic::AtomicU64; STAGES] = [const { std::sync::atomic::AtomicU64::new(0) }; STAGES];
static STAGE_SUM_US: [std::sync::atomic::AtomicU64; STAGES] = [const { std::sync::atomic::AtomicU64::new(0) }; STAGES];

fn timed_to(next: Option<Place>) {
    let now = std::time::Instant::now();
    TIMED.with(|t| {
        if let Some((at, since)) = t.get() {
            let us = now.saturating_duration_since(since).as_micros() as u64;
            STAGE_FRAME_US[at as usize].fetch_add(us, std::sync::atomic::Ordering::Relaxed);
            STAGE_SUM_US[at as usize].fetch_add(us, std::sync::atomic::Ordering::Relaxed);
        }
        t.set(next.map(|p| (p as u8, now)));
    });
}

const NAMES: [&str; STAGES] = [
    "lock", "plan", "blocked", "sweep", "begin", "ask_once", "steps", "preludes", "flush", "snapshots",
    "pieces_send", "texture_send", "small_send", "card_before", "execute", "after", "sync", "queue", "join",
    "most", "land", "release", "present", "signal", "wait", "frame_wait", "heap_send", "tiles", "tex_mips", "tex_drain", "tex_slots", "begin_order", "object_send", "shadow_prep", "prelude_flush",
    "title_close", "small_copies", "used_objects",
];

fn top(us: &[u64; STAGES], div: f64) -> String {
    let mut order: Vec<usize> = (0..STAGES).filter(|&i| us[i] > 0).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(us[i]));
    order.iter().take(5).map(|&i| format!("{}={:.1}", NAMES[i], us[i] as f64 / 1e3 / div)).collect::<Vec<_>>().join(" ")
}

/// As etapas que mais custaram desde a ultima apresentacao (para a linha do quadro lento).
pub(crate) fn frame_top() -> String {
    let us = STAGE_FRAME_US.each_ref().map(|c| c.swap(0, std::sync::atomic::Ordering::Relaxed));
    top(&us, 1.0)
}

/// O resumo periodico: ms por quadro de cada etapa.
pub(crate) fn report(frames: f64) {
    let us = STAGE_SUM_US.each_ref().map(|c| c.swap(0, std::sync::atomic::Ordering::Relaxed));
    if frames > 0.0 && us.iter().any(|&u| u > 0) {
        tracing::info!(etapas = top(&us, frames).as_str(), "preparo das submissoes por etapa, ms por quadro");
    }
}

fn of(place: Place) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match place {
        Place::Lock => at!("submit: the submission lock"),
        Place::Plan => at!("submit: plan_card_order"),
        Place::Blocked => at!("submit: late_blocked"),
        Place::Sweep => at!("submit: sweep"),
        Place::Begin => at!("submit: make_waiting"),
        Place::AskOnce => at!("submit: the write-watch asking"),
        Place::Steps => at!("submit: steps (copies, refreshes, fills)"),
        Place::Preludes => at!("submit: preludes"),
        Place::Flush => at!("submit: flushes"),
        Place::Snapshots => at!("submit: snapshots"),
        Place::PiecesSend => at!("submit: pieces_send"),
        Place::TextureSend => at!("submit: texture_send"),
        Place::SmallSend => at!("submit: small_send"),
        Place::CardBefore => at!("submit: card_before"),
        Place::Execute => at!("submit: execute and signal"),
        Place::After => at!("submit: after the send"),
        Place::Sync => at!("submit: waited-for submission"),
        Place::Queue => at!("the title's ExecuteCommandLists"),
        Place::Join => at!("execute_late: join the line"),
        Place::Most => at!("execute_late: the wait under 256 lists"),
        Place::Land => at!("land: lists reset"),
        Place::Release => at!("release_held"),
        Place::Present => at!("the title's present"),
        Place::Signal => at!("the title's queue Signal"),
        Place::Wait => at!("the title's queue Wait"),
        Place::FrameWait => at!("frame event wait"),
        Place::HeapSend => at!("submit: heap_send"),
        Place::Tiles => at!("submit: tile mappings"),
        Place::TexMips => at!("submit: texture_send: mips"),
        Place::TexDrain => at!("submit: texture_send: drain"),
        Place::TexSlots => at!("submit: texture_send: slots"),
        Place::BeginOrder => at!("submit: begin: order"),
        Place::ObjectSend => at!("submit: object_send"),
        Place::ShadowPrep => at!("submit: shadow preparing"),
        Place::PreludeFlush => at!("submit: prelude flush"),
        Place::TitleClose => at!("submit: title list close"),
        Place::SmallCopies => at!("submit: small copies"),
        Place::UsedObjects => at!("submit: used objects"),
    })
}

/// A place's zone and the stage it interrupts, until the guard goes.
#[must_use]
pub(crate) struct Opened {
    zone: Option<Zone>,
    outer: Option<Zone>,
    submission: bool,
}

/// In `place` until the guard goes.
pub(crate) fn enter(place: Place) -> Opened {
    if !larp_tracy::ON {
        return Opened { zone: None, outer: None, submission: false };
    }
    let zone = of(place);
    let outer = STAGE.with(|s| s.take());
    Opened { zone: Some(zone), outer, submission: false }
}

/// `Host::submit` until the guard goes: its first stage is the lock.
pub(crate) fn submission() -> Opened {
    timed_to(Some(Place::Lock));
    if !larp_tracy::ON {
        return Opened { zone: None, outer: None, submission: true };
    }
    let zone = larp_tracy::zone!("submission");
    let outer = STAGE.with(|s| s.replace(Some(of(Place::Lock))));
    Opened { zone: Some(zone), outer, submission: true }
}

impl Drop for Opened {
    fn drop(&mut self) {
        if self.submission {
            timed_to(None);
        }
        if !larp_tracy::ON {
            return;
        }
        // Its last stage, then itself, then the stage it interrupted
        // goes on: zones end in the order they began.
        drop(STAGE.with(|s| s.take()));
        drop(self.zone.take());
        let outer = self.outer.take();
        STAGE.with(|s| *s.borrow_mut() = outer);
    }
}

/// The next stage of a submission (or the next part of a place).
pub(crate) fn to(place: Place) {
    if TIMED.with(|t| t.get().is_some()) {
        timed_to(Some(place));
    }
    if !larp_tracy::ON {
        return;
    }
    drop(STAGE.with(|s| s.take()));
    let next = of(place);
    STAGE.with(|s| *s.borrow_mut() = Some(next));
}

/// A wait or host call, a zone until it goes.
pub(crate) fn within(kind: Kind) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match kind {
        Kind::Landings => at!("wait: landings or the card"),
        Kind::Lock => at!("wait: the submission lock"),
        Kind::Host => at!("host call"),
    })
}

/// `f`, a host call of the layer's own ([`Kind::Host`]).
pub(crate) fn host<R>(f: impl FnOnce() -> R) -> R {
    let _host = within(Kind::Host);
    f()
}
