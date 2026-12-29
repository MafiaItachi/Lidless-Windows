# Idle measurements only. Does not start a stay-awake session.
$ErrorActionPreference = 'Stop'
if (Get-Process -Name Lidless -ErrorAction SilentlyContinue) { throw 'Close Lidless before measuring.' }
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Panel {
  [DllImport("user32.dll", CharSet=CharSet.Unicode)]
  public static extern IntPtr FindWindow(string cls, string title);
  [DllImport("user32.dll")]
  public static extern bool PostMessage(IntPtr window, uint msg, IntPtr w, IntPtr l);
  [DllImport("user32.dll")]
  public static extern bool IsWindowVisible(IntPtr window);
}
'@
$proc = Start-Process -FilePath (Join-Path $PSScriptRoot 'Lidless.exe') -ArgumentList '--show' -PassThru
$panel = [IntPtr]::Zero
try {
    for ($i=0; $i -lt 50; $i++) {
        Start-Sleep -Milliseconds 200
        $panel = [Panel]::FindWindow('LidlessWinPanel1','Lidless for Windows')
        if ([Panel]::IsWindowVisible($panel)) { break }
        if ($proc.HasExited) { throw 'Lidless exited early' }
    }
    if (![Panel]::IsWindowVisible($panel)) { throw 'Panel missing' }
    $samples = foreach ($phase in 'Open','Tray') {
        if ($phase -eq 'Tray') {
            [void][Panel]::PostMessage($panel,0x100,[IntPtr]27,[IntPtr]0)
        }
        Start-Sleep -Seconds 2
        if ($phase -eq 'Tray' -and [Panel]::IsWindowVisible($panel)) {
            Write-Warning 'No notification area. The panel may be minimized.'
        }
        1..5 | ForEach-Object {
            Start-Sleep -Seconds 1
            $proc.Refresh()
            if ($proc.HasExited) { throw 'Unexpected exit' }
            $counter=Get-CimInstance -ClassName Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$($proc.Id)" -Property WorkingSetPrivate
            if ($null -eq $counter.WorkingSetPrivate) { throw 'No Windows memory sample available' }
            [pscustomobject]@{
                PrivateRAMMiB = [math]::Round($counter.WorkingSetPrivate / 1MB, 2)
                Phase = $phase
                Visible = [Panel]::IsWindowVisible($panel)
                WorkingSetMiB = [math]::Round($proc.WorkingSet64 / 1MB, 2)
                PrivateCommittedMiB = [math]::Round($proc.PrivateMemorySize64 / 1MB, 2)
                TotalCPUms = $proc.TotalProcessorTime.TotalMilliseconds
            }
        }
    }
    $samples | Format-Table
    $samples | Export-Csv -Path (Join-Path $PSScriptRoot 'memory-windows.csv') -NoTypeInformation
} finally {
    if ($panel -ne [IntPtr]::Zero) {
        [void][Panel]::PostMessage($panel,0x8003,[IntPtr]0,[IntPtr]0)
    }
    if (!$proc.WaitForExit(5000)) { throw 'The idle app did not close' }
}
if ($proc.ExitCode -ne 0) { throw 'Non-zero exit' }
