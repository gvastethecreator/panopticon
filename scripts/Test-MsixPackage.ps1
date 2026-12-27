#Requires -Version 5.1

<#
.SYNOPSIS
Unpacks a built Panopticon MSIX and inspects what Windows and Partner Center will see.

.PARAMETER Register
Also registers the unpacked layout with the Windows deployment engine and removes
it again. Requires Developer Mode.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $PackagePath,
    [Parameter(Mandatory)] [string] $ExpectedVersion,
    [Parameter(Mandatory)] [string] $MakeAppxPath,
    [Parameter()] [switch] $Register
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

Add-Type -AssemblyName System.Drawing

$errors = [System.Collections.Generic.List[string]]::new()
function Assert-Package {
    param(
        [Parameter(Mandatory)] [bool] $Condition,
        [Parameter(Mandatory)] [string] $Message
    )
    if (-not $Condition) {
        $errors.Add($Message)
    }
}

$expectedAssets = [ordered]@{
    'Assets/StoreLogo.png' = @(50, 50)
    'Assets/Square44x44Logo.png' = @(44, 44)
    'Assets/Square150x150Logo.png' = @(150, 150)
    'Assets/Wide310x150Logo.png' = @(310, 150)
    'Assets/SplashScreen.png' = @(620, 300)
}
foreach ($size in @(16, 24, 32, 48, 256)) {
    foreach ($form in @('', '_altform-unplated', '_altform-lightunplated')) {
        $expectedAssets["Assets/Square44x44Logo.targetsize-$size$form.png"] = @($size, $size)
    }
}

