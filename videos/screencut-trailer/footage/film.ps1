# Run with Windows PowerShell 5.1. Use the project's native test input and desktop-duplication recorder.
param([Parameter(Mandatory=$true)][string]$Helpers, [switch]$Editor, [switch]$Window)
$ErrorActionPreference = 'Stop'
. (Join-Path $Helpers 'lib.ps1')
$take = Join-Path $PSScriptRoot 'takes'
$local = Join-Path $PSScriptRoot 'local'
$backup = Join-Path $local ('backup-' + [guid]::NewGuid())
$profile = Join-Path $local ('chrome-' + [guid]::NewGuid())
$exe = Join-Path $env:USERPROFILE '.t3\projects\screencut\src-tauri\target\release\screencut.exe'
$settings = Join-Path $env:APPDATA 'ScreenCut\settings.json'
$captures = Join-Path $env:LOCALAPPDATA 'ScreenCut\captures'
if(Get-Process screencut -ErrorAction SilentlyContinue){throw 'An existing ScreenCut session owns the hotkeys.'}
New-Item -Type Directory -Force $take,$backup | Out-Null
function TreeHash($dir){@(Get-ChildItem -LiteralPath $dir -File -Recurse -Force | Sort-Object FullName | ForEach-Object { $_.FullName.Substring($dir.Length) + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash }) -join "`n"}
$original = TreeHash $captures
$settingsHash = (Get-FileHash $settings).Hash
Copy-Item -LiteralPath $settings -Destination "$backup\settings.json"
# Keep the complete original directory (metadata and names) untouched during filming.
if((Resolve-Path $captures).Path -ne (Join-Path $env:LOCALAPPDATA 'ScreenCut\captures')){throw 'Unexpected capture directory'}
if(!(Resolve-Path $backup).Path.StartsWith((Resolve-Path $local).Path + '\')){throw 'Unexpected backup directory'}
Move-Item -LiteralPath $captures -Destination "$backup\captures"
try {
  $config = Get-Content -Raw "$Helpers\staged-output\settings.staged.json" | ConvertFrom-Json
  $config.copyToClipboard = $false
  $config.folder = $take
  $config.recordFolder = $take
  $config.dismissSecs = 20
  [IO.File]::WriteAllText($settings, ($config|ConvertTo-Json -Depth 6))
  $env:SCREENCUT_SHOW_IN_CAPTURE = '1'
  $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9333'
  $app = Start-Process $exe -PassThru -WindowStyle Hidden
  $uri = ([uri](Join-Path $PSScriptRoot 'stage.html')).AbsoluteUri
  $chrome = Start-Process 'C:\Program Files\Google\Chrome\Application\chrome.exe' -ArgumentList "--user-data-dir=`"$profile`" --no-first-run --no-default-browser-check --disable-session-crashed-bubble --kiosk --app=`"$uri`"" -PassThru -WindowStyle Hidden
  Wait 3
  $stageWindow = Find-Win 'Northline proof board' | Where-Object Class -like 'Chrome_WidgetWin*' | Select-Object -First 1
  if(!$stageWindow){throw 'The stage did not open'}
  [void][SW]::ShowWindow([IntPtr]$stageWindow.H,3)
  if(!(Ensure-Top $stageWindow.H)){throw 'The stage was occluded'}
  Wait 1
  Add-Type -AssemblyName System.Windows.Forms
  $bounds=[Windows.Forms.Screen]::PrimaryScreen.Bounds
  $w=$bounds.Width; $h=$bounds.Height
  "Display: $w x $h"
  $psi=New-Object Diagnostics.ProcessStartInfo 'ffmpeg'
  $takeName = if($Editor){'edit-wave'}elseif($Window){'window-edge'}else{'handoff'}
  $psi.Arguments="-loglevel error -y -filter_complex ddagrab=output_idx=0:framerate=30:draw_mouse=1,hwdownload,format=bgra -c:v libx264 -preset ultrafast -crf 15 -pix_fmt yuv420p `"$take\$takeName.mp4`""
  $psi.UseShellExecute=$false; $psi.RedirectStandardInput=$true; $psi.CreateNoWindow=$true
  $recorder=[Diagnostics.Process]::Start($psi)
  Wait 1
  if($Window){
    Send-Keys 'w'; Wait 1
    $proof=Find-Win 'Northline study viewer' | Where-Object Class -like 'Chrome_WidgetWin*' | Select-Object -First 1
    if(!$proof){throw 'Study viewer did not open'}
    if(!(Ensure-Top $proof.H)){throw 'Study viewer occluded'}
    $midX=[int](($proof.L+$proof.R)/2); $midY=[int](($proof.T+$proof.B)/2)
    "Study window: $($proof.L),$($proof.T),$($proof.R),$($proof.B)"
    Move-To ($proof.L-70) $midY; Send-Keys 'ctrl+shift+4'; Wait .6
    Glide ($proof.L-70) $midY $midX $midY 32 17; Wait 1; Send-Keys 'enter'; Wait 1
    Move-To ($proof.L+85) ($proof.T+140); Send-Keys 'ctrl+shift+4'; Wait .6
    [SC]::Down(); Glide ($proof.L+85) ($proof.T+140) ($proof.R-2) ($proof.B-2) 45 18; Wait 1; [SC]::Up(); Wait .6
    return
  }
  Move-To ([int]($w*.32)) ([int]($h*.27)); Send-Keys 'ctrl+shift+4'; Wait .55
  [SC]::Down(); Glide ([int]($w*.32)) ([int]($h*.27)) ([int]($w*.64)) ([int]($h*.73)) 45 17; Wait .45; [SC]::Up(); Wait .8
  Glide ([int]($w*.64)) ([int]($h*.73)) ($w-130) ($h-90) 24 14; Wait .4
  if($Editor){
    Click-At ($w-54) ($h-37); Wait 2
    $ew=Editor-Win; if(!$ew){throw 'Editor did not open'}
    if(!(Ensure-Top $ew.H)){throw 'Editor was occluded'}
    $m=Editor-Map
    $cx=$m.x+$m.w/2; $cy=$m.y+$m.h/2
    Send-Keys 't'; Click-At ($cx-160) ($cy-40)
    foreach($ch in 'proof'.ToCharArray()){Send-Keys "$ch"; Wait .16}
    Send-Keys 'enter'; Wait .7
    Send-Keys 'b'; Drag-To ($cx-240) ($cy-250) ($cx+30) ($cy-180) 32 18; Wait .8
    Send-Keys 'c'; Wait .6
    Drag-To ([int]($cx-410*$m.z)) ([int]($cy-330*$m.z)) ($cx-235) ($cy-130) 34 18
    Wait .8; Send-Keys 'enter'; Wait 1
    return
  }
  Drag-To ($w-130) ($h-90) ([int]($w*.84)) ([int]($h*.82)) 45 18
  Wait 1.2
  if(!(Find-Win 'Artwork received - Northline proof board')){throw 'The page did not receive a dropped file'}
} finally {
  if($recorder -and !$recorder.HasExited){$recorder.StandardInput.Write('q');$recorder.StandardInput.Flush();$recorder.WaitForExit(12000)|Out-Null}
  if($app -and !$app.HasExited){$app.Kill();$app.WaitForExit()}
  if($chrome -and !$chrome.HasExited){[void]$chrome.CloseMainWindow();if(!$chrome.WaitForExit(2500)){$chrome.Kill()}}
  if(Test-Path $captures){if((Resolve-Path $captures).Path -ne (Join-Path $env:LOCALAPPDATA 'ScreenCut\captures')){throw 'Unexpected working history'};Move-Item -LiteralPath $captures -Destination "$backup\filmed-captures"}
  if((Resolve-Path "$backup\captures").Path -ne (Join-Path $backup 'captures')){throw 'Unexpected backup path'}
  Move-Item -LiteralPath "$backup\captures" -Destination $captures
  Copy-Item -LiteralPath "$backup\settings.json" -Destination $settings -Force
  if((TreeHash $captures) -cne $original -or (Get-FileHash $settings).Hash -ne $settingsHash){throw 'Restore verification failed'}
  Write-Output 'Original settings and capture tree verified.'
}
