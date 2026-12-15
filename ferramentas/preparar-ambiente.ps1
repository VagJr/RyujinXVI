# RyujinXVI - confere o que precisa para compilar e prepara o que e do proprio Rust.
# Nao baixa instaladores: quando falta um programa, mostra o site oficial dele.
. (Join-Path $PSScriptRoot 'comum.ps1')
$repo = $Script:Repo
$faltas = 0

Write-Passo 'Rust (rustup + cargo)'
try {
    Initialize-Rust
    Push-Location -LiteralPath $repo
    try {
        # O rust-toolchain.toml da raiz fixa a versao: o rustup instala ela na primeira chamada.
        Invoke-Nativo { rustup show active-toolchain } 'rustup nao respondeu'
        Invoke-Nativo { rustup component add llvm-tools } 'rustup component add llvm-tools falhou'
        Write-Ok "cargo: $((& cargo --version | Out-String).Trim())"
    } finally { Pop-Location }
} catch {
    Write-Aviso $_.Exception.Message
    $faltas++
}

Write-Passo 'Compilador C++ (Visual Studio Build Tools, carga "Desenvolvimento para desktop com C++")'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if ((Test-Path -LiteralPath $vswhere) -and (& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)) {
    Write-Ok 'Build Tools com C++ encontrados.'
} else {
    Write-Aviso 'Nao achei o compilador C++ da Microsoft. Instale o "Build Tools for Visual Studio" pelo site oficial visualstudio.microsoft.com (marque Desenvolvimento para desktop com C++).'
    $faltas++
}

Write-Passo 'DXC (compilador de shaders; opcional com -ShadersDe)'
$dxc = Find-Dxc
if ($dxc) { Write-Ok "DXC: $dxc" } else { Write-Aviso 'DXC nao encontrado: use -ShadersDe com a pasta shader-replace do release oficial do VODKA 0.7.3, ou instale o Windows SDK (site da Microsoft).' }

Write-Passo 'Node.js + pnpm (opcional: sem eles a interface pronta de launcher\dist-pronto e usada)'
$pnpm = @(Get-Pnpm)
if ($pnpm.Count) { Write-Ok "pnpm: $($pnpm -join ' ')" } else { Write-Aviso 'Sem Node.js: tudo bem para compilar. Para mudar a interface do launcher, instale o Node.js LTS (nodejs.org) e rode "corepack enable".' }

Write-Passo 'Git (para publicar no GitHub)'
if (Get-Command git -ErrorAction SilentlyContinue) { Write-Ok "git: $((& git --version | Out-String).Trim())" } else { Write-Aviso 'Git nao encontrado: instale pelo site oficial git-scm.com.'; $faltas++ }

Write-Passo 'GitHub CLI (opcional: cria a versao no GitHub sozinho)'
if (Get-Command gh -ErrorAction SilentlyContinue) { Write-Ok 'gh encontrado.' } else { Write-Host 'Sem o gh: o publicar abre a pagina da versao no navegador para voce soltar os dois arquivos. (Opcional: cli.github.com)' }

Write-Host ''
if ($faltas) { Write-Aviso "Faltam $faltas item(ns) obrigatorio(s) acima." } else { Write-Ok 'Tudo pronto para compilar: ferramentas\compilar.cmd ou ferramentas\compilar-pgo.cmd' }
