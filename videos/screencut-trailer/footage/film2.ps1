# Round-2 takes. Run with Windows PowerShell 5.1:
#   powershell -File film2.ps1 -Helpers <dir with lib.ps1> -Take hook|window|pin|timer|record|editor|spot [-Probe]
# -Probe opens the set and saves a still to footage/local without starting ScreenCut.
# Every take backs up settings.json and the History folder first and restores them exactly afterwards.
# Round 3 added 'hook': the print studio with a drifting tide (stage.html#live), frozen, framed and dropped.
# Round 4 starts the hook's drag below the title and adds 'spot': the ticket (desk.html) annotated, redacted
# and spotlit on its "stops at 99%" sentence and Steps line.
param([Parameter(Mandatory=$true)][string]$Helpers, [Parameter(Mandatory=$true)][ValidateSet('hook','window','pin','timer','record','editor','spot','cover')][string]$Take, [ValidateSet('mp4','gif')][string]$Format = 'mp4', [switch]$Probe)
$ErrorActionPreference = 'Stop'
. (Join-Path $Helpers 'lib.ps1')
$takes = Join-Path $PSScriptRoot 'takes'
$local = Join-Path $PSScriptRoot 'local'
$exe = Join-Path $env:USERPROFILE '.t3\projects\screencut\src-tauri\target\release\screencut.exe'
$settings = Join-Path $env:APPDATA 'ScreenCut\settings.json'
$captures = Join-Path $env:LOCALAPPDATA 'ScreenCut\captures'
New-Item -Type Directory -Force $takes,$local | Out-Null
$page = if($Take -eq 'editor'){ 'stage.html' } elseif($Take -eq 'hook'){ 'stage.html#live' } elseif($Take -in 'spot','cover'){ 'desk.html' } else { 'stage2.html#' + $Take }
$uri = ([uri](Join-Path $PSScriptRoot ($page -split '#')[0])).AbsoluteUri + $(if($page -like '*#*'){'#' + ($page -split '#')[1]}else{''})
$profileDir = Join-Path $local ('chrome-' + [guid]::NewGuid())
$titles = @{ hook='Northline proof board'; window='Studio backdrop'; pin='Reports'; timer='Monthly report'; record='Live exports'; editor='Northline proof board'; spot='Ticket 4821'; cover='Ticket 4821' }

function Open-Stage {
  $c = Start-Process 'C:\Program Files\Google\Chrome\Application\chrome.exe' -ArgumentList "--user-data-dir=`"$profileDir`" --no-first-run --no-default-browser-check --disable-session-crashed-bubble --kiosk --app=`"$uri`"" -PassThru -WindowStyle Hidden
  Wait 3
  $win = Find-Win $titles[$Take] | Where-Object Class -like 'Chrome_WidgetWin*' | Select-Object -First 1
  if(!$win){ throw 'The stage did not open' }
  [void][SW]::ShowWindow([IntPtr]$win.H, 3)
  if(!(Ensure-Top $win.H)){ throw 'The stage was occluded' }
  Wait 1
  return @($c, $win)
}

if($Probe){
  $chrome, $win = Open-Stage
  try {
    if($Take -eq 'window'){ Send-Keys 'w'; Wait 1.2; $s = Find-Win 'Northline study viewer' | Where-Object Class -like 'Chrome_WidgetWin*' | Select-Object -First 1; "Study window: $($s.L),$($s.T),$($s.R),$($s.B)" }
    Shot ("probe-" + $Take) 0 0 2560 1440
    Copy-Item (Join-Path $Shots ("probe-" + $Take + '.png')) (Join-Path $local ("probe-" + $Take + '.png')) -Force
    "Stage window: $($win.L),$($win.T),$($win.R),$($win.B)"
  } finally { if($chrome -and !$chrome.HasExited){ [void]$chrome.CloseMainWindow(); if(!$chrome.WaitForExit(2500)){ $chrome.Kill() } } }
  return
}

