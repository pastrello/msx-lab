param([string]$Assembler = $env:SJASMPLUS)
$ErrorActionPreference = 'Stop'
if (-not $Assembler) {
    $localTool = Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'tools/sjasmplus') -Filter sjasmplus.exe -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($localTool) { $Assembler = $localTool.FullName }
    else { $toolCommand = Get-Command sjasmplus -ErrorAction SilentlyContinue; if ($toolCommand) { $Assembler = $toolCommand.Source } }
}
if (-not $Assembler) { throw 'Instale SjASMPlus 1.24.0 ou indique -Assembler CAMINHO. Veja README.md.' }
New-Item -ItemType Directory -Force -Path (Join-Path $PSScriptRoot 'build') | Out-Null
Push-Location $PSScriptRoot
try {
    & $Assembler '--raw=build/ultimo-sinal.rom' '--sym=build/symbols.txt' 'src/main.asm'
    if ($LASTEXITCODE -ne 0) { throw "Montagem falhou: $LASTEXITCODE" }
    if ((Get-Item -LiteralPath 'build/ultimo-sinal.rom').Length -ne 16384) { throw 'Tamanho de ROM inesperado.' }
    Write-Host 'ROM pronta: build/ultimo-sinal.rom (16 KiB)'
} finally { Pop-Location }
