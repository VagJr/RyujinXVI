# RyujinXVI - funcoes usadas pelos scripts de ferramentas\ (compilar, PGO, publicar).
# Nada aqui baixa ou instala programas: quando falta algo, o script diz o link oficial.

$ErrorActionPreference = 'Stop'
$Script:Repo = (Get-Item -LiteralPath (Join-Path $PSScriptRoot '..')).FullName

function Write-Passo([string]$Texto) { Write-Host ''; Write-Host "== $Texto" -ForegroundColor Cyan }
function Write-Ok([string]$Texto) { Write-Host $Texto -ForegroundColor Green }
function Write-Aviso([string]$Texto) { Write-Host $Texto -ForegroundColor Yellow }

# Rust: o ~\.cargo\bin entra no PATH desta janela (o rustup instala ali).
function Initialize-Rust {
    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    if (Test-Path -LiteralPath $cargoBin) { $env:Path = "$cargoBin;$env:Path" }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw 'Rust nao encontrado. Instale pelo site oficial https://rustup.rs (rustup-init.exe) e abra esta janela de novo. Depois rode ferramentas\preparar-ambiente.cmd.'
    }
}

# A versao do RyujinXVI: a do launcher (launcher\src-tauri\Cargo.toml).
function Get-VersaoRyujinXVI {
    $toml = Get-Content -Raw -LiteralPath (Join-Path $Script:Repo 'launcher\src-tauri\Cargo.toml')
    if ($toml -notmatch '(?m)^name\s*=\s*"ryujinxvi-launcher"\s*\r?\nversion\s*=\s*"(\d+\.\d+\.\d+)"') {
        throw 'Nao achei a versao em launcher\src-tauri\Cargo.toml'
    }
    $Matches[1]
}

# Git sem erro fatal: no Windows PowerShell 5.1 qualquer texto do git no stderr (ex.: "No such remote")
# vira erro com ErrorActionPreference = Stop, mesmo com 2>$null.
function Invoke-GitQuieto {
    $antes = $ErrorActionPreference
    $ErrorActionPreference = 'SilentlyContinue'
    try { & git -C $Script:Repo @args 2>$null } catch { } finally { $ErrorActionPreference = $antes }
}

# A identidade da compilacao gravada no vodka.exe e no RyujinXVI.exe: <commit12>-<yyyyMMddHHmmss>.
# O atualizador do launcher confere que os dois tem a mesma.
function New-BuildId {
    $commit = ''
    if (Get-Command git -ErrorAction SilentlyContinue) {
        $commit = (Invoke-GitQuieto rev-parse HEAD | Out-String).Trim()
    }
    if ($commit -notmatch '^[0-9a-f]{40}$') { $commit = '0' * 40 }
    $commit.Substring(0, 12) + '-' + (Get-Date).ToUniversalTime().ToString('yyyyMMddHHmmss')
}

# dono/nome do repositorio no GitHub: parametro, repositorio.txt ou o remote origin.
function Get-RepositorioGitHub([string]$Dado) {
    $texto = $Dado
    if (-not $texto) {
        $arquivo = Join-Path $Script:Repo 'repositorio.txt'
        if (Test-Path -LiteralPath $arquivo) { $texto = (Get-Content -LiteralPath $arquivo -TotalCount 1).Trim() }
    }
    if (-not $texto -and (Get-Command git -ErrorAction SilentlyContinue)) {
        $texto = (Invoke-GitQuieto remote get-url origin | Out-String).Trim()
    }
    if ($texto -match 'github\.com[:/]+([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+?)(\.git)?/?$') { return "$($Matches[1])/$($Matches[2])" }
    if ($texto -match '^([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+)$') { return $texto }
    return ''
}

# pnpm (ou o do corepack, que vem com o Node.js).
function Get-Pnpm {
    if (Get-Command pnpm -ErrorAction SilentlyContinue) { return @('pnpm') }
    if (Get-Command corepack -ErrorAction SilentlyContinue) { return @('corepack', 'pnpm') }
    return @()
}

# O dxc.exe (Windows SDK ou Vulkan SDK), para compilar os shaders de substituicao.
function Find-Dxc {
    if ($env:DXC -and (Test-Path -LiteralPath $env:DXC)) { return $env:DXC }
    $kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    if (Test-Path -LiteralPath $kits) {
        $achado = Get-ChildItem -LiteralPath $kits -Directory -ErrorAction SilentlyContinue |
            Where-Object Name -Match '^\d+\.\d+' | Sort-Object { [version]$_.Name } -Descending |
            ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
        if ($achado) { return $achado }
    }
    $cmd = Get-Command dxc.exe -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($cmd) { return $cmd.Source }
    return ''
}

# Roda um comando nativo e falha pelo codigo de saida (o cargo escreve andamento no stderr).
function Invoke-Nativo([scriptblock]$Comando, [string]$Erro) {
    $antes = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try { & $Comando } finally { $ErrorActionPreference = $antes }
    if ($LASTEXITCODE -ne 0) { throw $Erro }
}

# Confere a identidade gravada num executavel.
function Assert-BuildId([string]$Arquivo, [string]$Id) {
    $bytes = [IO.File]::ReadAllBytes($Arquivo)
    $texto = [Text.Encoding]::GetEncoding(28591).GetString($bytes)
    if (-not $texto.Contains("VODKA-BUILD-ID:$Id;")) { throw "$Arquivo nao tem a identidade $Id (compilacao velha ou de outra pasta)" }
}

# A pasta do programa fica FORA do codigo-fonte (o nucleo e o launcher recusam dados e cache dentro de
# uma arvore com .larp-root): ao lado do clone. Ex.: fonte em C:\RyujinXVI-fonte -> programa em C:\RyujinXVI.
function Get-PastaPrograma([string]$Sufixo = '') {
    Join-Path (Split-Path -Parent $Script:Repo) ('RyujinXVI' + $Sufixo)
}

# Os arquivos do programa que vao para a pasta do RyujinXVI e para o zip da versao (nunca dados do jogador).
function Get-ArquivosDoPrograma {
    [ordered]@{
        'LICENSE' = 'LICENSE'
        'README.md' = 'README.md'
        'CHANGELOG.md' = 'CHANGELOG.md'
        'ryujinxvi-portable.txt' = 'ferramentas\ryujinxvi-portable.txt'
        'scripts\get-runtimes.ps1' = 'scripts\get-runtimes.ps1'
        'licenses\D3D12MA-LICENSE.txt' = 'crates\larp-gpu\d3d12ma\LICENSE.txt'
        'licenses\D3D12MA-NOTICES.txt' = 'crates\larp-gpu\d3d12ma\NOTICES.txt'
        'licenses\VI-Ultrawide-CREDITS.txt' = 'crates\larp-ultrawide\CREDITS.txt'
    }
}
