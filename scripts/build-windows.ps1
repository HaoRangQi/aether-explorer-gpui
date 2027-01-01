[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

if ($env:OS -ne "Windows_NT") {
    throw "Run this script on native Windows with the MSVC toolchain."
}
Get-Command cargo -ErrorAction Stop | Out-Null
Get-Command rustc -ErrorAction Stop | Out-Null
Get-Command python -ErrorAction Stop | Out-Null
$rustInfo = & rustc -vV
if ($LASTEXITCODE -ne 0 -or ($rustInfo -join "`n") -notmatch "(?m)^host: x86_64-pc-windows-msvc\r?$") {
    throw "This build requires native x86_64-pc-windows-msvc Rust."
}

$repositoryRoot = Split-Path -Parent $PSScriptRoot
$target = "x86_64-pc-windows-msvc"
$targetParent = Join-Path $repositoryRoot "target"
$outputParent = Join-Path $repositoryRoot "dist"
$buildRoot = Join-Path $targetParent "windows-package"
$outputRoot = Join-Path $outputParent "windows"
$stagingRoot = Join-Path $outputRoot ".building"
$packageRoot = Join-Path $outputRoot "Aether Explorer GPUI"
$archivePath = Join-Path $outputRoot "aether-explorer-windows-x86_64.zip"

function Assert-PlainDirectory([string]$Path, [switch]$Recurse) {
    $item = Get-Item -LiteralPath $Path -Force -ErrorAction SilentlyContinue
    if ($null -ne $item) {
        if (-not $item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw "Refusing build path that is a file or reparse point: $Path"
        }
        if ($Recurse) {
            foreach ($child in Get-ChildItem -LiteralPath $Path -Force) {
                if ($child.Attributes -band [IO.FileAttributes]::ReparsePoint) {
                    throw "Refusing build output containing a reparse point: $($child.FullName)"
                }
                if ($child.PSIsContainer) {
                    Assert-PlainDirectory $child.FullName -Recurse
                }
            }
        }
    }
}

function Remove-OwnedDirectory([string]$Path) {
    # 只允许删除本脚本的固定输出；不清理共享 target 或其他平台的包。
    if ($Path -notin @($buildRoot, $outputRoot)) {
        throw "Refusing to remove a directory outside Windows build outputs: $Path"
    }
    Assert-PlainDirectory $targetParent
    Assert-PlainDirectory $outputParent
    Assert-PlainDirectory $Path -Recurse
    if (Test-Path -LiteralPath $Path) {
        Remove-Item -LiteralPath $Path -Recurse -Force
    }
}

foreach ($path in @($targetParent, $outputParent, $buildRoot, $outputRoot)) {
    Assert-PlainDirectory $path
}
$noticeFiles = @("LICENSE", "THIRD_PARTY_NOTICES.md")
foreach ($name in @("Cargo.toml") + $noticeFiles) {
    if (-not (Test-Path -LiteralPath (Join-Path $repositoryRoot $name) -PathType Leaf)) {
        throw "Required repository file not found: $name"
    }
}

$succeeded = $false
Push-Location $repositoryRoot
try {
    Remove-OwnedDirectory $buildRoot
    Remove-OwnedDirectory $outputRoot
    New-Item -ItemType Directory -Path $stagingRoot -Force | Out-Null
    & python scripts/build-plugins.py
    if ($LASTEXITCODE -ne 0) { throw "Plugin package build failed." }
    & cargo build --release --locked --package aether-gpui --package aether-plugin-host --target $target --target-dir $buildRoot
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo build failed with exit code $LASTEXITCODE."
    }
    $releaseDirectory = Join-Path (Join-Path $buildRoot $target) "release"
    $executable = Join-Path $releaseDirectory "aether-gpui.exe"
    if (-not (Test-Path -LiteralPath $executable -PathType Leaf)) {
        throw "Built executable not found: $executable"
    }
    Copy-Item -LiteralPath $executable -Destination $stagingRoot
    $helper = Join-Path $releaseDirectory "aether-plugin-host.exe"
    if (-not (Test-Path -LiteralPath $helper -PathType Leaf)) { throw "Built plugin helper not found: $helper" }
    Copy-Item -LiteralPath $helper -Destination $stagingRoot
    $plugins = Join-Path $stagingRoot "plugins"
    New-Item -ItemType Directory -Path $plugins -Force | Out-Null
    $themes = Join-Path $plugins "Themes"
    New-Item -ItemType Directory -Path $themes -Force | Out-Null
    $theme = Join-Path (Join-Path $repositoryRoot "plugins/themes") "chinese-elegance-v2.json"
    Copy-Item -LiteralPath $theme -Destination $themes
    $materials = Join-Path $plugins "Materials"
    New-Item -ItemType Directory -Path $materials -Force | Out-Null
    foreach ($name in @("native-glass.json", "wallpaper-refraction.json", "toolbar-glass.json")) {
        $material = Join-Path (Join-Path $repositoryRoot "plugins/materials") $name
        Copy-Item -LiteralPath $material -Destination $materials
    }
    $skins = Join-Path $plugins "Skins"
    New-Item -ItemType Directory -Path $skins -Force | Out-Null
    foreach ($name in @("mulan.json", "qingyu.json", "yehang.json", "zhuxu.json")) {
        $skin = Join-Path (Join-Path $repositoryRoot "plugins/skins") $name
        Copy-Item -LiteralPath $skin -Destination $skins
    }
    $discover = Join-Path $plugins "Discover"
    New-Item -ItemType Directory -Path $discover -Force | Out-Null
    $finderClassic = Join-Path $repositoryRoot "examples/skins/finder-classic.json"
    Copy-Item -LiteralPath $finderClassic -Destination $discover
    $catalogFile = Join-Path (Join-Path $repositoryRoot "plugins/code") "catalog.json"
    if (-not (Test-Path -LiteralPath $catalogFile -PathType Leaf)) { throw "Built plugin package not found: $catalogFile" }
    $catalog = Get-Content -LiteralPath $catalogFile -Raw -Encoding UTF8 | ConvertFrom-Json
    if ($catalog.schemaVersion -ne 1 -or @($catalog.packages).Count -lt 1) { throw "Invalid plugin catalog" }
    Copy-Item -LiteralPath $catalogFile -Destination $plugins
    foreach ($entry in $catalog.packages) {
        $name = $entry.file
        if ($name -cnotmatch '^[a-z0-9-]+\.aether-plugin$') { throw "Invalid plugin package name" }
        $pluginPackage = Join-Path (Join-Path $repositoryRoot "plugins/code") $name
        if (-not (Test-Path -LiteralPath $pluginPackage -PathType Leaf)) {
            throw "Built plugin package not found: $pluginPackage"
        }
        Copy-Item -LiteralPath $pluginPackage -Destination $plugins
    }
    Get-ChildItem -LiteralPath $releaseDirectory -Filter "*.dll" -File |
        Copy-Item -Destination $stagingRoot
    foreach ($name in $noticeFiles) {
        Copy-Item -LiteralPath (Join-Path $repositoryRoot $name) -Destination $stagingRoot
    }
    Move-Item -LiteralPath $stagingRoot -Destination $packageRoot
    Compress-Archive -LiteralPath $packageRoot -DestinationPath $archivePath -CompressionLevel Optimal
    $succeeded = $true
    Write-Output "Built: $packageRoot"
    Write-Output "Archive: $archivePath"
} finally {
    try {
        Remove-OwnedDirectory $buildRoot
        if (-not $succeeded) {
            Remove-OwnedDirectory $outputRoot
        }
    } finally {
        Pop-Location
    }
}
