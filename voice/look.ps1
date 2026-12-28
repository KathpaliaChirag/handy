# CLAUDE 28-12-26 :: takes ONE picture of the screen, only when asked, and prints
# where it saved it. The same file is replaced each time, so pictures do not pile up.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Name Dpi -Namespace Handy -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();'
# Without this, a scaled display gives a cropped picture.
[void][Handy.Dpi]::SetProcessDPIAware()
$r = [System.Windows.Forms.SystemInformation]::VirtualScreen
$shot = New-Object System.Drawing.Bitmap $r.Width, $r.Height
$g = [System.Drawing.Graphics]::FromImage($shot)
$g.CopyFromScreen($r.Location, [System.Drawing.Point]::Empty, $r.Size)
$file = Join-Path $env:TEMP 'claude-look.png'
$shot.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $shot.Dispose()
$file
