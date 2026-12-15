# RyujinXVI - compilacao com PGO (otimizacao guiada por perfil), em tres passos:
#   1. compila uma versao de TREINO que anota o caminho quente do codigo (saida\pgo-treino);
#   2. voce joga 10-15 minutos com ela (e a medicao: rua de dia, dirigindo, tiroteio, mirando);
#   3. junta as anotacoes e compila a versao final, otimizada pelo que o jogo realmente executa.
# -Nativo: tambem com as instrucoes do seu processador (so para o seu PC, nunca para publicar).
# -SoFinal: pula o treino e usa as anotacoes que ja estao em saida\pgo-dados.
param([switch]$Nativo, [switch]$SoFinal, [string]$ShadersDe, [string]$Repositorio)
. (Join-Path $PSScriptRoot 'comum.ps1')
$repo = $Script:Repo
$final = Join-Path $repo 'saida\RyujinXVI'
$treino = Join-Path $repo 'saida\pgo-treino'
$comum = @{}
if ($Nativo) { $comum.Nativo = $true }
if ($ShadersDe) { $comum.ShadersDe = $ShadersDe }
if ($Repositorio) { $comum.Repositorio = $Repositorio }

if (-not $SoFinal) {
    & (Join-Path $PSScriptRoot 'compilar.ps1') -Modo pgo-gerar -Saida $treino @comum
    # A versao de treino usa as mesmas escolhas do launcher e do nucleo da versao final, se ja existir.
    foreach ($nome in 'launcher-config.json', 'opcoes.ini') {
        $de = Join-Path $final $nome
        if ((Test-Path -LiteralPath $de) -and -not (Test-Path -LiteralPath (Join-Path $treino $nome))) { Copy-Item -LiteralPath $de -Destination $treino }
    }
    Write-Passo 'Agora o treino'
    Write-Host "1. Abra $treino\RyujinXVI.exe (vai abrir agora)."
    Write-Host '2. Na primeira vez escolha a pasta do jogo. Jogue 10 a 15 minutos: rua de dia, dirigir rapido, tiroteio, mirar.'
    Write-Host '3. Feche o jogo PELO MENU do jogo (nao mate o processo: as anotacoes sao gravadas ao fechar).'
    Write-Host '4. Volte aqui e aperte Enter.'
    Start-Process -FilePath (Join-Path $treino 'RyujinXVI.exe') -WorkingDirectory $treino
    Read-Host 'Aperte Enter depois de jogar e fechar o jogo'
}
& (Join-Path $PSScriptRoot 'compilar.ps1') -Modo pgo-usar -Saida $final @comum
Write-Ok 'PGO pronto: saida\RyujinXVI tem a versao final otimizada.'
