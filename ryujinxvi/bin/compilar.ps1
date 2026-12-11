# Compila o ryujinxvi.exe a partir deste repositorio (a pasta acima de ryujinxvi\).
#   -Etapa publico : x86-64-v3 (AVX2), roda em qualquer CPU que o VODKA aceita. E o do release.
#   -Etapa nativo  : com as instrucoes do SEU processador (-Ctarget-cpu=native). So roda nele.
#   -Etapa tracy   : copia com o profiler Tracy em app-tracy\ (para medir onde vai cada ms).
# Precisa do Rust (https://rustup.rs). O Rust 1.98.1 pedido pelo rust-toolchain.toml e baixado sozinho.
param([ValidateSet('publico', 'nativo', 'tracy')][string]$Etapa = 'publico')
$ErrorActionPreference = 'Stop'
$kit = Split-Path -Parent $PSScriptRoot
$repo = Split-Path -Parent $kit
if (-not (Test-Path -LiteralPath (Join-Path $repo 'Cargo.toml'))) { throw "nao achei o codigo-fonte em $repo (clone o repositorio inteiro)" }
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (Test-Path -LiteralPath $cargoBin) { $env:Path = "$cargoBin;$env:Path" }
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'falta o Rust: instale pelo https://rustup.rs e rode de novo' }

# Os shaders de substituicao prontos do release oficial (assim nao precisa do DXC).
$oficial = Join-Path $kit 'vodka-oficial'
if (-not (Test-Path -LiteralPath (Join-Path $oficial 'shader-replace'))) {
    $zip = Join-Path $kit 'vodka-win64.zip'
    if (-not (Test-Path -LiteralPath $zip)) { throw 'Falta o vodka-win64.zip do VODKA 0.5.4 nesta pasta (veja o README).' }
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $zip).Hash.ToLowerInvariant()
    if ($hash -ne '390db9da2c6b7a8dfd61b92788b3648462d8c8716c157499d5423fb32dea4381') { throw "vodka-win64.zip com SHA-256 diferente: $hash" }
    Expand-Archive -LiteralPath $zip -DestinationPath $oficial -Force
}
$shaders = Join-Path $repo 'target\shader-replace'
if (-not (Test-Path -LiteralPath $shaders)) {
    New-Item -ItemType Directory -Force (Split-Path -Parent $shaders) | Out-Null
    Copy-Item -LiteralPath (Join-Path $oficial 'shader-replace') -Destination $shaders -Recurse
    $now = Get-Date
    Get-ChildItem -LiteralPath $shaders -Recurse -File | ForEach-Object { $_.LastWriteTime = $now }
}

$cpu = if ($Etapa -eq 'publico') { 'x86-64-v3' } else { 'native' }
$env:RUSTFLAGS = "-Ctarget-cpu=$cpu"
Remove-Item Env:CARGO_ENCODED_RUSTFLAGS -ErrorAction SilentlyContinue
$commit = (git -C $repo rev-parse --short=12 HEAD 2>$null)
if (-not $commit) { $commit = '000000000000' }
$env:RYUJINXVI_BUILD_ID = "$commit-" + (Get-Date).ToUniversalTime().ToString('yyyyMMddHHmmss')
$dir = "target-$Etapa"
Write-Host "Compilando RyujinXVI ($Etapa, -Ctarget-cpu=$cpu). Leva de 15 a 40 minutos (LTO completo)."
Push-Location -LiteralPath $repo
$ErrorActionPreference = 'Continue'
try {
    if ($Etapa -eq 'tracy') { cargo build --profile tracy -p larp --features tracy --target-dir $dir }
    else { cargo build --profile fast -p larp --target-dir $dir }
    if ($LASTEXITCODE -ne 0) { throw 'a compilacao falhou (as mensagens acima dizem onde)' }
} finally { Pop-Location; Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue; $ErrorActionPreference = 'Stop' }
$exe = Join-Path $repo "$dir\$(if ($Etapa -eq 'tracy') { 'tracy' } else { 'fast' })\ryujinxvi.exe"
if (-not (Test-Path -LiteralPath $exe)) { throw "nao encontrei $exe" }
$to = Join-Path $kit $(if ($Etapa -eq 'tracy') { 'app-tracy' } else { 'app' })
New-Item -ItemType Directory -Force $to | Out-Null
Copy-Item -LiteralPath $exe -Destination (Join-Path $to 'ryujinxvi.exe') -Force
Set-Content -LiteralPath (Join-Path $to 'VERSAO.txt') -Value "ryujinxvi.exe $Etapa (-Ctarget-cpu=$cpu), $env:RYUJINXVI_BUILD_ID, SHA-256 $((Get-FileHash -LiteralPath $exe).Hash)"
Write-Host ''
Write-Host "Pronto: $to\ryujinxvi.exe ($Etapa)."
