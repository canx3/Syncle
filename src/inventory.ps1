[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$ErrorActionPreference='SilentlyContinue'
$paths=@('HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*')
$names=@(Get-ItemProperty -Path $paths | Where-Object {$_.DisplayName -and $_.SystemComponent -ne 1} | Select-Object -ExpandProperty DisplayName)
$names+=@(Get-StartApps | Select-Object -ExpandProperty Name)
$names+=@(Get-AppxPackage | Where-Object { !$_.IsFramework -and !$_.IsResourcePackage } | Select-Object -ExpandProperty Name)
ConvertTo-Json -InputObject @($names | Sort-Object -Unique) -Compress
