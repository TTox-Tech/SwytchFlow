# Install the setup file, open the app, remove it. Usage: scripts/try-windows.ps1 FILE.exe
param([Parameter(Mandatory)][string]$Setup)
$ErrorActionPreference = "Stop"
$env:SWYTCHFLOW_HOME = Join-Path $env:TEMP "swytchflow-try"
$env:SWYTCHFLOW_PASSPHRASE = "only-for-this-test"
$db = Join-Path $env:SWYTCHFLOW_HOME "crm.db"
$dir = Join-Path $env:LOCALAPPDATA "SwytchFlow"
$exe = Join-Path $dir "swytchflow-app.exe"
Start-Process -Wait $Setup "/S"
if (!(Test-Path $exe)) { throw "nothing was installed in $dir" }
$app = Start-Process $exe -PassThru
# The page itself makes the database, so its file proves that the window works, not only that it opened.
$opened = $false
foreach ($i in 1..60) {
  Start-Sleep 1
  $app.Refresh()
  if ($app.HasExited) { throw "the app closed by itself: $($app.ExitCode)" }
  if ($app.MainWindowTitle -like "SwytchFlow*" -and (Test-Path $db)) { $opened = $true; break }
}
if (!$opened) { throw "no window with a database after a minute (title '$($app.MainWindowTitle)')" }
Stop-Process $app; $app.WaitForExit()
Start-Process -Wait (Join-Path $dir "uninstall.exe") "/S"
# The remover copies itself elsewhere and goes on after it returns.
foreach ($i in 1..30) { if (!(Test-Path $exe)) { break }; Start-Sleep 1 }
if (Test-Path $exe) { throw "the app is still there" }
if (!(Test-Path $db)) { throw "removing the app took the records along" }
"installed, opened, removed; the records stayed"
