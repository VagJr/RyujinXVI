// RyujinXVI page: the port's own controls in one place.
//
// - the game folder (folder or game_scarlett_master.exe);
// - the PC diagnostic and the profile for its processor and video card;
// - shader and pipeline preparation (warm-up before play);
// - the game's engine presets (the F10 Untested page in one click);
// - every core option of opcoes.ini, grouped, with help;
// - updates (automatic / ask / stay on this version, older versions);
// - building from source with PGO, for those who compile.
import { confirmAction } from '../confirm'
import { icons } from '../controls'
import { setNotice } from '../feedback'
import { changePath, pickPath } from '../paths'
import { el, isBusyProcess, renderFieldByKey, renderPathSettingRow } from '../render'
import { state } from '../state'
import { esc } from '../ui'
import { checkForUpdates, setUpdatePolicy, showPreviousVersions, updatePolicy, type UpdatePolicy } from '../updates'
import { type Page, views } from '../views'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { chatIcon, codeIcon, emPortugues, logoSvg, rx, rxh } from './rx'

import './page.css'

type Escolha = { valor: string, rotulo: string, rotuloEn: string }
type Opcao = {
  chave: string, grupo: string, rotulo: string, rotuloEn: string, ajuda: string, ajudaEn: string,
  padrao: string, escolhas: Escolha[], numero: [number, number] | null, unidade: string, hardware: boolean, avancada: boolean,
}
type Grupo = { id: string, titulo: string, tituloEn: string }
type Recomendacao = { chave: string, valor: string, motivo: string }
type Perfil = {
  id: string, classeCpu: string, classeGpu: string, resumo: string, medido: boolean,
  consoleSugerido: string, upscalerSugerido: string, recomendacoes: Recomendacao[], avisos: string[],
}
type Pc = {
  cpu: {
    fabricante: string, nome: string, nucleos: number, threads: number, nucleosRapidos: number, nucleosEficientes: number,
    smt: boolean, l2KbPorNucleoRapido: number, l3Kb: number[], avx2: boolean, avx512: boolean, sufixo: string, geracao: number,
    coreUltra: boolean, notebook: boolean,
  }
  gpu: { nome: string, fabricante: string, vendorId: number, vramMb: number, driver: string | null, familia: string }
  ramMb: number
  ramLivreMb: number
  windows: { versao: string, modoDesenvolvedor: boolean | null, hags: boolean | null, modoJogo: boolean | null }
}
type Preset = { id: string, nome: string, descricao: string, chaves: [string, string][] }
type Estado = {
  versao: string, repositorio: string, discord: string, arquivo: string, grupos: Grupo[], opcoes: Opcao[],
  valores: Record<string, string>, pc: Pc, perfil: Perfil, presets: Preset[],
}
type Compilacao = { cargo: boolean, fonteValida: boolean }

const GAME_EXE = 'game_scarlett_master.exe'
const SOURCE_KEY = 'rxvi.fonte'

let dados: Estado | null = null
let carregando = false
let erro = ''
let avancadas = false
let salvando: ReturnType<typeof setTimeout> | undefined
let pendentes: Record<string, string> = {}
let compilacao: Compilacao | null = null

function fonte(): string {
  try { return localStorage.getItem(SOURCE_KEY) ?? '' } catch { return '' }
}

async function carregar(force = false): Promise<void> {
  if (carregando || (dados && !force)) return
  carregando = true
  erro = ''
  try {
    dados = await invoke<Estado>('rxvi_estado')
  } catch (e) {
    erro = String(e)
  } finally {
    carregando = false
    if (state.tab === 'Ryujin') views.renderPane()
  }
  void verificarCompilacao()
}

async function verificarCompilacao(): Promise<void> {
  try {
    compilacao = await invoke<Compilacao>('rxvi_compilacao', { pasta: fonte() })
  } catch {
    compilacao = null
  }
  const box = el('rx-build-state')
  if (box) box.innerHTML = estadoCompilacao()
}

const gb = (mb: number) => mb ? (mb / 1024).toFixed(mb >= 10240 ? 0 : 1) + ' GB' : '—'
const yes = (v: boolean | null) => v == null ? '—' : v ? rx('Ligado', 'On') : rx('Desligado', 'Off')

