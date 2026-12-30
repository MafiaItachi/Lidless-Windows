# Integration test for a disposable, interactive Windows CI desktop.
# Only exercise open-lid operation. Never apply a physical lid policy.
param([switch]$Tray)
$ErrorActionPreference='Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Run on an isolated GitHub Windows runner' }
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Threading;
public static class Controls {
    [StructLayout(LayoutKind.Sequential)]
    public struct Point { public int x,y; }
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int x,y,r,b; }
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string cls,string title);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,uint msg,IntPtr w,IntPtr l);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out Rect rect);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x,int y);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
    [DllImport("user32.dll")] static extern void mouse_event(uint flags,int dx,int dy,int data,UIntPtr extra);
    [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr h);
    [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr h,IntPtr dc);
    [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr dc,int x,int y);
    [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
    [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleBitmap(IntPtr dc,int width,int height);
    [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr dc,IntPtr bitmap);
    [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr dc,int x,int y,int w,int h,IntPtr src,int sx,int sy,uint op);
    [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr obj);
    [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
    [DllImport("user32.dll")] static extern int GetSystemMetrics(int n);
    public static int offset;
    public static void OpenTray(){
        offset=-10;
        if(!SetCursorPos(GetSystemMetrics(0)-80,GetSystemMetrics(1)-10))throw new Exception("Cursor unavailable");
        if(!PostMessage(h,0x8001,(IntPtr)1,(IntPtr)0x202))throw new Exception("Tray activation failed");
    }
    public static IntPtr h;
    public static Rect Box() {Rect r; if(!GetWindowRect(h,out r))throw new Exception("Panel missing");return r;}
    public static Point Pt(int x,int y) {
        Rect r=Box(); double z=(r.r-r.x)/342.0;
        return new Point{x=r.x+(int)Math.Round(x*z),y=r.y+(int)Math.Round((y+offset)*z)};
    }
    public static void Move(int x,int y){
        var p=Pt(x,y);
        if(!SetCursorPos(p.x,p.y))throw new Exception("No interactive desktop");
        Thread.Sleep(80);
        if(WindowFromPoint(p)!=h)throw new Exception("Panel did not receive pointer at "+x+","+y);
    }
    public static void Event(uint f,int n=0){mouse_event(f,0,0,n,UIntPtr.Zero);Thread.Sleep(65);}
    public static void Click(int x,int y){Move(x,y);Event(2);Event(4);Thread.Sleep(350);}
    public static void Wheel(int n){Move(160,139);Event(0x800,n);Thread.Sleep(300);}
    public static void Drag(int a,int b){
        Move(a,139); Event(2);
        try {for(int i=1;i<=5;i++) Move(a+(b-a)*i/5,139);}
        finally {Event(4);}
        Thread.Sleep(300);
    }
    public static void Capture(IntPtr dst) {
        Rect r=Box();
        var screen=GetDC(IntPtr.Zero);
        bool ok=BitBlt(dst,0,0,r.r-r.x,r.b-r.y,screen,r.x,r.y,0x40CC0020);
        ReleaseDC(IntPtr.Zero,screen);
        if(!ok)throw new Exception("Panel capture failed");
    }
    public static uint Pixel(int x,int y) {
        var p=Pt(x,y);
        var screen=GetDC(IntPtr.Zero);
        var dst=CreateCompatibleDC(screen);
        var bmp=CreateCompatibleBitmap(screen,1,1);
        var old=SelectObject(dst,bmp);
        bool ok=BitBlt(dst,0,0,1,1,screen,p.x,p.y,0x40CC0020);
        uint c=GetPixel(dst,0,0);
        SelectObject(dst,old);DeleteObject(bmp);DeleteDC(dst);ReleaseDC(IntPtr.Zero,screen);
        if(!ok||c==0xffffffff)throw new Exception("Desktop capture failed");
        return c;
    }
}
'@
function Save-Panel($state) {
    [Controls]::Move(204,85)
    Start-Sleep -Milliseconds 200
    $box=[Controls]::Box()
    $bitmap=[Drawing.Bitmap]::new(($box.r-$box.x),($box.b-$box.y))
    $g=[Drawing.Graphics]::FromImage($bitmap)
    $dc=$g.GetHdc()
    try { [Controls]::Capture($dc) }
    finally { $g.ReleaseHdc($dc); $g.Dispose() }
    $theme=if ($Tray) {'Dark'} else {'Light'}
    $bitmap.Save((Join-Path $PWD "$theme-$state.png"), [Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
}
function Assert-Blue($x,$y,$on,$step) {
    $c=[Controls]::Pixel($x,$y)
    $blue=(($c -shr 16) -band 255) - ($c -band 255) -gt 90
    Write-Host ("Control {0} at {1},{2} BGR={3:X6} blue={4}" -f $step,$x,$y,$c,$blue)
    if ($blue -ne $on) { throw "Incorrect visible state at $step" }
}
$reg='HKCU:\Software\LidlessWin'
New-Item -Path $reg -Force | Out-Null
Set-ItemProperty $reg Lid 0 -Type DWord
Set-ItemProperty $reg Theme $(if ($Tray) {2} else {1}) -Type DWord
Set-ItemProperty $reg Dim 0 -Type DWord
# Use a plain background behind translucent window edges on the CI desktop.
Add-Type -AssemblyName System.Windows.Forms
$back=[System.Windows.Forms.Form]::new()
$back.FormBorderStyle='None'
$back.StartPosition='Manual'
$back.Bounds=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$back.BackColor=[Drawing.ColorTranslator]::FromHtml($(if ($Tray) {'#171823'} else {'#E6EBF3'}))
$back.Show()
$back.Refresh()
[System.Windows.Forms.Application]::DoEvents()
$exe=Join-Path (Split-Path $PSScriptRoot) 'Lidless.exe'
$p=Start-Process -FilePath $exe -ArgumentList $(if ($Tray) {'--tray'} else {'--show'}) -PassThru
try {
    Start-Sleep -Seconds 2
    [Controls]::h=[Controls]::FindWindow('LidlessWinPanel1','Lidless for Windows')
    if ($Tray) { [Controls]::OpenTray(); Start-Sleep -Seconds 1 }
    if (![Controls]::IsWindowVisible([Controls]::h)) { throw 'Missing panel' }
    $b=[Controls]::Box()
    Write-Host "Window $($b.x),$($b.y) to $($b.r),$($b.b)"
    Assert-Blue 282 56 $false 'initial'
    Save-Panel 'idle'
    [Controls]::Click(295,56)
    Assert-Blue 282 56 $true 'switch on'
    [Controls]::Click(295,56)
    Assert-Blue 282 56 $false 'switch off'
    [Controls]::Click(127,163)
    Assert-Blue 282 56 $true 'timer enabled'
    Assert-Blue 100 139 $true 'one hour'
    Assert-Blue 150 139 $false 'one hour limit'
    Save-Panel 'timer'
    [Controls]::Drag(127,215)
    Assert-Blue 190 139 $true 'drag to four hours'
    [Controls]::Click(39,163)
    Assert-Blue 282 56 $false 'off preset'
    [Controls]::Click(83,202)
    Start-Sleep -Milliseconds 300
    if ([Controls]::Box().b - [Controls]::Box().y -lt 1.8*($b.b-$b.y)) {throw 'Settings did not expand'}
    [Controls]::Click(292,443)
    if ((Get-ItemProperty $reg).Dim -ne 1) {throw 'Dim preference did not change'}
    Assert-Blue 286 443 $true 'dim on'
    Save-Panel 'settings'
    [Controls]::Click(292,443)
    Assert-Blue 286 443 $false 'dim off'
    [Controls]::Click(292,246)
    Assert-Blue 286 246 $false 'battery guard off'
    [Controls]::Click(292,246)
    Assert-Blue 286 246 $true 'battery guard on'
    [Controls]::Click(83,202)
    [Controls]::Wheel(120)
    Assert-Blue 282 56 $true 'wheel starts 30 minutes'
    [Controls]::Wheel(-120)
    Assert-Blue 282 56 $false 'wheel back to off'
} finally {
    if ([Controls]::h -ne [IntPtr]::Zero) { [void][Controls]::PostMessage([Controls]::h,0x8003,[IntPtr]0,[IntPtr]0) }
    $null=$p.WaitForExit(4000)
    $back.Dispose()
}
