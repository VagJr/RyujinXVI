//! `energia = maxima`: while the game runs the processor answers a spike at
//! once (no parked cores, 100% minimum state, aggressive boost); the plan's
//! own values come back when the game closes. The values replaced are saved
//! in a file first, so a launcher that was closed mid-game puts them back on
//! its next start.

use std::{fs, path::{Path, PathBuf}};

const AJUSTES: &[(&str, u32)] = &[("PROCTHROTTLEMIN", 100), ("CPMINCORES", 100), ("PERFBOOSTMODE", 2)];

fn arquivo(base: &Path) -> PathBuf {
    base.join("energia-antes-do-jogo.txt")
}

#[cfg(windows)]
fn powercfg(args: &[&str]) -> Option<String> {
    let out = crate::platform::command("powercfg").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The plan's current AC value of `alias` (the next-to-last hex number of the query).
#[cfg(windows)]
fn atual(alias: &str) -> Option<u32> {
    let q = powercfg(&["/query", "SCHEME_CURRENT", "SUB_PROCESSOR", alias])?;
    let hex: Vec<u32> = q
        .split_whitespace()
        .filter_map(|w| w.strip_prefix("0x"))
        .filter(|h| h.len() == 8)
        .filter_map(|h| u32::from_str_radix(h, 16).ok())
        .collect();
    (hex.len() >= 2).then(|| hex[hex.len() - 2])
}

#[cfg(windows)]
fn definir(alias: &str, valor: u32) {
    let v = valor.to_string();
    let _ = powercfg(&["/setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", alias, &v]);
}

#[cfg(windows)]
fn ativar() {
    let _ = powercfg(&["/setactive", "SCHEME_CURRENT"]);
}

/// Puts back what a previous run saved, if anything.
pub fn restaurar(base: &Path) {
    let path = arquivo(base);
    let Ok(texto) = fs::read_to_string(&path) else { return };
    #[cfg(windows)]
    {
        for linha in texto.lines() {
            if let Some((alias, valor)) = linha.split_once('=')
                && AJUSTES.iter().any(|(a, _)| *a == alias.trim())
                && let Ok(v) = valor.trim().parse::<u32>()
            {
                definir(alias.trim(), v);
            }
        }
        ativar();
    }
    #[cfg(not(windows))]
    let _ = texto;
    let _ = fs::remove_file(path);
}

/// Restores the plan when dropped.
pub struct Guarda {
    base: PathBuf,
}

impl Drop for Guarda {
    fn drop(&mut self) {
        restaurar(&self.base);
    }
}

/// Applies the game-time values; `None` when nothing was changed.
pub fn aplicar(base: &Path) -> Option<Guarda> {
    #[cfg(windows)]
    {
        restaurar(base);
        let mut salvos = String::new();
        for (alias, _) in AJUSTES {
            if let Some(v) = atual(alias) {
                salvos.push_str(&format!("{alias}={v}\n"));
            }
        }
        if salvos.is_empty() || fs::write(arquivo(base), &salvos).is_err() {
            return None;
        }
        for (alias, valor) in AJUSTES {
            definir(alias, *valor);
        }
        ativar();
        Some(Guarda { base: base.to_owned() })
    }
    #[cfg(not(windows))]
    {
        let _ = base;
        None
    }
}
