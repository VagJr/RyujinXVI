# RyujinXVI - publica o projeto no seu GitHub e cria a versao que o launcher baixa sozinho.
#
#   1. pergunta (uma vez) o endereco do repositorio e grava em repositorio.txt;
#   2. troca SEU_USUARIO/RyujinXVI pelo seu repositorio no README, docs e modelos do GitHub;
#   3. commit de tudo e push do ramo main (o Git pede o login do GitHub no navegador na 1a vez);
#   4. compila a versao (PGO, se houver anotacoes em saida\pgo-dados) com o repositorio gravado nela;
#   5. monta RyujinXVI-win64.zip + SHA256SUMS.txt e cria a tag vX.Y.Z;
#   6. cria a versao no GitHub (pelo gh, se instalado) ou abre a pagina para voce soltar os 2 arquivos.
#
#   -SoCodigo     : so o push do codigo (sem compilar nem criar versao).
#   -SemCompilar  : usa o que ja esta em saida\RyujinXVI (precisa ser da mesma identidade do commit).
#   -ShadersDe    : pasta shader-replace pronta (ver compilar.ps1).
param([string]$Repositorio, [switch]$SoCodigo, [switch]$SemCompilar, [string]$ShadersDe)
. (Join-Path $PSScriptRoot 'comum.ps1')
$repo = $Script:Repo
Set-Location -LiteralPath $repo

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    throw 'Git nao encontrado. Instale pelo site oficial git-scm.com e abra esta janela de novo.'
}
function Invoke-Git { $antes = $ErrorActionPreference; $ErrorActionPreference = 'Continue'; try { & git -C $repo @args } finally { $ErrorActionPreference = $antes } }

# 1. O repositorio.
$dono = Get-RepositorioGitHub $Repositorio
while (-not $dono) {
    Write-Host ''
    Write-Host 'Crie antes um repositorio VAZIO no GitHub (github.com/new), por exemplo RyujinXVI, sem README.'
    $resp = Read-Host 'Endereco do seu repositorio (ex.: https://github.com/seunome/RyujinXVI)'
    $dono = Get-RepositorioGitHub $resp
    if (-not $dono) { Write-Aviso 'Endereco nao reconhecido. Use https://github.com/<usuario>/<repositorio>.' }
}
Set-Content -LiteralPath (Join-Path $repo 'repositorio.txt') -Value $dono -Encoding ascii
$url = "https://github.com/$dono.git"
Write-Passo "Repositorio: $dono"

# 2. Os links do README e dos modelos apontam para o seu repositorio.
$trocados = 0
$textos = @('README.md', 'CHANGELOG.md', '.github\ISSUE_TEMPLATE\config.yml') + @(Get-ChildItem -LiteralPath (Join-Path $repo 'docs') -Filter *.md -File | ForEach-Object { 'docs\' + $_.Name })
foreach ($rel in $textos) {
    $arquivo = Join-Path $repo $rel
    if (-not (Test-Path -LiteralPath $arquivo)) { continue }
    $texto = [IO.File]::ReadAllText($arquivo)
    if ($texto.Contains('SEU_USUARIO/RyujinXVI')) {
        [IO.File]::WriteAllText($arquivo, $texto.Replace('SEU_USUARIO/RyujinXVI', $dono), (New-Object System.Text.UTF8Encoding($false)))
        $trocados++
    }
}
if ($trocados) { Write-Ok "$trocados arquivo(s) com os links do seu repositorio" }

# 3. Git: repositorio, autor, remote, commit e push.
if (-not (Test-Path -LiteralPath (Join-Path $repo '.git'))) {
    Write-Passo 'Criando o repositorio Git local'
    Invoke-Git init -b main | Out-Host
}
$ramo = (Invoke-Git rev-parse --abbrev-ref HEAD | Out-String).Trim()
if ($ramo -and $ramo -ne 'main' -and $ramo -ne 'HEAD') { Invoke-Git branch -M main | Out-Host }
if (-not (Invoke-Git config user.name)) { Invoke-Git config user.name (Read-Host 'Seu nome para os commits (aparece no GitHub)') }
if (-not (Invoke-Git config user.email)) { Invoke-Git config user.email (Read-Host 'Seu e-mail do GitHub (ou o noreply do GitHub)') }
if (Invoke-Git remote get-url origin 2>$null) { Invoke-Git remote set-url origin $url } else { Invoke-Git remote add origin $url }
$versao = Get-VersaoRyujinXVI
$tag = "v$versao"
Invoke-Git add -A
if ((Invoke-Git status --porcelain | Out-String).Trim()) {
    Invoke-Git commit -q -m "RyujinXVI $versao" | Out-Host
    Write-Ok "Commit: RyujinXVI $versao"
}
Write-Passo "Enviando o codigo para $url (o Git pode abrir o navegador para o login do GitHub)"
Invoke-Git push -u origin main | Out-Host
if ($LASTEXITCODE -ne 0) { throw 'O push falhou. Confira se o repositorio existe, esta vazio e se o login do GitHub foi aceito.' }
Write-Ok 'Codigo publicado.'
if ($SoCodigo) { Write-Ok "Pronto: https://github.com/$dono"; return }

# 4. A versao compilada, com a identidade do commit publicado.
if ((Invoke-Git tag -l $tag | Out-String).Trim()) {
    throw "A tag $tag ja existe. Suba a versao em launcher\src-tauri\Cargo.toml, tauri.conf.json, package.json e no CHANGELOG.md (ex.: 1.0.1) e rode de novo."
}
$programa = Join-Path $repo 'saida\RyujinXVI'
if (-not $SemCompilar) {
    $params = @{ Repositorio = $dono }
    if ($ShadersDe) { $params.ShadersDe = $ShadersDe }
    $temPgo = @(Get-ChildItem -LiteralPath (Join-Path $repo 'saida\pgo-dados') -Filter *.profraw -ErrorAction SilentlyContinue).Count -gt 0
    if ($temPgo) {
        Write-Passo 'Compilando a versao com PGO (anotacoes de saida\pgo-dados)'
        & (Join-Path $PSScriptRoot 'compilar.ps1') -Modo pgo-usar -Saida $programa @params
    } else {
        Write-Aviso 'Sem anotacoes de PGO: compilando sem PGO. (Para PGO: ferramentas\compilar-pgo.cmd antes de publicar.)'
        & (Join-Path $PSScriptRoot 'compilar.ps1') -Modo normal -Saida $programa @params
    }
}
foreach ($exe in 'RyujinXVI.exe', 'vodka.exe') {
    if (-not (Test-Path -LiteralPath (Join-Path $programa $exe))) { throw "falta $programa\$exe" }
}
$commit12 = (Invoke-Git rev-parse HEAD | Out-String).Trim().Substring(0, 12)
$texto = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes((Join-Path $programa 'vodka.exe')))
if ($texto -notmatch "VODKA-BUILD-ID:($commit12-\d{14});") { throw 'O vodka.exe de saida\RyujinXVI nao e deste commit: rode sem -SemCompilar.' }
Assert-BuildId (Join-Path $programa 'RyujinXVI.exe') $Matches[1]

# 5. O zip da versao e o SHA-256 (o launcher confere os dois antes de instalar).
Write-Passo "Montando RyujinXVI-win64.zip ($tag)"
$pub = Join-Path $repo "saida\publicar\$tag"
if (Test-Path -LiteralPath $pub) { Remove-Item -LiteralPath $pub -Recurse -Force }
$stage = Join-Path $pub 'RyujinXVI'
New-Item -ItemType Directory -Force $stage | Out-Null
$nomes = @('RyujinXVI.exe', 'vodka.exe', 'shader-replace', 'repositorio.txt', 'VERSAO.txt') + @((Get-ArquivosDoPrograma).Keys)
foreach ($nome in $nomes) {
    $de = Join-Path $programa $nome
    if (-not (Test-Path -LiteralPath $de)) { continue }
    $para = Join-Path $stage $nome
    New-Item -ItemType Directory -Force (Split-Path -Parent $para) | Out-Null
    Copy-Item -LiteralPath $de -Destination $para -Recurse -Force
}
$zip = Join-Path $pub 'RyujinXVI-win64.zip'
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip, [IO.Compression.CompressionLevel]::Optimal, $false)
$hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $zip).Hash.ToLowerInvariant()
Set-Content -LiteralPath (Join-Path $pub 'SHA256SUMS.txt') -Value "$hash  RyujinXVI-win64.zip" -Encoding ascii
Write-Ok "RyujinXVI-win64.zip  $([math]::Round((Get-Item $zip).Length / 1MB, 1)) MB  sha256 $hash"

