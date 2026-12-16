# Pixeladão: updates the launcher package version for a VODKA-based release.
# Release versions end in .28: 1.3.28, 1.4.28, ...
#   tools/pixeladao-maintenance\version.ps1 -Version 1.4.28 -VodkaBase 0.5.3
#   tools/pixeladao-maintenance\version.ps1 -Next -VodkaBase 0.5.3
param(
    [string]$Version,
    [Parameter(Mandatory = $true)][string]$VodkaBase,
    [switch]$Next
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)

function Read-Text([string]$path) { [IO.File]::ReadAllText($path) }
function Write-Text([string]$path, [string]$text) { [IO.File]::WriteAllText($path, $text, [Text.UTF8Encoding]::new($false)) }
function Set-FirstMatch([string]$path, [string]$pattern, [string]$replacement) {
    $text = Read-Text $path
    $updated = [regex]::Replace($text, $pattern, $replacement, 1)
    if ($updated -ceq $text) { throw "Nao encontrei o campo de versao em $path." }
    Write-Text $path $updated
}

$packageJson = Join-Path $root 'launcher\package.json'
$current = ([regex]::Match((Read-Text $packageJson), '"version"\s*:\s*"([^"]+)"')).Groups[1].Value
if ($Next) {
    $parts = $current.Split('.')
    $Version = '{0}.{1}.28' -f [int]$parts[0], ([int]$parts[1] + 1)
}
if ($Version -notmatch '^\d+\.\d+\.28$') { throw "A versao do Pixeladão tem que terminar em .28 (pedida: '$Version')." }
if ($VodkaBase -notmatch '^\d+\.\d+\.\d+$') { throw "Base VODKA invalida: '$VodkaBase'." }
$VodkaBase = $VodkaBase.TrimStart('v')

Set-FirstMatch $packageJson '("version"\s*:\s*")[^"]+(")' "`${1}$Version`${2}"

$cargo = Join-Path $root 'launcher\src-tauri\Cargo.toml'
Set-FirstMatch $cargo '(?ms)(\[package\]\s*\r?\nname = "pixeladao-launcher"\r?\nversion = ")[^"]+(")' "`${1}$Version`${2}"

$lock = Join-Path $root 'launcher\src-tauri\Cargo.lock'
Set-FirstMatch $lock '(?ms)(\[\[package\]\]\r?\nname = "pixeladao-launcher"\r?\nversion = ")[^"]+(")' "`${1}$Version`${2}"

$conf = Join-Path $root 'launcher\src-tauri\tauri.conf.json'
Set-FirstMatch $conf '("version"\s*:\s*")[^"]+(")' "`${1}$Version`${2}"

foreach ($path in @($packageJson, $cargo, $lock, $conf)) {
    if (-not (Read-Text $path).Contains($Version)) { throw "Nao consegui gravar a versao $Version em $path." }
}
"Pixeladão $Version (base VODKA $VodkaBase)"
