param([string]$Pattern='*-Msx2-*.ppm',[string]$Suffix='')
Add-Type -AssemblyName System.Drawing
foreach ($p in (Get-ChildItem captures -Filter $Pattern)) {
$b=[IO.File]::ReadAllBytes($p.FullName)
$ends=@(); for($i=0;$ends.Count -lt 3;$i++){if($b[$i] -eq 10){$ends+=$i}}
$dim=[Text.Encoding]::ASCII.GetString($b,$ends[0]+1,$ends[1]-$ends[0]-1).Split(' ')
$w=[int]$dim[0]; $h=[int]$dim[1]; $bmp=New-Object Drawing.Bitmap $w,$h
$off=$ends[2]+1
for($y=0;$y -lt $h;$y++){for($x=0;$x -lt $w;$x++){$bmp.SetPixel($x,$y,[Drawing.Color]::FromArgb($b[$off],$b[$off+1],$b[$off+2]));$off+=3}}
$dest=Join-Path $p.DirectoryName ($p.BaseName+$Suffix+'.png')
$bmp.Save($dest);$bmp.Dispose()
}