function rotulo(o: Opcao): string { return emPortugues() ? o.rotulo : o.rotuloEn }
function ajuda(o: Opcao): string { return emPortugues() ? o.ajuda : o.ajudaEn }
function rotuloEscolha(c: Escolha): string { return emPortugues() ? c.rotulo : c.rotuloEn }

function valorTexto(o: Opcao, v: string): string {
  const c = o.escolhas.find(e => e.valor === v)
  return c ? rotuloEscolha(c) : v + (o.unidade ? ' ' + o.unidade : '')
}

// ------------------------------------------------------------------- header
function cabecalho(d: Estado | null): string {
  return `<section class="rx-hero">
    <div class="rx-hero-brand">${logoSvg(64)}
      <div>
        <h2 class="rx-hero-title">Ryujin<span>XVI</span></h2>
        <p class="rx-hero-sub">${rxh('Port de compatibilidade · motor VODKA 0.7.3 + núcleo RyujinXVI', 'Compatibility port · VODKA 0.7.3 engine + RyujinXVI core')}${d ? ` · <bdi dir="ltr">v${esc(d.versao)}</bdi>` : ''}</p>
      </div>
    </div>
    <div class="rx-hero-actions">
      <button type="button" class="btn sm rx-discord" data-action="open-link" data-link="discord">${chatIcon}<span>Discord</span></button>
      <button type="button" class="btn sm" data-action="open-link" data-link="github">${codeIcon}<span>GitHub</span></button>
      <button type="button" class="btn sm" data-action="open-link" data-link="docs">${icons.info}<span>${rxh('Guia', 'Guide')}</span></button>
    </div>
  </section>`
}

// ---------------------------------------------------------------- game path
function cartaoJogo(): string {
  return `<section class="card rx-card">
    <div class="card-head"><h2 class="card-title">${rxh('Jogo', 'Game')}</h2>
      <button type="button" class="btn sm primary" data-rx="exe">${icons.folder}<span>${rxh('Escolher o executável do jogo', 'Choose the game executable')}</span></button>
    </div>
    <div class="rx-card-body">
      <p class="rx-help">${rxh('Escolha a pasta do jogo ou o próprio {0}. O RyujinXVI não traz nenhum arquivo do jogo: use a sua cópia.', 'Choose the game folder or {0} itself. RyujinXVI ships no game files: use your own copy.', GAME_EXE)}</p>
      ${renderPathSettingRow('gameDir')}
      ${renderPathSettingRow('dataDir')}
      ${renderPathSettingRow('cacheDir')}
    </div>
  </section>`
}

