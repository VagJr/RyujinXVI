//! RyujinXVI: the port's name, version and the hardware profile the launcher
//! picked for this PC, shown in the F9 HUD and logged once at start.
//!
//! The launcher (RyujinXVI.exe) passes `RXVI_VERSION` (its release),
//! `RXVI_PERFIL` (a short profile name such as `intel-hibrido`) and
//! `RXVI_PERFIL_TEXTO` (the long description of the PC it detected). Run
//! directly, the core shows the version it was compiled with.

use std::sync::OnceLock;

/// The release compiled in (`RXVI_VERSION` at build time), else the core's.
pub const VERSAO_COMPILADA: &str = match option_env!("RXVI_VERSION") {
    Some(v) => v,
    None => "1.0.0",
};

/// The internal line of core changes this build carries (see docs/HISTORICO.md).
pub const NUCLEO: &str = "10.1.2";

fn env_text(key: &str) -> Option<String> {
    std::env::var(key).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// The release shown to the player.
pub fn versao() -> &'static str {
    static V: OnceLock<String> = OnceLock::new();
    V.get_or_init(|| env_text("RXVI_VERSION").unwrap_or_else(|| VERSAO_COMPILADA.to_owned()))
}

/// The short hardware profile name, ASCII only (the overlay font has no accents).
pub fn perfil() -> &'static str {
    static P: OnceLock<String> = OnceLock::new();
    P.get_or_init(|| {
        env_text("RXVI_PERFIL")
            .map(|p| p.chars().filter(|c| c.is_ascii_graphic()).take(14).collect())
            .unwrap_or_else(|| "manual".to_owned())
    })
}

/// The F9 brand row's value: version and profile, at most `width` characters.
pub fn linha_hud(width: usize) -> String {
    let mut text = format!("{} {}", versao(), perfil());
    if text.chars().count() > width {
        text = text.chars().take(width).collect();
    }
    text
}

/// Logs the port, version and profile once (called when the host device is made).
pub fn anunciar() {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        tracing::info!(
            "RyujinXVI {} (nucleo {}, motor VODKA 0.7.3) | perfil de hardware: {} | {}",
            versao(),
            NUCLEO,
            perfil(),
            env_text("RXVI_PERFIL_TEXTO").unwrap_or_else(|| "sem launcher RyujinXVI: opcoes por variavel".to_owned())
        );
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn hud_line_fits() {
        assert!(super::linha_hud(20).chars().count() <= 20);
    }
}