# As notas da versao: a secao dela no CHANGELOG.md.
$notas = Join-Path $pub 'NOTAS.md'
$log = [IO.File]::ReadAllText((Join-Path $repo 'CHANGELOG.md'))
$m = [regex]::Match($log, "(?ms)^## \[?$([regex]::Escape($versao))\]?.*?(?=^#{1,2} |^---|\z)")
$corpo = if ($m.Success) { $m.Value.Trim() } else { "RyujinXVI $versao" }
$corpo += "`n`nBaixe **RyujinXVI-win64.zip**, extraia numa pasta propria e abra o **RyujinXVI.exe**. Quem ja tem o RyujinXVI recebe esta versao pelo proprio launcher.`n`nDiscord: https://discord.gg/z4JXVuchn3"
[IO.File]::WriteAllText($notas, $corpo, (New-Object System.Text.UTF8Encoding($false)))

# 6. A tag e a versao no GitHub.
Invoke-Git tag -a $tag -m "RyujinXVI $versao" | Out-Host
Invoke-Git push origin $tag | Out-Host
if ($LASTEXITCODE -ne 0) { throw "O push da tag $tag falhou." }
$criada = $false
if (Get-Command gh -ErrorAction SilentlyContinue) {
    $antes = $ErrorActionPreference; $ErrorActionPreference = 'Continue'
    & gh auth status 2>$null | Out-Null
    if ($LASTEXITCODE -eq 0) {
        & gh release create $tag $zip (Join-Path $pub 'SHA256SUMS.txt') --repo $dono --title "RyujinXVI $versao" --notes-file $notas
        $criada = $LASTEXITCODE -eq 0
    }
    $ErrorActionPreference = $antes
}
if ($criada) {
    Write-Ok "Versao $tag publicada: https://github.com/$dono/releases/tag/$tag"
    Write-Ok 'Todo launcher RyujinXVI com atualizacao automatica vai instalar esta versao na proxima abertura.'
} else {
    Write-Passo 'Falta so soltar os arquivos na pagina da versao'
    Write-Host "Vou abrir a pagina da versao $tag e a pasta com os arquivos."
    Write-Host '1. Na pagina, o titulo e as notas: copie de NOTAS.md (na pasta que abriu).'
    Write-Host '2. Arraste RyujinXVI-win64.zip e SHA256SUMS.txt para a caixa de anexos.'
    Write-Host '3. Clique em Publish release. Os launchers passam a ver a versao nova.'
    Start-Process "https://github.com/$dono/releases/new?tag=$tag&title=RyujinXVI%20$versao"
    Start-Process explorer.exe $pub
}
