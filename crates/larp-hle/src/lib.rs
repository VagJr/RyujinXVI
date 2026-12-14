//! Our implementation of the Xbox system API surface.
//!
//! A title imports from three kinds of DLLs, and each gets its own policy:
//!
//! | kind | examples | handled by |
//! |------|----------|------------|
//! | Windows API sets the console shares with PC | `api-ms-win-core-synch-*`, `ws2_32.dll` | host pass-through, overridden here where console behaviour differs (paths, memory) |
//! | console-only system APIs | `xgameruntime.dll`, `xmem.dll`, `d3d12_xs.dll` | implemented here, in [`modules`] |
//! | anything else | | an unimplemented-import stub from the loader |
//!
//! Resolution order for every import: an implementation in [`modules`],
//! then the host if [`HostPolicy`] allows that DLL, then `Missing`.

pub mod firstperson;
mod host;
pub mod modules;
pub mod mouselook;
pub mod native_actions;
pub mod population;
mod registry;
pub mod rainrange;
pub mod runtime;
pub mod settings;
// Ported from larpcity/larp v1.3.0 (#3179): rescues the title's spatial audio setup when the
// default endpoint refuses it, which otherwise leaves the game silent.
pub mod spatial_fallback;
pub mod vehicle;

pub use host::HostPolicy;
pub use registry::{HleExport, HleModule, registry};
pub use larp_gpu::bvh;
pub use larp_gpu::cardmem;
pub use larp_gpu::cardzones;
pub use larp_gpu::dlss;
pub use larp_gpu::dlssfg;
pub use larp_gpu::rr;
pub use larp_gpu::ffx;
pub use larp_gpu::fsr;
pub use larp_gpu::xess;
pub use larp_gpu::xefg;
pub use larp_gpu::sharpen;
pub use larp_gpu::console;
pub use larp_gpu::copyback;
pub use larp_gpu::descriptor::translate_as_host;
pub use larp_gpu::reflex;
pub use larp_gpu::nvprofile;
pub use modules::xmem::alias_pool_pages;
pub use larp_gpu::title_wc_heap;
pub use larp_gpu::wcdemand;
pub use larp_gpu::descriptor::view_slot_freed;
pub use larp_gpu::descriptor::view_slot_freeing;
pub use larp_gpu::heapfeed;
pub use larp_gpu::mips;
pub use larp_gpu::slotfree;
#[cfg(feature = "diagnostics")]
pub use larp_gpu::tableslots;
pub use larp_gpu::rootsize;
pub use larp_gpu::pager;
pub use larp_gpu::pieces;
pub use larp_gpu::streamed;
pub use larp_gpu::tablefill;
pub use larp_gpu::texevents;
pub use larp_gpu::fence::wait_on_address;
pub use larp_gpu::list::{thin_drain, thin_note_rewrite};
pub use larp_gpu::wcheap;

use larp_loader::{ImportResolver, Provenance, Resolution};
use larp_pe::ImportSymbol;

/// Resolves a title's imports against our runtime and the host.
#[derive(Debug, Default)]
pub struct HleResolver {
    pub host: HostPolicy,
}

impl HleResolver {
    pub fn new(host: HostPolicy) -> Self {
        HleResolver { host }
    }

    /// Where an import would come from, without binding anything.
    pub fn classify(&self, dll: &str, symbol: &ImportSymbol) -> Option<Provenance> {
        match self.resolve(dll, symbol) {
            Resolution::Found { provenance, .. } => Some(provenance),
            Resolution::Missing => None,
        }
    }
}

impl ImportResolver for HleResolver {
    fn resolve(&self, dll: &str, symbol: &ImportSymbol) -> Resolution {
        // Ordinal imports look up `#n`.
        if let Some(address) = registry::lookup(dll, &symbol.to_string()) {
            return Resolution::Found {
                address,
                provenance: Provenance::Hle,
            };
        }
        match self.host.resolve(dll, symbol) {
            Some(address) => Resolution::Found {
                address,
                provenance: Provenance::Host,
            },
            None => Resolution::Missing,
        }
    }
}

/// PGO (compilar-definitiva-pgo-1): o exe anotador so grava o que anotou
/// quando alguem pede; o jogo termina com TerminateProcess, que nao passa
/// pelo fim normal do processo. Grava agora (sem efeito em builds comuns).
#[cfg(pgo_gen)]
pub fn pgo_flush() {
    unsafe extern "C" {
        fn __llvm_profile_write_file() -> i32;
    }
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _held = LOCK.lock();
    // SAFETY: funcao do runtime de perfil do LLVM, presente com -Cprofile-generate.
    let r = unsafe { __llvm_profile_write_file() };
    tracing::info!(resultado = r, "PGO: anotacoes gravadas");
}

/// Sem `pgo_gen`: nada.
#[cfg(not(pgo_gen))]
#[inline(always)]
pub fn pgo_flush() {}

/// No exe anotador: grava as anotacoes a cada 60 s (um fechamento a forca
/// nao perde a sessao inteira).
pub fn pgo_start() {
    #[cfg(pgo_gen)]
    {
        tracing::info!("PGO: exe anotador (compilar-definitiva-pgo-1); gravando a cada 60 s e ao sair");
        let _ = std::thread::Builder::new().name("larp-pgo".into()).spawn(|| loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
            pgo_flush();
        });
    }
}
