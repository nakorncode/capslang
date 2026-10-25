<#
.SYNOPSIS
Shows whether CapsLang was the first user app started after the last boot, and what its log recorded.

.DESCRIPTION
Read-only. Lists the processes in your session that started after the last boot, in start order,
marks CapsLang, and prints the CapsLang diagnostic log lines from the last boot.

.EXAMPLE
powershell -ExecutionPolicy Bypass -File scripts\check-startup-order.ps1
#>
param(
    [int] $Top = 15
)

$ErrorActionPreference = "Stop"

$boot = (Get-CimInstance Win32_OperatingSystem).LastBootUpTime
$sessionId = (Get-Process -Id $PID).SessionId

$started = Get-Process -ErrorAction SilentlyContinue |
    Where-Object { $_.SessionId -eq $sessionId -and $_.StartTime -ge $boot } |
    Sort-Object StartTime |
    ForEach-Object {
        [pscustomobject]@{
            Start = $_.StartTime
            Name  = $_.ProcessName
            Id    = $_.Id
        }
    }

Write-Host "Last boot:  $boot"
Write-Host ""

if (-not $started) {
    Write-Host "No processes in this session started after the last boot."
    exit 0
}

$first = $started | Select-Object -First 1
Write-Host "First user-session processes after boot (session $sessionId):"
$started | Select-Object -First $Top | ForEach-Object {
    $offset = ($_.Start - $boot).TotalSeconds
    $mark = if ($_.Name -eq "CapsLang") { "  <== CapsLang" } else { "" }
    "{0,8:N2}s  {1,-28} pid={2}{3}" -f $offset, $_.Name, $_.Id, $mark
}

$capsLang = $started | Where-Object { $_.Name -eq "CapsLang" } | Select-Object -First 1
Write-Host ""
if ($capsLang) {
    $rank = [array]::IndexOf(@($started.Name), "CapsLang") + 1
    $behind = ($capsLang.Start - $first.Start).TotalSeconds
    Write-Host ("CapsLang started #{0} of {1} user processes, {2:N2}s after the first one ({3})." -f $rank, $started.Count, $behind, $first.Name)
    if ($rank -eq 1) {
        Write-Host "Result: CapsLang was the first user process after boot." -ForegroundColor Green
    } else {
        Write-Host ("Result: CapsLang was not first. Started before it: {0}" -f (($started | Select-Object -First ($rank - 1)).Name -join ", ")) -ForegroundColor Yellow
    }
} else {
    Write-Host "CapsLang is not running in this session." -ForegroundColor Yellow
}

$log = Join-Path $env:LOCALAPPDATA "CapsLang\capslang.log"
Write-Host ""
if (Test-Path $log) {
    Write-Host "CapsLang log since last boot ($log):"
    $lines = Get-Content $log | Where-Object {
        try { ([datetime]($_.Substring(0, 23))) -ge $boot } catch { $false }
    }
    if ($lines) { $lines | ForEach-Object { "  $_" } } else { "  (no entries since the last boot)" }
} else {
    Write-Host "No CapsLang log yet: $log"
}
