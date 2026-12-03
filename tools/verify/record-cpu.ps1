# Recording CPU, base build against new, alternating over three rounds. Each run records a
# 1280x720 area (640,360 to 1920,1080) of whatever is on screen: 20 s still, then 20 s with the
# pointer moving through it at about 60 moves a second. Settings and History are backed up
# first and restored exactly afterwards; the recordings made are moved into -Out\recordings.
# -Out holds base\screencut.exe and new\screencut.exe, and receives the CSVs and results.txt.
param([Parameter(Mandatory)][string]$Out, [int]$Rounds = 3)
$ErrorActionPreference = 'Stop'
$S = $Out
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
$drv = "$root\tools\verify\sc.ps1"
$m = "$root\tools\verify\measure.ps1"
$settings = Join-Path $env:APPDATA 'ScreenCut\settings.json'
$captures = Join-Path $env:LOCALAPPDATA 'ScreenCut\captures'
$videos = Join-Path $env:USERPROFILE 'Videos\ScreenCut'
if (Get-Process screencut -ErrorAction SilentlyContinue) { throw 'ScreenCut is already running; not touching it' }

function TreeHash($dir) { @(Get-ChildItem -LiteralPath $dir -File -Recurse -Force | Sort-Object FullName | ForEach-Object { $_.FullName.Substring($dir.Length) + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash }) -join "`n" }
$backup = Join-Path $S ('backup-' + [guid]::NewGuid())
New-Item -Type Directory -Force $backup | Out-Null
$original = TreeHash $captures
$settingsHash = (Get-FileHash $settings).Hash
Copy-Item -LiteralPath $settings -Destination "$backup\settings.json"
Copy-Item -LiteralPath $captures -Destination "$backup\captures" -Recurse
$videosBefore = @(Get-ChildItem -LiteralPath $videos -File -ErrorAction SilentlyContinue | ForEach-Object FullName)

function Invoke-Drive { powershell -NoProfile -ExecutionPolicy Bypass -File $drv @args | Out-Null }
function Get-Usage($tag) {
  $r = powershell -NoProfile -ExecutionPolicy Bypass -File $m -Seconds 20 -Out "$S\$tag.csv" | Out-String
  $avg = [regex]::Match($r, 'cpu_avg_core_pct\s*:\s*([\d.]+)').Groups[1].Value
  $max = [regex]::Match($r, 'cpu_max_core_pct\s*:\s*([\d.]+)').Groups[1].Value
  "$tag avg $avg max $max" | Tee-Object -FilePath "$S\results.txt" -Append
}
$mover = {
  param($inputCs)
  Add-Type -Path $inputCs -ReferencedAssemblies System.Drawing
  [SC]::Init()
  for ($i = 0; $i -lt 1500; $i++) { [SC]::Move(700 + ($i * 7) % 1100, 500 + ($i * 13) % 400); Start-Sleep -Milliseconds 15 }
  [SC]::Move(1280, 720)
}

try {
  Remove-Item Env:SCREENCUT_SHOW_IN_CAPTURE -ErrorAction SilentlyContinue
  for ($round = 1; $round -le $Rounds; $round++) {
    $order = if ($round % 2) { 'base', 'new' } else { 'new', 'base' }
    foreach ($b in $order) {
      $p = Start-Process "$S\$b\screencut.exe" -PassThru; Start-Sleep 6
      Invoke-Drive move 1300 700; Invoke-Drive keys 'ctrl+shift+6'; Start-Sleep 1; Invoke-Drive drag 640 360 1920 1080 20 10 0; Start-Sleep 3
      Get-Usage "$b-r$round-still"
      $job = Start-Job $mover -ArgumentList "$root\tools\verify\Input.cs"
      Start-Sleep 2
      Get-Usage "$b-r$round-moving"
      Stop-Job $job; Remove-Job $job -Force
      Invoke-Drive move 1280 720; Start-Sleep 2
      Invoke-Drive keys 'ctrl+shift+6'; Start-Sleep 6
      Stop-Process -Id $p.Id -Force; Start-Sleep 2
    }
  }
}
finally {
  Get-Process screencut -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$S*" } | Stop-Process -Force
  Start-Sleep 1
  $made = @(Get-ChildItem -LiteralPath $videos -File -ErrorAction SilentlyContinue | Where-Object { $videosBefore -notcontains $_.FullName })
  New-Item -Type Directory -Force "$S\recordings" | Out-Null
  $made | ForEach-Object { Move-Item -LiteralPath $_.FullName -Destination "$S\recordings\" }
  Remove-Item -LiteralPath $captures -Recurse -Force
  Copy-Item -LiteralPath "$backup\captures" -Destination $captures -Recurse
  Copy-Item -LiteralPath "$backup\settings.json" -Destination $settings -Force
  if ((TreeHash $captures) -cne $original -or (Get-FileHash $settings).Hash -ne $settingsHash) { throw 'Restore verification failed' }
  "restored; recordings moved to $S\recordings: $($made.Count)" | Tee-Object -FilePath "$S\results.txt" -Append
}
