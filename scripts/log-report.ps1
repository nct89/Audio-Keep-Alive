# Summarise the latest Audio Keep-Alive session for bug triage.
# Usage:  .\scripts\log-report.ps1 [-EventsPath <path>] [-Session <id>] [-LastEvents <n>]
param(
    [string]$EventsPath,
    [string]$Session,
    [int]$LastEvents = 12
)

$root = Split-Path -Parent $PSScriptRoot
if (-not $EventsPath) { $EventsPath = Join-Path $root 'logs\events.jsonl' }

if (-not (Test-Path $EventsPath)) {
    Write-Error "Event log not found: $EventsPath"
    exit 1
}

$events = @()
foreach ($line in Get-Content -Path $EventsPath -Encoding UTF8) {
    if (-not $line.Trim()) { continue }
    try { $events += ($line | ConvertFrom-Json) } catch { }
}
if ($events.Count -eq 0) {
    Write-Host 'No parsed events in the log.'
    exit 0
}

if (-not $Session) {
    # Prefer the most recent real app run; skip short `--scan` CLI sessions so
    # a diagnostic scan does not hide the running app's session.
    $boot = $events | Where-Object { $_.event -eq 'app_boot' -and -not ($_.args -contains '--scan') } | Select-Object -Last 1
    if (-not $boot) {
        $boot = $events | Where-Object { $_.event -eq 'app_boot' } | Select-Object -Last 1
    }
    $Session = if ($boot) { $boot.session } else { $events[-1].session }
}

$sessionEvents = @($events | Where-Object { $_.session -eq $Session })
if ($sessionEvents.Count -eq 0) {
    Write-Host "Session not found: $Session"
    exit 0
}

Write-Host "== Session $Session ==" -ForegroundColor Cyan
$boot = $sessionEvents | Where-Object { $_.event -eq 'app_boot' } | Select-Object -First 1
if ($boot) {
    Write-Host ("exe: {0}  console={1}" -f $boot.exe, $boot.console)
}
Write-Host ("events: {0}  first={1}  last={2}" -f $sessionEvents.Count, $sessionEvents[0].ts, $sessionEvents[-1].ts)

$last = $sessionEvents[-1]
Write-Host ("last event: {0} ({1})" -f $last.event, $last.level)

$exits = @($sessionEvents | Where-Object { $_.event -eq 'app_exit' })
if ($exits.Count -eq 0) {
    Write-Warning 'No app_exit in this session (still running, or the process was killed/crashed/suspended).'
} else {
    Write-Host ("app_exit: {0}" -f (($exits | ForEach-Object { $_.reason }) -join ', '))
}

$engine = @($sessionEvents | Where-Object { $_.event -in @('engine_phase', 'stream_started', 'stream_reconnected', 'stream_stopped', 'device_lost', 'stream_open_failed', 'stream_write_failed', 'engine_waiting', 'engine_command_start', 'engine_command_stop') })
Write-Host ''
Write-Host '-- Engine timeline (last 20) --' -ForegroundColor Cyan
$engine | Select-Object -Last 20 | ForEach-Object {
    $extra = ''
    if ($_.event -eq 'engine_phase') { $extra = " $($_.from) -> $($_.to)" }
    elseif ($_.event -eq 'stream_stopped') { $extra = " reason=$($_.reason)" }
    elseif ($_.event -eq 'stream_open_failed') { $extra = " error=$($_.error)" }
    elseif ($_.event -eq 'device_lost') { $extra = " frames=$($_.frames_written)" }
    elseif ($_.event -eq 'engine_waiting') { $extra = " device=$($_.device_name)" }
    elseif ($_.event -eq 'stream_started' -or $_.event -eq 'stream_reconnected') { $extra = " rate=$($_.sample_rate) channels=$($_.channels)" }
    elseif ($_.event -eq 'engine_command_start') { $extra = " device=$($_.device_name) connected=$($_.connected)" }
    "{0} {1}{2}" -f $_.ts, $_.event, $extra
}

$hb = @($sessionEvents | Where-Object { $_.event -eq 'heartbeat' })
Write-Host ''
Write-Host '-- Heartbeats --' -ForegroundColor Cyan
if ($hb.Count -eq 0) {
    Write-Host 'No heartbeat logged (engine never enabled, or stopped before the first 60 s mark).'
} else {
    $hb | Select-Object -Last 8 | ForEach-Object {
        "ts=$($_.ts) phase=$($_.phase) uptime=$($_.uptime_secs)s waiting=$($_.waiting_secs)s frames=$($_.frames_written) reconnects=$($_.reconnects) cpu=$([math]::Round([double]$_.cpu_percent,1))%"
    }
    if ($hb.Count -ge 2) {
        $a = $hb[-2]; $b = $hb[-1]
        $dt = ([datetime]$b.ts - [datetime]$a.ts).TotalSeconds
        if ($dt -gt 0) {
            $fps = ($b.frames_written - $a.frames_written) / $dt
            Write-Host ("rate between last two heartbeats: {0:N0} frames/s (expected ~48000 while running)" -f $fps)
        }
    }
}

$problems = @($sessionEvents | Where-Object { $_.level -in @('WARN', 'ERROR') })
Write-Host ''
Write-Host ("-- WARN/ERROR ({0}) --" -f $problems.Count) -ForegroundColor Yellow
if ($problems.Count -gt 0) {
    $problems | Select-Object -Last 15 | ForEach-Object {
        "{0} {1} {2} {3}" -f $_.ts, $_.level, $_.event, $(if ($_.error) { $_.error } elseif ($_.reason) { $_.reason } else { '' })
    }
}

Write-Host ''
Write-Host ("-- Last {0} events --" -f $LastEvents) -ForegroundColor Cyan
$sessionEvents | Select-Object -Last $LastEvents | ForEach-Object {
    "{0} {1,-5} {2}" -f $_.ts, $_.level, $_.event
}