// ------------------------------------------------------------------- the PC
function cartaoPc(d: Estado): string {
  const { cpu, gpu } = d.pc
  const p = d.perfil
  const l3 = cpu.l3Kb.length ? cpu.l3Kb.map(k => (k / 1024).toFixed(0) + ' MB').join(' + ') : '—'
  const fatos: [string, string][] = [
    [rx('Processador', 'Processor'), cpu.nome || cpu.fabricante || '—'],
    [rx('Núcleos', 'Cores'), cpu.nucleosEficientes
      ? rx('{0} P + {1} E · {2} threads', '{0} P + {1} E · {2} threads', cpu.nucleosRapidos, cpu.nucleosEficientes, cpu.threads)
      : rx('{0} núcleos · {1} threads', '{0} cores · {1} threads', cpu.nucleos, cpu.threads)],
    [rx('Cache', 'Cache'), `L2 ${cpu.l2KbPorNucleoRapido ? (cpu.l2KbPorNucleoRapido >= 1024 ? (cpu.l2KbPorNucleoRapido / 1024).toFixed(2).replace(/\.?0+$/, '') + ' MB' : cpu.l2KbPorNucleoRapido + ' KB') : '—'} · L3 ${l3}`],
    [rx('Modelo', 'Model'), [cpu.sufixo && rx('sufixo {0}', 'suffix {0}', cpu.sufixo), cpu.geracao && rx('geração {0}', 'generation {0}', cpu.geracao), cpu.notebook && rx('notebook', 'laptop'), cpu.avx2 ? 'AVX2' : rx('sem AVX2', 'no AVX2'), cpu.avx512 && 'AVX-512'].filter(Boolean).join(' · ') || '—'],
    [rx('Placa de vídeo', 'Video card'), `${gpu.nome || '—'}${gpu.vramMb ? ' · ' + gb(gpu.vramMb) : ''}`],
    [rx('Driver', 'Driver'), gpu.driver ?? '—'],
    [rx('Memória', 'Memory'), rx('{0} ({1} livres)', '{0} ({1} free)', gb(d.pc.ramMb), gb(d.pc.ramLivreMb))],
    ['Windows', `${d.pc.windows.versao} · ${rx('Modo Desenvolvedor', 'Developer Mode')} ${yes(d.pc.windows.modoDesenvolvedor)} · HAGS ${yes(d.pc.windows.hags)}`],
  ]
  const diffs = p.recomendacoes.filter(r => (d.valores[r.chave] ?? '') !== r.valor).length
  return `<section class="card rx-card">
    <div class="card-head">
      <div class="card-head-left"><h2 class="card-title">${rxh('Seu PC e o perfil dele', 'Your PC and its profile')}</h2>
        <span class="rx-badge ${p.medido ? 'ok' : 'derived'}">${p.medido ? rxh('perfil medido', 'measured profile') : rxh('perfil derivado', 'derived profile')}</span>
        <code class="rx-id">${esc(p.id)}</code></div>
      <div class="rx-row-actions">
        <button type="button" class="btn sm" data-rx="reanalisar">${icons.refresh}<span>${rxh('Analisar de novo', 'Analyze again')}</span></button>
        <button type="button" class="btn sm primary" data-rx="perfil"${diffs ? '' : ' disabled'}>${rxh('Aplicar perfil deste PC ({0})', 'Apply this PC\'s profile ({0})', diffs)}</button>
      </div>
    </div>
    <div class="rx-card-body">
      <dl class="rx-facts">${fatos.map(([k, v]) => `<div><dt>${esc(k)}</dt><dd>${esc(String(v))}</dd></div>`).join('')}</dl>
      <p class="rx-class"><strong>${esc(p.classeCpu)}</strong> · <strong>${esc(p.classeGpu)}</strong></p>
      <p class="rx-help">${esc(p.resumo)} ${rxh('Console sugerido: {0}. Upscaler sugerido: {1}.', 'Suggested console: {0}. Suggested upscaler: {1}.', p.consoleSugerido === 'series-x' ? 'Series X' : 'Series S', p.upscalerSugerido.toUpperCase())}</p>
      ${p.avisos.length ? `<ul class="rx-warnings">${p.avisos.map(a => `<li>${esc(a)}</li>`).join('')}</ul>` : ''}
      <details class="rx-recs"${diffs ? ' open' : ''}>
        <summary>${rxh('O que o perfil ajusta neste PC ({0} opções, {1} diferentes do atual)', 'What the profile sets on this PC ({0} options, {1} differ from now)', p.recomendacoes.length, diffs)}</summary>
        <table class="rx-table"><thead><tr><th>${rxh('Opção', 'Option')}</th><th>${rxh('Agora', 'Now')}</th><th>${rxh('Perfil', 'Profile')}</th><th>${rxh('Por quê', 'Why')}</th></tr></thead><tbody>
        ${p.recomendacoes.map(r => {
          const o = d.opcoes.find(x => x.chave === r.chave)
          const now = d.valores[r.chave] ?? ''
          return `<tr class="${now === r.valor ? '' : 'rx-diff'}"><td>${esc(o ? rotulo(o) : r.chave)}<br><code>${esc(r.chave)}</code></td>
            <td>${esc(o ? valorTexto(o, now) : now)}</td><td>${esc(o ? valorTexto(o, r.valor) : r.valor)}</td><td>${esc(r.motivo)}</td></tr>`
        }).join('')}
        </tbody></table>
      </details>
    </div>
  </section>`
}

