# Ajustes do Windows para o RyujinXVI: rode uma vez como administrador (otimizar-windows.cmd).
$ErrorActionPreference = 'Continue'
$kit = Split-Path -Parent $PSScriptRoot
$report = Join-Path $kit 'logs\otimizar-windows.txt'
New-Item -ItemType Directory -Force (Split-Path -Parent $report) | Out-Null
$lines = New-Object System.Collections.Generic.List[string]
function Say($text) { Write-Host $text; $lines.Add($text) }
Say "== Ajustes do Windows para o RyujinXVI - $(Get-Date -Format 'yyyy-MM-dd HH:mm')"
$exes = @('app\ryujinxvi.exe', 'app-tracy\ryujinxvi.exe', 'vodka-oficial\vodka.exe') |
    ForEach-Object { Join-Path $kit $_ } | Where-Object { Test-Path -LiteralPath $_ }
Say '1. Power throttling (EcoQoS) desligado para os exes do jogo'
foreach ($exe in $exes) {
    $out = powercfg /powerthrottling disable /path "$exe" 2>&1
    Say "   $exe -> $(if ($LASTEXITCODE -eq 0) { 'ok' } else { $out })"
}
Say '2. Graficos do Windows: GPU de alto desempenho e otimizacoes para jogos em janela'
$key = 'HKCU:\Software\Microsoft\DirectX\UserGpuPreferences'
if (-not (Test-Path $key)) { New-Item -Path $key -Force | Out-Null }
foreach ($exe in $exes) {
    New-ItemProperty -Path $key -Name $exe -Value 'GpuPreference=2;SwapEffectUpgradeEnable=1;' -PropertyType String -Force | Out-Null
    Say "   $exe -> ok"
}
Say '3. Perfil do driver NVIDIA (heap de shaders) feito pelo proprio emulador'
$nv = $exes | Select-Object -First 1
if ($nv) { $out = & $nv nvprofile 2>&1 | Out-String; Say "   $($out.Trim())" } else { Say '   nenhum exe encontrado' }
Say '4. Modo de Jogo ligado'
$gb = 'HKCU:\Software\Microsoft\GameBar'
if (-not (Test-Path $gb)) { New-Item -Path $gb -Force | Out-Null }
Set-ItemProperty -Path $gb -Name AutoGameModeEnabled -Value 1 -Type DWord
$lines | Set-Content -LiteralPath $report -Encoding UTF8
Write-Host "Relatorio em $report"
