# Run in a separate PowerShell process. No focus changes, input, clipboard or saves.
[CmdletBinding()]
param([Parameter(Mandatory)][string] $Launch,
      [Parameter(Mandatory)][string] $Destination,
      [Parameter(Mandatory)][ValidateSet('before','after','check')][string] $Phase,
      [Parameter(Mandatory)][string] $State)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$record = Get-Content -LiteralPath $Launch -Raw -Encoding UTF8 | ConvertFrom-Json
$game = Get-Process -Id $record.pid
$exe = [IO.Path]::GetFullPath((Join-Path $record.folder 'first-light.exe'))
if ($game.Path -ne $exe -or $game.MainWindowHandle -eq 0 -or
    (Get-FileHash -LiteralPath $exe).Hash -ne $record.sha256) {
    throw 'The running game does not match this launch record.'
}
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class MiraClient {
    [StructLayout(LayoutKind.Sequential)] struct Box { public int l,t,r,b; }
    [StructLayout(LayoutKind.Sequential)] struct Point { public int x,y; }
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr mode);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out Box r);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref Point pt);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point pt);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h, uint flag);
    public static int[] Bounds(IntPtr h, uint expected) {
        Box r;
        var p = new Point();
        uint pid;
        if (GetForegroundWindow()!=h || IsIconic(h) || !IsWindowVisible(h) ||
            GetWindowThreadProcessId(h, out pid)==0 || pid!=expected ||
            !GetClientRect(h,out r) || !ClientToScreen(h,ref p) || r.r<=0 || r.b<=0)
            throw new InvalidOperationException("Need the target game in the foreground.");
        for(int x=2; x<r.r; x+=Math.Max(1,r.r/10-1))
            for(int y=2; y<r.b; y+=Math.Max(1,r.b/8-1))
                if(GetAncestor(WindowFromPoint(new Point{x=p.x+x,y=p.y+y}),2)!=h)
                    throw new InvalidOperationException("Client may be obscured. Check the window.");
        return new int[] {p.x,p.y,r.r,r.b};
    }
}
"@
$handle = $game.MainWindowHandle
$old = [MiraClient]::SetThreadDpiAwarenessContext([IntPtr](-4))
if ($old -eq [IntPtr]::Zero) { throw 'Physical client pixels unavailable.' }
$canvas = $null
try {
    $box = [MiraClient]::Bounds($handle,$game.Id)
    $canvas = [Drawing.Bitmap]::new($box[2],$box[3],[Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $dc = [Drawing.Graphics]::FromImage($canvas)
    try {
        $utc = [DateTime]::UtcNow.ToString('o')
        $dc.CopyFromScreen($box[0],$box[1],0,0,$canvas.Size,[Drawing.CopyPixelOperation]::SourceCopy)
    } finally { $dc.Dispose() }
    $check = [MiraClient]::Bounds($handle,$game.Id)
    if (($box -join ',') -ne ($check -join ',')) { throw 'Window moved. Discarded the capture.' }
    $where = New-Item -ItemType Directory -Path $Destination -ErrorAction Stop
    $path = Join-Path $where.FullName 'client.png'
    $stream = [IO.File]::Open($path,'CreateNew','Write','None')
    try { $canvas.Save($stream,[Drawing.Imaging.ImageFormat]::Png) } finally { $stream.Dispose() }
} finally {
    [void][MiraClient]::SetThreadDpiAwarenessContext($old)
    if ($null -ne $canvas) { $canvas.Dispose() }
}
$meta = [ordered]@{
    source='client.png'; sha256=(Get-FileHash -LiteralPath $path).Hash
    phase=$Phase; state=$State; kind='live window'; captured=$utc; pid=$game.Id
    width=$box[2]; height=$box[3]; build=$record.sha256
    seed=$record.seed; profile=$record.profile
}
$meta | ConvertTo-Json | Out-File -FilePath (Join-Path $where.FullName 'client.json') -NoClobber -Encoding utf8
$meta | ConvertTo-Json
