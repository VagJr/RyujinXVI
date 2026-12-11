# RyujinXVI 1.0: abre o jogo pelo ryujinxvi.exe (o port) ou pelo vodka.exe oficial (para comparar),
# com as opcoes do opcoes.ini. Os dois usam o mesmo settings.ini de graficos e o mesmo cache de
# shaders, para a comparacao entre eles ser justa.
#   -Versao ryujinxvi : o port (padrao)       -Versao oficial : o vodka.exe 0.5.4 oficial
#   -Versao tracy     : o port com o profiler Tracy (compilar-tracy.cmd)
param([ValidateSet('ryujinxvi', 'oficial', 'tracy')][string]$Versao = 'ryujinxvi')
$ErrorActionPreference = 'Stop'
$kit = Split-Path -Parent $PSScriptRoot

# --- 1. Opcoes -------------------------------------------------------------------------------
$opt = @{
    pasta_do_jogo = ''; pasta_dados = '%LOCALAPPDATA%\RyujinXVI\dados'; pasta_cache = '%LOCALAPPDATA%\RyujinXVI\cache'
    console = 's'; frame_rate = 'jogo'; resolucao = 'jogo'; dlss_modelo = 'k'; graficos = 'manual'
    segurar_lod = 'sim'; instrucoes_amd = 'sim'; nomes_pipelines = 'nao'
    nucleos = 'todos'; nucleos_hibridos = 'nao'; prioridade_quadro = 'nao'; tradutores = 'auto'
    workers_pipelines = 'auto'; streaming = 'auto'; prioridade = 'alta'; energia = 'windows'
    cache_driver = 'manter'; juntar_copias = 'perto'; heap_scatter = 'nao'
    envio_peso = 'vodka'; envio_partes = 'vodka'; rt_rapido = 'nao'
    medir = 'nao'; medir_excecoes = 'nao'
}
# opcoes-deste-pc.ini (fora do git), se existir, vale no lugar do opcoes.ini.
$ini = Join-Path $kit 'opcoes-deste-pc.ini'
if (-not (Test-Path -LiteralPath $ini)) { $ini = Join-Path $kit 'opcoes.ini' }
Write-Host "opcoes: $ini"
foreach ($line in Get-Content -LiteralPath $ini -ErrorAction SilentlyContinue) {
    if ($line -match '^\s*([a-z_]+)\s*=\s*(.*?)\s*$') { $opt[$Matches[1]] = $Matches[2] }
}
# Caminho de uma opcao: variaveis do Windows (%LOCALAPPDATA%...) expandidas; relativo = dentro desta pasta.
# O emulador recusa dados e cache dentro de uma pasta de codigo-fonte (o repositorio clonado): por isso
# o padrao fica em %LOCALAPPDATA%\RyujinXVI.
function Pasta($valor) {
    $valor = [Environment]::ExpandEnvironmentVariables($valor)
    if ([IO.Path]::IsPathRooted($valor)) { $valor } else { Join-Path $kit $valor }
}

# --- 2. O jogo ---------------------------------------------------------------------------------
if (-not $opt['pasta_do_jogo']) { throw 'Preencha pasta_do_jogo no opcoes.ini (a pasta com game_scarlett_master.exe).' }
$title = Join-Path $opt['pasta_do_jogo'] 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $title)) { throw "jogo nao encontrado em $title" }
$tid = '7952987A'

# --- 3. Os arquivos do VODKA 0.5.4 oficial (runtimes, shaders de substituicao, vodka.exe) ------
$oficial = Join-Path $kit 'vodka-oficial'
if (-not (Test-Path -LiteralPath (Join-Path $oficial 'vodka.exe'))) {
    $zip = Join-Path $kit 'vodka-win64.zip'
    if (-not (Test-Path -LiteralPath $zip)) {
        throw 'Falta o vodka-win64.zip do VODKA 0.5.4 (https://github.com/skuza-oss/vodka/releases/tag/v0.5.4) nesta pasta.'
    }
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $zip).Hash.ToLowerInvariant()
    if ($hash -ne '390db9da2c6b7a8dfd61b92788b3648462d8c8716c157499d5423fb32dea4381') { throw "vodka-win64.zip com SHA-256 diferente do publicado no VODKA 0.5.4: $hash" }
    Write-Host 'Extraindo o VODKA 0.5.4 oficial (uma vez)...'
    Expand-Archive -LiteralPath $zip -DestinationPath $oficial -Force
}
if (-not (Test-Path -LiteralPath (Join-Path $oficial 'D3D12'))) {
    Write-Host 'Baixando os runtimes pelo script do VODKA (Agility SDK, DLSS, Streamline, MFG, FSR, SDL3; hashes conferidos por ele)...'
    Push-Location -LiteralPath $oficial
    try { & (Join-Path $oficial 'scripts\get-runtimes.ps1') -Components D3D12, DLSS, Streamline, MFG, FSR, SDL3 } finally { Pop-Location }
}
$app = @{ ryujinxvi = (Join-Path $kit 'app'); tracy = (Join-Path $kit 'app-tracy'); oficial = $oficial }[$Versao]
$exeName = if ($Versao -eq 'oficial') { 'vodka.exe' } else { 'ryujinxvi.exe' }
$exe = Join-Path $app $exeName
if (-not (Test-Path -LiteralPath $exe)) { throw "nao ha $exe (baixe o release do RyujinXVI ou rode compilar.cmd)" }
if ($Versao -ne 'oficial') {
    # Runtimes e arquivos do release ao lado do ryujinxvi.exe (so o que falta; o exe nao e trocado).
    Get-ChildItem -LiteralPath $oficial -Force | Where-Object { $_.Name -notin 'vodka.exe', 'vodka-launcher.exe' } | ForEach-Object {
        $to = Join-Path $app $_.Name
        if (-not (Test-Path -LiteralPath $to)) { Copy-Item -LiteralPath $_.FullName -Destination $to -Recurse }
    }
}

