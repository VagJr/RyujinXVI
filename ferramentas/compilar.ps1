# RyujinXVI - compila o nucleo (vodka.exe) e o launcher (RyujinXVI.exe) e monta a pasta do programa.
#
#   -Modo normal    : LTO completo, instrucoes x86-64-v3 (roda em qualquer CPU com AVX2). E a de publicar.
#   -Modo pgo-gerar : nucleo instrumentado: anota o caminho quente enquanto voce joga (saida\pgo-dados).
#   -Modo pgo-usar  : junta as anotacoes e compila a versao final otimizada por elas (PGO).
#   -Modo tracy     : nucleo com o Tracy (medicao por zonas), na pasta RyujinXVI-tracy ao lado do codigo.
#   -Modo launcher  : so o launcher.
#   -Nativo         : instrucoes do SEU processador (-Ctarget-cpu=native). Mais rapido so no seu PC: nunca publique.
#   -ShadersDe      : pasta shader-replace pronta (do release oficial do VODKA 0.7.3 ou de uma instalacao),
#                     para compilar sem o DXC. Sem ela o DXC do Windows SDK compila os shaders.
#   -Saida          : pasta do programa (padrao: RyujinXVI ao lado da pasta do codigo). Dados do jogador nela ficam.
param(
    [ValidateSet('normal', 'pgo-gerar', 'pgo-usar', 'tracy', 'launcher')][string]$Modo = 'normal',
    [switch]$Nativo,
    [string]$ShadersDe,
    [string]$Saida,
    [string]$BuildId,
    [string]$Repositorio
)
. (Join-Path $PSScriptRoot 'comum.ps1')
$repo = $Script:Repo
Initialize-Rust
$versao = Get-VersaoRyujinXVI
if (-not $BuildId) { $BuildId = New-BuildId }
if ($BuildId -notmatch '^[0-9a-f]{12}-\d{14}$') { throw "identidade de compilacao invalida: $BuildId" }
$dono = Get-RepositorioGitHub $Repositorio
if (-not $Saida) {
    $Saida = switch ($Modo) { 'pgo-gerar' { Get-PastaPrograma '-pgo-treino' } 'tracy' { Get-PastaPrograma '-tracy' } default { Get-PastaPrograma } }
}
$pgoDados = Join-Path $repo 'saida\pgo-dados'
Write-Passo "RyujinXVI $versao | modo $Modo | identidade $BuildId | repositorio $(if ($dono) { $dono } else { '(nenhum: o launcher nao vai procurar atualizacoes)' })"

$env:VODKA_BUILD_ID = $BuildId
$env:RXVI_VERSION = $versao
if ($dono) { $env:RXVI_REPO = $dono } else { Remove-Item Env:RXVI_REPO -ErrorAction SilentlyContinue }

# 1. Shaders de substituicao (target\shader-replace).
$shaders = Join-Path $repo 'target\shader-replace'
if ($Modo -ne 'launcher') {
    if ($ShadersDe) {
        if (-not @(Get-ChildItem -LiteralPath $ShadersDe -Filter *.dxil -File -ErrorAction SilentlyContinue).Count) { throw "$ShadersDe nao tem arquivos .dxil (escolha a pasta shader-replace)" }
        Write-Passo "Shaders prontos de $ShadersDe"
        if (Test-Path -LiteralPath $shaders) { Remove-Item -LiteralPath $shaders -Recurse -Force }
        New-Item -ItemType Directory -Force (Split-Path -Parent $shaders) | Out-Null
        Copy-Item -LiteralPath $ShadersDe -Destination $shaders -Recurse
        # Mais novos que as fontes: a compilacao nao chama o DXC.
        $agora = Get-Date
        Get-ChildItem -LiteralPath $shaders -Recurse -File | ForEach-Object { $_.LastWriteTime = $agora }
    } elseif (-not @(Get-ChildItem -LiteralPath $shaders -Filter *.dxil -File -ErrorAction SilentlyContinue).Count) {
        $dxc = Find-Dxc
        if (-not $dxc) {
            throw 'Sem shaders prontos e sem DXC. Use -ShadersDe <pasta shader-replace do release oficial do VODKA 0.7.3> ou instale o Windows SDK (site da Microsoft).'
        }
        $env:DXC = $dxc
        Write-Passo "Os shaders serao compilados pelo DXC: $dxc"
    }
}

