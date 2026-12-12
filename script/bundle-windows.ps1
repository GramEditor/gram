#Requires -Version 7.4

using namespace System
using namespace System.IO
using namespace System.Text

<#
    .SYNOPSIS
    Creates a Windows package for distribution.

    .DESCRIPTION
    Creates a Windows package for distribution.

    .PARAMETER WixPath
    Specifies the path to the WiX v3 toolkit.
#>

[CmdletBinding()]
param(
    [string] $WixPath = $Env:WIX
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

<#
    Functions
#>

function Get-SupportedExtension
{
    <#
        .SYNOPSIS
        Retrieves a list of file extensions supported by Gram.

        .DESCRIPTION
        Retrieves a list of file extensions supported by Gram.

        .NOTES
        This script uses the `config.toml` files in `.\crates\languages\src\<LANG>`
        to generate its output.

        However, not all path suffixes represent file extensions, and while this
        script attempts to filter out non-extension suffixes, some entries may slip
        through regardless.
    #>

    $ErrorActionPreference = 'Stop'

    $PathSuffixesRegex = '(?s)path_suffixes\s*=\s*\[(.*?)\]'
    $PathSuffixRegex = '"(.*?)"'

    $params = @{
        Path    = '.\crates\languages\src'
        Filter  = 'config.toml'
        Recurse = $true
        Depth   = 1
        File    = $true
    }
    $ConfigPaths = Get-ChildItem @params

    $Extensions = @()
    foreach ($configPath in $ConfigPaths)
    {
        $ConfigContent = Get-Content -Path $configPath -Raw

        $PathSuffixesMatches = [regex]::Matches($ConfigContent, $PathSuffixesRegex)
        foreach ($pathSuffixesMatch in $PathSuffixesMatches)
        {
            $PathSuffixMatches = [regex]::Matches($pathSuffixesMatch.Groups[1].Value, $PathSuffixRegex)
            foreach ($pathSuffixMatch in $PathSuffixMatches)
            {
                $Extension = $pathSuffixMatch.Groups[1].Value
                if (-not $Extension)
                {
                    continue
                }

                # Presume that a path suffix with capital letters is not an extension.

                if ($Extension -cmatch '[A-Z]')
                {
                    continue
                }

                # Presume that a path suffix with a period sandwiched between letters is not an extension.

                if ($Extension -cmatch '[a-z]\.[a-z]')
                {
                    continue
                }

                $Extensions += $Extension.TrimStart('.')
            }
        }
    }

    return $Extensions | Sort-Object -Unique
}

function Build-FileTypesWxi
{
    [CmdletBinding()]
    param(
        [Parameter(Mandatory, Position = 0)]
        [string] $Path,

        [Parameter(Mandatory, Position = 1)]
        [string[]] $Extension
    )

    $ErrorActionPreference = 'Stop'

    $FileTypesTemplatePath = '.\crates\gram\resources\wix\templates\FileTypes.Template.xml'
    $FileTypeTemplatePath = '.\crates\gram\resources\wix\templates\FileType.Template.xml'

    Write-Debug 'Loading templates.'

    $FileTypesTemplate = Get-Content -Path $FileTypesTemplatePath -Raw
    $FileTypeTemplate = Get-Content -Path $FileTypeTemplatePath -Raw

    Write-Debug 'Populating templates.'

    $FileTypeXmls = [StringBuilder]::new()
    foreach ($ext in $Extension)
    {
        $FileTypeXml = $FileTypeTemplate -f ".$ext", $ext.ToUpper()
        $null = $FileTypeXmls.Append($FileTypeXml)
    }

    $FileTypesWxi = $FileTypesTemplate -f $FileTypeXmls.ToString()

    Write-Debug 'Exporting result.'

    $null = New-Item -Path ([Path]::GetDirectoryName($Path)) -ItemType Directory -Force
    $FileTypesWxi | Out-File -FilePath $Path -Force
}

function ConvertTo-WixPath
{
    <#
        .SYNOPSIS
        Converts a path into an escaped WiX path.

        .DESCRIPTION
        Converts a path into an escaped WiX path.

        .PARAMETER Path
        Specifies the path to escape.
    #>

    [CmdletBinding()]
    param(
        [Parameter(Mandatory, Position = 0)]
        [string] $Path
    )

    return [Path]::GetFullPath($Path).Replace(
        [Path]::DirectorySeparatorChar.ToString(),
        [Path]::DirectorySeparatorChar + [Path]::DirectorySeparatorChar
    )
}

function Build-WixObject
{
    <#
        .SYNOPSIS
        Compiles a Windows Installer XML document into a WiX object file.

        .DESCRIPTION
        Compiles a Windows Installer XML document into a WiX object file.

        .PARAMETER Path
        Specifies the path to the Windows Installer XML document.

        .PARAMETER Destination
        Specifies the output path.

        .PARAMETER ContentPath
        Specifies the path to the contents referenced in the Windows Installer XML document.

        .PARAMETER Version
        Specifies the application's version.

        .PARAMETER Channel
        Specifies the application's release channel.

        .PARAMETER WixPath
        Specifies the path to the WiX v3 toolkit.
    #>

    [CmdletBinding()]
    param(
        [Parameter(Mandatory, Position = 0)]
        [string] $Path,

        [Parameter(Mandatory, Position = 1)]
        [string] $Destination,

        [Parameter(Mandatory, Position = 2)]
        [string] $ContentPath,

        [Parameter(Mandatory, Position = 3)]
        [string] $Version,

        [Parameter(Mandatory, Position = 4)]
        [string] $Channel,

        [Parameter(Position = 5)]
        [string] $WixPath = $Env:WIX
    )

    $EscapedPath = ConvertTo-WixPath $Path
    $EscapedDestination = ConvertTo-WixPath $Destination
    $EscapedContentPath = ConvertTo-WixPath $ContentPath

    $params = @(
        '-nologo'
        $EscapedPath
        "-dSOURCE_PATH=$EscapedContentPath"
        "-dVERSION=$Version"
        "-dRELEASE_CHANNEL=$Channel"
        '-fips'
        '-v'
        '-o'
        $EscapedDestination
    )
    . "$WixPath\bin\candle" @params
}

function Build-WixPackage
{
    <#
        .SYNOPSIS
        Builds an MSI package from a WiX object file.

        .DESCRIPTION
        Builds an MSI package from a WiX object file.

        .PARAMETER Path
        Specifies the path to the WiX object file.

        .PARAMETER Destination
        Specifies the output path.

        .PARAMETER WixPath
        Specifies the path to the WiX v3 toolkit.
    #>

    [CmdletBinding()]
    param(
        [Parameter(Mandatory, Position = 0)]
        [string] $Path,

        [Parameter(Mandatory, Position = 1)]
        [string] $Destination,

        [Parameter(Position = 2)]
        [string] $WixPath = $Env:WIX
    )

    $EscapedPath = ConvertTo-WixPath $Path
    $EscapedDestination = ConvertTo-WixPath $Destination

    $params = @(
        '-nologo'
        $EscapedPath
        '-ext'
        'WixUIExtension'
        '-cultures:en-us'
        '-out'
        $EscapedDestination
    )
    . "$WixPath\bin\light" @params
}

<#
    Entry Point
#>

$ReleasePath = '.\target\x86_64-pc-windows-msvc\release'
$WixContentPath = '.\target\x86_64-pc-windows-msvc\release\wix\x86_64'
$WindowsResourcesPath = '.\crates\gram\resources\windows'
$WixResourcesPath = '.\crates\gram\resources\wix'

Write-Debug 'Checking architecture.'

if ($Env:PROCESSOR_ARCHITECTURE -ne 'AMD64')
{
    throw [PlatformNotSupportedException]::new()
}

Write-Debug 'Installing target platform.'

rustup target add 'x86_64-pc-windows-msvc'

Write-Debug 'Fetching metadata.'

$rawMetadata = cargo metadata --no-deps --offline | ConvertFrom-Json
$Metadata = [pscustomobject]@{
    ReleaseVersion = $rawMetadata.packages |
        Where-Object { $_.name -eq 'gram' } |
        Select-Object -ExpandProperty 'version'
    ReleaseChannel = Get-Content -Path '.\crates\gram\RELEASE_CHANNEL'
}

Write-Debug 'Building Gram.'

$Env:RELEASE_CHANNEL = $Metadata.ReleaseChannel
$Env:GRAM_RELEASE_CHANNEL = $Metadata.ReleaseChannel
cargo build --release --package gram --package cli --target 'x86_64-pc-windows-msvc'

Write-Debug 'Gathering components.'

if (Test-Path $WixContentPath)
{
    Remove-Item -Path $WixContentPath -Recurse -Force
}

$null = New-Item -Path $WixContentPath -ItemType Directory -Force
$null = New-Item -Path "$WixContentPath\bin" -ItemType Directory -Force
$null = New-Item -Path "$WixContentPath\tools" -ItemType Directory -Force

Copy-Item -Path "$ReleasePath\gram.exe" -Destination "$WixContentPath\Gram.exe" -Force
Copy-Item -Path "$ReleasePath\cli.exe" -Destination "$WixContentPath\bin\gram.exe" -Force
Copy-Item -Path "$WindowsResourcesPath\gram.sh" -Destination "$WixContentPath\bin\gram" -Force
Copy-Item -Path "$WindowsResourcesPath\app-icon.ico" -Destination $WixContentPath -Force
Copy-Item -Path "$WindowsResourcesPath\app-icon-dev.ico" -Destination $WixContentPath -Force
Copy-Item -Path "$WixResourcesPath\WixDialog.bmp" -Destination $WixContentPath -Force
Copy-Item -Path "$WixResourcesPath\WixBanner.bmp" -Destination $WixContentPath -Force
Copy-Item -Path "$WixResourcesPath\LICENSE.rtf" -Destination $WixContentPath -Force

Write-Debug 'Building WXIs.'

$Extensions = Get-SupportedExtension
Build-FileTypesWxi -Path "$WixResourcesPath\generated\FileTypes.wxi" -Extension $Extensions

Write-Debug 'Compiling WiX object (system).'

$params = @{
    Path        = "$WixResourcesPath\SystemPackage.wxs"
    Destination = "$ReleasePath\wix\Gram-x86_64-System.wixobj"
    ContentPath = $WixContentPath
    Version     = $Metadata.ReleaseVersion
    Channel     = $Metadata.ReleaseChannel
    WixPath     = $WixPath
}
Build-WixObject @params

Write-Debug 'Compiling WiX object (user).'

$params = @{
    Path        = "$WixResourcesPath\UserPackage.wxs"
    Destination = "$ReleasePath\wix\Gram-x86_64-User.wixobj"
    ContentPath = $WixContentPath
    Version     = $Metadata.ReleaseVersion
    Channel     = $Metadata.ReleaseChannel
    WixPath     = $WixPath
}
Build-WixObject @params

Write-Debug 'Building MSIs (system).'

$params = @{
    Path        = "$ReleasePath\wix\Gram-x86_64-System.wixobj"
    Destination = "$ReleasePath\wix\Gram-x86_64-System.msi"
    WixPath     = $WixPath
}
Build-WixPackage @params

Write-Debug 'Building MSIs (user).'

$params = @{
    Path        = "$ReleasePath\wix\Gram-x86_64-User.wixobj"
    Destination = "$ReleasePath\wix\Gram-x86_64-User.msi"
    WixPath     = $WixPath
}
Build-WixPackage @params