// ------------------------------------------------------------------ shaders
function cartaoShaders(): string {
  const busy = isBusyProcess() || state.updateInstalling
  return `<section class="card rx-card">
    <div class="card-head"><h2 class="card-title">${rxh('Shaders e pipelines', 'Shaders and pipelines')}</h2>
      <div class="rx-row-actions">
        <button type="button" class="btn sm" data-rx="preparar"${busy ? ' disabled' : ''}>${icons.refresh}<span>${rxh('Preparar agora', 'Prepare now')}</span></button>
        <button type="button" class="btn sm primary" data-rx="preparar-jogar"${busy ? ' disabled' : ''}>${icons.play}<span>${rxh('Preparar e jogar', 'Prepare and play')}</span></button>
      </div>
    </div>
    <div class="rx-card-body">
      <p class="rx-help">${rxh(
        'A preparação traduz os shaders do jogo para o PC (DXIL), compila as pipelines e deixa o cache do driver aquecido antes de jogar: menos travadas na primeira vez em cada lugar. Completa prepara tudo; Equilibrada usa o que você já jogou; Rápida economiza tempo. Faça de novo depois de trocar o driver de vídeo ou de atualizar o RyujinXVI.',
        'Preparation translates the game\'s shaders (DXIL), compiles pipelines and warms the driver cache before playing: fewer first-visit stutters. Full prepares everything; Balanced uses your play history; Fast saves time. Run it again after a driver change or a RyujinXVI update.')}</p>
      ${renderFieldByKey('prepareMode')}
    </div>
  </section>`
}

// ------------------------------------------------------------ engine presets
function cartaoPresets(d: Estado): string {
  return `<section class="card rx-card">
    <div class="card-head"><h2 class="card-title">${rxh('Presets do motor do jogo', 'Game engine presets')}</h2>
      <button type="button" class="btn sm" data-rx="f10">${icons.settings}<span>${rxh('Todas as configurações do F10', 'All F10 settings')}</span></button>
    </div>
    <div class="rx-card-body">
      <p class="rx-help">${rxh(
        'Escreve no settings.ini as configurações internas do jogo (a página Untested do F10) de uma vez. Texturas e o detalhe dos carros nunca mudam. A primeira vez guarda uma cópia (settings.ini.antes-do-preset). Tudo o que você muda no F10 ou aqui fica salvo para as próximas aberturas.',
        'Writes the game\'s internal settings (the F10 Untested page) to settings.ini at once. Textures and vehicle detail never change. The first time a copy is kept. Everything you change in F10 or here is saved for later sessions.')}</p>
      <div class="rx-presets">${d.presets.map(p => `<button type="button" class="rx-preset" data-rx="preset" data-preset="${esc(p.id)}">
        <strong>${esc(p.nome)}</strong><small>${esc(p.descricao)}</small>
        <em>${p.chaves.length ? rxh('{0} configurações', '{0} settings', p.chaves.length) : rxh('volta ao padrão do jogo', 'back to the game default')}</em></button>`).join('')}</div>
    </div>
  </section>`
}

// ------------------------------------------------------------- core options
function controle(o: Opcao, v: string): string {
  const id = 'rx-op-' + o.chave
  const escolhas = o.escolhas.map(c => `<option value="${esc(c.valor)}"${c.valor === v ? ' selected' : ''}>${esc(rotuloEscolha(c))}</option>`).join('')
  if (!o.numero) {
    return `<div class="select-wrap"><select class="select-native" id="${id}" data-rx-op="${esc(o.chave)}">${escolhas}</select><span class="select-chevron">${icons.chevron}</span></div>`
  }
  const numero = /^-?\d+$/.test(v)
  const [min, max] = o.numero
  const campo = `<input class="input rx-num" type="number" min="${min}" max="${max}" step="1" id="${id}" data-rx-op="${esc(o.chave)}" value="${numero ? esc(v) : ''}" placeholder="${min}–${max}">`
  if (!o.escolhas.length) return `<div class="rx-num-wrap">${campo}<span>${esc(o.unidade)}</span></div>`
  return `<div class="rx-num-wrap"><div class="select-wrap"><select class="select-native" data-rx-mode="${esc(o.chave)}">${escolhas}
      <option value="__numero"${numero ? ' selected' : ''}>${rxh('Número', 'Number')}</option></select><span class="select-chevron">${icons.chevron}</span></div>
      ${numero ? campo : ''}${numero ? `<span>${esc(o.unidade)}</span>` : ''}</div>`
}

