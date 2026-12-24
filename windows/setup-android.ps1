# SPDX-License-Identifier: GPL-3.0-or-later
# Prepares Virtual Android: Google's emulator, its tools and Android 16 with Google Play.
# Everything comes from Google, is checked, and stays in FruitBridge's own folder.
#   setup-android.ps1 [-Game <folder>] [-Files <folder with the zip files>]
param([string]$Game = (Get-Location).Path, [string]$Files = (Join-Path $env:USERPROFILE 'Downloads'))
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$parts = @(
    @{ Name = 'platform-tools_r37.0.3-win.zip'; Path = ''; Size = 8188601; Sha1 = '7fea85bc18d0480bc81d3603952d666f49496e5a'; To = ''; Has = 'platform-tools\adb.exe' }
    @{ Name = 'emulator-windows_x64-16970787.zip'; Path = ''; Size = 456613348; Sha1 = '7599293267e61ce67423f87848ff8219da09258b'; To = ''; Has = 'emulator\emulator.exe' }
    @{ Name = 'x86_64-36_r07.zip'; Path = 'sys-img/google_apis_playstore/'; Size = 1924689206; Sha1 = '16fa3c441d29fde6c9eea2f766eecf77032d68b4'
       To = 'system-images\android-36\google_apis_playstore'; Has = 'system-images\android-36\google_apis_playstore\x86_64\system.img' }
)
$found = @(Get-ChildItem -LiteralPath $Game -Filter fruitbridge.exe -Recurse -Depth 5 -File -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -notlike '*FruitBridge-previous*' -and $_.Directory.Name -eq 'FruitBridge' -and $_.Directory.Parent.Name -eq 'plugins' })
if ($found.Count -ne 1) { throw "Install FruitBridge first, and name the game's folder with -Game. Found here: $($found.Count)" }
$sdk = Join-Path $found[0].DirectoryName 'android\sdk'
$missing = @($parts | Where-Object { -not (Test-Path -LiteralPath (Join-Path $sdk $_.Has)) })
if ($missing) {
    Write-Host "This gets from Google: $(($missing | ForEach-Object { $_.Name }) -join ', ')"
    Write-Host 'Google''s terms apply: https://developer.android.com/studio/terms'
    if ((Read-Host 'Have you read them and do you accept them? (yes/no)') -ne 'yes') { Write-Host 'Nothing was changed.'; return }
    $free = (Get-Item -LiteralPath $found[0].DirectoryName).PSDrive.Free
    if ($free -lt 16GB) { throw "Virtual Android needs about 16 GB. This drive has $([int]($free / 1GB)) GB free." }
    New-Item -ItemType Directory -Force $sdk | Out-Null
}
foreach ($part in $missing) {
    $zip = Join-Path $Files $part.Name
    $good = { (Test-Path -LiteralPath $zip) -and (Get-Item -LiteralPath $zip).Length -eq $part.Size -and (Get-FileHash -LiteralPath $zip -Algorithm SHA1).Hash -eq $part.Sha1 }
    if (-not (& $good)) {
        New-Item -ItemType Directory -Force $Files | Out-Null
        Write-Host "Downloading $($part.Name) ($([math]::Round($part.Size / 1MB)) MB). If it stops, run this again: it goes on from there."
        & curl.exe --fail --location --continue-at - --retry 5 --output $zip "https://dl.google.com/android/repository/$($part.Path)$($part.Name)"
        if (-not (& $good)) { throw "$zip is not Google's file. Delete it and run this again." }
    }
    Write-Host "Unpacking $($part.Name)"
    # In a folder of its own first, so that a half unpacked one is never used.
    $new = Join-Path $sdk "new-$([guid]::NewGuid().ToString('N'))"
    New-Item -ItemType Directory $new | Out-Null
    try {
        & "$env:SystemRoot\System32\tar.exe" -xf $zip -C $new
        if ($LASTEXITCODE) { throw "$zip could not be unpacked" }
        $to = Join-Path $sdk $part.To
        New-Item -ItemType Directory -Force $to | Out-Null
        foreach ($item in Get-ChildItem -LiteralPath $new) {
            if (Test-Path -LiteralPath (Join-Path $to $item.Name)) { throw "$(Join-Path $to $item.Name) exists but is not complete. Move it away and run this again." }
            Move-Item -LiteralPath $item.FullName $to
        }
    } finally { Remove-Item -LiteralPath $new -Recurse -Force -ErrorAction SilentlyContinue }
    if (-not (Test-Path -LiteralPath (Join-Path $sdk $part.Has))) { throw "$($part.Has) is missing after unpacking" }
}
$said = (& (Join-Path $sdk 'emulator\emulator.exe') -accel-check 2>&1) -join ' '
if ($said -match 'is installed and usable') {
    Write-Host 'Virtual Android is ready. Its zip files are no longer needed.'
} else {
    Write-Warning "Windows cannot run Android fast enough yet: $said"
    Write-Host 'Turn on virtualization in the BIOS, and "Windows Hypervisor Platform" under "Turn Windows features on or off". Then restart Windows.'
}
