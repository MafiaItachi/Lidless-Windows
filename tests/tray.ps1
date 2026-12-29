# Run on an interactive Windows worker. Do not change the user's power plan.
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class TrayTest {
    [StructLayout(LayoutKind.Sequential)]
    public struct Identifier {
        public uint cbSize;
        public IntPtr hWnd;
        public uint uID;
        public Guid guid;
    }
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int left,top,right,bottom; }
    [DllImport("shell32.dll")]
    static extern int Shell_NotifyIconGetRect(ref Identifier id, out Rect rect);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]
    public static extern IntPtr FindWindow(string cls,string title);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]
    public static extern uint RegisterWindowMessage(string name);
    [DllImport("user32.dll")]
    public static extern bool PostMessage(IntPtr h,uint msg,IntPtr w,IntPtr l);
    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")]
    public static extern bool GetWindowRect(IntPtr h,out Rect rect);
    public static int Icon(IntPtr h) {
        Identifier i = new Identifier {cbSize=(uint)Marshal.SizeOf<Identifier>(), hWnd=h, uID=1};
        Rect r;
        return Shell_NotifyIconGetRect(ref i, out r);
    }
}
'@
$exe = Join-Path (Split-Path $PSScriptRoot) 'Lidless.exe'
function Assert-TrayState([bool]$visible, [string]$stage) {
    for ($i=0; $i -lt 60; $i++) {
        Start-Sleep -Milliseconds 100
        if ($proc.HasExited) { throw "Unexpected exit at $stage" }
        $script:h = [TrayTest]::FindWindow('LidlessWinPanel1','Lidless for Windows')
        if ($h -eq [IntPtr]::Zero) { continue }
        $hr = [TrayTest]::Icon($h)
        if ($hr -ge 0 -and [TrayTest]::IsWindowVisible($h) -eq $visible) {
            Write-Host "$stage passed. Shell_NotifyIconGetRect=$hr, visible=$visible"
            return
        }
    }
    throw "Failed at $stage. Tray lookup HRESULT=$hr, panel visible=$([TrayTest]::IsWindowVisible($h))"
}
function Send-PanelEvent([uint32]$msg, [int]$key=0, [int]$value=0) {
    if (![TrayTest]::PostMessage($h,$msg,[IntPtr]$key,[IntPtr]$value)) { throw 'Window message failed' }
}
if (Get-Process -Name Lidless -ErrorAction SilentlyContinue) {throw 'Close other copies first'}
$proc = Start-Process $exe -PassThru
$h = [IntPtr]::Zero
try {
    Start-Sleep -Seconds 1
    Assert-TrayState $false 'Default launch'
    Send-PanelEvent 0x8001 1 0x202
    Assert-TrayState $true 'Simulated tray left-click'
    Start-Sleep -Milliseconds 350
    $box = [TrayTest+Rect]::new()
    if (![TrayTest]::GetWindowRect($h,[ref]$box)) {throw 'Cannot read panel size'}
    $x = [int](($box.right-$box.left)*175/342)
    $y = [int](($box.bottom-$box.top)*239/273)
    $pos = ($y -shl 16) -bor $x
    Send-PanelEvent 0x201 1 $pos
    Send-PanelEvent 0x202 0 $pos
    Assert-TrayState $false 'Hide to tray button'
    $msg = [TrayTest]::RegisterWindowMessage('TaskbarCreated')
    Send-PanelEvent $msg
    Start-Sleep -Milliseconds 500
    Assert-TrayState $false 'TaskbarCreated broadcast'
    $again = Start-Process $exe -PassThru
    if (!$again.WaitForExit(5000) -or $again.ExitCode -ne 0) {throw 'Second launch failed'}
    Assert-TrayState $true 'Reopen from second launch'
    Send-PanelEvent 0x10
    Assert-TrayState $false 'Close keeps process and icon'
    Send-PanelEvent 0x8001 1 0x202
    Assert-TrayState $true 'Reopen from tray'
    Send-PanelEvent 0x100 27
    Assert-TrayState $false 'Escape hides'
} finally {
    if ($h -ne [IntPtr]::Zero) { [void][TrayTest]::PostMessage($h,0x8003,[IntPtr]0,[IntPtr]0) }
    if (!$proc.WaitForExit(5000)) { throw 'Explicit quit did not exit' }
}
if ($proc.ExitCode -ne 0) { throw 'Exit code was nonzero' }
