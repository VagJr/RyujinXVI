//! RyujinXVI: the port's own part of the launcher.
//!
//! - [`opcoes`]: every core option of `opcoes.ini`, its page schema and the
//!   `LARP_*` variables each value becomes at Play;
//! - [`hw`] and [`perfil`]: what the PC is and the values that fit it
//!   (Intel hybrid, Intel, Ryzen X3D, Ryzen with two CCDs, Ryzen; NVIDIA
//!   RTX/GTX, AMD Radeon, Intel Arc; memory and Windows settings);
//! - [`energia`]: the processor's power plan while the game runs;
//! - the game's engine presets (the former `perfil_motor`) and the source
//!   build with PGO for those who compile.

pub mod energia;
pub mod hw;
pub mod opcoes;
pub mod perfil;

use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use tauri::State;

use crate::{Launcher, Reply, reply};

/// The Discord of the project.
pub const DISCORD: &str = "https://discord.gg/z4JXVuchn3";
/// The title's id: its folder in the data directory.
pub const TITULO: &str = "7952987A";

static BASE: OnceLock<PathBuf> = OnceLock::new();

/// Called once at startup with the launcher's settings folder.
pub fn definir_base(base: &Path) {
    let _ = BASE.set(base.to_owned());
    // A launcher closed during a game left the power plan changed.
    energia::restaurar(base);
}

fn base() -> Option<&'static Path> {
    BASE.get().map(PathBuf::as_path)
}

fn arquivo_opcoes() -> Option<PathBuf> {
    base().map(opcoes::caminho)
}

fn valores_atuais() -> opcoes::Valores {
    arquivo_opcoes().map(|f| opcoes::ler(&f)).unwrap_or_else(opcoes::padroes)
}

/// Sets the game's variables from `opcoes.ini` (Play only), its priority
/// class, and the profile name the F9 HUD shows.
pub fn aplicar_no_jogo(child: &mut Command) {
    let valores = valores_atuais();
    for (k, v) in opcoes::ambiente(&valores) {
        match v {
            Some(v) => child.env(k, v),
            None => child.env_remove(k),
        };
    }
    let pc = hw::detectar();
    let perfil = perfil::calcular(&pc);
    child
        .env("RXVI_VERSION", crate::updater::CURRENT_VERSION)
        .env("RXVI_PERFIL", &perfil.id)
        .env("RXVI_PERFIL_TEXTO", format!("{} | {} | {} GB RAM", perfil.classe_cpu, perfil.classe_gpu, (pc.ram_mb + 512) / 1024));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        child.creation_flags(0x0800_0000 | opcoes::classe_prioridade(&valores)); // CREATE_NO_WINDOW | class
    }
}

