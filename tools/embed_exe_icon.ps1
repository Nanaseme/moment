# Embed app/resources/moment.ico as the Explorer file icon of the built exe.
# Win32 UpdateResource is used so no separate resource compiler is needed.
# Usage (from the project root):
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\embed_exe_icon.ps1 -Exe app\target\release\moment.exe
param(
    [Parameter(Mandatory=$true)][string]$Exe,
    [string]$Ico = ''
)
$ErrorActionPreference = 'Stop'
if (-not $Ico) {
    $Ico = Join-Path (Split-Path $PSScriptRoot -Parent) 'app\resources\moment.ico'
}
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class MomentResUpd {
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
  public static extern IntPtr BeginUpdateResourceW(string file, bool deleteExisting);
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
  public static extern bool UpdateResourceW(IntPtr h, IntPtr type, IntPtr name, ushort lang, byte[] data, uint cb);
  [DllImport("kernel32.dll", SetLastError=true)]
  public static extern bool EndUpdateResourceW(IntPtr h, bool discard);
}
'@
$exePath = (Resolve-Path -LiteralPath $Exe).Path
$icoPath = (Resolve-Path -LiteralPath $Ico).Path
$bytes = [IO.File]::ReadAllBytes($icoPath)
if ([BitConverter]::ToUInt16($bytes, 2) -ne 1) { throw 'Not an ICO file' }
$count = [BitConverter]::ToUInt16($bytes, 4)
$entries = @()
for ($i = 0; $i -lt $count; $i++) {
    $o = 6 + 16 * $i
    $w = $bytes[$o]; $h = $bytes[$o + 1]; $colors = $bytes[$o + 2]; $res = $bytes[$o + 3]
    $planes = [BitConverter]::ToUInt16($bytes, $o + 4)
    $bits = [BitConverter]::ToUInt16($bytes, $o + 6)
    $size = [BitConverter]::ToUInt32($bytes, $o + 8)
    $offset = [BitConverter]::ToUInt32($bytes, $o + 12)
    $data = New-Object byte[] $size
    [Array]::Copy($bytes, [int]$offset, $data, 0, [int]$size)
    $entries += [pscustomobject]@{ Id = ($i + 1); W = $w; H = $h; Colors = $colors; Res = $res; Planes = $planes; Bits = $bits; Data = $data }
}
$h = [MomentResUpd]::BeginUpdateResourceW($exePath, $false)
if ($h -eq [IntPtr]::Zero) { throw ('BeginUpdateResourceW failed: ' + [Runtime.InteropServices.Marshal]::GetLastWin32Error()) }
$ok = $true
foreach ($e in $entries) {
    if (-not [MomentResUpd]::UpdateResourceW($h, [IntPtr]3, [IntPtr]$e.Id, 1033, $e.Data, [uint32]$e.Data.Length)) { $ok = $false }
}
# GRPICONDIR + GRPICONDIRENTRY for the icon group (resource type 14, name 1).
$ms = New-Object IO.MemoryStream
$bw = New-Object IO.BinaryWriter($ms)
$bw.Write([uint16]0); $bw.Write([uint16]1); $bw.Write([uint16]$count)
foreach ($e in $entries) {
    $bw.Write([byte]$e.W); $bw.Write([byte]$e.H); $bw.Write([byte]$e.Colors); $bw.Write([byte]$e.Res)
    $bw.Write([uint16]$e.Planes); $bw.Write([uint16]$e.Bits)
    $bw.Write([uint32]$e.Data.Length); $bw.Write([uint16]$e.Id)
}
$bw.Flush()
$group = $ms.ToArray()
if (-not [MomentResUpd]::UpdateResourceW($h, [IntPtr]14, [IntPtr]1, 1033, $group, [uint32]$group.Length)) { $ok = $false }
if (-not [MomentResUpd]::EndUpdateResourceW($h, (-not $ok))) { throw ('EndUpdateResourceW failed: ' + [Runtime.InteropServices.Marshal]::GetLastWin32Error()) }
if (-not $ok) { throw 'UpdateResourceW failed' }
Write-Output ("Embedded {0} icon images into {1}" -f $count, $exePath)
