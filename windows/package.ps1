# SPDX-License-Identifier: GPL-3.0-or-later
# Puts together the folder that players get.
#   package.ps1 -Out <new folder> -Receiver <fruitbridge.exe> -Tools <folder with ffmpeg.exe and tools\scrcpy>
param([Parameter(Mandatory)][string]$Out, [Parameter(Mandatory)][string]$Receiver, [Parameter(Mandatory)][string]$Tools)
$ErrorActionPreference = 'Stop'
if (Test-Path -LiteralPath $Out) { throw "$Out exists already" }
$root = Split-Path $PSScriptRoot
$parts = [ordered]@{
    'plugins\FruitBridge.asi' = "$PSScriptRoot\build\FruitBridge.asi"
    'plugins\FruitBridge\fruitbridge.exe' = $Receiver
    'plugins\FruitBridge\ffmpeg.exe' = "$Tools\ffmpeg.exe"
    'scripts\fruitbridge.luau' = "$PSScriptRoot\scripts\fruitbridge.luau"
    'scripts\lib\fruitbridge-icon.png' = "$root\assets\fruitbridge-icon-256.png"
    'scripts\lib\fruitbridge-letters.png' = "$root\assets\letters.png"
}
# Only ADB and the program for the phone are used, not scrcpy's own window.
foreach ($name in 'adb.exe', 'AdbWinApi.dll', 'AdbWinUsbApi.dll', 'scrcpy-server', 'LICENSE.txt') {
    $parts["plugins\FruitBridge\tools\scrcpy\$name"] = "$Tools\tools\scrcpy\$name"
}
foreach ($part in $parts.GetEnumerator()) {
    $to = Join-Path $Out $part.Key
    New-Item -ItemType Directory -Force (Split-Path $to) | Out-Null
    Copy-Item -LiteralPath $part.Value $to
}
Copy-Item "$PSScriptRoot\install.ps1", "$PSScriptRoot\setup-android.ps1", "$PSScriptRoot\FruitBridge.ini", "$PSScriptRoot\README.md", "$PSScriptRoot\LEEME.md", "$PSScriptRoot\NOTICES.md", "$root\LICENSE" $Out
$parts.Keys | Set-Content (Join-Path $Out 'files.txt')