/// The power plan for the game, when `energia = maxima`.
pub fn antes_de_jogar() -> Option<energia::Guarda> {
    let base = base()?;
    (valores_atuais().get("energia").map(String::as_str) != Some("windows")).then(|| energia::aplicar(base)).flatten()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Grupo {
    id: &'static str,
    titulo: &'static str,
    titulo_en: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Estado {
    versao: &'static str,
    repositorio: String,
    discord: &'static str,
    arquivo: String,
    grupos: Vec<Grupo>,
    opcoes: &'static [opcoes::Opcao],
    valores: opcoes::Valores,
    pc: hw::Pc,
    perfil: perfil::Perfil,
    presets: Vec<PresetMotor>,
}

#[tauri::command]
pub async fn rxvi_estado() -> Reply<Estado> {
    tauri::async_runtime::spawn_blocking(|| {
        let pc = hw::detectar();
        let perfil = perfil::calcular(&pc);
        Ok(Estado {
            versao: crate::updater::CURRENT_VERSION,
            repositorio: crate::updater::repo(),
            discord: DISCORD,
            arquivo: arquivo_opcoes().map(|p| p.display().to_string()).unwrap_or_default(),
            grupos: opcoes::GRUPOS.iter().map(|(id, titulo, titulo_en)| Grupo { id, titulo, titulo_en }).collect(),
            opcoes: opcoes::OPCOES,
            valores: valores_atuais(),
            pc,
            perfil,
            presets: presets(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

fn salvar(state: &Launcher, valores: &opcoes::Valores) -> Result<opcoes::Valores> {
    let _io = crate::settings_write(&state.settings_io).map_err(anyhow::Error::msg)?;
    let arquivo = arquivo_opcoes().context("Pasta do launcher desconhecida")?;
    opcoes::salvar(&arquivo, valores)
}

#[tauri::command]
pub fn rxvi_salvar_opcoes(state: State<'_, Launcher>, valores: opcoes::Valores) -> Reply<opcoes::Valores> {
    reply(salvar(&state, &valores))
}

/// The detected profile's values over the current ones, saved.
#[tauri::command]
pub async fn rxvi_aplicar_perfil(state: State<'_, Launcher>) -> Reply<opcoes::Valores> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let p = perfil::calcular(&hw::detectar());
        let mut v = valores_atuais();
        for r in p.recomendacoes {
            v.insert(r.chave.to_owned(), r.valor);
        }
        reply(salvar(&state, &v))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The defaults, then the detected profile's values.
#[tauri::command]
pub async fn rxvi_restaurar(state: State<'_, Launcher>) -> Reply<opcoes::Valores> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let p = perfil::calcular(&hw::detectar());
        let mut v = opcoes::padroes();
        for r in p.recomendacoes {
            v.insert(r.chave.to_owned(), r.valor);
        }
        reply(salvar(&state, &v))
    })
    .await
    .map_err(|e| e.to_string())?
}

// ------------------------------------------------------------ engine presets

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetMotor {
    id: &'static str,
    nome: &'static str,
    descricao: &'static str,
    chaves: Vec<(&'static str, &'static str)>,
}

/// The game's own engine settings (the `[untested]` page of the F10 menu)
/// the old `perfil_motor` wrote. Textures and the vehicles' LOD and texture
/// keys are never touched (they stay the game's).
pub fn presets() -> Vec<PresetMotor> {
    vec![
        PresetMotor {
            id: "desempenho",
            nome: "Desempenho (sombras e geometria leves)",
            descricao: "Sombras do sol e locais, ray tracing, BVH, grama, árvores, espelhos, partículas e água leves; texturas nativas. De dia corta milhares de draws (a sombra do sol é o que mais pesa).",
            chaves: vec![
                ("directional_shadow_quality", "low"), ("local_shadow_quality", "low"), ("world_height_shadow_quality", "0"),
                ("directional_screen_space_shadow_quality", "0"), ("shadow_particle_shadows", "off"), ("shadow_grass_shadows", "low"),
                ("shadow_long_shadows", "off"), ("shadow_soft_shadows", "low"), ("shadow_alpha_shadow_quality", "low"),
                ("rt_directional_shadows", "low"), ("rt_local_shadows", "low"), ("rt_lod_light_shadows", "off"), ("rt_dynamic_shadows", "off"),
                ("bvh_quality", "low"), ("lod_scale", "0.75"), ("small_cull_threshold", "1"), ("grass_lod", "0.5"), ("tree_quality", "low"),
                ("tree_tessellation_enabled", "off"), ("imposter_quality", "low"), ("vehicle_hd_count", "3"),
                ("mirror_quality", "low"), ("particle_quality", "low"), ("decal_quality", "low"), ("pom_quality", "low"),
                ("subsurface_scatter_quality", "low"), ("deepsurface_quality", "low"), ("fur_display_quality", "low"),
                ("hair_simulation_quality", "low"), ("volumetrics_quality", "low"), ("volumetrics_lighting_quality", "low"),
                ("water_quality", "low"), ("water_reflection_res_x", "512"), ("water_reflection_res_y", "512"),
                ("ssro_sample_count", "2"), ("lens_flares_screen_res_div_exponent", "2"), ("async_compute_enabled", "on"),
            ],
        },
        PresetMotor {
            id: "sombras",
            nome: "Só sombras leves",
            descricao: "Só as sombras e o ray tracing de sombra ficam leves: o que mais pesa de dia.",
            chaves: vec![
                ("directional_shadow_quality", "low"), ("local_shadow_quality", "low"), ("world_height_shadow_quality", "0"),
                ("shadow_particle_shadows", "off"), ("shadow_grass_shadows", "low"), ("shadow_long_shadows", "off"),
                ("rt_directional_shadows", "low"), ("rt_local_shadows", "low"), ("rt_lod_light_shadows", "off"), ("rt_dynamic_shadows", "off"),
                ("bvh_quality", "low"), ("async_compute_enabled", "on"),
            ],
        },
        PresetMotor {
            id: "equilibrado",
            nome: "Equilibrado",
            descricao: "Só os mais pesados: sombras locais, RT local, 4 carros em alto detalhe, espelhos e objetos pequenos.",
            chaves: vec![
                ("vehicle_hd_count", "4"), ("local_shadow_quality", "low"), ("rt_local_shadows", "low"), ("rt_lod_light_shadows", "off"),
                ("bvh_quality", "low"), ("small_cull_threshold", "1"), ("tree_tessellation_enabled", "off"),
                ("shadow_particle_shadows", "off"), ("mirror_quality", "low"), ("async_compute_enabled", "on"),
            ],
        },
        PresetMotor {
            id: "nativo",
            nome: "Nativo do jogo",
            descricao: "Tira todas as chaves da página Untested: o jogo volta aos valores dele (os do console).",
            chaves: Vec::new(),
        },
    ]
}

/// Keys of the F10 `[untested]` page a preset may remove ("nativo").
fn chaves_untested() -> Vec<&'static str> {
    crate::settings::SETTINGS
        .iter()
        .filter(|d| d.page == crate::settings::Page::Untested)
        .map(|d| d.key)
        .filter(|k| !matches!(*k, "vehicle_lod_bias" | "vehicle_max_texture_quality"))
        .collect()
}

fn aplicar_preset(dados: &Path, id: &str) -> Result<usize> {
    let p = presets().into_iter().find(|p| p.id == id).context("Preset desconhecido")?;
    let arquivo = dados.join(TITULO).join("settings.ini");
    let texto = std::fs::read_to_string(&arquivo).unwrap_or_default();
    // Saved once before the first preset, so the player can go back by hand.
    let copia = arquivo.with_extension("ini.antes-do-preset");
    if arquivo.is_file() && !copia.exists() {
        std::fs::copy(&arquivo, &copia).with_context(|| format!("Copiando {}", arquivo.display()))?;
    }
    let tirar: Vec<&str> = if p.chaves.is_empty() { chaves_untested() } else { Vec::new() };
    let mut linhas: Vec<String> = Vec::new();
    let mut feitos = std::collections::BTreeSet::new();
    for l in texto.trim_start_matches('\u{feff}').lines() {
        let chave = l.split_once('=').map(|(k, _)| k.trim()).filter(|k| !k.starts_with([';', '#', '[']));
        match chave {
            Some(k) if tirar.contains(&k) => continue,
            Some(k) => match p.chaves.iter().find(|(c, _)| *c == k) {
                Some((c, v)) => {
                    feitos.insert(*c);
                    linhas.push(format!("{c} = {v}"));
                }
                None => linhas.push(l.to_owned()),
            },
            None => linhas.push(l.to_owned()),
        }
    }
    let faltam: Vec<String> = p.chaves.iter().filter(|(c, _)| !feitos.contains(c)).map(|(c, v)| format!("{c} = {v}")).collect();
    if !faltam.is_empty() {
        let at = linhas.iter().position(|l| l.trim() == "[untested]");
        let at = match at {
            Some(i) => {
                let mut end = i + 1;
                while end < linhas.len() && !linhas[end].trim_start().starts_with('[') {
                    end += 1;
                }
                end
            }
            None => {
                linhas.push(String::new());
                linhas.push("[untested]".into());
                linhas.len()
            }
        };
        for (i, l) in faltam.into_iter().enumerate() {
            linhas.insert(at + i, l);
        }
    }
    std::fs::create_dir_all(arquivo.parent().context("Pasta de dados")?)?;
    std::fs::write(&arquivo, linhas.join("\r\n") + "\r\n").with_context(|| format!("Gravando {}", arquivo.display()))?;
    Ok(if p.chaves.is_empty() { tirar.len() } else { p.chaves.len() })
}

#[tauri::command]
pub fn rxvi_preset_motor(state: State<'_, Launcher>, dados: PathBuf, preset: String) -> Reply<usize> {
    let _io = crate::settings_write(&state.settings_io)?;
    if state.runner.busy() {
        return Err("Feche o jogo antes de aplicar um preset: o menu F10 grava o mesmo arquivo.".into());
    }
    reply(aplicar_preset(&dados, &preset))
}

// ------------------------------------------------------------- source build

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Compilacao {
    cargo: bool,
    fonte_valida: bool,
}

fn fonte_ok(pasta: &Path) -> bool {
    pasta.join("Cargo.toml").is_file() && pasta.join("ferramentas").join("compilar-pgo.cmd").is_file()
}

fn cargo_no_path() -> bool {
    #[cfg(windows)]
    {
        crate::platform::command("where").arg("cargo").output().is_ok_and(|o| o.status.success())
    }
    #[cfg(not(windows))]
    {
        Command::new("which").arg("cargo").output().is_ok_and(|o| o.status.success())
    }
}

#[tauri::command]
pub async fn rxvi_compilacao(pasta: PathBuf) -> Reply<Compilacao> {
    tauri::async_runtime::spawn_blocking(move || Ok(Compilacao { cargo: cargo_no_path(), fonte_valida: fonte_ok(&pasta) }))
        .await
        .map_err(|e| e.to_string())?
}

/// Runs one of the source tree's build scripts in its own console window.
#[tauri::command]
pub fn rxvi_ferramenta(pasta: PathBuf, nome: String) -> Reply<()> {
    reply((|| {
        ensure!(matches!(nome.as_str(), "compilar-pgo" | "compilar" | "compilar-tracy" | "preparar-ambiente"), "Ferramenta desconhecida");
        ensure!(fonte_ok(&pasta), "Escolha a pasta do código-fonte do RyujinXVI (a que tem Cargo.toml e ferramentas)");
        let script = pasta.join("ferramentas").join(format!("{nome}.cmd"));
        ensure!(script.is_file(), "Falta {}", script.display());
        #[cfg(windows)]
        {
            Command::new("cmd")
                .arg("/c")
                .arg("start")
                .arg(format!("RyujinXVI {nome}"))
                .arg("cmd")
                .arg("/k")
                .arg(&script)
                .current_dir(&pasta)
                .spawn()
                .context("Abrindo o console de compilação")?;
        }
        Ok(())
    })())
}
