[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$ErrorActionPreference='SilentlyContinue'
$paths=@('HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*')

Add-Type -AssemblyName System.Drawing
$cache=@{}
function Get-AppIcon($file){
 if(!$file -or $file -notmatch '^[a-z]:\\.+\.(exe|ico)$'){return}
 if($cache.ContainsKey($file)){return $cache[$file]}
 try{
  $icon=[Drawing.Icon]::ExtractAssociatedIcon($file)
  $bitmap=$icon.ToBitmap()
  $stream=[IO.MemoryStream]::new()
  $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
  $cache[$file]=[Convert]::ToBase64String($stream.ToArray())
  return $cache[$file]
 }catch{}finally{
  if($bitmap){$bitmap.Dispose()}
  if($icon){$icon.Dispose()}
  if($stream){$stream.Dispose()}
 }
}
function Record($name,$file,$dir,$version,$publisher,$prefs){
 if(!$name -or $name -match 'uninstall|remove |help$|kald.r|yard.m$'){return}
 $file=[Environment]::ExpandEnvironmentVariables(([string]$file -replace ',\s*-?\d+$','').Trim('" '))
 if($file -notmatch '^[a-z]:\\' -or !(Test-Path -LiteralPath $file -PathType Leaf)){$file=''}
 if($file){$dir=Split-Path -LiteralPath $file}
 if(!$prefs -and $name -match '^[\w +.-]+$' -and $name -notmatch '^\.+$'){
  foreach($base in $env:APPDATA,$env:LOCALAPPDATA){
   $candidate=Join-Path $base $name
   if(Test-Path -LiteralPath $candidate -PathType Container){$prefs=$candidate;break}
  }
 }
 [pscustomobject]@{name=$name;icon=[string](Get-AppIcon $file);dir=([string]$dir).Trim('" ');version=$version;publisher=$publisher;prefs=$prefs}
}
$rows=@(
 foreach($p in Get-ItemProperty -Path $paths){
  if($p.SystemComponent -ne 1 -and !$p.ParentKeyName -and !$p.ReleaseType){
   Record $p.DisplayName $p.DisplayIcon $p.InstallLocation $p.DisplayVersion $p.Publisher '' | Select-Object *,@{Name='registered';Expression={$true}}
  }
 }
 $shell=New-Object -ComObject WScript.Shell
 foreach($lnk in Get-ChildItem -Path ([Environment]::GetFolderPath('Programs')),([Environment]::GetFolderPath('CommonPrograms')) -Filter *.lnk -Recurse){
  $exe=$shell.CreateShortcut($lnk.FullName).TargetPath
  if($exe -match '^[a-z]:\\.+\.exe$' -and !$exe.StartsWith("$env:SystemRoot\",[StringComparison]::OrdinalIgnoreCase)){
   Record $lnk.BaseName $exe '' '' '' ''
  }
 }
 foreach($p in Get-AppxPackage){
  if(!$p.IsFramework -and !$p.IsResourcePackage -and !$p.NonRemovable -and $p.InstallLocation){
   $prefs=Join-Path "$env:LOCALAPPDATA\Packages" "$($p.PackageFamilyName)\LocalState"
   Record $p.Name '' $p.InstallLocation ([string]$p.Version) '' $prefs
  }
 }
)
ConvertTo-Json -InputObject $rows -Compress