# 2. Nucleo.
if ($Modo -ne 'launcher') {
    $cpu = if ($Nativo) { '-Ctarget-cpu=native' } else { '-Ctarget-cpu=x86-64-v3' }
    $perfil = 'fast'
    $dir = 'target-rxvi'
    $flags = $cpu
    $extra = @()
    switch ($Modo) {
        'pgo-gerar' {
            if (Test-Path -LiteralPath $pgoDados) { Remove-Item -LiteralPath $pgoDados -Recurse -Force }
            New-Item -ItemType Directory -Force $pgoDados | Out-Null
            $dir = 'target-pgo-gerar'
            # pgo_gen: o nucleo grava as anotacoes a cada 60 s e antes de fechar. vp-counters: chamadas indiretas.
            $flags = "$cpu --cfg pgo_gen -Cprofile-generate=$pgoDados -Cllvm-args=-vp-counters-per-site=8"
        }
        'pgo-usar' {
            $raws = @(Get-ChildItem -LiteralPath $pgoDados -Filter *.profraw -ErrorAction SilentlyContinue)
            if ($raws.Count -eq 0) { throw 'Nao ha anotacoes em saida\pgo-dados: rode compilar-pgo.cmd e jogue com a versao de treino primeiro.' }
            Push-Location -LiteralPath $repo
            try {
                $sysroot = (& rustc --print sysroot | Out-String).Trim()
                $profdata = Get-ChildItem -LiteralPath (Join-Path $sysroot 'lib\rustlib') -Recurse -Filter 'llvm-profdata.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
                if (-not $profdata) {
                    Invoke-Nativo { rustup component add llvm-tools } 'rustup component add llvm-tools falhou'
                    $profdata = Get-ChildItem -LiteralPath (Join-Path $sysroot 'lib\rustlib') -Recurse -Filter 'llvm-profdata.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
                }
            } finally { Pop-Location }
            if (-not $profdata) { throw 'llvm-profdata nao encontrado' }
            $merged = Join-Path $pgoDados 'ryujinxvi.profdata'
            $mb = [math]::Round((($raws | Measure-Object Length -Sum).Sum) / 1MB, 1)
            Write-Passo "PGO: $($raws.Count) arquivo(s) de anotacoes, $mb MB"
            if ($mb -lt 1) { Write-Aviso 'Anotacoes muito pequenas: jogue mais 10-15 minutos com a versao de treino.' }
            Invoke-Nativo { & $profdata.FullName merge --sparse -o $merged $raws.FullName } 'llvm-profdata merge falhou'
            $dir = 'target-pgo-usar'
            $flags = "$cpu -Cprofile-use=$merged -Cllvm-args=-no-pgo-warn-mismatch"
        }
        'tracy' {
            $perfil = 'tracy'
            $dir = 'target-tracy'
            $extra = @('--features', 'tracy')
        }
    }
    Write-Passo "Nucleo (vodka.exe): perfil $perfil, RUSTFLAGS=$flags"
    Write-Host 'LTO completo: 15 a 40 minutos na primeira vez.'
    $env:RUSTFLAGS = $flags
    Remove-Item Env:CARGO_ENCODED_RUSTFLAGS -ErrorAction SilentlyContinue
    Push-Location -LiteralPath $repo
    try {
        Invoke-Nativo { cargo build --locked --profile $perfil -p larp --target-dir $dir @extra } 'A compilacao do nucleo falhou: copie as mensagens acima e mande no Discord.'
    } finally { Pop-Location; Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue }
    $nucleo = Join-Path $repo "$dir\$perfil\vodka.exe"
    if (-not (Test-Path -LiteralPath $nucleo)) { throw "nao encontrei $nucleo" }
    Assert-BuildId $nucleo $BuildId
}

