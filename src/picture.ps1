$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$data=[Console]::In.ReadToEnd()
if(!$data){
 $path=(Get-ItemProperty 'HKCU:\Control Panel\Desktop').WallPaper
 if($path -notmatch '^[a-zA-Z]:\\' -or [IO.DriveInfo]::new($path.Substring(0,3)).DriveType -ne 'Fixed'){exit 1}
 $file=[IO.FileInfo]::new($path)
 if($file.Length -gt 64MB){exit 1}
 $inputStream=$file.OpenRead()
}else{
 $inputStream=[IO.MemoryStream]::new([Convert]::FromBase64String($data))
}
$image=[Drawing.Image]::FromStream($inputStream)
if([long]$image.Width*$image.Height -gt 50000000){exit 1}
if($data){
 if($image.RawFormat.Guid -ne [Drawing.Imaging.ImageFormat]::Jpeg.Guid){exit 1}
 Add-Type -TypeDefinition 'using System.Runtime.InteropServices; public class DesktopImage { [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern bool SystemParametersInfoW(int action,int param,string path,int flags); }'
 $dir=[IO.Directory]::CreateDirectory([IO.Path]::Combine($env:LOCALAPPDATA,'Syncle','Wallpapers'))
 $dest=[IO.Path]::Combine($dir.FullName,[Guid]::NewGuid().ToString()+'.jpg')
 $image.Save($dest,[Drawing.Imaging.ImageFormat]::Jpeg)
 if(![DesktopImage]::SystemParametersInfoW(20,0,$dest,3)){Remove-Item -LiteralPath $dest;exit 1}
}else{
 foreach($width in 2560,1920,1280,960){
  $scale=[Math]::Min(1.0,$width/[double][Math]::Max($image.Width,$image.Height))
  $bitmap=[Drawing.Bitmap]::new($image,[Math]::Max(1,[int]($image.Width*$scale)),[Math]::Max(1,[int]($image.Height*$scale)))
  $stream=[IO.MemoryStream]::new()
  $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Jpeg)
  $bitmap.Dispose()
  if($stream.Length -le 1100000){[Console]::Write([Convert]::ToBase64String($stream.ToArray()));exit 0}
  $stream.Dispose()
 }
 exit 1
}
