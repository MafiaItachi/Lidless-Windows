# Read-only sampling for a running portable Lidless app and its own helper.
# No runtime changes, no power plan edits and no working-set trims.
param([ValidateRange(1,600)][int]$Seconds=30)
$ErrorActionPreference='Stop'
$exe=(Get-Item (Join-Path $PSScriptRoot 'Lidless.exe')).FullName
$rows=New-Object 'System.Collections.Generic.List[object]'
Write-Host 'Use Lidless normally. This records memory for the app and any recovery helper.'
$clock=[System.Diagnostics.Stopwatch]::StartNew()
do {
    $programs=@(Get-Process -Name Lidless -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe })
    if (!$programs.Count) {
        if ($rows.Count -eq 0) { throw 'Start the copy of Lidless.exe in this folder first.' }
        break
    }
    $filter=($programs | ForEach-Object { "IDProcess=$($_.Id)" }) -join ' OR '
    $counters=@(Get-CimInstance -ClassName Win32_PerfRawData_PerfProc_Process -Filter $filter -Property IDProcess,WorkingSetPrivate,WorkingSet)
    if ($counters.Count -eq $programs.Count -and $null -ne $counters[0].WorkingSetPrivate) {
        $privateBytes=($counters | Measure-Object -Property WorkingSetPrivate -Sum).Sum
        $totalBytes=($counters | Measure-Object -Property WorkingSet -Sum).Sum
        $row=[PSCustomObject]@{
            ElapsedSeconds=[Math]::Round($clock.Elapsed.TotalSeconds,2)
            Processes=$counters.Count
            PrivateRAMMiB=[Math]::Round($privateBytes/1MB,2)
            WorkingSetsMiB=[Math]::Round($totalBytes/1MB,2)
        }
        $rows.Add($row)
        Write-Host ("{0,6:N1}s   {1,6:N2} MiB private   {2} process(es)" -f $row.ElapsedSeconds,$row.PrivateRAMMiB,$row.Processes)
    }
    Start-Sleep -Milliseconds 1000
} while ($clock.Elapsed.TotalSeconds -lt $Seconds)
if (!$rows.Count) { throw 'No complete samples. Check that Windows process performance counters are available.' }
$path=Join-Path $PSScriptRoot ('RAM-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.csv')
$rows | Export-Csv -NoTypeInformation -NoClobber -Path $path
Write-Host "Saved $path"