$layout = Join-Path ([System.IO.Path]::GetTempPath()) "panopticon-msix-$([Guid]::NewGuid().ToString('N'))"
try {
    & $MakeAppxPath unpack /p $PackagePath /d $layout /o | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "MakeAppx unpack failed with exit code $LASTEXITCODE."
    }

    $files = @(Get-ChildItem -LiteralPath $layout -Recurse -File | ForEach-Object {
            $_.FullName.Substring((Get-Item -LiteralPath $layout).FullName.Length + 1).Replace('\', '/')
        })
    $packageMetadata = @(
        'AppxManifest.xml', 'AppxBlockMap.xml', 'AppxSignature.p7x', '[Content_Types].xml',
        'AppxMetadata/CodeIntegrity.cat'
    )
    $payload = @('panopticon.exe', 'LICENSE', 'README.md', 'resources.pri') + @($expectedAssets.Keys)
    foreach ($file in $files) {
        Assert-Package (($packageMetadata + $payload) -contains $file) "unexpected file in package: $file"
    }
    foreach ($file in $payload) {
        Assert-Package ($files -contains $file) "missing file in package: $file"
    }

    foreach ($asset in $expectedAssets.GetEnumerator()) {
        $assetPath = Join-Path $layout $asset.Key
        if (-not (Test-Path -LiteralPath $assetPath -PathType Leaf)) {
            continue
        }
        $image = [System.Drawing.Image]::FromFile($assetPath)
        try {
            Assert-Package ($image.Width -eq $asset.Value[0] -and $image.Height -eq $asset.Value[1]) `
                "$($asset.Key) is $($image.Width)x$($image.Height), expected $($asset.Value[0])x$($asset.Value[1])"
        }
        finally {
            $image.Dispose()
        }
    }

    $manifestPath = Join-Path $layout 'AppxManifest.xml'
    $manifestText = Get-Content -LiteralPath $manifestPath -Raw
    [xml] $manifest = $manifestText
    $ns = [System.Xml.XmlNamespaceManager]::new($manifest.NameTable)
    $ns.AddNamespace('f', 'http://schemas.microsoft.com/appx/manifest/foundation/windows10')
    $ns.AddNamespace('uap', 'http://schemas.microsoft.com/appx/manifest/uap/windows10')
    $ns.AddNamespace('desktop', 'http://schemas.microsoft.com/appx/manifest/desktop/windows10')

    Assert-Package ($manifestText -cnotmatch '__[A-Z0-9_]+__|\$[a-z]+\$') 'manifest contains an unresolved placeholder'

    $identity = $manifest.SelectSingleNode('/f:Package/f:Identity', $ns)
    $version = $identity.GetAttribute('Version')
    Assert-Package ($version -eq $ExpectedVersion) "version is $version, expected $ExpectedVersion"
    Assert-Package ($version -match '^[1-9]\d*\.\d+\.\d+\.0$') "Partner Center would reject version $version"
    Assert-Package ($identity.GetAttribute('ProcessorArchitecture') -eq 'x64') 'architecture must be x64'

    $capabilities = @($manifest.SelectNodes('/f:Package/f:Capabilities/*', $ns))
    Assert-Package ($capabilities.Count -eq 1 -and $capabilities[0].GetAttribute('Name') -eq 'runFullTrust') `
        "capabilities must be exactly runFullTrust: $(($capabilities | ForEach-Object { $_.GetAttribute('Name') }) -join ', ')"

    $families = @($manifest.SelectNodes('/f:Package/f:Dependencies/f:TargetDeviceFamily', $ns))
    Assert-Package ($families.Count -eq 1 -and $families[0].GetAttribute('Name') -eq 'Windows.Desktop') `
        'the only TargetDeviceFamily must be Windows.Desktop'

    $languages = @($manifest.SelectNodes('/f:Package/f:Resources/f:Resource', $ns) | ForEach-Object { $_.GetAttribute('Language') })
    Assert-Package (($languages -join ',') -eq 'en-US') `
        "the UI is English only, but the manifest declares: $($languages -join ', ')"

    $application = $manifest.SelectSingleNode('/f:Package/f:Applications/f:Application', $ns)
    Assert-Package ($application.GetAttribute('Executable') -eq 'panopticon.exe') 'Application executable must be panopticon.exe'

    $startupExtension = $manifest.SelectSingleNode('//desktop:Extension[@Category="windows.startupTask"]', $ns)
    Assert-Package ($null -ne $startupExtension) 'the windows.startupTask extension is missing'
    if ($null -ne $startupExtension) {
        Assert-Package ($startupExtension.GetAttribute('Executable') -eq 'panopticon.exe') 'startup task executable must be panopticon.exe'
        $task = $startupExtension.SelectSingleNode('desktop:StartupTask', $ns)
        Assert-Package ($task.GetAttribute('TaskId') -eq 'PanopticonStartup') 'startup TaskId must match the app'
        Assert-Package ($task.GetAttribute('Enabled') -eq 'false') 'the startup task must be opt-in'
    }

    $executablePath = Join-Path $layout 'panopticon.exe'
    if (Test-Path -LiteralPath $executablePath -PathType Leaf) {
        $binary = [System.Text.Encoding]::GetEncoding(28591).GetString([System.IO.File]::ReadAllBytes($executablePath))
        foreach ($forbidden in @('api.github.com', 'winhttp.dll')) {
            Assert-Package ($binary.IndexOf($forbidden, [StringComparison]::OrdinalIgnoreCase) -lt 0) `
                "the Store executable references $forbidden, so it can reach the GitHub updater path"
        }
    }

    if ($Register -and $errors.Count -eq 0) {
        if ($PSVersionTable.PSEdition -eq 'Core') {
            Import-Module Appx -UseWindowsPowerShell -WarningAction SilentlyContinue
        }
        $name = $identity.GetAttribute('Name')
        Add-AppxPackage -Register $manifestPath
        try {
            $installed = Get-AppxPackage -Name $name
            Assert-Package ($null -ne $installed) "Windows did not register the package $name"
        }
        finally {
            Get-AppxPackage -Name $name | ForEach-Object { Remove-AppxPackage -Package $_.PackageFullName }
        }
        Write-Host 'Windows accepted and removed the unpacked package registration.' -ForegroundColor Green
    }
}
finally {
    if (Test-Path -LiteralPath $layout) {
        [System.IO.Directory]::Delete($layout, $true)
    }
}

if ($errors.Count -gt 0) {
    throw "MSIX inspection failed:`n - $($errors -join "`n - ")"
}
Write-Host "MSIX inspection passed: $PackagePath" -ForegroundColor Green
exit 0
