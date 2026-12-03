# Samples ScreenCut's resource use: CPU time, working set and private bytes of screencut.exe and
# any WebView2 processes it started, once a second for -Seconds. Writes a CSV of samples and
# prints a summary. CPU % is of one logical core (100 = one core busy), and also given as % of
# the whole machine.
param([int]$Seconds = 60, [string]$Out = "", [string]$Name = "screencut")
$ErrorActionPreference = 'Stop'
$cores = [Environment]::ProcessorCount
function Get-Tree([int]$root) {
  $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, Name
  $ids = [System.Collections.Generic.HashSet[int]]::new(); [void]$ids.Add($root)
  do {
    $added = $false
    foreach ($p in $all) { if ($ids.Contains([int]$p.ParentProcessId) -and -not $ids.Contains([int]$p.ProcessId)) { [void]$ids.Add([int]$p.ProcessId); $added = $true } }
  } while ($added)
  return $ids
}
$main = Get-Process -Name $Name -ErrorAction Stop | Sort-Object StartTime | Select-Object -First 1
$rows = @()
$prevCpu = $null; $prevT = $null
for ($i = 0; $i -le $Seconds; $i++) {
  $tree = Get-Tree $main.Id
  $procs = foreach ($id in $tree) { Get-Process -Id $id -ErrorAction SilentlyContinue }
  $cpuSec = ($procs | ForEach-Object { $_.TotalProcessorTime.TotalSeconds } | Measure-Object -Sum).Sum
  $ws = ($procs | Measure-Object WorkingSet64 -Sum).Sum / 1MB
  $priv = ($procs | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
  $mainP = Get-Process -Id $main.Id
  $t = Get-Date
  if ($null -ne $prevCpu) {
    $dt = ($t - $prevT).TotalSeconds
    $pct = 100 * ($cpuSec - $prevCpu) / $dt
    $rows += [pscustomobject]@{ t = $i; procs = $procs.Count; cpu_core_pct = [math]::Round($pct, 3); ws_total_mb = [math]::Round($ws, 1); private_total_mb = [math]::Round($priv, 1); ws_main_mb = [math]::Round($mainP.WorkingSet64 / 1MB, 1); private_main_mb = [math]::Round($mainP.PrivateMemorySize64 / 1MB, 1); threads_main = $mainP.Threads.Count }
  }
  $prevCpu = $cpuSec; $prevT = $t
  if ($i -lt $Seconds) { Start-Sleep -Milliseconds 1000 }
}
if ($Out) { $rows | Export-Csv -NoTypeInformation -Path $Out }
$cpuTotal = ($rows | Measure-Object cpu_core_pct -Average).Average
[pscustomobject]@{
  seconds = $Seconds
  processes = ($rows | Select-Object -Last 1).procs
  cpu_avg_core_pct = [math]::Round($cpuTotal, 3)
  cpu_avg_machine_pct = [math]::Round($cpuTotal / $cores, 4)
  cpu_max_core_pct = [math]::Round(($rows | Measure-Object cpu_core_pct -Maximum).Maximum, 3)
  ws_main_mb = ($rows | Select-Object -Last 1).ws_main_mb
  private_main_mb = ($rows | Select-Object -Last 1).private_main_mb
  ws_total_mb = ($rows | Select-Object -Last 1).ws_total_mb
  private_total_mb = ($rows | Select-Object -Last 1).private_total_mb
  threads_main = ($rows | Select-Object -Last 1).threads_main
} | Format-List
