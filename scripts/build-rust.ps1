param(
    [switch]$Release,
    [string[]]$Targets = @("arm64-v8a", "armeabi-v7a", "x86_64")
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent $ScriptDir
$RustDir = $ProjectRoot
$JniLibsDir = Join-Path $ProjectRoot "android\app\src\main\jniLibs"

# Locate NDK automatically from ANDROID_NDK_HOME or ANDROID_HOME
if (-not $env:ANDROID_NDK_HOME) {
    $sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { "D:\dev\android-sdk" }
    $ndkRoot = Join-Path $sdk "ndk"
    if (Test-Path $ndkRoot) {
        $latestNdk = Get-ChildItem $ndkRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1
        if ($latestNdk) {
            $env:ANDROID_NDK_HOME = $latestNdk.FullName
        }
    }
}

if (-not $env:ANDROID_NDK_HOME -or -not (Test-Path $env:ANDROID_NDK_HOME)) {
    throw "ANDROID_NDK_HOME not found. Set ANDROID_NDK_HOME or install Android NDK under ANDROID_HOME\ndk."
}

Write-Host "Using NDK: $env:ANDROID_NDK_HOME" -ForegroundColor Cyan

# Ensure MSVC linker is available for Rust build scripts on Windows
if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    $vcvars = @(
        "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvars64.bat"
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1

    if ($vcvars) {
        Write-Host "Loading MSVC environment from $vcvars" -ForegroundColor Cyan
        cmd /c "`"$vcvars`" >nul && set" | ForEach-Object {
            if ($_ -match "^([^=]+)=(.*)$") {
                [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
            }
        }
    }
}

# Enforce 16 KB ELF page-size alignment for Google Play Android 15+ compliance
$env:RUSTFLAGS = "-C link-arg=-Wl,-z,max-page-size=16384"

$argsList = @("ndk", "--platform", "26", "-o", $JniLibsDir)
foreach ($t in $Targets) {
    $argsList += @("-t", $t)
}
$argsList += @("build", "-p", "pocket-paws-jni")
if ($Release) {
    $argsList += "--release"
}

Push-Location $RustDir
try {
    Write-Host "Running: cargo $($argsList -join ' ')" -ForegroundColor Yellow
    & cargo @argsList
    if ($LASTEXITCODE -ne 0) {
        throw "cargo ndk build failed with exit code $LASTEXITCODE"
    }
    Write-Host "Built JNI libraries into $JniLibsDir" -ForegroundColor Green
} finally {
    Pop-Location
}
