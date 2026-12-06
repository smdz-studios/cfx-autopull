param([string]$Executable = "target/release/cfx-autopull.exe")
$ErrorActionPreference = "Stop"
$root = Join-Path ([System.IO.Path]::GetTempPath()) ("cfx-idle-" + [guid]::NewGuid())
$old = $env:LOCALAPPDATA
$process = $null
try {
    New-Item -ItemType Directory -Force (Join-Path $root "CFX-AutoPull") | Out-Null
    '{"automatic":false,"check_updates":false,"start_with_windows":false,"start_minimized":false}' | Set-Content -Encoding ascii (Join-Path $root "CFX-AutoPull/config.json")
    $env:LOCALAPPDATA = $root
    $process = Start-Process -FilePath (Resolve-Path $Executable).Path -PassThru
    Start-Sleep -Seconds 5
    $process.Refresh()
    if ($process.HasExited) { throw "Application exited before measurement" }
    $startCpu = $process.TotalProcessorTime.TotalSeconds
    $watch = [Diagnostics.Stopwatch]::StartNew()
    Start-Sleep -Seconds 10
    $process.Refresh()
    if ($process.HasExited) { throw "Application exited during measurement" }
    $watch.Stop()
    $metrics = [ordered]@{
        sample_seconds = [math]::Round($watch.Elapsed.TotalSeconds,2)
        cpu_percent_one_core = [math]::Round(100 * ($process.TotalProcessorTime.TotalSeconds - $startCpu) / $watch.Elapsed.TotalSeconds,3)
        working_set_mib = [math]::Round($process.WorkingSet64 / 1MB,2)
        private_memory_mib = [math]::Round($process.PrivateMemorySize64 / 1MB,2)
        threads = $process.Threads.Count
    }
    $metrics | ConvertTo-Json
} finally {
    if ($process -and !$process.HasExited) { Stop-Process -Id $process.Id -Force }
    $env:LOCALAPPDATA = $old
    Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue
}
