# Installs happyTelex silently, installs it again over the running copy (an
# update), then uninstalls it, checking each time what is left. Used in CI.
param([Parameter(Mandatory)][string]$Setup)
$ErrorActionPreference = 'Stop'

$exe = "$env:LOCALAPPDATA\Programs\happyTelex\happyTelex.exe"
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

function Need($what, $ok) {
    if (-not $ok) { throw "FAIL: $what" }
    Write-Host "ok    $what"
}
function Running { @(Get-Process happyTelex -ErrorAction SilentlyContinue) }
function Autostart { (Get-ItemProperty $run -ErrorAction SilentlyContinue).happyTelex }
function Install {
    $p = Start-Process $Setup '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
    Need 'setup succeeds' ($p.ExitCode -eq 0)
    Start-Sleep 3
}

Install
Need 'program installed' (Test-Path $exe)
Need 'program running' ((Running).Count -eq 1)
Need 'starts at sign-in' ((Autostart) -eq "`"$exe`"")
$first = (Running)[0].Id

Install
Need 'update leaves one copy running' ((Running).Count -eq 1)
Need 'the old copy was replaced' ((Running)[0].Id -ne $first)

# A second start only shows where the icon is.
Start-Process $exe -Wait
Need 'a second start does not add a copy' ((Running).Count -eq 1)

$un = Get-ChildItem (Split-Path $exe) 'unins*.exe' | Select-Object -First 1
$p = Start-Process $un.FullName '/VERYSILENT', '/SUPPRESSMSGBOXES' -Wait -PassThru
Need 'uninstaller succeeds' ($p.ExitCode -eq 0)
Start-Sleep 3
Need 'program stopped' ((Running).Count -eq 0)
Need 'program removed' (-not (Test-Path $exe))
Need 'autostart removed' (-not (Autostart))