# 3. Launcher: a interface (pnpm, ou a pronta em launcher\dist-pronto) e o executavel.
$launcherDir = Join-Path $repo 'launcher'
$dist = Join-Path $launcherDir 'dist'
$pnpm = @(Get-Pnpm)
if ($pnpm.Count) {
    Write-Passo 'Interface do launcher (pnpm)'
    $args0 = @($pnpm | Select-Object -Skip 1)
    Push-Location -LiteralPath $launcherDir
    try {
        $env:COREPACK_ENABLE_AUTO_PIN = '0'
        Invoke-Nativo { & $pnpm[0] @args0 install --frozen-lockfile } 'pnpm install falhou'
        Invoke-Nativo { & $pnpm[0] @args0 run build } 'pnpm build falhou'
    } finally { Pop-Location }
} else {
    $pronto = Join-Path $launcherDir 'dist-pronto'
    if (-not (Test-Path -LiteralPath (Join-Path $pronto 'index.html'))) {
        throw 'Sem pnpm e sem launcher\dist-pronto. Instale o Node.js LTS (site oficial nodejs.org) e rode "corepack enable".'
    }
    Write-Passo 'Interface do launcher: a pronta (launcher\dist-pronto; sem Node.js neste PC)'
    if (Test-Path -LiteralPath $dist) { Remove-Item -LiteralPath $dist -Recurse -Force }
    Copy-Item -LiteralPath $pronto -Destination $dist -Recurse
}
Write-Passo 'Launcher (RyujinXVI.exe)'
Push-Location -LiteralPath (Join-Path $launcherDir 'src-tauri')
try {
    Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
    Invoke-Nativo { cargo build --locked --release } 'A compilacao do launcher falhou: copie as mensagens acima e mande no Discord.'
} finally { Pop-Location }
$launcher = Join-Path $launcherDir 'src-tauri\target\release\ryujinxvi-launcher.exe'
Assert-BuildId $launcher $BuildId

# 4. A pasta do programa (o que ja existe de dados, cache, runtimes e opcoes do jogador fica).
$Saida = [IO.Path]::GetFullPath($Saida)
if ($Saida.StartsWith($repo + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw "A pasta do programa ($Saida) nao pode ficar dentro do codigo-fonte: o jogo recusa dados e cache ali. Use -Saida fora de $repo."
}
Write-Passo "Montando $Saida"
New-Item -ItemType Directory -Force $Saida | Out-Null
Copy-Item -LiteralPath $launcher -Destination (Join-Path $Saida 'RyujinXVI.exe') -Force
if ($Modo -ne 'launcher') {
    Copy-Item -LiteralPath $nucleo -Destination (Join-Path $Saida 'vodka.exe') -Force
    $destShaders = Join-Path $Saida 'shader-replace'
    if (Test-Path -LiteralPath $destShaders) { Remove-Item -LiteralPath $destShaders -Recurse -Force }
    Copy-Item -LiteralPath $shaders -Destination $destShaders -Recurse
}
$arquivos = Get-ArquivosDoPrograma
foreach ($nome in $arquivos.Keys) {
    $de = Join-Path $repo $arquivos[$nome]
    $para = Join-Path $Saida $nome
    New-Item -ItemType Directory -Force (Split-Path -Parent $para) | Out-Null
    Copy-Item -LiteralPath $de -Destination $para -Force
}
if ($dono) { Set-Content -LiteralPath (Join-Path $Saida 'repositorio.txt') -Value $dono -Encoding ascii }
Set-Content -LiteralPath (Join-Path $Saida 'VERSAO.txt') -Encoding ascii -Value @(
    "RyujinXVI $versao ($Modo$(if ($Nativo) { ', nativo' }))",
    "identidade $BuildId",
    "compilado $(Get-Date -Format 'yyyy-MM-dd HH:mm')"
)
Write-Ok ''
Write-Ok "Pronto: $Saida"
Write-Ok "  RyujinXVI.exe (launcher) e vodka.exe (nucleo), identidade $BuildId"
if ($Modo -eq 'pgo-gerar') {
    Write-Aviso 'Versao de TREINO do PGO: abra o RyujinXVI.exe dessa pasta, jogue 10-15 minutos (rua de dia, dirigindo, tiroteio) e feche o jogo pelo menu.'
}