function cartaoOpcoes(d: Estado): string {
  const grupos = d.grupos.map(g => {
    const linhas = d.opcoes.filter(o => o.grupo === g.id && (avancadas || !o.avancada))
    if (!linhas.length) return ''
    return `<div class="rx-group"><h3>${esc(emPortugues() ? g.titulo : g.tituloEn)}</h3>
      ${linhas.map(o => {
        const v = d.valores[o.chave] ?? o.padrao
        const mudou = v !== o.padrao
        return `<div class="setting-row rx-op${mudou ? ' rx-changed' : ''}" data-row-key="rx-${esc(o.chave)}">
          <div class="setting-info">
            <label class="setting-label" for="rx-op-${esc(o.chave)}">${esc(rotulo(o))}${o.hardware ? ` <span class="rx-tag">${rxh('perfil', 'profile')}</span>` : ''}</label>
            <p class="setting-desc">${esc(ajuda(o))} <code>${esc(o.chave)}</code>${mudou ? ` · ${rxh('padrão: {0}', 'default: {0}', valorTexto(o, o.padrao))}` : ''}</p>
          </div>
          <div class="setting-control">${controle(o, v)}</div>
        </div>`
      }).join('')}
    </div>`
  }).join('')
  return `<section class="card rx-card">
    <div class="card-head"><div class="card-head-left"><h2 class="card-title">${rxh('Opções do núcleo (opcoes.ini)', 'Core options (opcoes.ini)')}</h2>
      <span class="rx-saved" id="rx-saved" aria-live="polite"></span></div>
      <div class="rx-row-actions">
        <label class="rx-switch"><input type="checkbox" data-rx="avancadas"${avancadas ? ' checked' : ''}> ${rxh('Mostrar avançadas', 'Show advanced')}</label>
        <button type="button" class="btn sm" data-rx="restaurar">${rxh('Padrão + perfil deste PC', 'Defaults + this PC\'s profile')}</button>
      </div>
    </div>
    <div class="rx-card-body">
      <p class="rx-help">${rxh('Valem a partir da próxima vez que o jogo abrir. Salvo em {0} (pode editar à mão; os comentários são mantidos).', 'Applied the next time the game starts. Saved to {0} (hand edits and comments are kept).', d.arquivo)}</p>
      ${grupos}
    </div>
  </section>`
}

// ------------------------------------------------------------------ updates
function cartaoAtualizacoes(d: Estado): string {
  const policy = updatePolicy()
  const opcao = (v: UpdatePolicy, pt: string, en: string, dpt: string, den: string) => `<label class="rx-radio">
    <input type="radio" name="rx-policy" value="${v}" data-rx="politica"${policy === v ? ' checked' : ''}>
    <span><strong>${rxh(pt, en)}</strong><small>${rxh(dpt, den)}</small></span></label>`
  return `<section class="card rx-card">
    <div class="card-head"><h2 class="card-title">${rxh('Atualizações', 'Updates')}</h2>
      <div class="rx-row-actions">
        <button type="button" class="btn sm" data-rx="checar">${icons.refresh}<span>${rxh('Procurar agora', 'Check now')}</span></button>
        <button type="button" class="btn sm" data-rx="versoes">${icons.revert}<span>${rxh('Versões anteriores', 'Older versions')}</span></button>
      </div>
    </div>
    <div class="rx-card-body">
      <p class="rx-help">${rxh('Fonte: as versões publicadas em github.com/{0}. Cada download é conferido pelo SHA-256 da versão; saves, configurações e cache de shaders ficam.', 'Source: releases at github.com/{0}. Every download is checked against the release SHA-256; saves, settings and shader cache are kept.', d.repositorio)}</p>
      <div class="rx-radios">
        ${opcao('automatica', 'Automática', 'Automatic', 'Ao abrir, se houver versão nova, instala e reinicia o launcher.', 'On start, installs a new version and restarts the launcher.')}
        ${opcao('perguntar', 'Perguntar', 'Ask', 'Mostra o aviso e espera você clicar em Atualizar.', 'Shows the notice and waits for you.')}
        ${opcao('fixar', 'Ficar nesta versão', 'Stay on this version', 'Não atualiza sozinho. Escolher uma versão anterior liga esta opção.', 'Never updates by itself. Rolling back turns this on.')}
      </div>
    </div>
  </section>`
}

