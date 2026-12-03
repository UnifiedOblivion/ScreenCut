# ScreenCut verification driver. Usage (Windows PowerShell 5.1 or 7):
#   sc.ps1 keys ctrl+shift+4          press a shortcut
#   sc.ps1 move X Y | click X Y | down | up | rclick
#   sc.ps1 drag X1 Y1 X2 Y2 [steps] [ms] [holdMs]
#   sc.ps1 keydown K | keyup K
#   sc.ps1 shot OUT.png [X Y W H]      screenshot (whole virtual desktop by default)
#   sc.ps1 find TEXT                   windows whose title or class contains TEXT
#   sc.ps1 focus HWND
param([Parameter(Position = 0)][string]$Cmd, [Parameter(Position = 1, ValueFromRemainingArguments = $true)][string[]]$Rest)
$ErrorActionPreference = 'Stop'
if (-not ('SC' -as [type])) {
  Add-Type -Path (Join-Path $PSScriptRoot 'Input.cs') -ReferencedAssemblies System.Drawing
}
[SC]::Init()
$n = { param($i) [int]$Rest[$i] }
switch ($Cmd) {
  'keys' { [SC]::Keys($Rest[0]) }
  'keydown' { [SC]::KeyDown($Rest[0]) }
  'keyup' { [SC]::KeyUp($Rest[0]) }
  'move' { [SC]::Move((& $n 0), (& $n 1)) }
  'click' { [SC]::Click((& $n 0), (& $n 1)) }
  'down' { [SC]::Down() }
  'up' { [SC]::Up() }
  'rclick' { [SC]::RightClick() }
  'drag' {
    $steps = if ($Rest.Count -gt 4) { [int]$Rest[4] } else { 30 }
    $ms = if ($Rest.Count -gt 5) { [int]$Rest[5] } else { 12 }
    $hold = if ($Rest.Count -gt 6) { [int]$Rest[6] } else { 150 }
    [SC]::Drag((& $n 0), (& $n 1), (& $n 2), (& $n 3), $steps, $ms, $hold)
  }
  'shot' {
    if ($Rest.Count -ge 5) { [SC]::Shot($Rest[0], (& $n 1), (& $n 2), (& $n 3), (& $n 4)) } else { [SC]::Shot($Rest[0], 0, 0, 0, 0) }
    Write-Output $Rest[0]
  }
  'find' { [SC]::Find($Rest[0]) }
  'focus' { [SC]::Focus([long]$Rest[0]) }
  default { Write-Error "unknown command $Cmd" }
}
