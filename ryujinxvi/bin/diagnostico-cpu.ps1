# Diagnostico do PC para o RyujinXVI. Rode COM O JOGO ABERTO, no mundo, andando de carro.
# Nao muda nada no Windows: so le e grava um relatorio em logs\diagnostico-cpu.txt
$ErrorActionPreference = 'Continue'
$here = Split-Path -Parent $PSScriptRoot
$out = Join-Path $here 'logs\diagnostico-cpu.txt'
New-Item -ItemType Directory -Force (Split-Path -Parent $out) | Out-Null
$r = New-Object System.Collections.Generic.List[string]
function L($s) { $r.Add([string]$s); Write-Host $s }

L "=== Diagnostico $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
$cpu = Get-CimInstance Win32_Processor
L "CPU: $($cpu.Name) | nucleos $($cpu.NumberOfCores) threads $($cpu.NumberOfLogicalProcessors) | clock base $($cpu.MaxClockSpeed) MHz"

L "`n=== Memoria (pentes)"
Get-CimInstance Win32_PhysicalMemory | ForEach-Object {
    L ("{0} | {1} GB | configurado {2} MT/s | nominal {3} MT/s | {4} {5}" -f $_.DeviceLocator, [math]::Round($_.Capacity/1GB), $_.ConfiguredClockSpeed, $_.Speed, $_.Manufacturer, $_.PartNumber)
}
$os = Get-CimInstance Win32_OperatingSystem
L ("RAM livre agora: {0:N1} GB de {1:N1} GB | commit livre {2:N1} GB" -f ($os.FreePhysicalMemory/1MB), ($os.TotalVisibleMemorySize/1MB), ($os.FreeVirtualMemory/1MB))

L "`n=== Seguranca baseada em virtualizacao (VBS / Integridade da memoria)"
try {
    $dg = Get-CimInstance -Namespace root\Microsoft\Windows\DeviceGuard -ClassName Win32_DeviceGuard
    L "VBS status: $($dg.VirtualizationBasedSecurityStatus) (0=desligado 1=configurado 2=RODANDO)"
    L "Servicos rodando: $($dg.SecurityServicesRunning -join ',') (2=Integridade da memoria/HVCI)"
} catch { L "nao consegui ler: $_" }
$hv = (Get-CimInstance Win32_ComputerSystem).HypervisorPresent
L "Hypervisor presente: $hv"

L "`n=== Energia e Windows"
L ((powercfg /getactivescheme) -join ' ')
$gm = Get-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -ErrorAction SilentlyContinue
L "Modo de jogo (AutoGameModeEnabled): $($gm.AutoGameModeEnabled)"
$hags = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' -ErrorAction SilentlyContinue
L "HAGS (HwSchMode, 2=ligado): $($hags.HwSchMode)"
L "Windows: $($os.Caption) build $($os.BuildNumber)"

L "`n=== Clock real dos nucleos durante 20 s (% do clock base; 100% = $($cpu.MaxClockSpeed) MHz)"
try {
    # Pela classe WMI (o nome dos contadores muda com o idioma do Windows).
    $agg = @{}
    for ($i = 0; $i -lt 10; $i++) {
        foreach ($c in Get-CimInstance Win32_PerfFormattedData_Counters_ProcessorInformation) {
            if ($c.Name -like '*_Total*') { continue }
            if (-not $agg[$c.Name]) { $agg[$c.Name] = @(0.0, 0.0, 0) }
            $agg[$c.Name][0] += [double]$c.PercentProcessorPerformance
            $agg[$c.Name][1] += [double]$c.PercentProcessorUtility
            $agg[$c.Name][2] += 1
        }
        Start-Sleep -Seconds 2
    }
    foreach ($k in ($agg.Keys | Sort-Object { [int](($_ -split ',')[1]) })) {
        $v = $agg[$k]; $perf = $v[0] / $v[2]; $util = $v[1] / $v[2]
        L ("thread {0,-5} clock {1,4:N0}% (~{2,4:N0} MHz) | uso {3,4:N0}%" -f $k, $perf, ($perf * $cpu.MaxClockSpeed / 100), $util)
    }
} catch { L "contadores indisponiveis: $_" }

L "`n=== Threads do jogo (ryujinxvi.exe ou vodka.exe) que mais gastam CPU (10 s)"
$p = Get-Process ryujinxvi, vodka -ErrorAction SilentlyContinue | Select-Object -First 1
if ($p) {
    $a = @{}; foreach ($t in $p.Threads) { try { $a[$t.Id] = $t.TotalProcessorTime.TotalMilliseconds } catch {} }
    Start-Sleep -Seconds 10
    $p.Refresh()
    $d = foreach ($t in $p.Threads) { try { if ($a.ContainsKey($t.Id)) { [pscustomobject]@{ id = $t.Id; pct = ($t.TotalProcessorTime.TotalMilliseconds - $a[$t.Id]) / 100 } } } catch {} }
    $d | Sort-Object pct -Descending | Select-Object -First 15 | ForEach-Object { L ("thread {0,6}: {1,5:N1}% de um nucleo" -f $_.id, $_.pct) }
    L ("total do processo: {0:N0}% de um nucleo ({1} threads)" -f (($d | Measure-Object pct -Sum).Sum), $p.Threads.Count)
} else { L "o jogo nao esta rodando: abra o jogo e rode de novo para medir as threads" }

$r | Set-Content -LiteralPath $out -Encoding UTF8
Write-Host "`nRelatorio salvo em $out"