// ------------------------------------------------------------ source + PGO
function estadoCompilacao(): string {
  const pasta = fonte()
  if (!compilacao) return rxh('Verificando…', 'Checking…')
  const linhas = [
    compilacao.cargo ? rxh('Rust (cargo) encontrado.', 'Rust (cargo) found.') : rxh('Rust (cargo) não encontrado: instale pelo rustup.rs.', 'Rust (cargo) not found: install it from rustup.rs.'),
    !pasta ? rxh('Escolha a pasta do código-fonte (clone do repositório).', 'Choose the source folder (a clone of the repository).')
      : compilacao.fonteValida ? rxh('Código-fonte válido.', 'Source folder is valid.') : rxh('Essa pasta não tem Cargo.toml e ferramentas\\compilar-pgo.cmd.', 'That folder has no Cargo.toml and ferramentas\\compilar-pgo.cmd.'),
  ]
  return linhas.map(l => `<span>${l}</span>`).join('')
}

function cartaoCompilar(): string {
  const pronto = compilacao?.cargo && compilacao.fonteValida
  return `<section class="card rx-card">
    <div class="card-head"><h2 class="card-title">${rxh('Compilar do código-fonte (PGO)', 'Build from source (PGO)')}</h2>
      <button type="button" class="btn sm" data-action="open-link" data-link="docs-compilar">${rxh('Guia de compilação', 'Build guide')}</button>
    </div>
    <div class="rx-card-body">
      <p class="rx-help">${rxh(
        'As versões publicadas já saem compiladas com PGO (otimização guiada por perfil: o compilador reorganiza o código pelo que o jogo realmente executa). Para quem compila: escolha a pasta do clone e rode a compilação PGO — ela compila uma versão instrumentada, abre o jogo para você jogar uns minutos (é a medição), junta o perfil e compila a versão final otimizada para o seu processador.',
        'Published releases are already built with PGO (profile-guided optimization). For those who compile: choose your clone and run the PGO build — it builds an instrumented version, opens the game for a few minutes of play (the measurement), merges the profile and builds the final optimized version for your processor.')}</p>
      <div class="rx-source">
        <input class="input" dir="ltr" id="rx-source" value="${esc(fonte())}" placeholder="C:\\RyujinXVI" spellcheck="false">
        <button type="button" class="btn sm" data-rx="fonte">${icons.folder}<span>${rxh('Escolher', 'Choose')}</span></button>
      </div>
      <p class="rx-build-state" id="rx-build-state">${estadoCompilacao()}</p>
      <div class="rx-row-actions">
        <button type="button" class="btn sm" data-rx="ferramenta" data-nome="preparar-ambiente"${compilacao?.fonteValida ? '' : ' disabled'}>${rxh('Preparar ambiente', 'Prepare toolchain')}</button>
        <button type="button" class="btn sm" data-rx="ferramenta" data-nome="compilar"${pronto ? '' : ' disabled'}>${rxh('Compilar (normal)', 'Build (normal)')}</button>
        <button type="button" class="btn sm primary" data-rx="ferramenta" data-nome="compilar-pgo"${pronto ? '' : ' disabled'}>${rxh('Compilar com PGO', 'Build with PGO')}</button>
        <button type="button" class="btn sm" data-rx="ferramenta" data-nome="compilar-tracy"${pronto ? '' : ' disabled'}>${rxh('Compilar com Tracy (medição)', 'Build with Tracy (profiling)')}</button>
      </div>
    </div>
  </section>`
}

