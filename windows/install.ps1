# SPDX-License-Identifier: GPL-3.0-or-later
# Installs FruitBridge into any game folder that has VISE. The same files work
# for every one of them. What was there before is kept in FruitBridge-previous.
#   install.ps1 [-Game <folder>] [-Remove]
param([string]$Game = (Get-Location).Path, [switch]$Remove)
$ErrorActionPreference = 'Stop'
$from = $PSScriptRoot
$files = @(Get-Content -LiteralPath (Join-Path $from 'files.txt') | Where-Object { $_ })

if (-not (Test-Path -LiteralPath $Game -PathType Container)) { throw "There is no folder $Game" }
# VISE's own file says where plugins and scripts go. Backups of the game do not count.
$found = @(Get-ChildItem -LiteralPath $Game -Filter vise_core.dll -Recurse -Depth 3 -File -ErrorAction SilentlyContinue |
    Where-Object { Test-Path -LiteralPath (Join-Path $_.DirectoryName 'plugins') -PathType Container })
if ($found.Count -eq 0) { throw "VISE was not found in $Game. Install VISE first, or name the game's folder with -Game." }
if ($found.Count -gt 1) { throw "VISE is there more than once. Name one of these folders with -Game:`n$(($found.DirectoryName) -join "`n")" }
$bin = $found[0].DirectoryName

# A file in use means that this game is open. Nothing is changed then.
foreach ($file in $files + 'vise_core.dll') {
    $path = Join-Path $bin $file
    if (-not (Test-Path -LiteralPath $path)) { continue }
    try { [IO.File]::Open($path, 'Open', 'ReadWrite', 'None').Dispose() }
    catch { throw "Close the game first, and wait until Android has powered off. In use: $path" }
}

$previous = Join-Path $bin 'FruitBridge-previous'
$old = @($files | Where-Object { Test-Path -LiteralPath (Join-Path $bin $_) })
# Files that stay the same need no copy. FFmpeg alone is over 200 MB.
if (-not $Remove) {
    $old = @($old | Where-Object { (Get-FileHash -LiteralPath (Join-Path $bin $_)).Hash -ne (Get-FileHash -LiteralPath (Join-Path $from $_)).Hash })
    $files = @($files | Where-Object { $old -contains $_ -or -not (Test-Path -LiteralPath (Join-Path $bin $_)) })
}
if ($old) {
    $keep = Join-Path $previous (Get-Date -Format 'yyyyMMdd-HHmmss')
    foreach ($file in $old) {
        $to = Join-Path $keep $file
        New-Item -ItemType Directory -Force (Split-Path $to) | Out-Null
        Copy-Item -LiteralPath (Join-Path $bin $file) $to
    }
    Write-Host "The previous version is in $keep"
}
if ($Remove) {
    foreach ($file in $old) { Remove-Item -LiteralPath (Join-Path $bin $file) }
    Write-Host "FruitBridge was removed from $bin. Your settings and Android's data stay."
    return
}
foreach ($file in $files) {
    $to = Join-Path $bin $file
    New-Item -ItemType Directory -Force (Split-Path $to) | Out-Null
    Copy-Item -LiteralPath (Join-Path $from $file) $to -Force
    if ((Get-FileHash -LiteralPath $to).Hash -ne (Get-FileHash -LiteralPath (Join-Path $from $file)).Hash) { throw "Not copied well: $to" }
}
# The player's settings are never replaced.
$settings = Join-Path $bin 'plugins\FruitBridge\FruitBridge.ini'
if (-not (Test-Path -LiteralPath $settings)) { Copy-Item -LiteralPath (Join-Path $from 'FruitBridge.ini') $settings }
Write-Host "FruitBridge is installed in $bin"
