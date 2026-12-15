# RyujinXVI - resume um log do jogo para a tabela de benchmarks (docs\BENCHMARKS.md).
# Uso: powershell -ExecutionPolicy Bypass -File ferramentas\analisar-log.ps1 <log> [<log> ...]
# Le as linhas "larp_gpu::host: N fps, M ms/frame (...), D draws/frame" (uma a cada 5 s), ignora menus e
# carregamento (menos de 300 draws) e da o FPS medio por faixa de draws por quadro.
param([Parameter(Mandatory = $true, ValueFromRemainingArguments = $true)][string[]]$Logs)
$ErrorActionPreference = 'Stop'
$faixas = @(@(300, 1500), @(1500, 3000), @(3000, 4500), @(4500, 6000), @(6000, 8000), @(8000, [int]::MaxValue))
$ansi = [regex]'\x1b\[[0-9;]*m'
$host_ = [regex]'larp_gpu::host:\s+([\d.]+) fps, ([\d.]+) ms/frame .*?, (\d+) draws/frame'
$ritmo = [regex]'9\.3 ritmo estavel: .*?p95 ([\d.]+), p99 ([\d.]+)'
$cultura = [Globalization.CultureInfo]::InvariantCulture
foreach ($log in $Logs) {
    $amostras = New-Object System.Collections.Generic.List[object]
    $p95 = New-Object System.Collections.Generic.List[double]
    $p99 = New-Object System.Collections.Generic.List[double]
    foreach ($linha in [IO.File]::ReadLines((Resolve-Path -LiteralPath $log).Path)) {
        $l = $ansi.Replace($linha, '')
        $m = $host_.Match($l)
        if ($m.Success) {
            $fps = [double]::Parse($m.Groups[1].Value, $cultura)
            $draws = [int]$m.Groups[3].Value
            if ($draws -ge 300 -and $fps -gt 0) { $amostras.Add([pscustomobject]@{ Fps = $fps; Draws = $draws }) }
            continue
        }
        $r = $ritmo.Match($l)
        if ($r.Success) {
            $p95.Add([double]::Parse($r.Groups[1].Value, $cultura))
            $p99.Add([double]::Parse($r.Groups[2].Value, $cultura))
        }
    }
    Write-Host ''
    Write-Host "== $log" -ForegroundColor Cyan
    if ($amostras.Count -eq 0) { Write-Host 'sem amostras de jogo (menos de 300 draws em todas)'; continue }
    $media = ($amostras | Measure-Object Fps -Average).Average
    $draws = ($amostras | Measure-Object Draws -Average).Average
    Write-Host ('{0} amostras ({1:N1} min de jogo) | FPS medio {2:N1} | draws medios {3:N0}' -f $amostras.Count, ($amostras.Count * 5 / 60), $media, $draws)
    $linhaTabela = @()
    foreach ($f in $faixas) {
        $b = @($amostras | Where-Object { $_.Draws -ge $f[0] -and $_.Draws -lt $f[1] })
        $nome = if ($f[1] -eq [int]::MaxValue) { "$($f[0])+" } else { "$($f[0])-$($f[1])" }
        if ($b.Count) {
            $m = ($b | Measure-Object Fps -Average).Average
            Write-Host ('  {0,-11} draws: {1,5:N1} fps ({2} amostras){3}' -f $nome, $m, $b.Count, $(if ($b.Count -lt 5) { '  <- poucas amostras' } else { '' }))
            $linhaTabela += ('{0:N1} ({1})' -f $m, $b.Count)
        } else {
            Write-Host ('  {0,-11} draws:     -' -f $nome)
            $linhaTabela += '-'
        }
    }
    if ($p95.Count) {
        Write-Host ('  ritmo: p95 {0:N1} ms, p99 {1:N1} ms (media de {2} janelas de 10 s)' -f ($p95 | Measure-Object -Average).Average, ($p99 | Measure-Object -Average).Average, $p95.Count)
    }
    Write-Host ('  linha para a tabela: | seu perfil | {0:N1} | {1} |' -f $media, ($linhaTabela -join ' | '))
}