function render(): string {
  if (!dados) {
    return `<div class="rx-stack">${cabecalho(null)}${cartaoJogo()}
      <section class="card rx-card"><div class="rx-card-body">${carregando || !erro
        ? rxh('Analisando o processador, a placa de vídeo e a memória…', 'Analyzing processor, video card and memory…')
        : rxh('Não consegui ler o estado: {0}', 'Could not read the state: {0}', erro)}</div></section></div>`
  }
  return `<div class="rx-stack">
    ${cabecalho(dados)}
    ${cartaoJogo()}
    ${cartaoPc(dados)}
    ${cartaoShaders()}
    ${cartaoPresets(dados)}
    ${cartaoOpcoes(dados)}
    ${cartaoAtualizacoes(dados)}
    ${cartaoCompilar()}
  </div>`
}

function marcarSalvo(texto: string): void {
  const s = el('rx-saved')
  if (s) s.textContent = texto
}

function agendarSalvar(chave: string, valor: string): void {
  if (!dados) return
  pendentes[chave] = valor
  dados.valores[chave] = valor
  marcarSalvo(rx('Salvando…', 'Saving…'))
  clearTimeout(salvando)
  salvando = setTimeout(async () => {
    const valores = { ...dados!.valores, ...pendentes }
    pendentes = {}
    try {
      dados!.valores = await invoke<Record<string, string>>('rxvi_salvar_opcoes', { valores })
      marcarSalvo(rx('Salvo', 'Saved'))
    } catch (e) {
      setNotice(String(e), true)
      marcarSalvo('')
    }
  }, 350)
}

async function escolherExe(): Promise<void> {
  const chosen = await open({
    title: rx('Escolha o {0}', 'Choose {0}', GAME_EXE),
    multiple: false,
    directory: false,
    defaultPath: state.config.paths.gameDir || undefined,
    filters: [{ name: GAME_EXE, extensions: ['exe'] }],
  })
  if (typeof chosen !== 'string') return
  const name = chosen.split(/[\\/]/).pop() ?? ''
  if (name.toLowerCase() !== GAME_EXE) {
    setNotice(rx('Esse não é o {0}. Escolha o executável do jogo (ou a pasta dele).', 'That is not {0}. Choose the game executable (or its folder).', GAME_EXE), true)
    return
  }
  const pasta = chosen.slice(0, chosen.length - name.length).replace(/[\\/]+$/, '')
  if (await changePath('gameDir', pasta)) setNotice(rx('Pasta do jogo: {0}', 'Game folder: {0}', pasta))
  views.renderPane()
}

async function acao(nome: string, alvo: HTMLElement): Promise<void> {
  switch (nome) {
    case 'exe':
      await escolherExe()
      break
    case 'reanalisar':
      dados = null
      await carregar(true)
      break
    case 'perfil':
    case 'restaurar': {
      try {
        const valores = await invoke<Record<string, string>>(nome === 'perfil' ? 'rxvi_aplicar_perfil' : 'rxvi_restaurar')
        if (dados) dados.valores = valores
        setNotice(nome === 'perfil' ? rx('Perfil deste PC aplicado. Vale na próxima vez que o jogo abrir.', 'This PC\'s profile applied. It takes effect next game start.')
          : rx('Opções de volta ao padrão, com o perfil deste PC.', 'Options back to defaults with this PC\'s profile.'))
        views.renderPane()
      } catch (e) { setNotice(String(e), true) }
      break
    }
    case 'preparar':
    case 'preparar-jogar': {
      const { launchProcess } = await import('../shell')
      await launchProcess('shaders', nome === 'preparar-jogar')
      break
    }
    case 'f10': {
      const { selectTab } = await import('../shell')
      selectTab('Settings')
      break
    }
    case 'preset': {
      const id = alvo.dataset.preset ?? ''
      const p = dados?.presets.find(x => x.id === id)
      if (!p || !state.config.paths.dataDir) return
      const ok = await confirmAction(rx('Aplicar "{0}"?', 'Apply "{0}"?', p.nome),
        `<p>${rxh('As configurações deste preset vão para o settings.ini do jogo. Você pode mudar qualquer uma depois no F10 ou em Configurações.', 'This preset\'s settings go to the game\'s settings.ini. You can change any of them later in F10 or Settings.')}</p>`,
        rx('Aplicar', 'Apply'))
      if (!ok) return
      try {
        const n = await invoke<number>('rxvi_preset_motor', { dados: state.config.paths.dataDir, preset: id })
        setNotice(rx('{0}: {1} configurações gravadas no settings.ini.', '{0}: {1} settings written to settings.ini.', p.nome, n))
      } catch (e) { setNotice(String(e), true) }
      break
    }
    case 'checar':
      await checkForUpdates(true)
      break
    case 'versoes':
      await showPreviousVersions()
      break
    case 'fonte': {
      const chosen = await open({ title: rx('Pasta do código-fonte do RyujinXVI', 'RyujinXVI source folder'), directory: true, multiple: false, defaultPath: fonte() || undefined })
      if (typeof chosen !== 'string') return
      try { localStorage.setItem('rxvi.fonte', chosen) } catch { /* session only */ }
      compilacao = null
      views.renderPane()
      await verificarCompilacao()
      views.renderPane()
      break
    }
    case 'ferramenta':
      try {
        await invoke('rxvi_ferramenta', { pasta: fonte(), nome: alvo.dataset.nome ?? '' })
        setNotice(rx('A compilação abriu numa janela própria. Siga as instruções dela.', 'The build opened in its own window. Follow its instructions.'))
      } catch (e) { setNotice(String(e), true) }
      break
  }
}