# --- 4. Dados e cache --------------------------------------------------------------------------
Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
$dados = Pasta $opt['pasta_dados']
$data = if ($Versao -eq 'oficial') { "$dados-oficial" } else { $dados }
$env:LARP_DATA_DIR = $data
$env:LARP_CACHE_DIR = Pasta $opt['pasta_cache']
New-Item -ItemType Directory -Force $env:LARP_DATA_DIR, $env:LARP_CACHE_DIR | Out-Null
$settings = Join-Path $data "$tid\settings.ini"
New-Item -ItemType Directory -Force (Split-Path -Parent $settings) | Out-Null
# Preset de graficos (config\graficos-*.ini) posto a cada inicio; manual = vale o que voce mudou no jogo.
$preset = Join-Path $kit "config\graficos-$($opt['graficos']).ini"
if ($opt['graficos'] -ne 'manual' -and (Test-Path -LiteralPath $preset)) {
    Copy-Item -LiteralPath $preset -Destination $settings -Force
    Write-Host "graficos: preset $($opt['graficos'])"
}
# O settings.ini mudado por ultimo (port ou oficial) vale para os dois: comparacao justa.
$outro = Join-Path $(if ($Versao -eq 'oficial') { $dados } else { "$dados-oficial" }) "$tid\settings.ini"
if ((Test-Path -LiteralPath $outro) -and (-not (Test-Path -LiteralPath $settings) -or
        (Get-Item -LiteralPath $outro).LastWriteTimeUtc -gt (Get-Item -LiteralPath $settings).LastWriteTimeUtc)) {
    Copy-Item -LiteralPath $outro -Destination $settings -Force
    Write-Host "settings.ini: usando o mais recente ($outro)"
}

# --- 5. Opcoes -> variaveis do emulador ---------------------------------------------------------
$consoleArg = if ($opt['console'] -eq 'x') { 'series-x' } else { 'series-s' }
if ($opt['frame_rate'] -match '^[0-9]+$') { $env:LARP_FRAME_RATE = $opt['frame_rate'] }
if ($opt['resolucao'] -match '^[0-9]{3,4}x[0-9]{3,4}$') { $env:LARP_RESOLUTION = $opt['resolucao'] }
$env:LARP_DLSS_PATH = Join-Path $app 'dlss'
$env:LARP_FSR_PATH = Join-Path $app 'fsr'
if ($opt['dlss_modelo'] -match '^[a-zA-Z]$') { $env:LARP_DLSS_PRESET = $opt['dlss_modelo'].ToUpperInvariant() }
if (Test-Path -LiteralPath (Join-Path $app 'streamline')) { $env:LARP_STREAMLINE_DIR = Join-Path $app 'streamline' }
$mfg = Join-Path $app 'mfg\MFGUnlocker.dll'
if ($env:LARP_STREAMLINE_DIR -and (Test-Path -LiteralPath $mfg)) {
    # Geracao de quadros DLSS em RTX 20/30 (o launcher do VODKA faz o mesmo).
    $env:LARP_MFG_UNLOCKER = $mfg
    $mfgIni = Join-Path $app 'RTX40MFG-UI.ini'
    if (-not (Test-Path -LiteralPath $mfgIni)) { Set-Content -LiteralPath $mfgIni -Value "[Overlay]`r`nFirstLaunchMenuShown=1" -Encoding ASCII }
}
$cores = @{ vodka = $null; todos = 'free'; console = 'title' }[$opt['nucleos']]
if ($cores) { $env:LARP_CORES = $cores }
if ($opt['streaming'] -match '^[0-9]+$') { $env:LARP_DSTORAGE_WORKERS = $opt['streaming'] }
if ($opt['tradutores'] -match '^[1-9][0-9]?$') { $env:LARP_THIN_THREADS = $opt['tradutores'] }
if ($opt['workers_pipelines'] -match '^[1-9][0-9]?$') { $env:LARP_IN_WORLD_PIPELINE_WORKERS = $opt['workers_pipelines'] }
if ($opt['cache_driver'] -eq 'manter') { $env:LARP_DRIVER_CACHE_TRIM = '0' }
$gap = @{ vodka = $null; perto = '4096'; longe = '8192' }[$opt['juntar_copias']]
if ($gap) { $env:LARP_HEAP_GAP = $gap }
if ($opt['heap_scatter'] -eq 'sim') { $env:LARP_HEAP_SCATTER = '1' }
if ($opt['envio_peso'] -match '^[0-9]+$') { $env:LARP_SEND_AS_PREPARED_MIN_WEIGHT = $opt['envio_peso'] }
if ($opt['envio_partes'] -match '^[23]$') { $env:LARP_SEND_AS_PREPARED_PARTS = $opt['envio_partes'] }
if ($opt['rt_rapido'] -eq 'sim') { $env:LARP_RT_FAST_TRACE = 'all' }
if ($opt['medir'] -eq 'sim') { $env:LARP_CARD_TIMES = '1' }
if ($opt['medir_excecoes'] -eq 'sim') { $env:LARP_CLZERO_STATS = '1' }
# So o port (o oficial ignora estas):
$env:LARP_LOD_HOLD = if ($opt['segurar_lod'] -eq 'sim') { '1' } else { '0' }
if ($opt['instrucoes_amd'] -eq 'sim') { $env:LARP_SSE4A_PATCH = '1'; $env:LARP_MWAITX_PATCH = '1'; $env:LARP_CLZERO_PATCH = '1'; $env:LARP_CLZERO_PTR_LOOP = '1' }
if ($opt['nucleos_hibridos'] -eq 'sim') { $env:LARP_OPT_HYBRID = '1' }
if ($opt['prioridade_quadro'] -eq 'sim') { $env:LARP_OPT_FRAME_PRIO = '1' }
if ($opt['nomes_pipelines'] -eq 'nao') { $env:LARP_OPT_PIPELINE_NAMES = '0' }
if ($Versao -eq 'tracy') { $env:LARP_TRACY_FINE = '1'; $env:LARP_CLZERO_STATS = '1' }

