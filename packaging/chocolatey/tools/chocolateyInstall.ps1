$ErrorActionPreference = 'Stop'

if (Get-OSArchitectureWidth -Compare 32) {
    throw 'Lingose 1.1.0 provides a Windows x64 executable only.'
}
if ($env:chocolateyForceX86 -eq 'true') {
    throw 'Lingose 1.1.0 does not provide an x86 executable.'
}

$packageArgs = @{
    PackageName    = 'lingose'
    UnzipLocation  = $PSScriptRoot
    Url64bit       = 'https://github.com/englishword/lingose-rust/releases/download/v1.1.0/lingose-v1.1.0-windows-x86_64.zip'
    Checksum64     = '2679ad2cbff3083320428b6722db82f0b4f1fb90d48a88edafb8f9d00b0f854a'
    ChecksumType64 = 'sha256'
}
Install-ChocolateyZipPackage @packageArgs
# Chocolatey automatically creates/removes the shim for the downloaded .exe.
# Preserve the full archive, including the project and third-party notices.