if(Get-Process screencut -ErrorAction SilentlyContinue){ throw 'An existing ScreenCut session owns the hotkeys.' }
$backup = Join-Path $local ('backup-' + [guid]::NewGuid())
New-Item -Type Directory -Force $backup | Out-Null
function TreeHash($dir){ @(Get-ChildItem -LiteralPath $dir -File -Recurse -Force | Sort-Object FullName | ForEach-Object { $_.FullName.Substring($dir.Length) + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash }) -join "`n" }
$original = TreeHash $captures
$settingsHash = (Get-FileHash $settings).Hash
Copy-Item -LiteralPath $settings -Destination "$backup\settings.json"
if((Resolve-Path $captures).Path -ne (Join-Path $env:LOCALAPPDATA 'ScreenCut\captures')){ throw 'Unexpected capture directory' }
Move-Item -LiteralPath $captures -Destination "$backup\captures"
$out = Join-Path $takes ('r2-' + $Take)
New-Item -Type Directory -Force $out | Out-Null
try {
  $config = Get-Content -Raw "$Helpers\staged-output\settings.staged.json" | ConvertFrom-Json
  $config.copyToClipboard = $false
  $config.folder = $out
  $config.recordFolder = $out
  $config.dismissSecs = 20
  # The trailer films MP4. GIF output failed here before commit 33755d7 ("The GIF encoder failed (The codec is in the wrong state.)", 0-byte file); after it, -Format gif saved a 960 x 491 GIF.
  if($Take -eq 'record'){ $config.recordFormat = $Format }
  [IO.File]::WriteAllText($settings, ($config | ConvertTo-Json -Depth 6))
  $env:SCREENCUT_SHOW_IN_CAPTURE = '1'
  $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9333'
  $app = Start-Process $exe -PassThru -WindowStyle Hidden
  $chrome, $win = Open-Stage
  $psi = New-Object Diagnostics.ProcessStartInfo 'ffmpeg'
  $psi.Arguments = "-loglevel error -y -filter_complex ddagrab=output_idx=0:framerate=30:draw_mouse=1,hwdownload,format=bgra -c:v libx264 -preset ultrafast -crf 15 -pix_fmt yuv420p `"$takes\r2-$Take.mp4`""
  $psi.UseShellExecute = $false; $psi.RedirectStandardInput = $true; $psi.CreateNoWindow = $true
  $recorder = [Diagnostics.Process]::Start($psi)
  Wait 1.2
  switch($Take){
    'hook' {
      # The tide drifts, the shortcut freezes it, the selection starts at once (so the dim lands with the
      # freeze) and is drawn slowly over the artwork, and the corner thumbnail is dragged onto the board.
      # Round 4: the drag starts below the title at the wave's left edge (title ends near y 562, the wave's
      # area starts at y 587), so the loupe, which sits below and right of the cursor, never crosses
      # "Night tide" and the selection lights the wave's lines against the dimmed title and page.
      $w = 2560; $h = 1440; $x0 = [int]($w*.32) + 6; $y0 = [int]($h*.42)
      Move-To $x0 $y0; Wait 1.6
      Send-Keys 'ctrl+shift+4'; Wait .25
      [SC]::Down(); Glide $x0 $y0 ([int]($w*.64)) ([int]($h*.73)) 64 22; Wait .25; [SC]::Up(); Wait .6
      Glide ([int]($w*.64)) ([int]($h*.73)) ($w-130) ($h-90) 16 12; Wait .25
      Drag-To ($w-130) ($h-90) ([int]($w*.84)) ([int]($h*.82)) 30 16
      Wait 1.4
      if(!(Find-Win 'Artwork received - Northline proof board')){ throw 'The page did not receive a dropped file' }
    }
    'window' {
      Send-Keys 'w'; Wait 1.2
      $s = Find-Win 'Northline study viewer' | Where-Object Class -like 'Chrome_WidgetWin*' | Select-Object -First 1
      if(!$s){ throw 'Study viewer did not open' }
      if(!(Ensure-Top $s.H)){ throw 'Study viewer occluded' }
      "Study window: $($s.L),$($s.T),$($s.R),$($s.B)"
      $midY = [int](($s.T + $s.B) / 2)
      # Hover from the backdrop into the window, hold on the highlight, click to capture it.
      Move-To ($s.L - 260) $midY; Wait .5; Send-Keys 'ctrl+shift+4'; Wait .9
      Glide ($s.L - 260) $midY ($s.L + 300) ($midY + 40) 40 16; Wait 1.6
      [SC]::Click($s.L + 300, $midY + 40); Wait 2.2
      # Drag a region from inside the window out past its bottom-right corner; it snaps to the edge.
      Move-To ($s.L + 330) ($s.T + 210); Wait .4; Send-Keys 'ctrl+shift+4'; Wait .9
      [SC]::Down(); Glide ($s.L + 330) ($s.T + 210) ($s.R - 60) ($s.B - 48) 34 18
      Glide ($s.R - 60) ($s.B - 48) ($s.R + 3) ($s.B + 3) 26 30; Wait 1.6; [SC]::Up(); Wait 2.4
    }
    'pin' {
      # The chart card is on the right; pin it, move the pin over the list, then scroll the page under it.
      $x1 = $win.L + 1228; $y1 = $win.T + 50; $x2 = $win.L + 2200; $y2 = $win.T + 650
      Move-To ($x1 - 40) ($y1 + 60); Wait .4; Send-Keys 'ctrl+shift+4'; Wait .9
      Send-Keys 'p'; Wait .5
      [SC]::Down(); Glide $x1 $y1 $x2 $y2 40 18; Wait .5; [SC]::Up(); Wait 1.6
      $cx = [int](($x1 + $x2) / 2); $cy = $y1 + 120
      Drag-To $cx $cy ($cx - 560) ($cy + 300) 40 18; Wait 1.0
      # A click on the list (clear of the pin) scrolls the page under the pin; the pin stays on top.
      Glide ($cx - 560) ($cy + 300) ($win.L + 260) ($win.T + 1250) 24 16; Wait .3
      [SC]::Click($win.L + 260, $win.T + 1250); Wait 3.6
    }
    'timer' {
      # Export sits at (860,1172); its menu opens upwards and closes as soon as focus leaves the page.
      Move-To 1500 1240; Wait .4
      Send-Keys 'ctrl+shift+7'; Wait .6
      Glide 1500 1240 860 1172 14 18; [SC]::Click(860, 1172); Wait .45
      Glide 860 1172 985 903 16 18
      Wait 2.4
      # The overlay is up on the frozen screen with the menu still open: frame it.
      Move-To 772 786; Wait .25
      [SC]::Down(); Glide 772 786 1268 1214 30 16; Wait .4; [SC]::Up(); Wait 2.4
    }
    'record' {
      Move-To 660 140; Wait .4; Send-Keys 'ctrl+shift+6'; Wait 1.0
      [SC]::Down(); Glide 660 140 1900 775 36 18; Wait .4; [SC]::Up(); Wait 1.2
      Glide 1900 775 1300 520 30 20; Wait 4.6
      # Leave the encoder time to finish before the app is closed.
      Send-Keys 'ctrl+shift+6'; Wait 6
    }
    'editor' {
      $w = 2560; $h = 1440
      Move-To ([int]($w*.32)) ([int]($h*.27)); Send-Keys 'ctrl+shift+4'; Wait .55
      [SC]::Down(); Glide ([int]($w*.32)) ([int]($h*.27)) ([int]($w*.64)) ([int]($h*.73)) 45 17; Wait .45; [SC]::Up(); Wait .8
      Glide ([int]($w*.64)) ([int]($h*.73)) ($w-130) ($h-90) 24 14; Wait .4
      Click-At ($w-54) ($h-37); Wait 2
      $ew = Editor-Win; if(!$ew){ throw 'Editor did not open' }
      if(!(Ensure-Top $ew.H)){ throw 'Editor was occluded' }
      $m = Editor-Map
      $cx = $m.x + $m.w/2; $cy = $m.y + $m.h/2
      Send-Keys 't'; Click-At ($cx-160) ($cy-40)
      foreach($ch in 'proof'.ToCharArray()){ Send-Keys "$ch"; Wait .16 }
      Send-Keys 'enter'; Wait .9
      Send-Keys 'b'; Drag-To ($cx-240) ($cy-250) ($cx+30) ($cy-180) 32 18; Wait 1.0
      Send-Keys 'c'; Wait .6
      Drag-To ([int]($cx-410*$m.z)) ([int]($cy-330*$m.z)) ($cx-235) ($cy-130) 34 18
      Wait .8; Send-Keys 'enter'; Wait 1.2
      Send-Keys 'g'; Wait .8
      $sw = (Cdp 'editor' "JSON.stringify([...document.querySelectorAll('.swatches .sw')].map(b=>{const r=b.getBoundingClientRect();return [Math.round(window.screenX+r.left+r.width/2),Math.round(window.screenY+r.top+r.height/2)]}))" | ConvertFrom-Json | ConvertFrom-Json)
      "Swatches: $($sw | ForEach-Object { $_ -join ',' })"
      if($sw.Count -lt 3){ throw 'No background swatches' }
      Move-To $sw[2][0] ($sw[2][1] + 40); Wait .3; Glide $sw[2][0] ($sw[2][1] + 40) $sw[2][0] $sw[2][1] 10 20; Wait .3
      [SC]::Click($sw[2][0], $sw[2][1]); Wait 1.4
      Glide $sw[2][0] $sw[2][1] $sw[3][0] $sw[3][1] 10 20; [SC]::Click($sw[3][0], $sw[3][1]); Wait 2.6
    }
    { $_ -in 'spot','cover' } {
      # The walkthrough's ticket steps on the kiosk page: capture the card (x 42-1265, y 127-914) as the walk
      # did, 1250 x 812 from x 40, y 128, open the editor, annotate and find private details. 'spot' then
      # spotlights the paragraph's "stops at 99%" sentence and the Steps line (image px 24-1196 by 226-368);
      # 'cover' adds the Dusk background and saves ScreenCut's own PNG for the cover.
      if(-not ('CP' -as [type])){ Add-Type 'using System; using System.Runtime.InteropServices; public static class CP { struct P { public int X, Y; } [DllImport("user32.dll")] static extern bool GetCursorPos(out P p); public static int X() { P p; GetCursorPos(out p); return p.X; } public static int Y() { P p; GetCursorPos(out p); return p.Y; } }' }
      $IW = 1250; $IH = 812
      function Ed-Pt($x, $y){ $m = Editor-Map; Img-Pt $m $IW $IH $x $y }
      function Ed-Drag($x1, $y1, $x2, $y2){ $a = Ed-Pt $x1 $y1; $b = Ed-Pt $x2 $y2; Glide ([CP]::X()) ([CP]::Y()) $a[0] $a[1] 12 12; Drag-To $a[0] $a[1] $b[0] $b[1] 26 14; Wait .5 }
      function Ed-Click($x, $y){ $a = Ed-Pt $x $y; Glide ([CP]::X()) ([CP]::Y()) $a[0] $a[1] 12 12; Click-At $a[0] $a[1]; Wait .5 }
      Move-To 40 128; Wait .4; Send-Keys 'ctrl+shift+4'; Wait 1.0
      [SC]::Down(); Glide 40 128 1290 940 40 14; Wait .3; [SC]::Up(); Wait 1.6
      Glide 1290 940 2380 1300 30 12; Wait 1.2
      Glide 2380 1300 2506 1403 12 14; Click-At 2506 1403; Wait 2.5
      $ew = Editor-Win; if(!$ew){ throw 'Editor did not open' }
      if(!(Ensure-Top $ew.H)){ throw 'Editor was occluded' }
      $m = Editor-Map; "Editor canvas: $($m.x),$($m.y) $($m.w)x$($m.h) zoom $($m.z)"
      Send-Keys 'r'; Wait .3; Ed-Drag 588 236 734 276
      Send-Keys 'a'; Wait .3; Ed-Drag 1040 130 745 236
      Send-Keys 'h'; Wait .3; Ed-Drag 34 322 648 356
      Send-Keys 'n'; Wait .3; Ed-Click 676 339; Ed-Click 150 722
      Send-Keys 'v'; Ed-Click -24 400; Wait .6
      Send-Keys 'ctrl+shift+r'; Wait 2.8
      if($Take -eq 'spot'){
        Send-Keys 's'; Wait .3; Ed-Drag 24 226 1196 368
        Send-Keys 'v'; Ed-Click -24 400; Wait 2.4
      } else {
        Send-Keys 'g'; Wait .8
        $dusk = Cdp 'editor' "JSON.stringify((()=>{const b=document.querySelector('button.sw[aria-label=Dusk]');if(!b)return null;const r=b.getBoundingClientRect();return [Math.round(window.screenX+r.left+r.width/2),Math.round(window.screenY+r.top+r.height/2)]})())" | ConvertFrom-Json | ConvertFrom-Json
        if(!$dusk){ throw 'No Dusk swatch' }
        Glide ([CP]::X()) ([CP]::Y()) $dusk[0] $dusk[1] 12 14; [SC]::Click($dusk[0], $dusk[1]); Wait 1.4
        Send-Keys 'ctrl+s'; Wait 2.0
        if(!(Get-ChildItem $out -Filter *.png | Where-Object { $_.LastWriteTime -gt (Get-Date).AddSeconds(-5) })){ throw 'The editor did not save a PNG' }
      }
    }
  }
} finally {
  if($recorder -and !$recorder.HasExited){ $recorder.StandardInput.Write('q'); $recorder.StandardInput.Flush(); $recorder.WaitForExit(12000) | Out-Null }
  if($app -and !$app.HasExited){ $app.Kill(); $app.WaitForExit() }
  if($chrome -and !$chrome.HasExited){ [void]$chrome.CloseMainWindow(); if(!$chrome.WaitForExit(2500)){ $chrome.Kill() } }
  if(Test-Path $captures){ if((Resolve-Path $captures).Path -ne (Join-Path $env:LOCALAPPDATA 'ScreenCut\captures')){ throw 'Unexpected working history' }; Move-Item -LiteralPath $captures -Destination "$backup\filmed-captures" }
  Move-Item -LiteralPath "$backup\captures" -Destination $captures
  Copy-Item -LiteralPath "$backup\settings.json" -Destination $settings -Force
  if((TreeHash $captures) -cne $original -or (Get-FileHash $settings).Hash -ne $settingsHash){ throw 'Restore verification failed' }
  Write-Output 'Original settings and capture tree verified.'
}