# --- 6. Log (a partida anterior vai para logs\historico) ---------------------------------------
$logs = Join-Path $kit 'logs'
New-Item -ItemType Directory -Force $logs | Out-Null
$log = Join-Path $logs "$Versao.log"
if (Test-Path -LiteralPath $log) {
    $hist = Join-Path $logs 'historico'
    New-Item -ItemType Directory -Force $hist | Out-Null
    $stamp = (Get-Item -LiteralPath $log).LastWriteTime.ToString('yyyyMMdd-HHmm')
    Move-Item -LiteralPath $log -Destination (Join-Path $hist "$Versao-$stamp.log") -Force
}

# --- 7. Energia (maxima: nucleos sem estacionar e no clock maximo; volta ao normal ao fechar) ---
$powerSaved = @()
if ($opt['energia'] -eq 'maxima') {
    $want = @{ PROCTHROTTLEMIN = 100; CPMINCORES = 100; PERFBOOSTMODE = 2 }
    foreach ($alias in @($want.Keys)) {
        try {
            $q = (powercfg /query SCHEME_CURRENT SUB_PROCESSOR $alias 2>$null) -join "`n"
            $hex = [regex]::Matches($q, '0x[0-9a-fA-F]{8}') | ForEach-Object { $_.Value }
            if ($hex.Count -ge 2) {
                $powerSaved += , @($alias, [Convert]::ToInt32($hex[$hex.Count - 2], 16))
                powercfg /setacvalueindex SCHEME_CURRENT SUB_PROCESSOR $alias $want[$alias] 2>$null | Out-Null
            }
        } catch { }
    }
    powercfg /setactive SCHEME_CURRENT 2>$null | Out-Null
}

# --- 8. Jogar ------------------------------------------------------------------------------------
Write-Host "RyujinXVI 1.0 | $Versao ($exeName) | $consoleArg | dados: $data"
Write-Host "log: $log"
Set-Location -LiteralPath $app
$args_ = @('run', "`"$title`"", '--execute', '--console', $consoleArg, '--', '-skipToIIS')
$p = Start-Process -FilePath $exe -ArgumentList $args_ -NoNewWindow -PassThru -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$class = @{ normal = 'Normal'; acima = 'AboveNormal'; alta = 'High' }[$opt['prioridade']]
if ($class) { try { $p.PriorityClass = $class } catch { } }
try { $p.WaitForExit() } finally {
    foreach ($saved in $powerSaved) { powercfg /setacvalueindex SCHEME_CURRENT SUB_PROCESSOR $saved[0] $saved[1] 2>$null | Out-Null }
    if ($powerSaved.Count -gt 0) { powercfg /setactive SCHEME_CURRENT 2>$null | Out-Null }
}
Get-Content -LiteralPath "$log.err" -ErrorAction SilentlyContinue | Add-Content -LiteralPath $log
Remove-Item -LiteralPath "$log.err" -ErrorAction SilentlyContinue
Write-Host "saiu com codigo $($p.ExitCode)"
exit $p.ExitCode
