# Pixeladão: updates the launcher package version for a VODKA-based release.
# Accepts semantic versions such as 0.1.1 and the upstream .28 scheme (1.3.28, 1.4.28, ...).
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
    $regex = [regex]::new($pattern)
    if (-not $regex.IsMatch($text)) { throw "Nao encontrei o campo de versao em $path." }
    $updated = $regex.Replace($text, $replacement, 1)
    if ($updated -cne $text) { Write-Text $path $updated }
}

$packageJson = Join-Path $root 'launcher\package.json'
$current = ([regex]::Match((Read-Text $packageJson), '"version"\s*:\s*"([^"]+)"')).Groups[1].Value
if ($Next) {
    $parts = $current.Split('.')
    if ($parts.Length -ne 3) { throw "Versao atual invalida: '$current'." }
    $Version = '{0}.{1}.28' -f [int]$parts[0], ([int]$parts[1] + 1)
}
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Versao semantica invalida do Pixeladão: '$Version'." }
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
