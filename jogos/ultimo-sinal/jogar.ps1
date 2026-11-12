param(
    [string]$Emulator = (Join-Path (Split-Path $PSScriptRoot -Parent) 'Emulador MSX/msx-lab.exe'),
    [string]$Bios,
    [ValidateSet('msx1','msx2')][string]$Machine,
    [string]$Subrom
)
$ErrorActionPreference = 'Stop'
$rom = Join-Path $PSScriptRoot 'build/ultimo-sinal.rom'
if (-not (Test-Path -LiteralPath $rom)) { & (Join-Path $PSScriptRoot 'build.ps1') }
if (-not (Test-Path -LiteralPath $Emulator)) { throw 'MSX Lab nao encontrado. Use -Emulator CAMINHO ou abra a ROM no seu emulador.' }
$configuration = Join-Path $PSScriptRoot 'build/msx-lab.ini'
$savedConfiguration = Join-Path (Split-Path $Emulator -Parent) 'msx-lab.ini'
if (-not (Test-Path -LiteralPath $configuration) -and (Test-Path -LiteralPath $savedConfiguration)) {
    Copy-Item -LiteralPath $savedConfiguration -Destination $configuration
}
$arguments = @('--config', $configuration, '--cart', $rom)
if ($Machine) { $arguments += @('--machine', $Machine) }
if ($Bios) { $arguments += @('--rom', $Bios) }
if ($Subrom) { $arguments += @('--subrom', $Subrom) }
& $Emulator @arguments