function mounted(): void {
  void carregar()
  const pane = el('pane')
  if (!pane || pane.dataset.rxBound) return
  pane.dataset.rxBound = '1'
  pane.addEventListener('click', event => {
    if (state.tab !== 'Ryujin') return
    const alvo = (event.target as Element).closest<HTMLElement>('[data-rx]')
    if (!alvo || alvo instanceof HTMLInputElement) return
    void acao(alvo.dataset.rx ?? '', alvo)
  })
  pane.addEventListener('change', event => {
    if (state.tab !== 'Ryujin' || !dados) return
    const alvo = event.target as HTMLInputElement | HTMLSelectElement
    if (alvo.dataset.rx === 'avancadas') {
      avancadas = (alvo as HTMLInputElement).checked
      views.renderPane()
      return
    }
    if (alvo.dataset.rx === 'politica') {
      setUpdatePolicy(alvo.value as UpdatePolicy)
      setNotice(rx('Atualizações: {0}', 'Updates: {0}', (alvo.closest('label')?.querySelector('strong')?.textContent ?? '')))
      return
    }
    if (alvo.id === 'rx-source') {
      try { localStorage.setItem('rxvi.fonte', alvo.value.trim()) } catch { /* session only */ }
      void verificarCompilacao()
      return
    }
    const modo = alvo.dataset.rxMode
    if (modo) {
      const o = dados.opcoes.find(x => x.chave === modo)
      if (!o) return
      if (alvo.value === '__numero') {
        agendarSalvar(modo, String(o.numero?.[0] ?? 0))
      } else {
        agendarSalvar(modo, alvo.value)
      }
      views.renderPane()
      return
    }
    const chave = alvo.dataset.rxOp
    if (!chave) return
    const o = dados.opcoes.find(x => x.chave === chave)
    if (!o) return
    let valor = alvo.value.trim()
    if (o.numero && alvo instanceof HTMLInputElement) {
      const n = Math.round(Number(valor))
      if (!Number.isFinite(n) || valor === '') return
      valor = String(Math.min(o.numero[1], Math.max(o.numero[0], n)))
      alvo.value = valor
    }
    agendarSalvar(chave, valor)
    alvo.closest('.rx-op')?.classList.toggle('rx-changed', valor !== o.padrao)
  })
}

/** Reads the state again (after a profile, a path or a language change). */
export function refreshRyujin(): void {
  void carregar(true)
}

export const ryujinPage: Page = { render, mounted }

// Kept for the shell's quick links: pick the game folder from anywhere.
export const pickGameFolder = () => pickPath('gameDir')
