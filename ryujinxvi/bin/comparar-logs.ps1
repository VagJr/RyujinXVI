# RyujinXVI: compara as ultimas partidas (port e oficial) na MESMA quantidade de draws por quadro.
# O fps depende muito do lugar do mapa (3 mil draws num canto, 9 mil no centro): comparar o fps
# medio de duas partidas engana. Aqui cada faixa de draws e comparada com ela mesma.
$ErrorActionPreference = 'Continue'
$here = Split-Path -Parent $PSScriptRoot
$out = Join-Path $here 'logs\comparacao.txt'
$logs = @()
$hist = @(Get-ChildItem -LiteralPath (Join-Path $here 'logs\historico') -Filter '*.log' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | Select-Object -Last 8)
foreach ($f in $hist) { $logs += @{ nome = ($f.BaseName -replace '^(\w+)-.*$', '$1'); arq = $f.FullName } }
foreach ($v in 'ryujinxvi', 'oficial') {
    foreach ($ext in '.log', '.log.err') { $logs += @{ nome = $v; arq = Join-Path $here "logs\$v$ext" } }
}
$esc = [char]27
$sessoes = @()
foreach ($l in $logs) {
    if (-not (Test-Path -LiteralPath $l.arq)) { continue }
    $cur = $null; $graf = $null; $doArq = @(); $menus = 0
    $fs = [System.IO.File]::Open($l.arq, 'Open', 'Read', 'ReadWrite'); $sr = New-Object System.IO.StreamReader($fs)
    while ($null -ne ($line = $sr.ReadLine())) {
        $line = $line -replace "$esc\[[0-9;]*m", ''
        if ($line -match 'build build="(?:VODKA|RYUJINXVI)-BUILD-ID:([^;"]+)') {
            $cur = [pscustomobject]@{ nome = $l.nome; build = $Matches[1]; t = [datetime]::MinValue; inicio = ''; nucleos = '?'; graficos = '?'; chaves = New-Object System.Collections.Generic.List[string]; menu = 0; travadas = 0; p95 = New-Object System.Collections.Generic.List[double]; ini = $null; fim = $null; pontos = New-Object System.Collections.Generic.List[object] }
            if ($line -match '(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)') {
                $cur.t = [datetime]::ParseExact($Matches[1], 'yyyy-MM-ddTHH:mm:ss', [cultureinfo]::InvariantCulture, 'AssumeUniversal').ToLocalTime()
                $cur.inicio = $cur.t.ToString('dd/MM HH:mm')
            }
            $sessoes += $cur; $doArq += $cur
            continue
        }
        if ($line -match 'options set: (.*)') {
            $o = $Matches[1]
            $g = @()
            foreach ($k in 'upscaler_mode', 'frame_generation', 'draw_scale', 'lod_scale', 'directional_shadow_quality') {
                if ($o -match "$k=([^,;]+)") { $g += "$k=$($Matches[1])" }
            }
            $graf = if ($g) { $g -join ' ' } else { 'padrao do jogo' }
            if ($cur) { $cur.graficos = $graf }
            continue
        }
        if ($line -match '^settings\s+menu:' -and $line -notmatch 'menu: desired_fps') { $menus++; if ($cur) { $cur.menu++ }; continue }
        if (-not $cur) { continue }
        if ($line -match 'LARP_SSE4A_PATCH=1\)') { $cur.chaves.Add('amd') }
        elseif ($line -match 'hybrid cores: translators') { $cur.chaves.Add('hibridos') }
        elseif ($line -match 'frame path: the title') { $cur.chaves.Add('prio-quadro') }
        elseif ($line -match 'lod hold: the LOD scale') { $cur.chaves.Add('lod') }
        elseif ($line -match 'heap scatter: compute shader ready') { $cur.chaves.Add('scatter') }
        elseif ($line -match 'LARP_OPT_HEAP_PASS\)') { $cur.chaves.Add('passe-heap') }
        elseif ($line -match 'in_world_cap=(\d+)') { if ($Matches[1] -ne '2') { $cur.chaves.Add("pipelines $($Matches[1])") } }
        elseif ($line -match 'driver shader cache \(LARP_DRIVER_CACHE_TRIM\), look 1 ') { $cur.chaves.Add('trim-cache') }
        elseif ($line -match 'pipeline: stall on draw/dispatch') { $cur.travadas++ }
        elseif ($line -match 'times between presents over \d+ frames: .*?95th percentile ([0-9.]+)') { $cur.p95.Add([double]::Parse($Matches[1], [cultureinfo]::InvariantCulture)) }
        elseif ($line -match 'send as prepared: .*') { if ($line -match 'min_weight=(\d+)') { $w = $Matches[1] }; if ($line -match 'parts=(\d+)') { $cur.chaves.Add("envio $w/$($Matches[1])") } }
        if ($line -match 'thread placement: LARP_CORES=free') { $cur.nucleos = 'todos' }
        elseif ($line -match "thread placement: the title's threads .* bound to the host's better cores") { $cur.nucleos = 'vodka (P)' }
        elseif ($line -match 'host: ([0-9.]+) fps, ([0-9.]+) ms/frame \(([0-9.]+) ms preparing.*?\), (\d+) draws/frame') {
            $d = [int]$Matches[4]
            if ($d -ge 1500) { $cur.pontos.Add(@{ d = $d; ms = [double]::Parse($Matches[2], [cultureinfo]::InvariantCulture); prep = [double]::Parse($Matches[3], [cultureinfo]::InvariantCulture) }) }
            if ($d -ge 1500 -and $line -match '(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)') { $t = [datetime]::ParseExact($Matches[1], 'yyyy-MM-ddTHH:mm:ss', [cultureinfo]::InvariantCulture); if (-not $cur.ini) { $cur.ini = $t }; $cur.fim = $t }
        }
    }
    $sr.Close()
    # O cabecalho (com os graficos) vem antes da linha da build nos logs do jogar-*.cmd.
    if ($graf) { foreach ($x in $doArq) { if ($x.graficos -eq '?') { $x.graficos = $graf } } }
    if ($doArq.Count -eq 1 -and $doArq[0].menu -eq 0) { $doArq[0].menu = $menus }
}
$sessoes = @($sessoes | Where-Object { $_.pontos.Count -ge 3 -and $_.nome -ne 'tracy' } | Sort-Object t | Select-Object -Last 6)
if ($sessoes.Count -eq 0) { Write-Host 'Nenhuma partida com o jogo rodando no mundo encontrada nos logs.'; exit }
function Med($xs) { $s = @($xs | Sort-Object); if ($s.Count -eq 0) { return $null }; return $s[[int][math]::Floor($s.Count / 2)] }
$r = New-Object System.Collections.Generic.List[string]
$r.Add("=== Comparacao $(Get-Date -Format 'yyyy-MM-dd HH:mm')  (mediana do tempo de quadro por faixa de draws; menor = melhor)")
$i = 0
foreach ($s in $sessoes) {
    $i++
    $exe = if ($s.build -like '901ec6ca149c-20261211004937') { 'vodka.exe oficial 0.5.4' } else { "ryujinxvi.exe ($($s.build))" }
    $ch = if ($s.chaves.Count) { ($s.chaves | Select-Object -Unique) -join ',' } else { 'nenhuma' }
    $mn = if ($s.menu -gt 0) { " | ATENCAO: $($s.menu) mudancas no menu durante a partida" } else { '' }
    $r.Add("[$i] $($s.nome) $($s.inicio) | $exe | nucleos $($s.nucleos) | chaves: $ch | $($s.graficos) | $($s.pontos.Count) amostras$mn")
    $min = if ($s.ini -and $s.fim -and $s.fim -gt $s.ini) { ($s.fim - $s.ini).TotalMinutes } else { 0 }
    $tm = if ($min -gt 0) { '{0:N1}' -f ($s.travadas / $min) } else { '?' }
    $pp = if ($s.p95.Count) { '{0:N0}' -f (Med $s.p95) } else { '?' }
    $r.Add("     travadas por pipeline: $tm por minuto | quadro lento tipico (95%): $pp ms")
}
$r.Add('')
$head = 'draws        '
for ($j = 1; $j -le $sessoes.Count; $j++) { $head += ('[{0}] ms   fps  trad' -f $j).PadRight(24) }
$r.Add($head)
for ($lo = 1000; $lo -lt 14000; $lo += 1000) {
    $cells = @(); $any = $false
    foreach ($s in $sessoes) {
        $p = @($s.pontos | Where-Object { $_.d -ge $lo -and $_.d -lt $lo + 1000 })
        if ($p.Count -ge 1) {
            $ms = Med ($p | ForEach-Object { $_.ms }); $pr = Med ($p | ForEach-Object { $_.prep }); $any = $true
            $cells += ('{0,5:N1} {1,5:N1} {2,5:N1} ({3})' -f $ms, (1000 / $ms), $pr, $p.Count).PadRight(24)
        } else { $cells += '   -'.PadRight(24) }
    }
    if ($any) { $r.Add(('{0,5}-{1,-6} ' -f $lo, ($lo + 999)) + ($cells -join '')) }
}
$r.Add('')
# Veredito: a ultima partida contra a anterior com os mesmos graficos, nas faixas de draws que as duas tem.
$last = $sessoes[-1]
$prev = $null
for ($k = $sessoes.Count - 2; $k -ge 0; $k--) { if ($sessoes[$k].graficos -eq $last.graficos -and $sessoes[$k].nome -ne 'tracy' -and $sessoes[$k].nome -eq $last.nome) { $prev = $sessoes[$k]; break } }
if ($prev) {
    $soma = 0.0; $peso = 0
    for ($lo = 1000; $lo -lt 14000; $lo += 1000) {
        $a = @($prev.pontos | Where-Object { $_.d -ge $lo -and $_.d -lt $lo + 1000 })
        $b = @($last.pontos | Where-Object { $_.d -ge $lo -and $_.d -lt $lo + 1000 })
        if ($a.Count -ge 2 -and $b.Count -ge 2) {
            $n = [math]::Min($a.Count, $b.Count)
            $soma += $n * ((Med ($a | ForEach-Object { $_.ms })) / (Med ($b | ForEach-Object { $_.ms })) - 1)
            $peso += $n
        }
    }
    $ia = [array]::IndexOf($sessoes, $prev) + 1; $ib = $sessoes.Count
    if ($peso -ge 6) {
        $pct = 100 * $soma / $peso
        $v = if ($pct -ge 3) { 'GANHOU: deixe ligado' } elseif ($pct -le -3) { 'PERDEU: volte a opcao' } else { 'EMPATE (menos de 3%)' }
        $r.Add(('VEREDITO: partida [{0}] contra [{1}] (mesmos graficos): {2:+0.0;-0.0}% de fps na mesma quantidade de draws -> {3}' -f $ib, $ia, $pct, $v))
    } else { $r.Add("VEREDITO: poucas amostras em comum entre [$ib] e [$ia]; jogue mais tempo no mesmo trajeto.") }
    if ($last.menu -gt 0 -or $prev.menu -gt 0) { $r.Add('  (uma das duas teve mudancas no menu durante a partida: o resultado vale menos)') }
} else { $r.Add('VEREDITO: nenhuma partida anterior com os mesmos graficos para comparar.') }
$r.Add('ms = tempo do quadro (sem a geracao de quadros); trad = ms da traducao (preparing); (n) = amostras de 5 s.')
$r.Add('Compare so as faixas com amostras nas duas partidas. Diferenca menor que ~3% e empate.')
$r | Set-Content -LiteralPath $out -Encoding UTF8
$r | ForEach-Object { Write-Host $_ }
Write-Host "`nSalvo em $out"
